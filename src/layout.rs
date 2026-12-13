//! Pure layout logic: desktop items + settings + screen geometry in, icon positions out.

use std::cmp::Ordering;

use crate::settings::{OTHER_CATEGORY, Settings, Side, SortKey};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    pub const fn right(&self) -> i32 {
        self.x + self.w
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    /// Virtual shell items such as Recycle Bin or This PC.
    System,
    Folder,
    File,
}

/// One icon on the desktop.
#[derive(Debug, Clone, PartialEq)]
pub struct DesktopItem {
    /// Shell parsing name: a full path for files, `::{CLSID}` for virtual items. Unique.
    pub key: String,
    pub name: String,
    /// Lower-case extension with the dot, or empty.
    pub extension: String,
    pub kind: ItemKind,
    pub size: u64,
    /// Seconds since the Unix epoch (0 when unknown).
    pub modified: i64,
    pub created: i64,
    /// Current position in desktop list-view coordinates.
    pub position: Point,
}

pub const SYSTEM_GROUP: &str = "System";
pub const FOLDERS_GROUP: &str = "Folders";
pub const FILES_GROUP: &str = "Files";

#[derive(Debug, Clone)]
pub struct Group {
    /// [`SYSTEM_GROUP`], [`FOLDERS_GROUP`], [`FILES_GROUP`] or a category name.
    pub name: String,
    pub side: Side,
    pub items: Vec<DesktopItem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    pub group: usize,
    pub item: usize,
    pub column: i32,
    pub row: i32,
    pub position: Point,
}

#[derive(Debug, Clone, Default)]
pub struct Plan {
    pub groups: Vec<Group>,
    pub placements: Vec<Placement>,
    pub area: Rect,
    pub cell: (i32, i32),
    pub columns: i32,
    pub rows: i32,
    /// Column breaks or gaps were dropped, or groups moved off their side, to make everything fit.
    pub compacted: bool,
    /// Some icons fall outside the work area even after compacting.
    pub overflow: bool,
}

impl Plan {
    pub fn item(&self, p: &Placement) -> &DesktopItem {
        &self.groups[p.group].items[p.item]
    }

    pub fn positions(&self) -> Vec<(String, Point)> {
        self.placements.iter().map(|p| (self.item(p).key.clone(), p.position)).collect()
    }
}

/// Splits items into ordered groups: system items and folders on the folders side, then files on the
/// files side (one group per category, which may override the side). Empty groups are dropped.
pub fn build_groups(items: &[DesktopItem], settings: &Settings) -> Vec<Group> {
    let sorted = |pred: &dyn Fn(&DesktopItem) -> bool| {
        let mut v: Vec<DesktopItem> = items.iter().filter(|i| pred(i)).cloned().collect();
        v.sort_by(|a, b| compare(a, b, settings.sort_by, settings.descending));
        v
    };
    let mut groups = vec![
        Group { name: SYSTEM_GROUP.into(), side: settings.folders_side, items: sorted(&|i| i.kind == ItemKind::System) },
        Group { name: FOLDERS_GROUP.into(), side: settings.folders_side, items: sorted(&|i| i.kind == ItemKind::Folder) },
    ];

    if settings.group_files_by_category {
        let mut names: Vec<(&str, Side)> = settings.categories.iter().map(|c| (c.name.as_str(), c.side.unwrap_or(settings.files_side))).collect();
        if !names.iter().any(|(n, _)| *n == OTHER_CATEGORY) {
            names.push((OTHER_CATEGORY, settings.files_side));
        }
        let mut seen = std::collections::HashSet::new();
        for (name, side) in names {
            if seen.insert(name) {
                let items = sorted(&|i| i.kind == ItemKind::File && settings.category_of(&i.extension) == name);
                groups.push(Group { name: name.into(), side, items });
            }
        }
    } else {
        groups.push(Group { name: FILES_GROUP.into(), side: settings.files_side, items: sorted(&|i| i.kind == ItemKind::File) });
    }

    groups.retain(|g| !g.items.is_empty());
    groups
}

/// Orders by the chosen key, then Explorer-style natural name order, then key.
pub fn compare(a: &DesktopItem, b: &DesktopItem, key: SortKey, descending: bool) -> Ordering {
    let primary = match key {
        SortKey::Name => Ordering::Equal,
        SortKey::Extension => a.extension.cmp(&b.extension),
        SortKey::Size => a.size.cmp(&b.size),
        SortKey::Modified => a.modified.cmp(&b.modified),
        SortKey::Created => a.created.cmp(&b.created),
    };
    let ord = primary.then_with(|| natural_compare(&a.name, &b.name)).then_with(|| a.key.to_lowercase().cmp(&b.key.to_lowercase()));
    if descending { ord.reverse() } else { ord }
}

