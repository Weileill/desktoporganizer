//! The live preview: a miniature of the target monitor with every icon where it will land, coloured by
//! file type or category, plus an editable colour legend.

use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{Align2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use super::theme::{CATEGORY_PALETTE, Tokens, from_hsl, mix, parse_hex, readable_on, to_hsl};
use super::widgets::{icon, icon_font, semibold};
use crate::i18n::{group_name, t};
use crate::layout::{DesktopItem, ItemKind, Plan};
use crate::settings::{ColorBy, OTHER_CATEGORY, Settings};

pub fn category_color(settings: &Settings, index: usize) -> Color32 {
    settings.categories[index]
        .color
        .as_deref()
        .and_then(parse_hex)
        .unwrap_or_else(|| parse_hex(CATEGORY_PALETTE[index % CATEGORY_PALETTE.len()]).unwrap_or(Color32::GRAY))
}

fn hex_or(hex: &str, fallback: Color32) -> Color32 {
    parse_hex(hex).unwrap_or(fallback)
}

pub fn folder_color(s: &Settings) -> Color32 {
    hex_or(&s.folder_color, Color32::from_rgb(0xEA, 0xB3, 0x08))
}

pub fn system_color(s: &Settings) -> Color32 {
    hex_or(&s.system_color, Color32::from_rgb(0x64, 0x74, 0x8B))
}

pub fn other_color(s: &Settings) -> Color32 {
    hex_or(&s.other_color, Color32::from_rgb(0x94, 0xA3, 0xB8))
}

/// The colour for a file extension: the user's override, else a shade of its category's colour, so
/// related types look related but stay distinguishable. Unknown extensions get a muted colour of their own.
pub fn extension_color(s: &Settings, ext: &str) -> Color32 {
    if let Some(c) = s.extension_colors.get(ext).and_then(|h| parse_hex(h)) {
        return c;
    }
    derived_extension_color(s, ext)
}

pub fn derived_extension_color(s: &Settings, ext: &str) -> Color32 {
    for (ci, cat) in s.categories.iter().enumerate() {
        if let Some(ei) = cat.extensions.iter().position(|e| e.eq_ignore_ascii_case(ext)) {
            return shade(category_color(s, ci), ei);
        }
    }
    if ext.is_empty() {
        return other_color(s);
    }
    // FNV-1a: stable across runs.
    let hash = ext.bytes().fold(0x811C_9DC5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193));
    from_hsl((hash % 360) as f32, 0.30, 0.56)
}

/// The i-th distinct variation of a base colour (i = 0 is the base itself).
fn shade(base: Color32, i: usize) -> Color32 {
    if i == 0 {
        return base;
    }
    let (h, s, l) = to_hsl(base);
    let f = ((i as f32 * 0.618_034 + 0.5) % 1.0) - 0.5;
    let dl = [0.0, 0.11, -0.11][i % 3];
    from_hsl(h + f * 64.0, s, (l + dl).clamp(0.30, 0.72))
}

pub fn item_color(s: &Settings, item: &DesktopItem) -> Color32 {
    match item.kind {
        ItemKind::System => system_color(s),
        ItemKind::Folder => folder_color(s),
        ItemKind::File => match s.preview_color_by {
            ColorBy::Extension => extension_color(s, &item.extension),
            ColorBy::Category => match s.categories.iter().position(|c| c.extensions.iter().any(|e| e.eq_ignore_ascii_case(&item.extension))) {
                Some(i) => category_color(s, i),
                None => other_color(s),
            },
        },
    }
}

pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = bytes as f64;
    let mut u = 0;
    while v >= 1024.0 && u < UNITS.len() - 1 {
        v /= 1024.0;
        u += 1;
    }
    if u == 0 { format!("{bytes} B") } else { format!("{v:.1} {}", UNITS[u]) }
}

