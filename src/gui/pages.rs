//! The settings pages in the middle of the window.

use std::collections::HashMap;

use egui::{Color32, CornerRadius, Frame, Margin, RichText, Stroke, Ui, vec2};

use super::preview;
use super::theme::{self, ACCENTS, Tokens, parse_hex};
use super::widgets::{self, card, divider, icon, icon_text, row, segmented, semibold, switch};
use super::{App, BackupEntry, Page, ToastKind};
use crate::backup::{self, Snapshot};
use crate::i18n::{group_name, t};
use crate::layout::ItemKind;
use crate::settings::{Category, ColorBy, Settings, Side, SortKey, ThemeMode, normalize_extension};
use crate::{organizer, win};

const REPO: &str = "https://github.com/Weileill/desktoporganizer";

fn side_options() -> [(Side, &'static str); 2] {
    [(Side::Left, t("Left", "左側")), (Side::Right, t("Right", "右側"))]
}

fn sort_label(k: SortKey) -> &'static str {
    match k {
        SortKey::Name => t("Name", "名稱"),
        SortKey::Extension => t("File type", "檔案類型"),
        SortKey::Size => t("Size", "大小"),
        SortKey::Modified => t("Date modified", "修改日期"),
        SortKey::Created => t("Date created", "建立日期"),
    }
}

fn header(ui: &mut Ui, tk: &Tokens, title: &str, subtitle: &str) {
    ui.label(RichText::new(title).font(semibold(24.0)).color(tk.text));
    ui.add(egui::Label::new(RichText::new(subtitle).color(tk.muted)).wrap());
    ui.add_space(14.0);
}

