//! The settings window: navigation on the left, settings in the middle, live preview on the right.

mod fonts;
mod pages;
mod preview;
mod raster;
mod theme;
mod widgets;
mod window;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use egui::{Align, Align2, CentralPanel, Color32, CornerRadius, Frame, Layout, Margin, Panel, RichText, Ui, vec2};

use crate::i18n::t;
use crate::layout::Plan;
use crate::organizer::{self, DesktopState};
use crate::settings::{Settings, ThemeMode};
use crate::win;
use theme::{Tokens, parse_hex};
use widgets::{icon, icon_text, semibold};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Layout,
    Categories,
    Appearance,
    Automation,
    Backups,
    About,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ToastKind {
    Success,
    Error,
}

struct Toast {
    text: String,
    kind: ToastKind,
    until: Instant,
}

struct BackupEntry {
    path: PathBuf,
    label: String,
    icons: Option<usize>,
}

pub struct App {
    s: Settings,
    saved: Settings,
    settings_path: PathBuf,
    /// The settings file could not be read; don't overwrite it until the user decides.
    settings_locked: Option<String>,
    last_save: Instant,
    page: Page,
    desktop: Option<DesktopState>,
    desktop_error: Option<String>,
    plan: Plan,
    planned_for: Option<Settings>,
    toast: Option<Toast>,
    tokens: Tokens,
    style_key: Option<(bool, Color32, u32)>,
    system_dark: bool,
    system_dark_checked: Instant,
    backups: Option<Vec<BackupEntry>>,
    confirm_delete: Option<PathBuf>,
    new_extension: Vec<String>,
    startup: bool,
    start_tray_after_save: bool,
}

pub fn run() -> i32 {
    let Some(_lock) = win::InstanceLock::window() else {
        crate::tray::open_window();
        return 0;
    };
    let _com = win::Com::init();
    let path = Settings::default_path();
    let (settings, locked) = match Settings::load(&path) {
        Ok(s) => (s, None),
        Err(e) => (Settings::default(), Some(e)),
    };
    crate::i18n::set_language(&settings.language);
    let ctx = egui::Context::default();
    fonts::install(&ctx);
    let app = App::new(settings, path, locked);
    let options = window::Options { title: win::APP_NAME.into(), class: win::GUI_CLASS.into(), size: (1280.0, 820.0), min_size: (980.0, 640.0) };
    match window::run(options, ctx, app) {
        Ok(()) => 0,
        Err(e) => {
            win::message_box(&e, true);
            1
        }
    }
}

impl App {
    fn new(settings: Settings, settings_path: PathBuf, settings_locked: Option<String>) -> Self {
        let system_dark = win::system_prefers_dark();
        let dark = match settings.theme {
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
            ThemeMode::System => system_dark,
        };
        let accent = parse_hex(&settings.accent_color).unwrap_or(Color32::from_rgb(0x25, 0x63, 0xEB));
        let mut app = Self {
            saved: settings.clone(),
            s: settings,
            settings_path,
            settings_locked,
            last_save: Instant::now(),
            page: Page::Layout,
            desktop: None,
            desktop_error: None,
            plan: Plan::default(),
            planned_for: None,
            toast: None,
            tokens: Tokens::new(dark, accent),
            style_key: None,
            system_dark,
            system_dark_checked: Instant::now(),
            backups: None,
            confirm_delete: None,
            new_extension: Vec::new(),
            startup: win::startup_enabled(),
            start_tray_after_save: false,
        };
        app.reload_desktop();
        app
    }

    fn reload_desktop(&mut self) {
        match DesktopState::read() {
            Ok(d) => {
                self.desktop = Some(d);
                self.desktop_error = None;
            }
            Err(e) => {
                self.desktop = None;
                self.desktop_error = Some(e);
            }
        }
        self.planned_for = None;
    }

    fn ensure_plan(&mut self) {
        if self.planned_for.as_ref() == Some(&self.s) {
            return;
        }
        self.plan = self.desktop.as_ref().map(|d| d.plan(&self.s)).unwrap_or_default();
        self.planned_for = Some(self.s.clone());
    }

