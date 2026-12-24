//! Fonts and colours of the drawing in docs/design/desktop-cheatsheet.png.

use std::path::PathBuf;

use applog::applog;
use eframe::egui::{self, Color32, FontFamily, FontId, Stroke, vec2};

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

pub const INK: Color32 = rgb(0x1a1a1a);
pub const MUTED: Color32 = rgb(0x5d5b54);
/// Lines of the staff, and controls that are off.
pub const LIGHT: Color32 = rgb(0x787671);
/// What cannot be chosen.
pub const FADED: Color32 = rgb(0xa4a097);
pub const BORDER: Color32 = rgb(0xe5e3df);
/// What is chosen.
pub const ACCENT: Color32 = rgb(0x5645d4);
pub const TINT: Color32 = rgb(0xe6e0f5);
/// A black key that is chosen.
pub const KEY_TINT: Color32 = rgb(0xd6b6f6);
/// Behind something not chosen.
pub const CANVAS: Color32 = rgb(0xf6f5f4);
/// Landmark notes, and a notice.
pub const LANDMARK: Color32 = rgb(0x793400);
pub const LANDMARK_TINT: Color32 = rgb(0xffe8d4);

/// Something went wrong.
pub const FAILURE: Color32 = rgb(0xa02e6d);
pub const FAILURE_TINT: Color32 = rgb(0xfde0ec);

/// How near the edge of the window it is resized instead of clicked in.
pub const EDGE: f32 = 5.0;

const STRONG: &str = "strong";

pub fn font(size: f32) -> FontId {
    FontId::proportional(size)
}

/// Segoe UI Semibold.
pub fn strong(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(STRONG.into()))
}

pub fn configure(ctx: &egui::Context) {
    install_fonts(ctx);
    ctx.set_theme(egui::Theme::Light);
    ctx.options_mut(|o| o.zoom_with_keyboard = false);
    ctx.global_style_mut(|style| {
        style.spacing.item_spacing = vec2(4.0, 4.0);
        style.interaction.selectable_labels = false;
        // Clear of the edge that resizes the window.
        style.spacing.scroll.bar_outer_margin = EDGE;
        style.text_styles.insert(egui::TextStyle::Body, font(14.0));
        style.text_styles.insert(egui::TextStyle::Button, font(14.0));
        let v = &mut style.visuals;
        v.panel_fill = Color32::WHITE;
        v.window_fill = Color32::WHITE;
        v.widgets.noninteractive.fg_stroke.color = INK;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    });
}

fn install_fonts(ctx: &egui::Context) {
    use egui::{FontData, FontInsert, FontPriority::*, InsertFontFamily};
    let strong = || FontFamily::Name(STRONG.into());
    let fonts = [
        ("segoe-ui", "segoeui.ttf", vec![(FontFamily::Proportional, Highest), (strong(), Lowest)]),
        ("segoe-ui-semibold", "seguisb.ttf", vec![(strong(), Highest)]),
        // ♯, ♭ and ♮.
        ("segoe-ui-symbol", "seguisym.ttf", vec![(FontFamily::Proportional, Lowest), (strong(), Lowest)]),
    ];
    let dir = PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| r"C:\Windows".into())).join("Fonts");
    for (name, file, families) in fonts {
        match std::fs::read(dir.join(file)) {
            Ok(bytes) => ctx.add_font(FontInsert::new(
                name,
                FontData::from_owned(bytes),
                families.into_iter().map(|(family, priority)| InsertFontFamily { family, priority }).collect(),
            )),
            Err(e) => applog!(warn, APP, 2, "font missing", P1(file), P2("error", e.to_string())),
        }
    }
}