impl App {
    pub(super) fn page(&mut self, ui: &mut Ui) {
        let tk = self.tokens;
        if let Some(err) = self.settings_locked.clone() {
            Frame::new()
                .fill(theme::mix(tk.card, tk.error, 0.10))
                .stroke(Stroke::new(1.0, theme::mix(tk.border, tk.error, 0.4)))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(t("Your settings file has an error, so changes are not being saved.", "設定檔有錯誤，因此目前不會儲存變更。"))
                            .color(tk.text),
                    );
                    ui.add(egui::Label::new(RichText::new(err).size(12.0).color(tk.muted)).wrap());
                    ui.horizontal(|ui| {
                        if ui.button(t("Open settings file", "開啟設定檔")).clicked() {
                            let _ = std::process::Command::new("notepad.exe").arg(&self.settings_path).spawn();
                        }
                        if ui.button(t("Keep a copy and start over", "保留副本並重新開始")).clicked() {
                            let bad = self.settings_path.with_extension("json.bad");
                            if std::fs::rename(&self.settings_path, bad).is_ok() {
                                self.settings_locked = None;
                                match self.s.save(&self.settings_path) {
                                    Ok(()) => self.saved = self.s.clone(),
                                    Err(e) => self.toast(e, ToastKind::Error),
                                }
                            }
                        }
                    });
                });
            ui.add_space(10.0);
        }

        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.set_max_width(ui.available_width().min(760.0));
            match self.page {
                Page::Layout => self.layout_page(ui),
                Page::Categories => self.categories_page(ui),
                Page::Appearance => self.appearance_page(ui),
                Page::Automation => self.automation_page(ui),
                Page::Backups => self.backups_page(ui),
                Page::About => self.about_page(ui),
            }
            ui.add_space(24.0);
        });
    }

    fn layout_page(&mut self, ui: &mut Ui) {
        let tk = self.tokens;
        let s = &mut self.s;
        header(
            ui,
            &tk,
            t("Layout", "排列方式"),
            t("Choose where things go and in which order. The preview updates as you change settings.", "設定各類圖示的位置與順序。右側預覽會即時更新。"),
        );

        card(ui, &tk, Some((icon::SIDES, t("Sides", "左右位置"))), |ui| {
            row(
                ui,
                &tk,
                t("Folders", "資料夾"),
                Some(t("System icons such as Recycle Bin go with the folders.", "資源回收筒等系統圖示會和資料夾放在一起。")),
                |ui| {
                    segmented(ui, &tk, &mut s.folders_side, &side_options());
                },
            );
            divider(ui, &tk);
            row(
                ui,
                &tk,
                t("Files", "檔案"),
                Some(t("A category can override this under Categories.", "可在「檔案分類」中為個別分類指定位置。")),
                |ui| {
                    segmented(ui, &tk, &mut s.files_side, &side_options());
                },
            );
        });
        ui.add_space(12.0);

        card(ui, &tk, Some((icon::SORT, t("Sorting", "排序"))), |ui| {
            row(ui, &tk, t("Sort by", "排序依據"), None, |ui| {
                egui::ComboBox::from_id_salt("sort").selected_text(sort_label(s.sort_by)).show_ui(ui, |ui| {
                    for k in SortKey::ALL {
                        ui.selectable_value(&mut s.sort_by, *k, sort_label(*k));
                    }
                });
            });
            divider(ui, &tk);
            row(ui, &tk, t("Order", "順序"), None, |ui| {
                segmented(ui, &tk, &mut s.descending, &[(false, t("Ascending", "遞增")), (true, t("Descending", "遞減"))]);
            });
        });
        ui.add_space(12.0);

        card(ui, &tk, Some((icon::GROUP, t("Grouping", "分組"))), |ui| {
            row(
                ui,
                &tk,
                t("Group files by category", "依分類將檔案分組"),
                Some(t("Shortcuts, documents, images… each form their own group.", "捷徑、文件、圖片等各自成為一組。")),
                |ui| {
                    switch(ui, &tk, &mut s.group_files_by_category);
                },
            );
            divider(ui, &tk);
            row(ui, &tk, t("Start each group in a new column", "每個群組從新的一欄開始"), None, |ui| {
                switch(ui, &tk, &mut s.new_column_per_group);
            });
            divider(ui, &tk);
            row(
                ui,
                &tk,
                t("Space between groups", "群組間距"),
                Some(t("Empty columns left between groups.", "群組之間保留的空白欄數。")),
                |ui| {
                    ui.add_enabled(s.new_column_per_group, egui::Slider::new(&mut s.group_gap, 0..=3).suffix(t(" col", " 欄")));
                },
            );
        });
        ui.add_space(12.0);

        let areas = self.desktop.as_ref().map(|d| d.work_areas.clone()).unwrap_or_default();
        card(ui, &tk, Some((icon::MONITOR, t("Placement", "擺放"))), |ui| {
            row(ui, &tk, t("Monitor", "螢幕"), None, |ui| {
                let label = |i: usize| {
                    areas.get(i).map_or_else(
                        || format!("{} {}", t("Display", "螢幕"), i + 1),
                        |a| format!("{} {}{} · {} × {}", t("Display", "螢幕"), i + 1, if i == 0 { t(" (main)", "（主要）") } else { "" }, a.w, a.h),
                    )
                };
                egui::ComboBox::from_id_salt("monitor").width(220.0).selected_text(label(s.monitor)).show_ui(ui, |ui| {
                    for i in 0..areas.len().max(1) {
                        ui.selectable_value(&mut s.monitor, i, label(i));
                    }
                });
            });
            divider(ui, &tk);
            row(ui, &tk, t("Margin", "邊距"), Some(t("Distance from the screen edges.", "與螢幕邊緣的距離。")), |ui| {
                ui.add(egui::Slider::new(&mut s.margin, 0..=64).suffix(" px"));
            });
        });
    }

    fn categories_page(&mut self, ui: &mut Ui) {
        let tk = self.tokens;
        header(
            ui,
            &tk,
            t("Categories", "檔案分類"),
            t(
                "Files are grouped by extension, in this order. If an extension is listed twice, the first category wins.",
                "檔案依副檔名分組，並依此順序排列。若副檔名重複出現，以排在前面的分類為準。",
            ),
        );

        if !self.s.group_files_by_category {
            Frame::new().fill(theme::mix(tk.card, tk.warn, 0.10)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(icon_text(icon::WARNING, 14.0).color(tk.warn));
                    ui.label(
                        RichText::new(t("Grouping by category is off; categories only set preview colours.", "目前未依分類分組；分類只會影響預覽顏色。"))
                            .color(tk.text),
                    );
                    if ui.button(t("Turn on", "開啟")).clicked() {
                        self.s.group_files_by_category = true;
                    }
                });
            });
            ui.add_space(10.0);
        }

        let mut counts: HashMap<String, usize> = HashMap::new();
        if let Some(d) = &self.desktop {
            for i in d.items.iter().filter(|i| i.kind == ItemKind::File) {
                *counts.entry(self.s.category_of(&i.extension).to_owned()).or_default() += 1;
            }
        }
        self.new_extension.resize(self.s.categories.len(), String::new());

        let mut seen: HashMap<String, String> = HashMap::new();
        let mut action: Option<(usize, i32)> = None; // (index, -1 up / 1 down / 0 delete)
        let count = self.s.categories.len();
        for i in 0..count {
            let fallback = preview::category_color(&self.s, i);
            let cat = &mut self.s.categories[i];
            let buffer = &mut self.new_extension[i];
            card(ui, &tk, None, |ui| {
                ui.horizontal(|ui| {
                    widgets::optional_color_swatch(ui, &mut cat.color, fallback);
                    ui.add(egui::TextEdit::singleline(&mut cat.name).font(semibold(14.5)).desired_width(150.0).hint_text(t("Category name", "分類名稱")));
                    let side_label = |side: Option<Side>| match side {
                        None => t("Files side", "跟隨檔案"),
                        Some(Side::Left) => t("Left", "左側"),
                        Some(Side::Right) => t("Right", "右側"),
                    };
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::icon_button(ui, &tk, icon::DELETE, t("Delete category", "刪除分類")).clicked() {
                            action = Some((i, 0));
                        }
                        if i + 1 < count && widgets::icon_button(ui, &tk, icon::DOWN, t("Move down", "下移")).clicked() {
                            action = Some((i, 1));
                        }
                        if i > 0 && widgets::icon_button(ui, &tk, icon::UP, t("Move up", "上移")).clicked() {
                            action = Some((i, -1));
                        }
                        egui::ComboBox::from_id_salt(("side", i))
                            .width(104.0)
                            .selected_text(side_label(cat.side))
                            .show_ui(ui, |ui| {
                                for option in [None, Some(Side::Left), Some(Side::Right)] {
                                    ui.selectable_value(&mut cat.side, option, side_label(option));
                                }
                            })
                            .response
                            .on_hover_text(t("Which side of the screen this category goes on", "此分類放在螢幕哪一側"));
                    });
                });
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
                    let n = counts.get(&cat.name).copied().unwrap_or(0);
                    widgets::badge(ui, &format!("{n} {}", t("on desktop", "個在桌面")), if n > 0 { tk.accent } else { tk.faint }, &tk);
                    let mut remove = None;
                    for (j, ext) in cat.extensions.iter().enumerate() {
                        let owner = seen.get(ext).cloned();
                        if owner.is_none() {
                            seen.insert(ext.clone(), cat.name.clone());
                        }
                        let (fill, color) = match owner {
                            Some(_) => (theme::mix(tk.card, tk.warn, 0.14), tk.warn),
                            None => (tk.control, tk.text),
                        };
                        let (response, removed) = widgets::chip(ui, &tk, ext, color, fill, t("Remove", "移除"));
                        if let Some(o) = owner {
                            response.on_hover_text(format!("{} {}", t("Already in", "已在此分類中："), group_name(&o)));
                        }
                        if removed {
                            remove = Some(j);
                        }
                    }
                    if let Some(j) = remove {
                        cat.extensions.remove(j);
                    }
                    let edit = ui.add(egui::TextEdit::singleline(buffer).desired_width(84.0).hint_text(t("+ add .ext", "+ 新增副檔名")));
                    if edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        for part in buffer.split(|c: char| c == ',' || c == ';' || c.is_whitespace()) {
                            let e = normalize_extension(part);
                            if e.len() > 1 && !cat.extensions.contains(&e) {
                                cat.extensions.push(e);
                            }
                        }
                        buffer.clear();
                        edit.request_focus();
                    }
                });
            });
            ui.add_space(8.0);
        }

        if let Some((i, op)) = action {
            match op {
                0 => {
                    self.s.categories.remove(i);
                    self.new_extension.remove(i);
                }
                d => {
                    let j = (i as i32 + d) as usize;
                    self.s.categories.swap(i, j);
                    self.new_extension.swap(i, j);
                }
            }
        }

        let other_fallback = preview::other_color(&Settings::default());
        card(ui, &tk, None, |ui| {
            ui.horizontal(|ui| {
                widgets::color_swatch(ui, &mut self.s.other_color, other_fallback);
                ui.label(RichText::new(group_name("Other")).font(semibold(14.5)).color(tk.text));
                ui.label(
                    RichText::new(t("Files that match no category. Always placed last.", "不屬於任何分類的檔案，永遠排在最後。")).size(12.5).color(tk.muted),
                );
            });
        });
        ui.add_space(10.0);

        ui.horizontal(|ui| {
            if widgets::soft_button(ui, &tk, icon::ADD, t("Add category", "新增分類")).clicked() {
                let n = self.s.categories.len();
                self.s.categories.push(Category {
                    name: format!("{} {}", t("Category", "分類"), n + 1),
                    extensions: Vec::new(),
                    color: Some(theme::CATEGORY_PALETTE[n % theme::CATEGORY_PALETTE.len()].into()),
                    side: None,
                });
            }
            if widgets::soft_button(ui, &tk, icon::RESTORE, t("Reset to defaults", "還原預設分類")).clicked() {
                self.s.categories = crate::settings::default_categories();
                self.new_extension.clear();
            }
        });
    }

    fn appearance_page(&mut self, ui: &mut Ui) {
        let tk = self.tokens;
        header(ui, &tk, t("Appearance", "外觀"), t("Make the window and the preview look the way you like.", "自訂視窗與預覽的外觀。"));
        let s = &mut self.s;

        card(ui, &tk, Some((icon::COLOR, t("Window", "視窗"))), |ui| {
            row(ui, &tk, t("Theme", "主題"), None, |ui| {
                segmented(
                    ui,
                    &tk,
                    &mut s.theme,
                    &[(ThemeMode::System, t("System", "跟隨系統")), (ThemeMode::Light, t("Light", "淺色")), (ThemeMode::Dark, t("Dark", "深色"))],
                );
            });
            divider(ui, &tk);
            row(ui, &tk, t("Accent colour", "強調色"), None, |ui| {
                widgets::color_swatch(ui, &mut s.accent_color, tk.accent);
                ui.add_space(4.0);
                for hex in ACCENTS.iter().rev() {
                    let c = parse_hex(hex).unwrap_or_default();
                    let selected = s.accent_color.eq_ignore_ascii_case(hex);
                    let (rect, response) = ui.allocate_exact_size(vec2(22.0, 22.0), egui::Sense::click());
                    if selected {
                        ui.painter().circle_stroke(rect.center(), 10.5, Stroke::new(2.0, c));
                    }
                    ui.painter().circle_filled(rect.center(), if selected { 7.0 } else { 9.0 } + if response.hovered() { 1.0 } else { 0.0 }, c);
                    if response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        s.accent_color = (*hex).into();
                    }
                }
            });
            divider(ui, &tk);
            row(ui, &tk, t("Size", "介面大小"), None, |ui| {
                ui.add(egui::Slider::new(&mut s.ui_scale, 0.8..=1.6).step_by(0.05).custom_formatter(|v, _| format!("{:.0}%", v * 100.0)));
            });
            divider(ui, &tk);
            row(ui, &tk, t("Language", "語言"), None, |ui| {
                let label = |l: &str| match l {
                    "en" => "English",
                    "zh-TW" => "繁體中文",
                    _ => t("Same as Windows", "跟隨 Windows"),
                };
                egui::ComboBox::from_id_salt("lang").selected_text(label(&s.language)).show_ui(ui, |ui| {
                    for l in ["auto", "en", "zh-TW"] {
                        if ui.selectable_label(s.language == l, label(l)).clicked() {
                            s.language = l.into();
                        }
                    }
                });
            });
        });
        ui.add_space(12.0);

        card(ui, &tk, Some((icon::EYE, t("Preview", "預覽"))), |ui| {
            row(
                ui,
                &tk,
                t("Colour icons by", "圖示上色方式"),
                Some(t("File type gives every extension its own shade of its category's colour.", "依副檔名時，每種副檔名都會有屬於其分類色系的獨特顏色。")),
                |ui| {
                    segmented(ui, &tk, &mut s.preview_color_by, &[(ColorBy::Extension, t("File type", "副檔名")), (ColorBy::Category, t("Category", "分類"))]);
                },
            );
            divider(ui, &tk);
            row(ui, &tk, t("Show file type labels", "顯示副檔名標籤"), None, |ui| {
                switch(ui, &tk, &mut s.preview_labels);
            });
            divider(ui, &tk);
            let d = Settings::default();
            row(ui, &tk, t("Folder colour", "資料夾顏色"), None, |ui| {
                widgets::color_swatch(ui, &mut s.folder_color, parse_hex(&d.folder_color).unwrap_or_default());
            });
            row(ui, &tk, t("System icon colour", "系統圖示顏色"), None, |ui| {
                widgets::color_swatch(ui, &mut s.system_color, parse_hex(&d.system_color).unwrap_or_default());
            });
            divider(ui, &tk);
            let n = s.extension_colors.len();
            let desc = format!("{n} {}", t("custom. Click a colour in the preview legend to change one.", "個自訂。點預覽下方圖例的色塊即可修改。"));
            row(ui, &tk, t("File type colours", "副檔名顏色"), Some(&desc), |ui| {
                if ui.add_enabled(n > 0, egui::Button::new(t("Reset all", "全部重設"))).clicked() {
                    s.extension_colors.clear();
                }
            });
        });
    }

    fn automation_page(&mut self, ui: &mut Ui) {
        let tk = self.tokens;
        header(ui, &tk, t("Automation", "自動化"), t("Keep the desktop tidy without thinking about it.", "讓桌面自動保持整齊。"));
        let tray = win::tray_running();

        card(ui, &tk, Some((icon::AUTOMATION, t("Automatic arranging", "自動整理"))), |ui| {
            row(
                ui,
                &tk,
                t("Re-arrange when files are added or removed", "新增或移除檔案時自動重新整理"),
                Some(t(
                    "Runs in the notification area and waits for the desktop to be quiet first. It also waits while you rename an icon.",
                    "於通知區域執行，等桌面靜止後才整理；重新命名圖示時也會等待。",
                )),
                |ui| {
                    if switch(ui, &tk, &mut self.s.watch_desktop) && self.s.watch_desktop {
                        self.start_tray_after_save = true;
                    }
                },
            );
            divider(ui, &tk);
            row(ui, &tk, t("Wait before arranging", "整理前等待"), None, |ui| {
                ui.add_enabled(self.s.watch_desktop, egui::Slider::new(&mut self.s.watch_delay_seconds, 1..=60).suffix(t(" s", " 秒")));
            });
        });
        ui.add_space(12.0);

        card(ui, &tk, Some((icon::POWER, t("Background", "背景執行"))), |ui| {
            row(
                ui,
                &tk,
                t("Start with Windows", "開機時啟動"),
                Some(t("Starts in the notification area when you sign in.", "登入時於通知區域啟動。")),
                |ui| {
                    let mut on = self.startup;
                    if switch(ui, &tk, &mut on) {
                        match win::set_startup(on) {
                            Ok(()) => self.startup = on,
                            Err(e) => {
                                self.toast =
                                    Some(super::Toast { text: e, kind: ToastKind::Error, until: std::time::Instant::now() + std::time::Duration::from_secs(8) })
                            }
                        }
                    }
                },
            );
            divider(ui, &tk);
            let status =
                if tray { t("Running. Uses only a few MB of memory.", "執行中，只佔用數 MB 記憶體。") } else { t("Not running.", "未執行。") };
            row(ui, &tk, t("Notification-area icon", "通知區域圖示"), Some(status), |ui| {
                if tray {
                    if ui.button(t("Stop", "停止")).clicked() {
                        win::stop_tray();
                    }
                } else if ui.button(t("Start", "啟動")).clicked() {
                    let _ = win::spawn_self(&["--tray"]);
                }
                widgets::badge(ui, if tray { t("On", "開啟") } else { t("Off", "關閉") }, if tray { tk.success } else { tk.faint }, &tk);
            });
        });
        ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
    }

    fn backups_page(&mut self, ui: &mut Ui) {
        let tk = self.tokens;
        header(
            ui,
            &tk,
            t("Backups", "備份與還原"),
            t(
                "Icon positions are saved every time you arrange, so you can always go back. The newest 20 are kept.",
                "每次整理前都會儲存圖示位置，隨時可以還原。最多保留最近 20 份。",
            ),
        );
        ui.horizontal(|ui| {
            if widgets::soft_button(ui, &tk, icon::UNDO, t("Undo last arrange", "復原上次整理")).clicked() {
                self.undo();
            }
            if widgets::soft_button(ui, &tk, icon::OPEN_FOLDER, t("Open folder", "開啟資料夾")).clicked() {
                let dir = backup::dir();
                let _ = std::fs::create_dir_all(&dir);
                let _ = std::process::Command::new("explorer.exe").arg(dir).spawn();
            }
        });
        ui.add_space(10.0);

        let entries = self.backups.get_or_insert_with(|| {
            backup::list()
                .into_iter()
                .map(|path| {
                    let stamp = path.file_stem().and_then(|s| s.to_str()).unwrap_or("").trim_start_matches("layout-").to_owned();
                    let label = if stamp.len() >= 15 {
                        format!("{}-{}-{}  {}:{}:{}", &stamp[0..4], &stamp[4..6], &stamp[6..8], &stamp[9..11], &stamp[11..13], &stamp[13..15])
                    } else {
                        stamp
                    };
                    let icons = Snapshot::load(&path).ok().map(|s| s.items.len());
                    BackupEntry { path, label, icons }
                })
                .collect()
        });

        if entries.is_empty() {
            card(ui, &tk, None, |ui| {
                ui.label(RichText::new(t("No backups yet. One is made each time you arrange.", "尚無備份。每次整理時都會建立一份。")).color(tk.muted));
            });
            return;
        }

        let mut restore = None;
        let mut delete = None;
        let confirm = self.confirm_delete.clone();
        card(ui, &tk, None, |ui| {
            for (i, e) in entries.iter().enumerate() {
                if i > 0 {
                    divider(ui, &tk);
                }
                ui.horizontal(|ui| {
                    ui.label(icon_text(icon::HISTORY, 14.0).color(tk.muted));
                    ui.label(RichText::new(&e.label).color(tk.text).font(egui::FontId::monospace(13.0)));
                    if i == 0 {
                        widgets::badge(ui, t("Latest", "最新"), tk.accent, &tk);
                    }
                    if let Some(n) = e.icons {
                        ui.label(RichText::new(format!("{n} {}", t("icons", "個圖示"))).size(12.5).color(tk.faint));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if confirm.as_ref() == Some(&e.path) {
                            let b = egui::Button::new(RichText::new(t("Delete for good", "確定刪除")).color(Color32::WHITE)).fill(tk.error);
                            if ui.add(b).clicked() {
                                delete = Some(e.path.clone());
                            }
                        } else if widgets::icon_button(ui, &tk, icon::DELETE, t("Delete this backup", "刪除這份備份")).clicked() {
                            self.confirm_delete = Some(e.path.clone());
                        }
                        if ui.button(t("Restore", "還原")).clicked() {
                            restore = Some(e.path.clone());
                        }
                    });
                });
            }
        });

        if let Some(path) = delete {
            let _ = std::fs::remove_file(&path);
            self.confirm_delete = None;
            self.backups = None;
        }
        if let Some(path) = restore {
            match Snapshot::load(&path).and_then(|s| organizer::restore(&s)) {
                Ok(n) => self.toast(format!("{} ({n})", t("Layout restored.", "已還原排列。")), ToastKind::Success),
                Err(e) => self.toast(e, ToastKind::Error),
            }
            self.reload_desktop();
        }
    }

    fn about_page(&mut self, ui: &mut Ui) {
        let tk = self.tokens;
        header(ui, &tk, t("About", "關於"), t("Free and open source under the MIT license.", "以 MIT 授權免費開源。"));

        card(ui, &tk, None, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(52.0, 52.0), egui::Sense::hover());
                ui.painter().rect_filled(rect, CornerRadius::same(14), tk.accent);
                ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, icon::LAYOUT, widgets::icon_font(24.0), tk.on_accent);
                ui.vertical(|ui| {
                    ui.label(RichText::new("Desktop Organizer").font(semibold(19.0)).color(tk.text));
                    ui.label(RichText::new(format!("{} {}", t("Version", "版本"), env!("CARGO_PKG_VERSION"))).color(tk.muted));
                });
            });
            ui.add_space(6.0);
            ui.add(
                egui::Label::new(
                    RichText::new(t(
                        "Arranges your Windows desktop icons: folders on one side, files on the other, grouped and sorted the way you like.",
                        "自動整理 Windows 桌面圖示：資料夾一側、檔案一側，依你喜歡的方式分組與排序。",
                    ))
                    .color(tk.text),
                )
                .wrap(),
            );
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.hyperlink_to(t("Project page", "專案頁面"), REPO);
                ui.label("·");
                ui.hyperlink_to(t("Download updates", "下載更新"), format!("{REPO}/releases"));
                ui.label("·");
                ui.hyperlink_to(t("Report a problem", "回報問題"), format!("{REPO}/issues"));
            });
        });
        ui.add_space(12.0);

        card(ui, &tk, Some((icon::SHIELD, t("\"Windows protected your PC\"", "「Windows 已保護您的電腦」"))), |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(t(
                        "Windows SmartScreen shows this for new apps that don't yet have a download history, not because anything harmful was found. You can check that your copy is genuine by comparing its SHA-256 with SHA256SUMS.txt on the release page, or install with the PowerShell script, which avoids the prompt.",
                        "Windows SmartScreen 會對尚未累積下載紀錄的新程式顯示此提示，並不代表偵測到惡意內容。你可以比對發行頁面上 SHA256SUMS.txt 的 SHA-256 確認檔案為正版，或改用 PowerShell 安裝指令碼，就不會出現此提示。",
                    ))
                    .color(tk.text),
                )
                .wrap(),
            );
            ui.hyperlink_to(t("Read more", "了解更多"), format!("{REPO}/blob/main/docs/code-signing.md"));
        });
        ui.add_space(12.0);

        card(ui, &tk, Some((icon::OPEN_FOLDER, t("Your files", "你的檔案"))), |ui| {
            let settings_path = self.settings_path.clone();
            let paths = [
                (t("Settings", "設定"), settings_path.clone(), settings_path.parent().map(|p| p.to_path_buf())),
                (t("Backups", "備份"), backup::dir(), Some(backup::dir())),
            ];
            for (i, (label, path, open)) in paths.into_iter().enumerate() {
                if i > 0 {
                    divider(ui, &tk);
                }
                row(ui, &tk, label, Some(&path.display().to_string()), |ui| {
                    if let Some(dir) = open
                        && ui.button(t("Open", "開啟")).clicked()
                    {
                        let _ = std::fs::create_dir_all(&dir);
                        let _ = std::process::Command::new("explorer.exe").arg(dir).spawn();
                    }
                });
            }
        });
    }
}