    fn update_style(&mut self, ctx: &egui::Context) {
        if self.s.theme == ThemeMode::System && self.system_dark_checked.elapsed() > Duration::from_secs(2) {
            self.system_dark = win::system_prefers_dark();
            self.system_dark_checked = Instant::now();
        }
        let dark = match self.s.theme {
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
            ThemeMode::System => self.system_dark,
        };
        let accent = parse_hex(&self.s.accent_color).unwrap_or(Color32::from_rgb(0x25, 0x63, 0xEB));
        let key = (dark, accent, (self.s.ui_scale * 100.0).round() as u32);
        if self.style_key != Some(key) {
            self.tokens = Tokens::new(dark, accent);
            self.tokens.apply(ctx);
            ctx.set_zoom_factor(self.s.ui_scale);
            self.style_key = Some(key);
        }
        if self.s.theme == ThemeMode::System {
            ctx.request_repaint_after(Duration::from_secs(2));
        }
    }

    fn toast(&mut self, text: impl Into<String>, kind: ToastKind) {
        let secs = if kind == ToastKind::Error { 9 } else { 5 };
        self.toast = Some(Toast { text: text.into(), kind, until: Instant::now() + Duration::from_secs(secs) });
    }

    fn autosave(&mut self, ctx: &egui::Context) {
        if self.s == self.saved || self.settings_locked.is_some() {
            return;
        }
        let wait = Duration::from_millis(350);
        let elapsed = self.last_save.elapsed();
        if elapsed < wait {
            ctx.request_repaint_after(wait - elapsed);
            return;
        }
        self.save_now();
    }

    fn save_now(&mut self) {
        if self.s == self.saved || self.settings_locked.is_some() {
            return;
        }
        self.last_save = Instant::now();
        match self.s.save(&self.settings_path) {
            Ok(()) => {
                self.saved = self.s.clone();
                win::notify_tray_settings_changed();
                if std::mem::take(&mut self.start_tray_after_save) && !win::tray_running() {
                    let _ = win::spawn_self(&["--tray"]);
                }
            }
            Err(e) => {
                self.saved = self.s.clone(); // don't retry every frame
                self.toast(format!("{}{e}", t("Could not save settings: ", "無法儲存設定：")), ToastKind::Error);
            }
        }
    }

    fn arrange(&mut self) {
        self.save_now();
        match organizer::arrange(&self.s, true) {
            Ok(r) => {
                let kind = if r.misplaced > 0 || r.plan.overflow { ToastKind::Error } else { ToastKind::Success };
                self.toast(r.summary(), kind);
            }
            Err(e) => self.toast(e, ToastKind::Error),
        }
        self.backups = None;
        self.reload_desktop();
    }

    fn undo(&mut self) {
        match organizer::undo() {
            Ok(Some(n)) => self.toast(format!("{} ({n})", t("Restored the previous layout.", "已還原上一次的排列。")), ToastKind::Success),
            Ok(None) => self.toast(t("There is no saved layout to restore.", "沒有可還原的備份。"), ToastKind::Error),
            Err(e) => self.toast(e, ToastKind::Error),
        }
        self.backups = None;
        self.reload_desktop();
    }

