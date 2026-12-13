//! A small CPU rasteriser for egui meshes.
//!
//! egui hands us anti-aliased (feathered) triangles in premultiplied, gamma-space colour, so all that is
//! needed is triangle filling with barycentric interpolation, bilinear texture sampling and "over"
//! blending. Drawing on the CPU keeps the GPU driver stack (tens of MB) out of the process and works
//! the same over Remote Desktop and in VMs without graphics drivers.

use std::collections::HashMap;

use egui::epaint::textures::{TextureFilter, TexturesDelta};
use egui::epaint::{ClippedPrimitive, ImageData, Primitive, TextureId, Vertex};

struct Texture {
    width: usize,
    height: usize,
    /// Premultiplied RGBA.
    pixels: Vec<[u8; 4]>,
    linear: bool,
}

#[derive(Default)]
pub struct Raster {
    textures: HashMap<TextureId, Texture>,
}

impl Raster {
    /// Applies texture uploads. Call before [`Raster::paint`]; call [`Raster::free_textures`] after it.
    pub fn set_textures(&mut self, delta: &TexturesDelta) {
        for (id, deltas) in &delta.set {
            for d in deltas {
                let ImageData::Color(image) = &d.image;
                let [w, h] = image.resolution();
                let src: Vec<[u8; 4]> = image.pixels().iter().map(|c| c.to_array()).collect();
                let linear = d.options.magnification == TextureFilter::Linear;
                match d.pos {
                    None => {
                        self.textures.insert(*id, Texture { width: w, height: h, pixels: src, linear });
                    }
                    Some([x, y]) => {
                        if let Some(tex) = self.textures.get_mut(id) {
                            for row in 0..h {
                                let dst = (y + row) * tex.width + x;
                                tex.pixels[dst..dst + w].copy_from_slice(&src[row * w..row * w + w]);
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn free_textures(&mut self, delta: &TexturesDelta) {
        for id in &delta.free {
            self.textures.remove(id);
        }
    }

    /// Clears `target` (0x00RRGGBB, `width` × `height`) to `background` and draws the primitives into it.
    pub fn paint(&self, target: &mut [u32], width: usize, height: usize, prims: &[ClippedPrimitive], pixels_per_point: f32, background: u32) {
        if width == 0 || height == 0 {
            return;
        }
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).clamp(1, 8);
        let band_rows = height.div_ceil(threads).max(16);
        std::thread::scope(|scope| {
            for (i, band) in target[..width * height].chunks_mut(band_rows * width).enumerate() {
                let y0 = i * band_rows;
                scope.spawn(move || {
                    band.fill(background);
                    let rows = band.len() / width;
                    let mut ctx = Band { pixels: band, width, y0, y1: y0 + rows };
                    for prim in prims {
                        self.paint_primitive(&mut ctx, prim, pixels_per_point);
                    }
                });
            }
        });
    }

    fn paint_primitive(&self, band: &mut Band<'_>, prim: &ClippedPrimitive, ppp: f32) {
        let c = prim.clip_rect;
        let clip = Clip {
            x0: ((c.min.x * ppp).round().max(0.0) as usize).min(band.width),
            x1: ((c.max.x * ppp).round().max(0.0) as usize).min(band.width),
            y0: ((c.min.y * ppp).round().max(0.0) as usize).clamp(band.y0, band.y1),
            y1: ((c.max.y * ppp).round().max(0.0) as usize).clamp(band.y0, band.y1),
        };
        if clip.x0 >= clip.x1 || clip.y0 >= clip.y1 {
            return;
        }
        match &prim.primitive {
            Primitive::Mesh(mesh) => {
                let tex = self.textures.get(&mesh.texture_id);
                for t in mesh.indices.as_chunks::<3>().0 {
                    let v = [&mesh.vertices[t[0] as usize], &mesh.vertices[t[1] as usize], &mesh.vertices[t[2] as usize]];
                    triangle(band, &clip, v, ppp, tex);
                }
            }
            Primitive::Clear(rect) => {
                let x0 = ((rect.min.x * ppp).round().max(0.0) as usize).clamp(clip.x0, clip.x1);
                let x1 = ((rect.max.x * ppp).round().max(0.0) as usize).clamp(clip.x0, clip.x1);
                let y0 = ((rect.min.y * ppp).round().max(0.0) as usize).clamp(clip.y0, clip.y1);
                let y1 = ((rect.max.y * ppp).round().max(0.0) as usize).clamp(clip.y0, clip.y1);
                for y in y0..y1 {
                    let row = (y - band.y0) * band.width;
                    band.pixels[row + x0..row + x1].fill(0);
                }
            }
            Primitive::Callback(_) => {}
        }
    }
}

struct Band<'a> {
    pixels: &'a mut [u32],
    width: usize,
    y0: usize,
    y1: usize,
}

struct Clip {
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
}

#[inline]
fn edge(ax: f32, ay: f32, bx: f32, by: f32, px: f32, py: f32) -> f32 {
    (bx - ax) * (py - ay) - (by - ay) * (px - ax)
}

/// Top-left fill rule for a clockwise-in-screen-space edge, so shared edges are drawn exactly once.
#[inline]
fn is_top_left(ax: f32, ay: f32, bx: f32, by: f32) -> bool {
    (ay == by && bx < ax) || by > ay
}

fn triangle(band: &mut Band<'_>, clip: &Clip, v: [&Vertex; 3], ppp: f32, tex: Option<&Texture>) {
    let (mut a, mut b, c) = (v[0], v[1], v[2]);
    let (mut ax, mut ay) = (a.pos.x * ppp, a.pos.y * ppp);
    let (mut bx, mut by) = (b.pos.x * ppp, b.pos.y * ppp);
    let (cx, cy) = (c.pos.x * ppp, c.pos.y * ppp);
    let mut area = edge(ax, ay, bx, by, cx, cy);
    if area.abs() < 1e-6 {
        return;
    }
    if area < 0.0 {
        std::mem::swap(&mut a, &mut b);
        std::mem::swap(&mut ax, &mut bx);
        std::mem::swap(&mut ay, &mut by);
        area = -area;
    }

    let min_x = (ax.min(bx).min(cx).floor().max(0.0) as usize).max(clip.x0);
    let max_x = (ax.max(bx).max(cx).ceil().max(0.0) as usize).min(clip.x1);
    let min_y = (ay.min(by).min(cy).floor().max(0.0) as usize).max(clip.y0);
    let max_y = (ay.max(by).max(cy).ceil().max(0.0) as usize).min(clip.y1);
    if min_x >= max_x || min_y >= max_y {
        return;
    }

    let tl0 = is_top_left(bx, by, cx, cy);
    let tl1 = is_top_left(cx, cy, ax, ay);
    let tl2 = is_top_left(ax, ay, bx, by);
    let inv = 1.0 / area;

    let solid = a.color == b.color && b.color == c.color && a.uv == b.uv && b.uv == c.uv;
    let solid_color = if solid { modulate(a.color.to_array(), sample(tex, a.uv.x, a.uv.y)) } else { [0.0; 4] };
    if solid && solid_color[3] <= 0.0 && solid_color[0] <= 0.0 {
        return; // fully transparent
    }

    let ca = to_f32(a.color.to_array());
    let cb = to_f32(b.color.to_array());
    let cc = to_f32(c.color.to_array());

    // Edge function steps per pixel in x.
    let (dx0, dx1, dx2) = (-(cy - by), -(ay - cy), -(by - ay));

    for py in min_y..max_y {
        let fy = py as f32 + 0.5;
        let fx = min_x as f32 + 0.5;
        let mut w0 = edge(bx, by, cx, cy, fx, fy);
        let mut w1 = edge(cx, cy, ax, ay, fx, fy);
        let mut w2 = edge(ax, ay, bx, by, fx, fy);
        let row = (py - band.y0) * band.width;
        for px in min_x..max_x {
            let inside = (w0 > 0.0 || (w0 == 0.0 && tl0)) && (w1 > 0.0 || (w1 == 0.0 && tl1)) && (w2 > 0.0 || (w2 == 0.0 && tl2));
            if inside {
                let src = if solid {
                    solid_color
                } else {
                    let (l0, l1, l2) = (w0 * inv, w1 * inv, w2 * inv);
                    let col = [
                        ca[0] * l0 + cb[0] * l1 + cc[0] * l2,
                        ca[1] * l0 + cb[1] * l1 + cc[1] * l2,
                        ca[2] * l0 + cb[2] * l1 + cc[2] * l2,
                        ca[3] * l0 + cb[3] * l1 + cc[3] * l2,
                    ];
                    let u = a.uv.x * l0 + b.uv.x * l1 + c.uv.x * l2;
                    let vv = a.uv.y * l0 + b.uv.y * l1 + c.uv.y * l2;
                    let t = sample(tex, u, vv);
                    [col[0] * t[0], col[1] * t[1], col[2] * t[2], col[3] * t[3]]
                };
                let dst = &mut band.pixels[row + px];
                *dst = blend(*dst, src);
            }
            w0 += dx0;
            w1 += dx1;
            w2 += dx2;
        }
    }
}

#[inline]
fn to_f32(c: [u8; 4]) -> [f32; 4] {
    [c[0] as f32, c[1] as f32, c[2] as f32, c[3] as f32]
}

/// Vertex colour (0..255) times texel (0..1).
#[inline]
fn modulate(c: [u8; 4], t: [f32; 4]) -> [f32; 4] {
    [c[0] as f32 * t[0], c[1] as f32 * t[1], c[2] as f32 * t[2], c[3] as f32 * t[3]]
}

/// Samples a texel as 0..1 premultiplied RGBA. A missing texture samples as white.
#[inline]
fn sample(tex: Option<&Texture>, u: f32, v: f32) -> [f32; 4] {
    let Some(t) = tex else { return [1.0; 4] };
    if t.width == 0 || t.height == 0 {
        return [1.0; 4];
    }
    let fx = u * t.width as f32;
    let fy = v * t.height as f32;
    let max_x = t.width - 1;
    let max_y = t.height - 1;
    if !t.linear {
        let x = (fx as isize).clamp(0, max_x as isize) as usize;
        let y = (fy as isize).clamp(0, max_y as isize) as usize;
        let p = t.pixels[y * t.width + x];
        return [p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0, p[3] as f32 / 255.0];
    }
    let fx = fx - 0.5;
    let fy = fy - 0.5;
    let x0f = fx.floor();
    let y0f = fy.floor();
    let tx = fx - x0f;
    let ty = fy - y0f;
    let x0 = (x0f as isize).clamp(0, max_x as isize) as usize;
    let y0 = (y0f as isize).clamp(0, max_y as isize) as usize;
    let x1 = (x0f as isize + 1).clamp(0, max_x as isize) as usize;
    let y1 = (y0f as isize + 1).clamp(0, max_y as isize) as usize;
    let p00 = t.pixels[y0 * t.width + x0];
    let p10 = t.pixels[y0 * t.width + x1];
    let p01 = t.pixels[y1 * t.width + x0];
    let p11 = t.pixels[y1 * t.width + x1];
    let mut out = [0.0; 4];
    for i in 0..4 {
        let top = p00[i] as f32 + (p10[i] as f32 - p00[i] as f32) * tx;
        let bottom = p01[i] as f32 + (p11[i] as f32 - p01[i] as f32) * tx;
        out[i] = (top + (bottom - top) * ty) / 255.0;
    }
    out
}

/// Premultiplied "over" blend of `src` (0..255 floats) onto an opaque 0x00RRGGBB pixel.
#[inline]
fn blend(dst: u32, src: [f32; 4]) -> u32 {
    let k = 1.0 - (src[3] / 255.0).clamp(0.0, 1.0);
    let dr = ((dst >> 16) & 0xFF) as f32;
    let dg = ((dst >> 8) & 0xFF) as f32;
    let db = (dst & 0xFF) as f32;
    let r = (src[0] + dr * k).round().clamp(0.0, 255.0) as u32;
    let g = (src[1] + dg * k).round().clamp(0.0, 255.0) as u32;
    let b = (src[2] + db * k).round().clamp(0.0, 255.0) as u32;
    (r << 16) | (g << 8) | b
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::epaint::{Color32, Mesh, Pos2, Rect};

    fn render(mesh: Mesh, w: usize, h: usize) -> Vec<u32> {
        let mut fb = vec![0u32; w * h];
        let prim = ClippedPrimitive { clip_rect: Rect::EVERYTHING, primitive: Primitive::Mesh(mesh) };
        Raster::default().paint(&mut fb, w, h, &[prim], 1.0, 0x000000);
        fb
    }

    #[test]
    fn opaque_rect_covers_exact_pixels_once() {
        let mut mesh = Mesh::default();
        mesh.add_colored_rect(Rect::from_min_max(Pos2::new(2.0, 1.0), Pos2::new(6.0, 4.0)), Color32::from_rgb(10, 20, 30));
        let fb = render(mesh, 8, 6);
        for y in 0..6 {
            for x in 0..8 {
                let inside = (2..6).contains(&x) && (1..4).contains(&y);
                assert_eq!(fb[y * 8 + x], if inside { 0x0A141E } else { 0 }, "pixel {x},{y}");
            }
        }
    }

    #[test]
    fn translucent_quad_has_no_double_blended_diagonal() {
        let mut mesh = Mesh::default();
        mesh.add_colored_rect(Rect::from_min_max(Pos2::ZERO, Pos2::new(8.0, 8.0)), Color32::from_white_alpha(128));
        let fb = render(mesh, 8, 8);
        let first = fb[0];
        assert!(fb.iter().all(|&p| p == first), "uneven coverage: {fb:x?}");
    }
}
