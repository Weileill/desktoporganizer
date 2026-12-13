//! Two-language strings (English / Traditional Chinese): `t("English", "中文")`.

use std::sync::atomic::{AtomicBool, Ordering};

static CHINESE: AtomicBool = AtomicBool::new(false);

/// `language` is "auto", "en" or "zh-TW" (any "zh…").
pub fn set_language(language: &str) {
    let zh = if language.eq_ignore_ascii_case("en") {
        false
    } else if language.to_ascii_lowercase().starts_with("zh") {
        true
    } else {
        system_is_chinese()
    };
    CHINESE.store(zh, Ordering::Relaxed);
}

pub fn is_chinese() -> bool {
    CHINESE.load(Ordering::Relaxed)
}

fn system_is_chinese() -> bool {
    use windows::Win32::Globalization::GetUserDefaultUILanguage;
    // SAFETY: no preconditions. Primary language id 0x04 is Chinese.
    (unsafe { GetUserDefaultUILanguage() } & 0x3FF) == 0x04
}

pub fn t(en: &'static str, zh: &'static str) -> &'static str {
    if is_chinese() { zh } else { en }
}

/// Display name for a built-in group or default category; custom names pass through.
pub fn group_name(name: &str) -> String {
    let zh = match name {
        "System" => ("System", "系統"),
        "Folders" => ("Folders", "資料夾"),
        "Files" => ("Files", "檔案"),
        "Shortcuts" => ("Shortcuts", "捷徑"),
        "Documents" => ("Documents", "文件"),
        "Images" => ("Images", "圖片"),
        "Videos" => ("Videos", "影片"),
        "Audio" => ("Audio", "音訊"),
        "Archives" => ("Archives", "壓縮檔"),
        "Code" => ("Code", "程式碼"),
        "Programs" => ("Programs", "程式"),
        "Other" => ("Other", "其他"),
        _ => return name.to_owned(),
    };
    t(zh.0, zh.1).to_owned()
}
