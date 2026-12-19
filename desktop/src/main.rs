//! TapNotes lesson editor for Windows.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod draw;
mod edit;
mod staff;

use std::path::PathBuf;

use applog::applog;
use eframe::egui;
use tapnotes_core::store::Store;

/// `%APPDATA%\TapNotes`: database, `applog.conf` and `logs\`.
fn data_dir() -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_else(|| ".".into())).join("TapNotes")
}

fn install_fonts(ctx: &egui::Context) {
    use egui::{FontData, FontFamily, FontInsert, FontPriority, InsertFontFamily};
    let fonts = [
        ("segoe-ui", "segoeui.ttf", vec![(FontFamily::Proportional, FontPriority::Highest)]),
        (
            "segoe-ui-symbol",
            "seguisym.ttf",
            vec![
                (FontFamily::Proportional, FontPriority::Lowest),
                (FontFamily::Name(app::MUSIC_FONT.into()), FontPriority::Highest),
            ],
        ),
    ];
    let dir = PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| r"C:\Windows".into())).join("Fonts");
    for (name, file, families) in fonts {
        match std::fs::read(dir.join(file)) {
            Ok(bytes) => ctx.add_font(FontInsert::new(
                name,
                FontData::from_owned(bytes),
                families
                    .into_iter()
                    .map(|(family, priority)| InsertFontFamily { family, priority })
                    .collect(),
            )),
            Err(e) => applog!(warn, APP, 2, "font missing", P1(file), P2("error", e.to_string())),
        }
    }
}

fn main() -> eframe::Result {
    let dir = data_dir();
    // Before applog::init: it finds applog.conf and logs\ from the working directory.
    let ready = std::fs::create_dir_all(&dir).and_then(|_| std::env::set_current_dir(&dir));
    applog::init();
    applog!(info, APP, 1, "started", P2("dir", dir.display().to_string()));
    if let Err(e) = ready {
        applog!(error, APP, 3, "cannot use data folder", P2("error", e.to_string()));
    }

    let store = Store::open(&dir.join("tapnotes.db")).map_err(|e| {
        applog!(error, DB, 1, "cannot open database", P2("error", e.to_string()));
        e.to_string()
    });

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([620.0, 440.0])
            .with_title("TapNotes")
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon-256.png"))
                    .expect("the bundled icon is a valid PNG"),
            ),
        ..Default::default()
    };
    eframe::run_native(
        "TapNotes",
        options,
        Box::new(move |cc| {
            install_fonts(&cc.egui_ctx);
            cc.egui_ctx.set_theme(egui::Theme::Light);
            app::configure(&cc.egui_ctx);
            Ok(Box::new(app::TapNotesApp::new(store)))
        }),
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn log_ids_unique() {
        applog::assert_unique_ids("src");
    }

    #[test]
    fn data_dir_is_appdata_tapnotes() {
        let d = super::data_dir();
        assert!(d.ends_with("TapNotes"));
        assert!(d.starts_with(std::env::var("APPDATA").unwrap()));
    }
}
