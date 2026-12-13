//! The app's own widgets: cards, setting rows, segmented controls, switches, colour swatches.

use egui::{Align, Align2, Color32, CornerRadius, FontFamily, FontId, Frame, Layout, Margin, Response, RichText, Sense, Stroke, StrokeKind, Ui, vec2};

use super::fonts;
use super::theme::{Tokens, mix, parse_hex, rgb, to_hex};

/// Segoe Fluent Icons / MDL2 Assets code points.
pub mod icon {
    pub const LAYOUT: &str = "\u{E80A}";
    pub const TAG: &str = "\u{E8EC}";
    pub const COLOR: &str = "\u{E790}";
    pub const AUTOMATION: &str = "\u{E895}";
    pub const HISTORY: &str = "\u{E81C}";
    pub const INFO: &str = "\u{E946}";
    pub const REFRESH: &str = "\u{E72C}";
    pub const UNDO: &str = "\u{E7A7}";
    pub const PLAY: &str = "\u{E768}";
    pub const ADD: &str = "\u{E710}";
    pub const DELETE: &str = "\u{E74D}";
    pub const UP: &str = "\u{E70E}";
    pub const DOWN: &str = "\u{E70D}";
    pub const CLOSE: &str = "\u{E711}";
    pub const OPEN_FOLDER: &str = "\u{E838}";
    pub const SYSTEM: &str = "\u{E770}";
    pub const SORT: &str = "\u{E8CB}";
    pub const SIDES: &str = "\u{E89F}";
    pub const MONITOR: &str = "\u{E7F4}";
    pub const GROUP: &str = "\u{E8FD}";
    pub const SUN: &str = "\u{E706}";
    pub const MOON: &str = "\u{E708}";
    pub const AUTO_THEME: &str = "\u{E793}";
    pub const SHIELD: &str = "\u{EA18}";
    pub const WARNING: &str = "\u{E7BA}";
    pub const CHECK: &str = "\u{E73E}";
    pub const POWER: &str = "\u{E7E8}";
    pub const RESTORE: &str = "\u{E777}";
    pub const EYE: &str = "\u{E7B3}";
}

pub fn icon_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(fonts::ICONS.into()))
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(fonts::SEMIBOLD.into()))
}

pub fn icon_text(glyph: &str, size: f32) -> RichText {
    RichText::new(glyph).font(icon_font(size))
}

/// A rounded surface with an optional icon + title header.
pub fn card<R>(ui: &mut Ui, t: &Tokens, header: Option<(&str, &str)>, add: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::new()
        .fill(t.card)
        .stroke(Stroke::new(1.0, t.border))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin { left: 18, right: 18, top: 14, bottom: 14 })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if let Some((glyph, title)) = header {
                ui.horizontal(|ui| {
                    ui.label(icon_text(glyph, 15.0).color(t.accent));
                    ui.add_space(2.0);
                    ui.label(RichText::new(title).font(semibold(15.0)).color(t.text));
                });
                ui.add_space(4.0);
            }
            add(ui)
        })
        .inner
}

/// Title (+ optional description) on the left, the control right-aligned.
pub fn row(ui: &mut Ui, t: &Tokens, title: &str, description: Option<&str>, control: impl FnOnce(&mut Ui)) {
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        let label_width = (ui.available_width() * 0.5).max(160.0);
        ui.allocate_ui_with_layout(vec2(label_width, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_max_width(label_width);
            ui.label(RichText::new(title).color(t.text));
            if let Some(d) = description {
                ui.add(egui::Label::new(RichText::new(d).size(12.0).color(t.muted)).wrap());
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().slider_width = (ui.available_width() - 70.0).clamp(90.0, 200.0);
            control(ui)
        });
    });
    ui.add_space(2.0);
}

pub fn divider(ui: &mut Ui, t: &Tokens) {
    let rect = ui.available_rect_before_wrap();
    let y = rect.top() + 4.0;
    ui.painter().line_segment([egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)], Stroke::new(1.0, t.border));
    ui.add_space(9.0);
}

