//! What is in the window.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use applog::applog;
use eframe::egui::{self, Color32, Frame, Margin, Response, RichText, Sense, Stroke, Ui, ViewportCommand, WindowLevel, vec2};

use crate::look::{self, ACCENT, BORDER, INK, LANDMARK, LANDMARK_TINT, MUTED, TINT};
use crate::settings::Settings;
use crate::shell;

/// How long after the last change to write the settings: moving the window changes them all the time.
const SAVE_AFTER: Duration = Duration::from_secs(1);

pub fn level(pinned: bool) -> WindowLevel {
    if pinned { WindowLevel::AlwaysOnTop } else { WindowLevel::Normal }
}

pub struct Cheatsheet {
    settings: Settings,
    /// As in the file, and when `settings` last became different from them.
    saved: Settings,
    changed: Option<(Settings, Instant)>,
    file: PathBuf,
    hide: fn(),
}

impl Cheatsheet {
    pub fn new(settings: Settings, file: PathBuf, hide: fn()) -> Cheatsheet {
        Cheatsheet { saved: settings.clone(), settings, changed: None, file, hide }
    }

    fn save(&mut self) {
        self.changed = None;
        if self.settings == self.saved {
            return;
        }
        if let Err(e) = self.settings.save(&self.file) {
            applog!(warn, APP, 4, "cannot save settings", P2("error", e.to_string()));
        }
        // Also after an error: it would fail again every second.
        self.saved = self.settings.clone();
    }

    /// Saves once the settings have stayed the same for a while.
    fn save_later(&mut self, ctx: &egui::Context) {
        if self.settings == self.saved {
            self.changed = None;
            return;
        }
        match &self.changed {
            Some((settings, at)) if *settings == self.settings => {
                if at.elapsed() >= SAVE_AFTER {
                    self.save();
                    return;
                }
            }
            _ => self.changed = Some((self.settings.clone(), Instant::now())),
        }
        ctx.request_repaint_after(SAVE_AFTER);
    }

    fn header(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if pin(ui, self.settings.pinned).clicked() {
                    self.settings.pinned = !self.settings.pinned;
                    ui.ctx().send_viewport_cmd(ViewportCommand::WindowLevel(level(self.settings.pinned)));
                }
            });
        });
    }
}

impl eframe::App for Cheatsheet {
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if let Some(place) = shell::place() {
            self.settings.position = Some((place.x, place.y));
            if let Some(inside) = ctx.input(|i| i.viewport().inner_rect) {
                self.settings.size = (inside.width().round(), inside.height().round());
            }
        }
        if shell::quitting() {
            self.save();
            ctx.send_viewport_cmd(ViewportCommand::Close);
        } else if ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            (self.hide)();
        }
        if shell::visible() { self.save_later(ctx) } else { self.save() }
    }

    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            (self.hide)();
        }
        let page = Frame::new().fill(Color32::WHITE).inner_margin(Margin::symmetric(16, 8));
        egui::CentralPanel::default().frame(page).show(ui, |ui| {
            self.header(ui);
            if shell::hot_key_taken() {
                notice(
                    ui,
                    "Ctrl+Alt+N đang được chương trình khác dùng.",
                    "Mở bảng tra bằng biểu tượng ở khay hệ thống.",
                );
            }
        });
    }
}

/// The button that keeps the window above the others.
fn pin(ui: &mut Ui, on: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
    let (fill, edge, ink) = match (on, response.hovered()) {
        (true, false) => (TINT, TINT, ACCENT),
        (true, true) => (TINT, ACCENT, ACCENT),
        (false, false) => (Color32::WHITE, BORDER, MUTED),
        (false, true) => (Color32::WHITE, ACCENT, MUTED),
    };
    ui.painter().rect(rect, 8.0, fill, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    let at = |x: f32, y: f32| rect.center() + vec2(x, y);
    // A head, a waist, a brim and a needle.
    let shape = |points: Vec<egui::Pos2>| egui::Shape::convex_polygon(points, ink, Stroke::NONE);
    ui.painter().extend([
        shape(vec![at(-4.0, -8.0), at(4.0, -8.0), at(4.0, -6.5), at(2.8, -5.5), at(-2.8, -5.5), at(-4.0, -6.5)]),
        shape(vec![at(-2.8, -5.6), at(2.8, -5.6), at(2.8, -1.0), at(5.5, 2.0), at(5.5, 3.5), at(-5.5, 3.5), at(-5.5, 2.0), at(-2.8, -1.0)]),
        shape(vec![at(-0.7, 3.4), at(0.7, 3.4), at(0.7, 9.0), at(-0.7, 9.0)]),
    ]);
    const NAME: &str = "Luôn nằm trên cùng";
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, on, NAME));
    response.on_hover_text(NAME)
}

fn notice(ui: &mut Ui, title: &str, text: &str) {
    Frame::new().fill(LANDMARK_TINT).corner_radius(10).inner_margin(Margin::symmetric(16, 9)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(title).font(look::strong(14.0)).color(LANDMARK));
        ui.label(RichText::new(text).font(look::font(12.5)).color(INK));
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    thread_local!(static HIDDEN: Cell<u32> = const { Cell::new(0) });

    /// The window without a window.
    struct Screen {
        app: Cheatsheet,
        ctx: egui::Context,
        frame: eframe::Frame,
    }

    impl Screen {
        fn new() -> Screen {
            HIDDEN.set(0);
            let ctx = egui::Context::default();
            look::configure(&ctx);
            let app = Cheatsheet::new(Settings::default(), PathBuf::new(), || HIDDEN.set(HIDDEN.get() + 1));
            let mut screen = Screen { app, ctx, frame: eframe::Frame::_new_kittest() };
            screen.step(vec![]);
            screen
        }

        fn step(&mut self, events: Vec<egui::Event>) {
            let window = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(420.0, 600.0));
            let input = egui::RawInput { screen_rect: Some(window), events, ..Default::default() };
            let mut output = self.ctx.run_ui(input, |ui| eframe::App::ui(&mut self.app, ui, &mut self.frame));
            // Nothing is painted, and egui wants to be told so.
            output.textures_delta.clear();
        }

        fn press(&mut self, key: egui::Key) {
            let event = |pressed| egui::Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            };
            self.step(vec![event(true), event(false)]);
        }
    }

    #[test]
    fn esc_hides_the_window() {
        let mut screen = Screen::new();
        assert_eq!(HIDDEN.get(), 0);
        screen.press(egui::Key::Escape);
        assert_eq!(HIDDEN.get(), 1);
    }
}