    fn sidebar(&mut self, ui: &mut Ui) {
        let tk = self.tokens;
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(36.0, 36.0), egui::Sense::hover());
            ui.painter().rect_filled(rect, CornerRadius::same(10), tk.accent);
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, icon::LAYOUT, widgets::icon_font(17.0), tk.on_accent);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.label(RichText::new("Desktop Organizer").font(semibold(15.0)).color(tk.text));
                ui.label(RichText::new(format!("v{}", env!("CARGO_PKG_VERSION"))).size(12.0).color(tk.faint));
            });
        });
        ui.add_space(20.0);
        ui.spacing_mut().item_spacing.y = 2.0;
        let items = [
            (Page::Layout, icon::LAYOUT, t("Layout", "排列方式")),
            (Page::Categories, icon::TAG, t("Categories", "檔案分類")),
            (Page::Appearance, icon::COLOR, t("Appearance", "外觀")),
            (Page::Automation, icon::AUTOMATION, t("Automation", "自動化")),
            (Page::Backups, icon::HISTORY, t("Backups", "備份與還原")),
            (Page::About, icon::INFO, t("About", "關於")),
        ];
        for (page, glyph, label) in items {
            if widgets::nav_item(ui, &tk, glyph, label, self.page == page) {
                self.page = page;
                self.confirm_delete = None;
            }
        }

        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (mode, glyph, tip) in [
                    (ThemeMode::System, icon::AUTO_THEME, t("Follow Windows", "跟隨 Windows")),
                    (ThemeMode::Light, icon::SUN, t("Light", "淺色")),
                    (ThemeMode::Dark, icon::MOON, t("Dark", "深色")),
                ] {
                    let selected = self.s.theme == mode;
                    let color = if selected { tk.accent } else { tk.muted };
                    let fill = if selected { tk.accent_soft } else { Color32::TRANSPARENT };
                    let b = egui::Button::new(icon_text(glyph, 14.0).color(color))
                        .fill(fill)
                        .stroke(egui::Stroke::NONE)
                        .corner_radius(CornerRadius::same(7))
                        .min_size(vec2(34.0, 30.0));
                    if ui.add(b).on_hover_text(tip).clicked() {
                        self.s.theme = mode;
                    }
                }
            });
            ui.label(RichText::new(t("Theme", "主題")).size(12.0).color(tk.faint));
        });
    }

    fn preview_panel(&mut self, ui: &mut Ui) {
        let tk = self.tokens;
        Panel::bottom("preview-actions").frame(Frame::new().inner_margin(Margin { left: 0, right: 0, top: 10, bottom: 0 })).show_separator_line(false).show(
            ui,
            |ui| {
                if let Some(toast) = &self.toast {
                    if Instant::now() >= toast.until {
                        self.toast = None;
                    } else {
                        let (color, glyph) = match toast.kind {
                            ToastKind::Success => (tk.success, icon::CHECK),
                            ToastKind::Error => (tk.warn, icon::WARNING),
                        };
                        let text = toast.text.clone();
                        let until = toast.until;
                        Frame::new()
                            .fill(theme::mix(tk.card, color, 0.12))
                            .stroke(egui::Stroke::new(1.0, theme::mix(tk.border, color, 0.35)))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(12, 8))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(icon_text(glyph, 14.0).color(color));
                                    ui.add(egui::Label::new(RichText::new(text).color(tk.text)).wrap());
                                });
                            });
                        ui.ctx().request_repaint_after(until.saturating_duration_since(Instant::now()));
                        ui.add_space(4.0);
                    }
                }
                ui.horizontal(|ui| {
                    let enabled = self.desktop.is_some();
                    if ui.add_enabled_ui(enabled, |ui| widgets::accent_button(ui, &tk, icon::PLAY, t("Arrange now", "立即整理"))).inner.clicked() {
                        self.arrange();
                    }
                    if widgets::soft_button(ui, &tk, icon::UNDO, t("Undo", "復原"))
                        .on_hover_text(t("Put icons back where they were before the last arrange.", "將圖示放回上次整理前的位置。"))
                        .clicked()
                    {
                        self.undo();
                    }
                });
            },
        );

        CentralPanel::no_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(t("Live preview", "即時預覽")).font(semibold(17.0)).color(tk.text));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if widgets::icon_button(ui, &tk, icon::REFRESH, t("Read the desktop again", "重新讀取桌面")).clicked() {
                        self.reload_desktop();
                    }
                });
            });

            let Some(desktop) = &self.desktop else {
                let error = self.desktop_error.clone().unwrap_or_default();
                widgets::card(ui, &tk, Some((icon::WARNING, t("The desktop could not be read", "無法讀取桌面"))), |ui| {
                    ui.label(RichText::new(error).color(tk.muted));
                    if widgets::soft_button(ui, &tk, icon::REFRESH, t("Try again", "重試")).clicked() {
                        self.reload_desktop();
                    }
                });
                return;
            };

            let plan = &self.plan;
            let monitor = self.s.monitor.min(desktop.work_areas.len().saturating_sub(1));
            ui.label(
                RichText::new(format!(
                    "{} {} · {} × {} · {} × {} {}",
                    t("Display", "螢幕"),
                    monitor + 1,
                    plan.area.w,
                    plan.area.h,
                    plan.columns,
                    plan.rows,
                    t("grid", "格")
                ))
                .size(12.0)
                .color(tk.faint),
            );
            let (total, folders, files, system) = preview::summary(plan);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                widgets::badge(ui, &format!("{total} {}", t("icons", "個圖示")), tk.accent, &tk);
                widgets::badge(ui, &format!("{folders} {}", t("folders", "資料夾")), preview::folder_color(&self.s), &tk);
                widgets::badge(ui, &format!("{files} {}", t("files", "檔案")), tk.muted, &tk);
                if system > 0 {
                    widgets::badge(ui, &format!("{system} {}", t("system", "系統")), preview::system_color(&self.s), &tk);
                }
                if plan.overflow {
                    widgets::badge(ui, t("Doesn't fit – some icons off-screen", "放不下－部分圖示超出螢幕"), tk.error, &tk).on_hover_text(t(
                        "Use smaller desktop icons (Ctrl + mouse wheel on the desktop) or fewer groups.",
                        "請縮小桌面圖示（在桌面按住 Ctrl 滾動滑鼠滾輪）或減少群組。",
                    ));
                } else if plan.compacted {
                    widgets::badge(ui, t("Groups packed to fit", "群組已緊湊排列以容納"), tk.warn, &tk).on_hover_text(t(
                        "There isn't room to start every group in its own column, so some groups share columns.",
                        "空間不足以讓每個群組各自換欄，部分群組共用欄位。",
                    ));
                }
            });
            ui.add_space(6.0);

            let legend_reserve = 120.0;
            let max_h = (ui.available_height() - legend_reserve).max(160.0);
            preview::canvas(ui, &tk, &self.s, plan, max_h);
            ui.add_space(8.0);
            let plan = self.plan.clone();
            egui::ScrollArea::vertical().id_salt("legend").auto_shrink([false, true]).show(ui, |ui| {
                ui.label(
                    RichText::new(match self.s.preview_color_by {
                        crate::settings::ColorBy::Extension => t("Colour by file type · click a colour to change it", "依副檔名上色 · 點色塊可更改"),
                        crate::settings::ColorBy::Category => t("Colour by category · click a colour to change it", "依分類上色 · 點色塊可更改"),
                    })
                    .size(12.0)
                    .color(tk.faint),
                );
                preview::legend(ui, &tk, &mut self.s, &plan);
            });
        });
    }
}