/// Pill-shaped segmented control. Returns true when the value changed.
pub fn segmented<T: PartialEq + Copy>(ui: &mut Ui, t: &Tokens, value: &mut T, options: &[(T, &str)]) -> bool {
    let font = FontId::proportional(13.5);
    let galleys: Vec<_> = options.iter().map(|(_, label)| ui.painter().layout_no_wrap((*label).to_owned(), font.clone(), t.text)).collect();
    let pad = 14.0;
    let height = 30.0;
    let inner: f32 = galleys.iter().map(|g| g.size().x + 2.0 * pad).sum();
    let (rect, _) = ui.allocate_exact_size(vec2(inner + 6.0, height), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(8), t.control);
    painter.rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0, t.border), StrokeKind::Inside);

    let mut changed = false;
    let mut x = rect.left() + 3.0;
    for ((option, label), galley) in options.iter().zip(galleys) {
        let w = galley.size().x + 2.0 * pad;
        let seg = egui::Rect::from_min_size(egui::pos2(x, rect.top() + 3.0), vec2(w, height - 6.0));
        x += w;
        let response = ui.interact(seg, ui.scope_id().with(("seg", *label)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let selected = *value == *option;
        if response.clicked() && !selected && ui.is_enabled() {
            *value = *option;
            changed = true;
        }
        let painter = ui.painter();
        let color = if selected {
            painter.rect_filled(seg, CornerRadius::same(6), t.accent);
            t.on_accent
        } else if response.hovered() {
            painter.rect_filled(seg, CornerRadius::same(6), mix(t.control, t.text, 0.07));
            t.text
        } else {
            t.muted
        };
        painter.text(seg.center(), Align2::CENTER_CENTER, label, font.clone(), color);
    }
    changed
}

/// An on/off switch. Returns true when toggled.
pub fn switch(ui: &mut Ui, t: &Tokens, on: &mut bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(42.0, 22.0), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let clicked = response.clicked() && ui.is_enabled();
    if clicked {
        *on = !*on;
    }
    let how_on = ui.ctx().animate_bool_with_time(response.id, *on, 0.12);
    let radius = rect.height() / 2.0;
    let track = mix(mix(t.control, t.text, 0.16), t.accent, how_on);
    let track = if ui.is_enabled() { track } else { mix(track, t.card, 0.5) };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(radius as u8), track);
    if how_on < 0.5 {
        painter.rect_stroke(rect, CornerRadius::same(radius as u8), Stroke::new(1.0, mix(t.border, t.text, 0.15)), StrokeKind::Inside);
    }
    let knob_x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
    let knob_r = radius - 4.0 + if response.hovered() { 1.0 } else { 0.0 };
    painter.circle_filled(egui::pos2(knob_x, rect.center().y), knob_r, if how_on > 0.5 { t.on_accent } else { t.muted });
    clicked
}

