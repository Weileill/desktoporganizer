//! User settings, stored as hand-editable JSON in `%APPDATA%\DesktopOrganizer\settings.json`.
//!
//! The file format is a superset of version 1: every v1 key keeps its name and meaning, missing keys
//! take their defaults, enum-like values are case-insensitive strings, and unknown values fall back
//! to the default instead of failing.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

macro_rules! string_enum {
    ($(#[$m:meta])* $name:ident { $($variant:ident = $text:literal),+ $(,)? } default $default:ident) => {
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name {
            $(#[allow(dead_code)] $variant,)+
        }

        impl $name {
            #[allow(dead_code)]
            pub const ALL: &'static [$name] = &[$($name::$variant),+];
        }

        impl FromStr for $name {
            type Err = ();
            fn from_str(s: &str) -> Result<Self, ()> {
                $(if s.eq_ignore_ascii_case($text) { return Ok($name::$variant); })+
                Err(())
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(match self { $($name::$variant => $text),+ })
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                s.collect_str(self)
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                // Anything unrecognised (including non-strings) falls back to the default.
                let value = serde_json::Value::deserialize(d)?;
                Ok(value.as_str().and_then(|s| s.parse().ok()).unwrap_or($name::$default))
            }
        }
    };
}

string_enum!(Side { Left = "Left", Right = "Right" } default Left);
string_enum!(SortKey { Name = "Name", Extension = "Extension", Size = "Size", Modified = "Modified", Created = "Created" } default Name);
string_enum!(
    /// Colour theme of the settings window.
    ThemeMode { System = "System", Light = "Light", Dark = "Dark" } default System
);
string_enum!(
    /// How the preview colours file icons.
    ColorBy { Category = "Category", Extension = "Extension" } default Extension
);

/// A named group of file extensions. The order of categories is the order of the groups on screen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub name: String,
    #[serde(default)]
    pub extensions: Vec<String>,
    /// `#RRGGBB`. Missing means "pick from the palette".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Overrides `filesSide` for this category.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "lenient_option")]
    pub side: Option<Side>,
}

impl Category {
    fn new(name: &str, color: &str, extensions: &[&str]) -> Self {
        Self { name: name.into(), extensions: extensions.iter().map(|e| (*e).into()).collect(), color: Some(color.into()), side: None }
    }
}

fn lenient_option<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Side>, D::Error> {
    let value = serde_json::Value::deserialize(d)?;
    Ok(value.as_str().and_then(|s| s.parse().ok()))
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    // --- v1 keys -------------------------------------------------------------------------------
    pub folders_side: Side,
    pub files_side: Side,
    pub sort_by: SortKey,
    pub descending: bool,
    pub group_files_by_category: bool,
    pub new_column_per_group: bool,
    pub margin: i32,
    /// 0 = primary monitor, 1.. = other monitors.
    pub monitor: usize,
    pub watch_desktop: bool,
    pub watch_delay_seconds: u32,
    /// "auto", "en" or "zh-TW".
    pub language: String,
    pub categories: Vec<Category>,

    // --- added in v2 ---------------------------------------------------------------------------
    /// Empty columns left between groups.
    pub group_gap: u32,
    pub theme: ThemeMode,
    /// `#RRGGBB`.
    pub accent_color: String,
    /// Zoom of the settings window, 0.8 – 1.6.
    pub ui_scale: f32,
    pub preview_color_by: ColorBy,
    pub preview_labels: bool,
    pub system_color: String,
    pub folder_color: String,
    pub other_color: String,
    /// Per-extension colour overrides for the preview, e.g. `".pdf": "#E11D48"`.
    pub extension_colors: BTreeMap<String, String>,
}

pub const OTHER_CATEGORY: &str = "Other";

impl Default for Settings {
    fn default() -> Self {
        Self {
            folders_side: Side::Left,
            files_side: Side::Right,
            sort_by: SortKey::Name,
            descending: false,
            group_files_by_category: true,
            new_column_per_group: true,
            margin: 4,
            monitor: 0,
            watch_desktop: false,
            watch_delay_seconds: 5,
            language: "auto".into(),
            categories: default_categories(),
            group_gap: 0,
            theme: ThemeMode::System,
            accent_color: "#2563EB".into(),
            ui_scale: 1.0,
            preview_color_by: ColorBy::Extension,
            preview_labels: true,
            system_color: "#64748B".into(),
            folder_color: "#EAB308".into(),
            other_color: "#94A3B8".into(),
            extension_colors: BTreeMap::new(),
        }
    }
}

pub fn default_categories() -> Vec<Category> {
    vec![
        Category::new("Shortcuts", "#EF4444", &[".lnk", ".url", ".appref-ms", ".website"]),
        Category::new(
            "Documents",
            "#8B5CF6",
            &[
                ".pdf", ".doc", ".docx", ".odt", ".rtf", ".txt", ".md", ".epub", ".xls", ".xlsx", ".ods", ".csv", ".ppt", ".pptx", ".odp", ".pages",
                ".numbers", ".key",
            ],
        ),
        Category::new(
            "Images",
            "#10B981",
            &[".jpg", ".jpeg", ".png", ".gif", ".bmp", ".webp", ".svg", ".ico", ".tif", ".tiff", ".heic", ".raw", ".psd", ".ai"],
        ),
        Category::new("Videos", "#F97316", &[".mp4", ".mkv", ".avi", ".mov", ".wmv", ".flv", ".webm", ".m4v"]),
        Category::new("Audio", "#EC4899", &[".mp3", ".wav", ".flac", ".aac", ".ogg", ".m4a", ".wma"]),
        Category::new("Archives", "#14B8A6", &[".zip", ".rar", ".7z", ".tar", ".gz", ".bz2", ".xz", ".iso"]),
        Category::new(
            "Code",
            "#0EA5E9",
            &[
                ".py", ".js", ".ts", ".cs", ".java", ".c", ".cpp", ".h", ".go", ".rs", ".html", ".css", ".json", ".xml", ".yml", ".yaml", ".ps1", ".bat",
                ".cmd", ".sh", ".sql", ".ipynb",
            ],
        ),
        Category::new("Programs", "#84CC16", &[".exe", ".msi", ".msix", ".appx"]),
    ]
}

/// Lower-case, with a leading dot; empty stays empty.
pub fn normalize_extension(ext: &str) -> String {
    let ext = ext.trim().to_lowercase();
    if ext.is_empty() || ext.starts_with('.') { ext } else { format!(".{ext}") }
}

impl Settings {
    /// Category name for an extension (`.png`), or [`OTHER_CATEGORY`].
    pub fn category_of(&self, extension: &str) -> &str {
        self.categories.iter().find(|c| c.extensions.iter().any(|e| e.eq_ignore_ascii_case(extension))).map_or(OTHER_CATEGORY, |c| c.name.as_str())
    }

    /// Repairs values a user may have typed by hand.
    pub fn normalize(&mut self) {
        self.categories.retain(|c| !c.name.trim().is_empty());
        for c in &mut self.categories {
            c.extensions = c.extensions.iter().map(|e| normalize_extension(e)).filter(|e| !e.is_empty()).collect();
        }
        self.margin = self.margin.clamp(0, 400);
        self.watch_delay_seconds = self.watch_delay_seconds.clamp(1, 600);
        self.group_gap = self.group_gap.min(3);
        self.ui_scale = if self.ui_scale.is_finite() { self.ui_scale.clamp(0.8, 1.6) } else { 1.0 };
        self.extension_colors =
            std::mem::take(&mut self.extension_colors).into_iter().map(|(k, v)| (normalize_extension(&k), v)).filter(|(k, _)| !k.is_empty()).collect();
    }

    pub fn default_path() -> PathBuf {
        crate::win::data_dir().join("settings.json")
    }

    /// Loads settings. A missing or empty file gives defaults; a malformed one is an error, so the user's
    /// edits are never silently replaced.
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(format!("{}: {e}", path.display())),
        };
        Self::from_json(&text).map_err(|e| format!("Settings file is not valid JSON: {}\n{e}", path.display()))
    }

    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        let text = text.trim_start_matches('\u{FEFF}');
        if text.trim().is_empty() {
            return Ok(Self::default());
        }
        let mut s: Self = serde_json::from_str(text)?;
        s.normalize();
        Ok(s)
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        crate::win::write_atomic(path, json.as_bytes()).map_err(|e| format!("{}: {e}", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_file_matches_defaults() {
        let example: serde_json::Value = serde_json::from_str(include_str!("../docs/settings.example.json")).unwrap();
        assert_eq!(example, serde_json::to_value(Settings::default()).unwrap());
    }

    #[test]
    fn defaults_match_v1() {
        let s = Settings::default();
        assert_eq!(s.folders_side, Side::Left);
        assert_eq!(s.files_side, Side::Right);
        assert_eq!(s.sort_by, SortKey::Name);
        assert!(s.group_files_by_category && s.new_column_per_group);
        assert_eq!(s.margin, 4);
        assert_eq!(s.watch_delay_seconds, 5);
        assert_eq!(s.categories.len(), 8);
    }

    #[test]
    fn round_trip_keeps_values_and_v1_key_names() {
        let mut s = Settings { folders_side: Side::Right, sort_by: SortKey::Modified, descending: true, margin: 10, ..Default::default() };
        s.extension_colors.insert(".pdf".into(), "#FF0000".into());
        let json = serde_json::to_string_pretty(&s).unwrap();
        assert!(json.contains("\"foldersSide\": \"Right\""));
        assert!(json.contains("\"groupFilesByCategory\""));
        assert!(json.contains("\"watchDelaySeconds\""));
        assert_eq!(Settings::from_json(&json).unwrap(), s);
    }

    #[test]
    fn partial_file_keeps_defaults() {
        let s = Settings::from_json(r#"{ "sortBy": "size" }"#).unwrap();
        assert_eq!(s.sort_by, SortKey::Size);
        assert!(s.new_column_per_group);
        assert_eq!(s.margin, 4);
        assert!(!s.categories.is_empty());
    }

    #[test]
    fn unknown_enum_text_falls_back() {
        let s = Settings::from_json(r#"{ "foldersSide": "middle", "sortBy": 42, "theme": "neon" }"#).unwrap();
        assert_eq!(s.folders_side, Side::Left);
        assert_eq!(s.sort_by, SortKey::Name);
        assert_eq!(s.theme, ThemeMode::System);
    }

    #[test]
    fn v1_file_loads() {
        let v1 = r#"{
          "foldersSide": "Left", "filesSide": "Right", "sortBy": "Name", "descending": false,
          "groupFilesByCategory": true, "newColumnPerGroup": true, "margin": 4, "monitor": 0,
          "watchDesktop": true, "watchDelaySeconds": 5, "language": "auto",
          "categories": [ { "name": "Shortcuts", "extensions": [ ".lnk", ".url" ] } ]
        }"#;
        let s = Settings::from_json(v1).unwrap();
        assert!(s.watch_desktop);
        assert_eq!(s.categories.len(), 1);
        assert_eq!(s.categories[0].color, None);
        assert_eq!(s.accent_color, "#2563EB");
    }

    #[test]
    fn custom_categories_normalize_extensions() {
        let s = Settings::from_json(r#"{ "categories": [ { "name": "Design", "extensions": [ "FIG", ".Sketch", " " ], "side": "left" }, { "name": "  " } ] }"#)
            .unwrap();
        assert_eq!(s.categories.len(), 1);
        assert_eq!(s.categories[0].extensions, vec![".fig", ".sketch"]);
        assert_eq!(s.categories[0].side, Some(Side::Left));
        assert_eq!(s.category_of(".fig"), "Design");
        assert_eq!(s.category_of(".png"), OTHER_CATEGORY);
    }

    #[test]
    fn byte_order_mark_and_empty_file() {
        assert_eq!(Settings::from_json("\u{FEFF}{ \"sortBy\": \"Size\" }").unwrap().sort_by, SortKey::Size);
        assert_eq!(Settings::from_json("  ").unwrap(), Settings::default());
    }

    #[test]
    fn malformed_is_an_error() {
        assert!(Settings::from_json("{ not json").is_err());
    }

    #[test]
    fn values_are_clamped() {
        let s = Settings::from_json(r#"{ "margin": -5, "watchDelaySeconds": 0, "uiScale": 9 }"#).unwrap();
        assert_eq!(s.margin, 0);
        assert_eq!(s.watch_delay_seconds, 1);
        assert_eq!(s.ui_scale, 1.6);
    }
}