impl window::Ui for App {
    fn ui(&mut self, root: &mut Ui) {
        let ctx = root.ctx().clone();
        crate::i18n::set_language(&self.s.language);
        self.update_style(&ctx);
        self.ensure_plan();
        let tk = self.tokens;

        Panel::left("nav")
            .exact_size(224.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::new().fill(tk.sidebar).inner_margin(Margin { left: 12, right: 12, top: 18, bottom: 14 }))
            .show(root, |ui| self.sidebar(ui));

        Panel::right("preview")
            .resizable(true)
            .default_size(480.0)
            .size_range(360.0..=900.0)
            .frame(Frame::new().fill(tk.bg).inner_margin(Margin { left: 18, right: 20, top: 18, bottom: 18 }))
            .show(root, |ui| self.preview_panel(ui));

        CentralPanel::no_frame()
            .frame(Frame::new().fill(tk.bg).inner_margin(Margin { left: 26, right: 18, top: 18, bottom: 0 }))
            .show(root, |ui| self.page(ui));

        self.autosave(&ctx);
    }

    fn background(&self) -> u32 {
        let c = self.tokens.bg;
        (c.r() as u32) << 16 | (c.g() as u32) << 8 | c.b() as u32
    }

    fn theme(&self) -> winit::window::Theme {
        if self.tokens.dark { winit::window::Theme::Dark } else { winit::window::Theme::Light }
    }

    fn on_close(&mut self) {
        self.last_save = Instant::now() - Duration::from_secs(1);
        self.save_now();
        if self.s.watch_desktop && !win::tray_running() {
            let _ = win::spawn_self(&["--tray"]);
        }
    }
}
