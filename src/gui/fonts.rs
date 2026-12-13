//! Uses the fonts Windows already has instead of embedding any.
//!
//! Font files are memory-mapped, so only the pages egui actually reads become resident: loading the
//! Chinese/Japanese/Korean fallbacks costs almost nothing until such characters are drawn.

use std::path::PathBuf;
use std::sync::Arc;

use egui::{FontData, FontDefinitions, FontFamily};

/// Family for the Segoe icon font (Fluent Icons on Windows 11, MDL2 Assets on Windows 10).
pub const ICONS: &str = "icons";
/// Semibold UI text for headings.
pub const SEMIBOLD: &str = "semibold";

fn fonts_dir() -> PathBuf {
    let windir = std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into());
    PathBuf::from(windir).join("Fonts")
}

fn map(file: &str, index: u32) -> Option<FontData> {
    let f = std::fs::File::open(fonts_dir().join(file)).ok()?;
    // SAFETY: system font files are not modified while mapped; a concurrent change could at worst garble glyphs.
    let mmap = unsafe { memmap2::Mmap::map(&f) }.ok()?;
    Some(FontData::from_blob(Arc::new(mmap), index))
}

/// Adds the first available face of each candidate list to `families` (in order).
fn add(defs: &mut FontDefinitions, name: &str, candidates: &[(&str, u32)], families: &[FontFamily]) {
    if let Some(data) = candidates.iter().find_map(|(file, index)| map(file, *index)) {
        defs.font_data.insert(name.to_owned(), Arc::new(data));
        for family in families {
            defs.families.entry(family.clone()).or_default().push(name.to_owned());
        }
    }
}

pub fn install(ctx: &egui::Context) {
    let mut defs = FontDefinitions::empty();
    let semibold = FontFamily::Name(SEMIBOLD.into());
    let icons = FontFamily::Name(ICONS.into());
    let text = [FontFamily::Proportional, FontFamily::Monospace];

    add(&mut defs, "segoe-ui", &[("segoeui.ttf", 0)], &[FontFamily::Proportional]);
    add(&mut defs, "segoe-ui-semibold", &[("seguisb.ttf", 0), ("segoeui.ttf", 0)], std::slice::from_ref(&semibold));
    add(&mut defs, "consolas", &[("consola.ttf", 0)], &[FontFamily::Monospace]);
    add(&mut defs, "icons", &[("SegoeIcons.ttf", 0), ("segmdl2.ttf", 0)], std::slice::from_ref(&icons));

    // East Asian fallbacks (index 1 of the .ttc files is the "UI" variant).
    let all = [FontFamily::Proportional, FontFamily::Monospace, semibold.clone()];
    add(&mut defs, "cjk-tc", &[("msjh.ttc", 1), ("msjh.ttf", 0)], &all);
    add(&mut defs, "cjk-tc-bold", &[("msjhbd.ttc", 1)], std::slice::from_ref(&semibold));
    add(&mut defs, "cjk-sc", &[("msyh.ttc", 1)], &all);
    add(&mut defs, "cjk-ja", &[("YuGothM.ttc", 0), ("meiryo.ttc", 0)], &all);
    add(&mut defs, "cjk-ko", &[("malgun.ttf", 0)], &all);
    add(&mut defs, "symbols", &[("seguisym.ttf", 0)], &[text[0].clone(), text[1].clone(), semibold, icons]);

    ctx.set_fonts(defs);
}
