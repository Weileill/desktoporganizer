//! Embeds the icon, the application manifest (per-monitor DPI awareness, no elevation, common
//! controls v6) and version information into the executable. Windows shows the version information
//! in the file's Properties and in SmartScreen / UAC prompts.

use std::path::PathBuf;

fn main() {
    let res = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("res");
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    println!("cargo:rerun-if-changed=res/app.ico");
    println!("cargo:rerun-if-changed=res/app.manifest");

    let version = std::env::var("CARGO_PKG_VERSION").unwrap();
    let mut parts: Vec<u16> = version.split(['.', '-']).filter_map(|p| p.parse().ok()).take(3).collect();
    parts.resize(4, 0);
    let numeric = parts.iter().map(u16::to_string).collect::<Vec<_>>().join(",");
    let path = |name: &str| res.join(name).display().to_string().replace('\\', "/");

    let rc = format!(
        r#"1 ICON "{icon}"
1 24 "{manifest}"
1 VERSIONINFO
FILEVERSION {numeric}
PRODUCTVERSION {numeric}
FILEFLAGSMASK 0x3F
FILEFLAGS 0x0
FILEOS 0x40004
FILETYPE 0x1
FILESUBTYPE 0x0
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "CompanyName", "Weileill"
      VALUE "FileDescription", "Desktop Organizer"
      VALUE "FileVersion", "{version}"
      VALUE "InternalName", "DesktopOrganizer"
      VALUE "LegalCopyright", "Copyright (c) 2026 Weileill. MIT License."
      VALUE "OriginalFilename", "DesktopOrganizer.exe"
      VALUE "ProductName", "Desktop Organizer"
      VALUE "ProductVersion", "{version}"
      VALUE "Comments", "https://github.com/Weileill/desktoporganizer"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#,
        icon = path("app.ico"),
        manifest = path("app.manifest"),
    );
    let rc_path = out.join("app.rc");
    std::fs::write(&rc_path, rc).unwrap();
    embed_resource::compile(&rc_path, embed_resource::NONE).manifest_required().unwrap();
}
