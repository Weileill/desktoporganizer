//! Glue between the shell view and the pure layout engine. Call on a COM STA thread.

use std::collections::HashMap;
use std::path::PathBuf;

use crate::backup::{self, Snapshot};
use crate::layout::{self, DesktopItem, Plan, Point, Rect};
use crate::settings::Settings;
use crate::shell::{AUTO_ARRANGE, DesktopView, SNAP_TO_GRID};

/// The desktop as last read: enough to compute layouts without touching Explorer again.
#[derive(Debug, Clone, Default)]
pub struct DesktopState {
    pub items: Vec<DesktopItem>,
    pub cell: (i32, i32),
    pub work_areas: Vec<Rect>,
    pub folder_flags: u32,
}

impl DesktopState {
    pub fn read() -> Result<Self, String> {
        let view = DesktopView::open()?;
        Ok(Self::from_view(&view))
    }

    fn from_view(view: &DesktopView) -> Self {
        Self { items: view.read_items(), cell: view.spacing(), work_areas: view.work_areas(), folder_flags: view.folder_flags() }
    }

    pub fn snap_to_grid(&self) -> bool {
        self.folder_flags & SNAP_TO_GRID != 0
    }

    pub fn plan(&self, settings: &Settings) -> Plan {
        let area = self.work_areas.get(settings.monitor).or(self.work_areas.first()).copied().unwrap_or(Rect::new(0, 0, 1920, 1080));
        layout::plan(layout::build_groups(&self.items, settings), area, self.cell, settings, self.snap_to_grid())
    }
}

#[derive(Debug, Clone)]
pub struct ArrangeResult {
    pub plan: Plan,
    pub moved: usize,
    /// Icons more than half a cell from their planned spot afterwards (Explorer's own small grid nudges
    /// with "Align icons to grid" are expected and not counted).
    pub misplaced: usize,
    pub auto_arrange_turned_off: bool,
    pub backup: Option<PathBuf>,
}

impl ArrangeResult {
    /// One line for a notification or status message.
    pub fn summary(&self) -> String {
        use crate::i18n::{is_chinese, t};
        let mut text = if is_chinese() { format!("已整理 {} 個圖示。", self.moved) } else { format!("Arranged {} icons.", self.moved) };
        if self.plan.overflow {
            text.push(' ');
            text.push_str(t("Not everything fits on the screen; try smaller icons.", "螢幕放不下全部圖示，請縮小圖示。"));
        } else if self.misplaced > 0 {
            text.push(' ');
            text.push_str(&if is_chinese() {
                format!("{} 個圖示未能放到預定位置。", self.misplaced)
            } else {
                format!("{} icons did not land where planned.", self.misplaced)
            });
        }
        if self.auto_arrange_turned_off {
            text.push(' ');
            text.push_str(t("\"Auto arrange icons\" was turned off.", "已關閉「自動排列圖示」。"));
        }
        text
    }
}

pub fn arrange(settings: &Settings, save_backup: bool) -> Result<ArrangeResult, String> {
    let view = DesktopView::open()?;
    let state = DesktopState::from_view(&view);
    let plan = state.plan(settings);

    let backup = if save_backup { Some(backup::save(&Snapshot::of(&state.items, state.folder_flags))?) } else { None };

    // Explorer ignores positions while "Auto arrange icons" is on.
    let auto_arrange_turned_off = view.auto_arrange();
    if auto_arrange_turned_off {
        view.set_flag(AUTO_ARRANGE, false)?;
    }

    let wanted = plan.positions();
    let moved = view.set_positions(&wanted)?;
    if state.snap_to_grid() {
        view.snap_icons();
    }
    let misplaced = count_misplaced(&view.read_items(), &wanted, plan.cell);
    Ok(ArrangeResult { plan, moved, misplaced, auto_arrange_turned_off, backup })
}

/// Restores a saved layout, including its auto-arrange and align-to-grid settings. Returns icons moved.
pub fn restore(snapshot: &Snapshot) -> Result<usize, String> {
    let view = DesktopView::open()?;
    view.set_flag(AUTO_ARRANGE, false)?;
    let moved = view.set_positions(&snapshot.positions())?;
    for flag in [AUTO_ARRANGE, SNAP_TO_GRID] {
        let was = snapshot.folder_flags & flag != 0;
        if (view.folder_flags() & flag != 0) != was {
            view.set_flag(flag, was)?;
        }
    }
    Ok(moved)
}

/// Restores the newest backup and deletes it, so repeated undo walks further back. `None` if there is none.
pub fn undo() -> Result<Option<usize>, String> {
    let Some(latest) = backup::latest() else { return Ok(None) };
    let moved = restore(&Snapshot::load(&latest)?)?;
    let _ = std::fs::remove_file(latest);
    Ok(Some(moved))
}

pub fn is_user_renaming() -> bool {
    DesktopView::open().map(|v| v.is_renaming()).unwrap_or(false)
}

fn count_misplaced(after: &[DesktopItem], wanted: &[(String, Point)], cell: (i32, i32)) -> usize {
    let map: HashMap<String, Point> = wanted.iter().map(|(k, p)| (k.to_lowercase(), *p)).collect();
    after
        .iter()
        .filter(|i| map.get(&i.key.to_lowercase()).is_some_and(|p| (p.x - i.position.x).abs() * 2 > cell.0 || (p.y - i.position.y).abs() * 2 > cell.1))
        .count()
}
