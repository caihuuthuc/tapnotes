//! The Cheatsheet: a small window above the others to look up music theory in.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
#[path = "../../desktop/src/fonts.rs"]
mod fonts;
mod guide;
mod look;
mod paint;
mod settings;
mod shell;
mod sound;
mod tabs;
mod widgets;

use applog::applog;
use eframe::egui;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use tapnotes_core::store::data_dir;

use crate::settings::{MIN_SIZE, Settings, opening_position};

fn main() -> eframe::Result {
    // A folder of its own: two programs must not write one log file.
    let dir = data_dir().join("cheatsheet");
    // Before applog::init: it finds applog.conf and logs\ from the working directory.
    let ready = std::fs::create_dir_all(&dir).and_then(|_| std::env::set_current_dir(&dir));
    applog::init();
    if !shell::first_instance() {
        return Ok(());
    }
    applog!(info, APP, 1, "started", P2("dir", dir.display().to_string()));
    if let Err(e) = ready {
        applog!(error, APP, 3, "cannot use data folder", P2("error", e.to_string()));
    }

    let file = dir.join("cheatsheet.json");
    let settings = Settings::load(&file);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(settings.size)
            .with_min_inner_size(MIN_SIZE)
            .with_title(app::title(settings.lang))
            .with_decorations(false)
            .with_window_level(app::level(settings.pinned))
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../../desktop/assets/icon-256.png"))
                    .expect("the bundled icon is a valid PNG"),
            ),
        ..Default::default()
    };
    eframe::run_native(
        "TapNotes Cheatsheet",
        options,
        Box::new(move |cc| {
            look::configure(&cc.egui_ctx);
            if let RawWindowHandle::Win32(window) = cc.window_handle()?.as_raw() {
                let ctx = cc.egui_ctx.clone();
                shell::set_lang(settings.lang);
                shell::start(window.hwnd.get(), move || ctx.request_repaint());
                // eframe shows the window after the first frame, so nobody sees it move.
                let width = shell::place().map_or(settings.size.0 as i32, |p| p.w);
                if let Some((x, y)) = opening_position(settings.position, width, &shell::screens()) {
                    shell::move_to(x, y);
                }
            }
            Ok(Box::new(app::Cheatsheet::new(settings, file, shell::hide)))
        }),
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn log_ids_unique() {
        applog::assert_unique_ids(concat!(env!("CARGO_MANIFEST_DIR"), "/src"));
    }
}