/// Same ordering as Explorer ("file2" before "file10").
pub fn natural_compare(a: &str, b: &str) -> Ordering {
    let a = windows::core::HSTRING::from(a);
    let b = windows::core::HSTRING::from(b);
    // SAFETY: both arguments are valid NUL-terminated wide strings.
    unsafe { windows::Win32::UI::Shell::StrCmpLogicalW(&a, &b) }.cmp(&0)
}

/// Places groups column by column (top to bottom): left-side groups grow rightwards from the left edge
/// and right-side groups grow leftwards from the right edge. If that does not fit it retries without
/// gaps, then without per-group column breaks, then as one sequence from the left; anything that still
/// does not fit overflows past the right edge.
///
/// With `snap_to_grid`, Explorer will move each icon up to half a cell onto its own grid, so half a cell
/// is kept free at the right and bottom edges. Positions at least one cell apart never snap onto the
/// same grid point, so icons still cannot overlap.
pub fn plan(groups: Vec<Group>, area: Rect, cell: (i32, i32), settings: &Settings, snap_to_grid: bool) -> Plan {
    let (cw, ch) = (cell.0.max(1), cell.1.max(1));
    let margin = settings.margin;
    let usable = if snap_to_grid { Rect::new(area.x, area.y, area.w - cw / 2, area.h - ch / 2) } else { area };
    let columns = ((usable.w - 2 * margin) / cw).max(1);
    let rows = ((usable.h - 2 * margin) / ch).max(1);
    let mut plan = Plan { groups, area, cell: (cw, ch), columns, rows, ..Default::default() };

    let left: Vec<usize> = (0..plan.groups.len()).filter(|&g| plan.groups[g].side == Side::Left).collect();
    let right: Vec<usize> = (0..plan.groups.len()).filter(|&g| plan.groups[g].side == Side::Right).collect();

    let wanted_gap = if settings.new_column_per_group { settings.group_gap as i32 } else { 0 };
    let mut attempts = vec![(settings.new_column_per_group, wanted_gap)];
    if wanted_gap > 0 {
        attempts.push((true, 0));
    }
    if settings.new_column_per_group {
        attempts.push((false, 0));
    }

    for (breaks, gap) in attempts {
        let (l, lc) = flow(&plan.groups, &left, rows, breaks, gap);
        let (r, rc) = flow(&plan.groups, &right, rows, breaks, gap);
        if lc + rc <= columns {
            plan.compacted = breaks != settings.new_column_per_group || gap != wanted_gap;
            emit(&mut plan, l, |c| usable.x + margin + c * cw, margin);
            emit(&mut plan, r, |c| usable.right() - margin - (c + 1) * cw, margin);
            return plan;
        }
    }

    let all: Vec<usize> = left.into_iter().chain(right).collect();
    let (single, used) = flow(&plan.groups, &all, rows, false, 0);
    plan.compacted = true;
    plan.overflow = used > columns;
    emit(&mut plan, single, |c| usable.x + margin + c * cw, margin);
    plan
}

/// Column/row slots for the given groups, plus the number of columns used.
fn flow(groups: &[Group], order: &[usize], rows: i32, breaks: bool, gap: i32) -> (Vec<Placement>, i32) {
    let mut out = Vec::new();
    let (mut col, mut row) = (0, 0);
    for &g in order {
        if breaks && !out.is_empty() {
            if row > 0 {
                col += 1;
                row = 0;
            }
            col += gap;
        }
        for i in 0..groups[g].items.len() {
            if row == rows {
                col += 1;
                row = 0;
            }
            out.push(Placement { group: g, item: i, column: col, row, position: Point::default() });
            row += 1;
        }
    }
    let used = if out.is_empty() {
        0
    } else if row == 0 {
        col
    } else {
        col + 1
    };
    (out, used)
}