/// A frameless icon button with a tooltip.
pub fn icon_button(ui: &mut Ui, t: &Tokens, glyph: &str, tooltip: &str) -> Response {
    ui.add(egui::Button::new(icon_text(glyph, 14.0).color(t.muted)).frame(false).min_size(vec2(28.0, 28.0)))
        .on_hover_text(tooltip)
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The main call-to-action button.
pub fn accent_button(ui: &mut Ui, t: &Tokens, glyph: &str, label: &str) -> Response {
    let button = egui::Button::new((icon_text(glyph, 14.0).color(t.on_accent), RichText::new(label).font(semibold(14.0)).color(t.on_accent)))
        .fill(t.accent)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(8))
        .min_size(vec2(0.0, 36.0));
    ui.add(button).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A secondary button with an icon.
pub fn soft_button(ui: &mut Ui, t: &Tokens, glyph: &str, label: &str) -> Response {
    let button = egui::Button::new((icon_text(glyph, 13.0).color(t.text), RichText::new(label).color(t.text)))
        .corner_radius(CornerRadius::same(8))
        .min_size(vec2(0.0, 32.0));
    ui.add(button)
}

/// A small coloured label (allocated in one piece, so it wraps in `horizontal_wrapped`).
pub fn badge(ui: &mut Ui, text: &str, color: Color32, t: &Tokens) -> Response {
    let galley = ui.painter().layout_no_wrap(text.to_owned(), FontId::proportional(12.0), color);
    let (rect, response) = ui.allocate_exact_size(galley.size() + vec2(18.0, 6.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(11), mix(t.card, color, 0.16));
    painter.galley(rect.center() - galley.size() / 2.0, galley, color);
    response
}

/// A colour swatch that opens a picker; edits a `#RRGGBB` string. `fallback` shows when the string is
/// empty or invalid. Returns true when the colour changed.
pub fn color_swatch(ui: &mut Ui, hex: &mut String, fallback: Color32) -> bool {
    let current = parse_hex(hex).unwrap_or(fallback);
    let mut rgb_arr = [current.r(), current.g(), current.b()];
    let response = egui::color_picker::color_edit_button_srgb(ui, &mut rgb_arr);
    if response.changed() {
        *hex = to_hex(rgb(rgb_arr[0], rgb_arr[1], rgb_arr[2]));
        true
    } else {
        false
    }
}

/// Same as [`color_swatch`] for an optional colour (`None` = automatic).
pub fn optional_color_swatch(ui: &mut Ui, hex: &mut Option<String>, fallback: Color32) -> bool {
    let mut s = hex.clone().unwrap_or_default();
    if color_swatch(ui, &mut s, fallback) {
        *hex = Some(s);
        true
    } else {
        false
    }
}

/// A sidebar navigation entry.
pub fn nav_item(ui: &mut Ui, t: &Tokens, glyph: &str, label: &str, selected: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, CornerRadius::same(8), t.accent_soft);
        let bar = egui::Rect::from_min_size(egui::pos2(rect.left(), rect.center().y - 9.0), vec2(3.0, 18.0));
        painter.rect_filled(bar, CornerRadius::same(2), t.accent);
    } else if response.hovered() {
        painter.rect_filled(rect, CornerRadius::same(8), mix(t.sidebar, t.text, 0.05));
    }
    let color = if selected { t.text } else { t.muted };
    painter.text(egui::pos2(rect.left() + 16.0, rect.center().y), Align2::LEFT_CENTER, glyph, icon_font(15.0), if selected { t.accent } else { t.muted });
    painter.text(
        egui::pos2(rect.left() + 44.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        if selected { semibold(14.0) } else { FontId::proportional(14.0) },
        color,
    );
    response.clicked()
}

/// A removable tag, allocated in one piece so it wraps inside `horizontal_wrapped`.
/// Returns the chip's response and whether its remove button was clicked.
pub fn chip(ui: &mut Ui, t: &Tokens, text: &str, color: Color32, fill: Color32, remove_tooltip: &str) -> (Response, bool) {
    let galley = ui.painter().layout_no_wrap(text.to_owned(), FontId::proportional(12.5), color);
    let size = vec2(10.0 + galley.size().x + 24.0, 22.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let x_rect = egui::Rect::from_center_size(egui::pos2(rect.right() - 12.0, rect.center().y), vec2(16.0, 16.0));
    let x = ui.interact(x_rect, response.id.with("remove"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(remove_tooltip);
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(11), fill);
    painter.galley(egui::pos2(rect.left() + 10.0, rect.center().y - galley.size().y / 2.0), galley, color);
    if x.hovered() {
        painter.circle_filled(x_rect.center(), 8.0, mix(fill, t.text, 0.14));
    }
    painter.text(x_rect.center(), Align2::CENTER_CENTER, icon::CLOSE, icon_font(8.0), if x.hovered() { t.text } else { t.faint });
    (response, x.clicked())
}
