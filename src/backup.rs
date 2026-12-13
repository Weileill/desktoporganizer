//! Saved desktop layouts in `%APPDATA%\DesktopOrganizer\backups` (same JSON format as version 1).

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::layout::{DesktopItem, Point};

pub const MAX_BACKUPS: usize = 20;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub key: String,
    pub x: i32,
    pub y: i32,
}

/// Every icon's position plus the view flags (auto-arrange, align-to-grid).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    #[serde(default)]
    pub created: String,
    #[serde(default)]
    pub folder_flags: u32,
    #[serde(default)]
    pub items: Vec<Entry>,
}

impl Snapshot {
    pub fn of(items: &[DesktopItem], folder_flags: u32) -> Self {
        Self {
            created: crate::win::now_local().iso(),
            folder_flags,
            items: items.iter().map(|i| Entry { key: i.key.clone(), x: i.position.x, y: i.position.y }).collect(),
        }
    }

    pub fn positions(&self) -> Vec<(String, Point)> {
        self.items.iter().map(|e| (e.key.clone(), Point::new(e.x, e.y))).collect()
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        serde_json::from_str(text.trim_start_matches('\u{FEFF}')).map_err(|e| format!("{}: {e}", path.display()))
    }
}

pub fn dir() -> PathBuf {
    crate::win::data_dir().join("backups")
}

/// Saves a snapshot and prunes all but the newest [`MAX_BACKUPS`]. Returns the new file.
pub fn save(snapshot: &Snapshot) -> Result<PathBuf, String> {
    let dir = dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("layout-{}.json", crate::win::now_local().file_stamp()));
    let json = serde_json::to_string_pretty(snapshot).map_err(|e| e.to_string())?;
    crate::win::write_atomic(&path, json.as_bytes()).map_err(|e| e.to_string())?;
    for old in list().into_iter().skip(MAX_BACKUPS) {
        let _ = std::fs::remove_file(old);
    }
    Ok(path)
}

/// Backup files, newest first.
pub fn list() -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir()) else { return Vec::new() };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("layout-") && n.ends_with(".json")))
        .collect();
    files.sort_by(|a, b| b.file_name().cmp(&a.file_name()));
    files
}

pub fn latest() -> Option<PathBuf> {
    list().into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_v1_backup_format() {
        let json = "\u{FEFF}{\n  \"created\": \"2026-12-14T00:25:24\",\n  \"folderFlags\": 1075839525,\n  \"items\": [ { \"key\": \"C:\\\\a.txt\", \"x\": 10, \"y\": 20 } ]\n}";
        let dir = std::env::temp_dir().join(format!("do-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("b.json");
        std::fs::write(&path, json).unwrap();
        let s = Snapshot::load(&path).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(s.folder_flags, 0x40200225);
        assert_eq!(s.positions(), vec![("C:\\a.txt".to_string(), Point::new(10, 20))]);
    }

    #[test]
    fn serializes_with_v1_key_names() {
        let s = Snapshot { created: "x".into(), folder_flags: 0x41, items: vec![Entry { key: "k".into(), x: 1, y: 2 }] };
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(json, r#"{"created":"x","folderFlags":65,"items":[{"key":"k","x":1,"y":2}]}"#);
    }
}