fn emit(plan: &mut Plan, placements: Vec<Placement>, column_x: impl Fn(i32) -> i32, margin: i32) {
    for mut p in placements {
        p.position = Point::new(column_x(p.column), plan.area.y + margin + p.row * plan.cell.1);
        plan.placements.push(p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Category;

    // 10 columns × 4 rows of 75×100 cells with a 4 px margin.
    const AREA: Rect = Rect::new(0, 0, 75 * 10 + 8, 100 * 4 + 8);
    const CELL: (i32, i32) = (75, 100);

    fn file(name: &str) -> DesktopItem {
        file_sized(name, 0)
    }

    fn file_sized(name: &str, size: u64) -> DesktopItem {
        let ext = name.rfind('.').map(|i| name[i..].to_lowercase()).unwrap_or_default();
        DesktopItem {
            key: format!("C:\\Desk\\{name}"),
            name: name.into(),
            extension: ext,
            kind: ItemKind::File,
            size,
            modified: 0,
            created: 0,
            position: Point::default(),
        }
    }

    fn folder(name: &str) -> DesktopItem {
        DesktopItem { kind: ItemKind::Folder, extension: String::new(), ..file(name) }
    }

    fn virtual_item(name: &str) -> DesktopItem {
        DesktopItem { key: format!("::{{{name}}}"), kind: ItemKind::System, extension: String::new(), ..file(name) }
    }

    fn make(items: &[DesktopItem], s: &Settings) -> Plan {
        plan(build_groups(items, s), AREA, CELL, s, false)
    }

    fn names(plan: &Plan) -> Vec<&str> {
        plan.groups.iter().map(|g| g.name.as_str()).collect()
    }

    fn xs(plan: &Plan) -> Vec<i32> {
        let mut v: Vec<i32> = plan.placements.iter().map(|p| p.position.x).collect();
        v.dedup();
        v
    }

    fn distinct_positions(plan: &Plan) -> usize {
        plan.placements.iter().map(|p| p.position).collect::<std::collections::HashSet<_>>().len()
    }

    #[test]
    fn groups_system_and_folders_first_then_categories_in_order() {
        let s = Settings::default();
        let g = build_groups(&[file("song.mp3"), file("a.lnk"), folder("Work"), virtual_item("Recycle Bin"), file("photo.png"), file("weird.xyz")], &s);
        assert_eq!(g.iter().map(|g| g.name.as_str()).collect::<Vec<_>>(), ["System", "Folders", "Shortcuts", "Images", "Audio", "Other"]);
        assert!(g[..2].iter().all(|g| g.side == Side::Left));
        assert!(g[2..].iter().all(|g| g.side == Side::Right));
    }

    #[test]
    fn without_categories_all_files_share_one_group() {
        let s = Settings { group_files_by_category: false, ..Default::default() };
        let g = build_groups(&[file("b.txt"), file("a.png"), folder("F")], &s);
        assert_eq!(g.iter().map(|g| g.name.as_str()).collect::<Vec<_>>(), ["Folders", "Files"]);
        assert_eq!(g[1].items.iter().map(|i| i.name.as_str()).collect::<Vec<_>>(), ["a.png", "b.txt"]);
    }

    #[test]
    fn category_side_override() {
        let mut s = Settings::default();
        s.categories[0].side = Some(Side::Left); // Shortcuts
        let g = build_groups(&[file("a.lnk"), file("b.png")], &s);
        assert_eq!(g[0].side, Side::Left);
        assert_eq!(g[1].side, Side::Right);
    }

    #[test]
    fn sort_by_name_is_natural() {
        let s = Settings { group_files_by_category: false, ..Default::default() };
        let g = build_groups(&[file("file10.txt"), file("file2.txt"), file("File1.txt")], &s);
        assert_eq!(g[0].items.iter().map(|i| i.name.as_str()).collect::<Vec<_>>(), ["File1.txt", "file2.txt", "file10.txt"]);
    }

    #[test]
    fn sort_by_size_descending() {
        let s = Settings { group_files_by_category: false, sort_by: SortKey::Size, descending: true, ..Default::default() };
        let g = build_groups(&[file_sized("s.txt", 1), file_sized("l.txt", 300), file_sized("m.txt", 20)], &s);
        assert_eq!(g[0].items.iter().map(|i| i.name.as_str()).collect::<Vec<_>>(), ["l.txt", "m.txt", "s.txt"]);
    }

    #[test]
    fn sort_by_extension_then_name() {
        let s = Settings { group_files_by_category: false, sort_by: SortKey::Extension, ..Default::default() };
        let g = build_groups(&[file("b.txt"), file("z.doc"), file("a.txt")], &s);
        assert_eq!(g[0].items.iter().map(|i| i.name.as_str()).collect::<Vec<_>>(), ["z.doc", "a.txt", "b.txt"]);
    }

    #[test]
    fn folders_fill_from_left_edge_files_from_right_edge() {
        let s = Settings { group_files_by_category: false, ..Default::default() };
        let items: Vec<_> = (1..=5).map(|i| folder(&format!("F{i}"))).chain((1..=3).map(|i| file(&format!("f{i}.txt")))).collect();
        let p = make(&items, &s);
        assert_eq!((p.columns, p.rows), (10, 4));
        assert!(!p.compacted);
        let folders: Vec<_> = p.placements.iter().filter(|x| p.item(x).kind == ItemKind::Folder).collect();
        assert_eq!(folders[0].position, Point::new(4, 4));
        assert_eq!(folders[3].position, Point::new(4, 304));
        assert_eq!(folders[4].position, Point::new(79, 4));
        let files: Vec<_> = p.placements.iter().filter(|x| p.item(x).kind == ItemKind::File).collect();
        assert!(files.iter().all(|x| x.position.x == AREA.right() - 4 - 75));
        assert_eq!(files.iter().map(|x| x.position.y).collect::<Vec<_>>(), [4, 104, 204]);
    }

    #[test]
    fn right_side_columns_grow_inwards() {
        let s = Settings { group_files_by_category: false, ..Default::default() };
        let p = make(&(1..=6).map(|i| file(&format!("f{i}.txt"))).collect::<Vec<_>>(), &s);
        assert_eq!(xs(&p), [AREA.right() - 4 - 75, AREA.right() - 4 - 150]);
    }

    #[test]
    fn each_group_starts_new_column() {
        let p = make(&[file("a.png"), file("b.mp3"), file("c.lnk")], &Settings::default());
        assert_eq!(xs(&p).len(), 3);
        assert!(p.placements.iter().all(|x| x.position.y == 4));
    }

    #[test]
    fn group_gap_leaves_empty_columns() {
        let s = Settings { group_gap: 1, ..Default::default() };
        let p = make(&[file("a.lnk"), file("b.png")], &s);
        assert_eq!(xs(&p), [AREA.right() - 4 - 75, AREA.right() - 4 - 225]);
    }

    #[test]
    fn without_new_columns_groups_share_columns() {
        let s = Settings { new_column_per_group: false, ..Default::default() };
        let p = make(&[file("a.png"), file("b.mp3"), file("c.lnk")], &s);
        assert_eq!(xs(&p).len(), 1);
    }

    #[test]
    fn both_on_same_side_files_follow_folders() {
        let s = Settings { files_side: Side::Left, group_files_by_category: false, ..Default::default() };
        let p = make(&[folder("A"), file("x.txt")], &s);
        assert_eq!(p.placements[0].position, Point::new(4, 4));
        assert_eq!(p.placements[1].position, Point::new(79, 4));
    }

    #[test]
    fn drops_column_breaks_when_groups_do_not_fit_otherwise() {
        let s = Settings {
            categories: (0..11).map(|i| Category { name: format!("C{i}"), extensions: vec![format!(".e{i}")], color: None, side: None }).collect(),
            ..Default::default()
        };
        let p = make(&(0..11).map(|i| file(&format!("f.e{i}"))).collect::<Vec<_>>(), &s);
        assert!(p.compacted && !p.overflow);
        assert_eq!(xs(&p).len(), 3);
        assert_eq!(names(&p).len(), 11);
    }

    #[test]
    fn flags_overflow_when_screen_is_full() {
        let s = Settings { group_files_by_category: false, ..Default::default() };
        let p = make(&(0..41).map(|i| file(&format!("f{i}.txt"))).collect::<Vec<_>>(), &s);
        assert!(p.overflow);
        assert_eq!(p.placements.len(), 41);
        assert_eq!(distinct_positions(&p), 41);
    }

    #[test]
    fn never_overlaps_icons() {
        let items: Vec<_> = (0..12)
            .map(|i| folder(&format!("F{i}")))
            .chain((0..20).map(|i| file(&format!("f{i}{}", if i % 3 == 0 { ".png" } else { ".lnk" }))))
            .chain([virtual_item("Bin")])
            .collect();
        let p = make(&items, &Settings::default());
        assert_eq!(distinct_positions(&p), p.placements.len());
        assert!(p.placements.iter().all(|x| x.position.x >= AREA.x && x.position.x <= AREA.right() - CELL.0));
    }

    #[test]
    fn snap_to_grid_keeps_half_a_cell_free() {
        let s = Settings { group_files_by_category: false, ..Default::default() };
        let items: Vec<_> = (0..3).map(|i| file(&format!("f{i}.txt"))).collect();
        let p = plan(build_groups(&items, &s), AREA, CELL, &s, true);
        assert_eq!((p.columns, p.rows), (9, 3));
        assert!(p.placements.iter().all(|x| x.position.x + CELL.0 / 2 + CELL.0 <= AREA.right()));
        assert!(p.placements.iter().all(|x| x.position.y + CELL.1 / 2 + CELL.1 <= AREA.y + AREA.h));
    }

    #[test]
    fn uses_area_offset() {
        let s = Settings::default();
        let p = plan(build_groups(&[folder("A")], &s), Rect::new(1920, 40, 758, 408), CELL, &s, false);
        assert_eq!(p.placements[0].position, Point::new(1924, 44));
    }
}