fn gradient_rect(painter: &egui::Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = Mesh::default();
    for (pos, color) in [(rect.left_top(), top), (rect.right_top(), top), (rect.right_bottom(), bottom), (rect.left_bottom(), bottom)] {
        mesh.vertices.push(Vertex { pos, uv: WHITE_UV, color });
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(mesh);
}

/// Draws the miniature screen, at most `max_height` tall. Shows a tooltip for the icon under the pointer.
pub fn canvas(ui: &mut Ui, tk: &Tokens, s: &Settings, plan: &Plan, max_height: f32) {
    let area = plan.area;
    if area.w <= 0 || area.h <= 0 {
        return;
    }
    let aspect = area.w as f32 / area.h as f32;
    let bezel = 7.0;
    let mut w = ui.available_width() - 2.0 * bezel;
    let mut h = w / aspect;
    if h > max_height - 2.0 * bezel {
        h = (max_height - 2.0 * bezel).max(60.0);
        w = h * aspect;
    }
    let (outer, response) = ui.allocate_exact_size(vec2(ui.available_width(), h + 2.0 * bezel), Sense::hover());
    let screen = Rect::from_center_size(outer.center(), vec2(w, h));
    let painter = ui.painter_at(outer);
    painter.rect_filled(screen.expand(bezel), CornerRadius::same(12), tk.bezel);
    let wallpaper = painter.with_clip_rect(screen);
    gradient_rect(&wallpaper, screen, mix(tk.screen, tk.accent, 0.30), mix(tk.screen, tk.accent, 0.06));

    let scale = w / area.w as f32;
    let cell = vec2(plan.cell.0 as f32 * scale, plan.cell.1 as f32 * scale);
    let hover = response.hover_pos();
    let mut hovered: Option<&DesktopItem> = None;

    for p in &plan.placements {
        let item = plan.item(p);
        let min = pos2(screen.left() + (p.position.x - area.x) as f32 * scale, screen.top() + (p.position.y - area.y) as f32 * scale);
        let cell_rect = Rect::from_min_size(min, cell);
        if !screen.intersects(cell_rect) {
            continue;
        }
        let color = item_color(s, item);
        let is_hovered = hover.is_some_and(|h| cell_rect.contains(h));
        if is_hovered {
            hovered = Some(item);
            wallpaper.rect_filled(cell_rect.shrink(0.5), CornerRadius::same(4), Color32::from_white_alpha(28));
            wallpaper.rect_stroke(cell_rect.shrink(0.5), CornerRadius::same(4), Stroke::new(1.0, Color32::from_white_alpha(140)), StrokeKind::Inside);
        }
        draw_icon(&wallpaper, s, item, cell_rect, color);
    }

    if plan.placements.is_empty() {
        wallpaper.text(
            screen.center(),
            Align2::CENTER_CENTER,
            t("No icons on this desktop", "桌面上沒有圖示"),
            FontId::proportional(13.0),
            Color32::from_white_alpha(160),
        );
    }

    if let Some(item) = hovered {
        response.on_hover_ui_at_pointer(|ui| {
            ui.label(RichText::new(&item.name).font(semibold(13.5)));
            let kind = match item.kind {
                ItemKind::System => group_name("System"),
                ItemKind::Folder => group_name("Folders"),
                ItemKind::File => {
                    let cat = group_name(s.category_of(&item.extension));
                    let ext = if item.extension.is_empty() { t("no extension", "無副檔名").to_owned() } else { item.extension.clone() };
                    format!("{cat} · {ext} · {}", human_size(item.size))
                }
            };
            ui.label(RichText::new(kind).size(12.0).weak());
        });
    }
}

fn draw_icon(painter: &egui::Painter, s: &Settings, item: &DesktopItem, cell: Rect, color: Color32) {
    // Like a real desktop icon: a square glyph in the upper part of the cell and the name below it.
    let side = (cell.width().min(cell.height() * 0.62) * 0.74).max(3.0);
    let top = cell.top() + cell.height() * 0.10;
    let glyph = Rect::from_min_size(pos2(cell.center().x - side / 2.0, top), vec2(side, side));
    let radius = CornerRadius::same((side * 0.18).clamp(1.0, 6.0) as u8);

    match item.kind {
        ItemKind::Folder => {
            let tab = Rect::from_min_size(glyph.left_top() + vec2(0.0, side * 0.06), vec2(side * 0.45, side * 0.2));
            painter.rect_filled(tab, radius, mix(color, Color32::BLACK, 0.18));
            let body = Rect::from_min_max(glyph.left_top() + vec2(0.0, side * 0.18), glyph.right_bottom() - vec2(0.0, side * 0.04));
            painter.rect_filled(body, radius, color);
        }
        _ => {
            painter.rect_filled(glyph, radius, color);
        }
    }

    if side >= 16.0 {
        let fg = readable_on(color);
        match item.kind {
            ItemKind::System => {
                painter.text(glyph.center(), Align2::CENTER_CENTER, icon::SYSTEM, icon_font(side * 0.5), fg);
            }
            ItemKind::File if s.preview_labels && !item.extension.is_empty() => {
                let label: String = item.extension.trim_start_matches('.').chars().take(4).collect::<String>().to_uppercase();
                let size = (side * if label.chars().count() > 3 { 0.27 } else { 0.32 }).clamp(6.0, 13.0);
                painter.text(glyph.center(), Align2::CENTER_CENTER, label, FontId::new(size, egui::FontFamily::Name(super::fonts::SEMIBOLD.into())), fg);
            }
            _ => {}
        }
    }

    // The file name, as a soft bar.
    let bar_h = (cell.height() * 0.06).clamp(1.5, 4.0);
    let bar_w = cell.width() * 0.62;
    let bar = Rect::from_center_size(pos2(cell.center().x, glyph.bottom() + bar_h * 2.2), vec2(bar_w, bar_h));
    painter.rect_filled(bar, CornerRadius::same(2), Color32::from_white_alpha(70));
}

/// What a legend entry's colour belongs to.
#[derive(Clone, PartialEq)]
enum Target {
    Folders,
    System,
    Extension(String),
    Category(usize),
    Other,
}

/// The colour key under the preview. Clicking a swatch edits that colour.
pub fn legend(ui: &mut Ui, tk: &Tokens, s: &mut Settings, plan: &Plan) {
    let mut entries: Vec<(Target, String, usize, Color32)> = Vec::new();
    let all = plan.groups.iter().flat_map(|g| g.items.iter());
    let folders = all.clone().filter(|i| i.kind == ItemKind::Folder).count();
    let system = all.clone().filter(|i| i.kind == ItemKind::System).count();
    if folders > 0 {
        entries.push((Target::Folders, group_name("Folders"), folders, folder_color(s)));
    }
    if system > 0 {
        entries.push((Target::System, group_name("System"), system, system_color(s)));
    }
    let files: Vec<&DesktopItem> = all.filter(|i| i.kind == ItemKind::File).collect();
    let category_index = |ext: &str| s.categories.iter().position(|c| c.extensions.iter().any(|e| e.eq_ignore_ascii_case(ext)));
    match s.preview_color_by {
        ColorBy::Extension => {
            let mut counts: std::collections::BTreeMap<&str, usize> = Default::default();
            for f in &files {
                *counts.entry(f.extension.as_str()).or_default() += 1;
            }
            let mut exts: Vec<(&str, usize)> = counts.into_iter().collect();
            exts.sort_by_key(|(e, n)| (category_index(e).unwrap_or(usize::MAX), std::cmp::Reverse(*n), *e));
            for (ext, n) in exts {
                let label = if ext.is_empty() { t("(none)", "(無)").to_owned() } else { ext.to_owned() };
                entries.push((Target::Extension(ext.to_owned()), label, n, extension_color(s, ext)));
            }
        }
        ColorBy::Category => {
            let mut counts = vec![0usize; s.categories.len()];
            let mut other = 0;
            for f in &files {
                match category_index(&f.extension) {
                    Some(i) => counts[i] += 1,
                    None => other += 1,
                }
            }
            for (i, n) in counts.into_iter().enumerate().filter(|(_, n)| *n > 0) {
                entries.push((Target::Category(i), group_name(&s.categories[i].name), n, category_color(s, i)));
            }
            if other > 0 {
                entries.push((Target::Other, group_name(OTHER_CATEGORY), other, other_color(s)));
            }
        }
    }

    let defaults = Settings::default();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(5.0, 6.0);
        for (target, label, count, color) in entries {
            // Chips are allocated in one piece so the row wraps like text.
            let label_galley = ui.painter().layout_no_wrap(label, FontId::proportional(12.5), tk.text);
            let count_galley = ui.painter().layout_no_wrap(count.to_string(), FontId::proportional(12.0), tk.faint);
            let size = vec2(26.0 + label_galley.size().x + 6.0 + count_galley.size().x + 10.0, 24.0);
            let (rect, response) = ui.allocate_exact_size(size, Sense::click());
            let fill = if response.hovered() { mix(tk.control, tk.text, 0.08) } else { tk.control };
            let painter = ui.painter();
            painter.rect_filled(rect, CornerRadius::same(12), fill);
            painter.circle_filled(pos2(rect.left() + 13.0, rect.center().y), 5.5, color);
            let label_pos = pos2(rect.left() + 26.0, rect.center().y - label_galley.size().y / 2.0);
            let count_pos = pos2(label_pos.x + label_galley.size().x + 6.0, rect.center().y - count_galley.size().y / 2.0);
            painter.galley(label_pos, label_galley, tk.text);
            painter.galley(count_pos, count_galley, tk.faint);

            let resettable = match &target {
                Target::Extension(e) => s.extension_colors.contains_key(e),
                Target::Folders => s.folder_color != defaults.folder_color,
                Target::System => s.system_color != defaults.system_color,
                Target::Other => s.other_color != defaults.other_color,
                Target::Category(_) => false,
            };
            let response = response.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(t("Click to change the colour", "點一下更改顏色"));
            egui::Popup::from_toggle_button_response(&response).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                let mut c = color;
                if egui::color_picker::color_picker_color32(ui, &mut c, egui::color_picker::Alpha::Opaque) {
                    set_color(s, &target, Some(super::theme::to_hex(c)));
                }
                if resettable && ui.button(t("Reset to automatic", "重設為自動")).clicked() {
                    set_color(s, &target, None);
                }
            });
        }
    });
}

