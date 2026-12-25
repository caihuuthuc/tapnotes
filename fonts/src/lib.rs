//! Windows fonts for egui, for the lesson editor and the Cheatsheet.

use std::path::PathBuf;

use eframe::egui::{Context, FontData, FontFamily, FontInsert, FontPriority, InsertFontFamily};

/// The name of a font, its file, and the families it belongs to.
pub type Font = (&'static str, &'static str, Vec<(FontFamily, FontPriority)>);

/// Returns the files that cannot be read, and why.
pub fn install(ctx: &Context, fonts: Vec<Font>) -> Vec<(&'static str, std::io::Error)> {
    let dir = PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| r"C:\Windows".into())).join("Fonts");
    let mut missing = Vec::new();
    for (name, file, families) in fonts {
        match std::fs::read(dir.join(file)) {
            Ok(bytes) => ctx.add_font(FontInsert::new(
                name,
                FontData::from_owned(bytes),
                families.into_iter().map(|(family, priority)| InsertFontFamily { family, priority }).collect(),
            )),
            Err(e) => missing.push((file, e)),
        }
    }
    missing
}
