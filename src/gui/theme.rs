//! Colours, the egui style derived from them, and small colour helpers.

use egui::epaint::Shadow;
use egui::{Color32, CornerRadius, FontFamily, FontId, Stroke, TextStyle, Visuals, vec2};

use super::fonts;

/// The design tokens every widget draws with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tokens {
    pub dark: bool,
    pub bg: Color32,
    pub sidebar: Color32,
    pub card: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub faint: Color32,
    pub hover: Color32,
    pub control: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub accent_soft: Color32,
    pub warn: Color32,
    pub error: Color32,
    pub success: Color32,
    pub screen: Color32,
    pub bezel: Color32,
}

impl Tokens {
    pub fn new(dark: bool, accent: Color32) -> Self {
        let base = if dark {
            Self {
                dark,
                bg: rgb(0x12, 0x14, 0x19),
                sidebar: rgb(0x0D, 0x0F, 0x13),
                card: rgb(0x1A, 0x1D, 0x23),
                border: rgb(0x2A, 0x2E, 0x37),
                text: rgb(0xEC, 0xEE, 0xF1),
                muted: rgb(0xA3, 0xA9, 0xB4),
                faint: rgb(0x6F, 0x76, 0x83),
                hover: rgb(0x24, 0x28, 0x30),
                control: rgb(0x22, 0x26, 0x2E),
                accent,
                on_accent: Color32::WHITE,
                accent_soft: Color32::TRANSPARENT,
                warn: rgb(0xF5, 0xB0, 0x41),
                error: rgb(0xF8, 0x71, 0x71),
                success: rgb(0x4A, 0xDE, 0x80),
                screen: rgb(0x0A, 0x0C, 0x10),
                bezel: rgb(0x2A, 0x2E, 0x37),
            }
        } else {
            Self {
                dark,
                bg: rgb(0xF5, 0xF6, 0xF8),
                sidebar: rgb(0xEC, 0xEE, 0xF2),
                card: Color32::WHITE,
                border: rgb(0xE2, 0xE5, 0xEA),
                text: rgb(0x15, 0x17, 0x1C),
                muted: rgb(0x5A, 0x61, 0x6E),
                faint: rgb(0x8C, 0x93, 0xA0),
                hover: rgb(0xEE, 0xF0, 0xF4),
                control: rgb(0xF0, 0xF2, 0xF5),
                accent,
                on_accent: Color32::WHITE,
                accent_soft: Color32::TRANSPARENT,
                warn: rgb(0xB4, 0x6A, 0x00),
                error: rgb(0xC8, 0x2B, 0x2B),
                success: rgb(0x15, 0x80, 0x3D),
                screen: rgb(0x1C, 0x20, 0x29),
                bezel: rgb(0x0F, 0x11, 0x16),
            }
        };
        Self { accent_soft: mix(base.bg, accent, if dark { 0.22 } else { 0.14 }), on_accent: readable_on(accent), ..base }
    }

    /// Applies the tokens to egui's global style.
    pub fn apply(&self, ctx: &egui::Context) {
        let mut v = if self.dark { Visuals::dark() } else { Visuals::light() };
        let radius = CornerRadius::same(7);
        v.panel_fill = self.bg;
        v.window_fill = self.card;
        v.window_stroke = Stroke::new(1.0, self.border);
        v.window_corner_radius = CornerRadius::same(10);
        v.menu_corner_radius = CornerRadius::same(8);
        let shadow = Color32::from_black_alpha(if self.dark { 110 } else { 38 });
        v.window_shadow = Shadow { offset: [0, 6], blur: 20, spread: 0, color: shadow };
        v.popup_shadow = Shadow { offset: [0, 4], blur: 14, spread: 0, color: shadow };
        v.extreme_bg_color = self.control;
        v.text_edit_bg_color = Some(self.control);
        v.faint_bg_color = self.hover;
        v.weak_text_color = Some(self.muted);
        v.hyperlink_color = self.accent;
        v.warn_fg_color = self.warn;
        v.error_fg_color = self.error;
        v.selection.bg_fill = self.accent;
        v.selection.stroke = Stroke::new(1.0, self.on_accent);
        v.slider_trailing_fill = true;

        let w = &mut v.widgets;
        w.noninteractive.bg_fill = self.card;
        w.noninteractive.weak_bg_fill = self.card;
        w.noninteractive.bg_stroke = Stroke::new(1.0, self.border);
        w.noninteractive.fg_stroke = Stroke::new(1.0, self.text);
        w.noninteractive.corner_radius = radius;
        for (state, fill, stroke) in [
            (&mut w.inactive, self.control, self.border),
            (&mut w.hovered, mix(self.control, self.text, 0.06), mix(self.border, self.text, 0.18)),
            (&mut w.active, mix(self.control, self.text, 0.11), self.accent),
            (&mut w.open, mix(self.control, self.text, 0.06), self.border),
        ] {
            state.bg_fill = fill;
            state.weak_bg_fill = fill;
            state.bg_stroke = Stroke::new(1.0, stroke);
            state.fg_stroke = Stroke::new(1.0, self.text);
            state.corner_radius = radius;
            state.expansion = 0.0;
        }
        ctx.set_visuals(v);

        ctx.global_style_mut(|s| {
            s.spacing.item_spacing = vec2(8.0, 8.0);
            s.spacing.button_padding = vec2(12.0, 5.0);
            s.spacing.interact_size = vec2(36.0, 30.0);
            s.spacing.slider_width = 200.0;
            s.spacing.combo_width = 170.0;
            s.spacing.text_edit_width = 220.0;
            s.spacing.menu_margin = egui::Margin::same(6);
            s.text_styles = [
                (TextStyle::Heading, FontId::new(22.0, FontFamily::Name(fonts::SEMIBOLD.into()))),
                (TextStyle::Body, FontId::proportional(14.0)),
                (TextStyle::Button, FontId::proportional(14.0)),
                (TextStyle::Small, FontId::proportional(12.0)),
                (TextStyle::Monospace, FontId::monospace(13.0)),
            ]
            .into();
        });
    }
}