fn set_color(s: &mut Settings, target: &Target, hex: Option<String>) {
    match target {
        Target::Folders => s.folder_color = hex.unwrap_or_else(|| crate::settings::Settings::default().folder_color),
        Target::System => s.system_color = hex.unwrap_or_else(|| crate::settings::Settings::default().system_color),
        Target::Other => s.other_color = hex.unwrap_or_else(|| crate::settings::Settings::default().other_color),
        Target::Category(i) => s.categories[*i].color = hex,
        Target::Extension(e) => match hex {
            Some(h) => {
                s.extension_colors.insert(e.clone(), h);
            }
            None => {
                s.extension_colors.remove(e);
            }
        },
    }
}

/// Counts shown above the preview.
pub fn summary(plan: &Plan) -> (usize, usize, usize, usize) {
    let all = plan.groups.iter().flat_map(|g| g.items.iter());
    let total = all.clone().count();
    let folders = all.clone().filter(|i| i.kind == ItemKind::Folder).count();
    let system = all.clone().filter(|i| i.kind == ItemKind::System).count();
    (total, folders, total - folders - system, system)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extensions_in_one_category_get_distinct_related_colours() {
        let s = Settings::default();
        let pdf = extension_color(&s, ".pdf");
        let doc = extension_color(&s, ".doc");
        let docx = extension_color(&s, ".docx");
        assert_eq!(pdf, category_color(&s, 1));
        assert_ne!(pdf, doc);
        assert_ne!(doc, docx);
        let (h1, _, _) = to_hsl(pdf);
        let (h2, _, _) = to_hsl(docx);
        let d = (h1 - h2).abs().min(360.0 - (h1 - h2).abs());
        assert!(d <= 33.0, "hue drift {d}");
    }

    #[test]
    fn overrides_win_and_unknown_is_stable() {
        let mut s = Settings::default();
        s.extension_colors.insert(".pdf".into(), "#000000".into());
        assert_eq!(extension_color(&s, ".pdf"), Color32::BLACK);
        assert_eq!(extension_color(&s, ".xyz"), extension_color(&s, ".xyz"));
    }

    #[test]
    fn sizes() {
        assert_eq!(human_size(512), "512 B");
        assert_eq!(human_size(1536), "1.5 KB");
    }
}