pub const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

/// `#RRGGBB` (or `RRGGBB`, `#RGB`).
pub fn parse_hex(s: &str) -> Option<Color32> {
    let h = s.trim().trim_start_matches('#');
    let v = u32::from_str_radix(h, 16).ok()?;
    match h.len() {
        6 => Some(rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)),
        3 => Some(rgb(((v >> 8) & 0xF) as u8 * 17, ((v >> 4) & 0xF) as u8 * 17, (v & 0xF) as u8 * 17)),
        _ => None,
    }
}

pub fn to_hex(c: Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

fn luminance(c: Color32) -> f32 {
    let lin = |v: u8| {
        let v = v as f32 / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

/// White or near-black, whichever reads better on `bg`.
pub fn readable_on(bg: Color32) -> Color32 {
    if luminance(bg) > 0.42 { rgb(0x11, 0x13, 0x18) } else { Color32::WHITE }
}

/// Hue in degrees, saturation and lightness in 0..1.
pub fn to_hsl(c: Color32) -> (f32, f32, f32) {
    let (r, g, b) = (c.r() as f32 / 255.0, c.g() as f32 / 255.0, c.b() as f32 / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    let d = max - min;
    if d < 1e-6 {
        return (0.0, 0.0, l);
    }
    let s = d / (1.0 - (2.0 * l - 1.0).abs());
    let h = if max == r {
        60.0 * (((g - b) / d).rem_euclid(6.0))
    } else if max == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    (h, s, l)
}

pub fn from_hsl(h: f32, s: f32, l: f32) -> Color32 {
    let (s, l) = (s.clamp(0.0, 1.0), l.clamp(0.0, 1.0));
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let h = h.rem_euclid(360.0) / 60.0;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let (r, g, b) = match h as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c / 2.0;
    let u = |v: f32| ((v + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    rgb(u(r), u(g), u(b))
}

/// Accent presets offered in Appearance.
pub const ACCENTS: [&str; 10] = ["#2563EB", "#7C3AED", "#DB2777", "#DC2626", "#EA580C", "#CA8A04", "#16A34A", "#0D9488", "#0891B2", "#475569"];

/// Colours given to categories that have none.
pub const CATEGORY_PALETTE: [&str; 12] =
    ["#EF4444", "#8B5CF6", "#10B981", "#F97316", "#EC4899", "#14B8A6", "#0EA5E9", "#84CC16", "#F59E0B", "#6366F1", "#06B6D4", "#D946EF"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_round_trip() {
        assert_eq!(parse_hex("#2563eb").map(to_hex).as_deref(), Some("#2563EB"));
        assert_eq!(parse_hex("#fff"), Some(Color32::WHITE));
        assert_eq!(parse_hex("nope"), None);
    }

    #[test]
    fn hsl_round_trip() {
        for hex in CATEGORY_PALETTE {
            let c = parse_hex(hex).unwrap();
            let (h, s, l) = to_hsl(c);
            let back = from_hsl(h, s, l);
            assert!(
                (back.r() as i32 - c.r() as i32).abs() <= 1 && (back.g() as i32 - c.g() as i32).abs() <= 1 && (back.b() as i32 - c.b() as i32).abs() <= 1,
                "{hex}"
            );
        }
    }
}
