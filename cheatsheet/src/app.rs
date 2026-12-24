//! What is in the window.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use applog::applog;
use eframe::egui::{self, Color32, Frame, Key, Margin, RichText, Ui, ViewportCommand, WindowLevel};

use serde::{Deserialize, Serialize};

use crate::look::{self, BORDER, INK, LANDMARK, LANDMARK_TINT};
use crate::paint::Masks;
use crate::settings::Settings;
use crate::{shell, widgets};

/// How long after the last change to write the settings: moving the window changes them all the time.
const SAVE_AFTER: Duration = Duration::from_secs(1);

pub fn level(pinned: bool) -> WindowLevel {
    if pinned { WindowLevel::AlwaysOnTop } else { WindowLevel::Normal }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tab {
    Notes,
    Intervals,
    Scales,
    Keys,
    Chords,
}

impl Tab {
    /// From left to right, each with the key that opens it.
    const ALL: [(Tab, &str, Key); 5] = [
        (Tab::Notes, "Nốt", Key::Num1),
        (Tab::Intervals, "Quãng", Key::Num2),
        (Tab::Scales, "Gam", Key::Num3),
        (Tab::Keys, "Giọng", Key::Num4),
        (Tab::Chords, "Hợp âm", Key::Num5),
    ];
}

pub struct Cheatsheet {
    pub settings: Settings,
    pub masks: Masks,
    /// The note pointed at, which is shown instead of the chosen one.
    pub pointed: Option<i32>,
    /// Whether the memory aids are unfolded.
    aids: bool,
    /// As in the file, and when `settings` last became different from them.
    saved: Settings,
    changed: Option<(Settings, Instant)>,
    file: PathBuf,
    hide: fn(),
}

impl Cheatsheet {
    pub fn new(settings: Settings, file: PathBuf, hide: fn()) -> Cheatsheet {
        Cheatsheet { saved: settings.clone(), settings, masks: Masks::default(), pointed: None, aids: false, changed: None, file, hide }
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
            for (tab, name, _) in Tab::ALL {
                if widgets::tab(ui, name, self.settings.tab == tab).clicked() {
                    self.settings.tab = tab;
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::pin(ui, self.settings.pinned).clicked() {
                    self.settings.pinned = !self.settings.pinned;
                    ui.ctx().send_viewport_cmd(ViewportCommand::WindowLevel(level(self.settings.pinned)));
                }
            });
        });
        // Right under the tabs, from edge to edge.
        let y = ui.min_rect().bottom();
        ui.painter().hline(ui.max_rect().x_range().expand(SIDE as f32), y, (1.0, BORDER));
    }

    fn keys(&mut self, ui: &Ui) {
        if ui.input(|i| i.key_pressed(Key::Escape)) {
            (self.hide)();
        }
        for (tab, _, key) in Tab::ALL {
            if ui.input(|i| i.key_pressed(key)) {
                self.settings.tab = tab;
            }
        }
    }

    fn page(&mut self, ui: &mut Ui) {
        if shell::hot_key_taken() {
            notice(
                ui,
                "Ctrl+Alt+N đang được chương trình khác dùng.",
                "Mở bảng tra bằng biểu tượng ở khay hệ thống.",
            );
        }
        let aids = match self.settings.tab {
            Tab::Notes => self.notes(ui),
            Tab::Intervals => self.intervals(ui),
            Tab::Scales => self.scales(ui),
            Tab::Keys => self.keys_of(ui),
            Tab::Chords => self.chords(ui),
        };
        ui.add_space(4.0);
        widgets::aids(ui, &mut self.aids, aids);
    }
}

/// Between the edge of the window and what is in it.
const SIDE: i8 = 16;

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
        self.keys(ui);
        let page = Frame::new().fill(Color32::WHITE);
        egui::CentralPanel::default().frame(page).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let sides = |top, bottom| Frame::new().inner_margin(Margin { left: SIDE, right: SIDE, top, bottom });
            sides(6, 0).show(ui, |ui| self.header(ui));
            egui::ScrollArea::vertical().auto_shrink(false).id_salt(self.settings.tab as u8).show(ui, |ui| {
                sides(10, 12).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 8.0;
                    self.page(ui);
                });
            });
        });
    }
}

fn notice(ui: &mut Ui, title: &str, text: &str) {
    Frame::new().fill(LANDMARK_TINT).corner_radius(10).inner_margin(Margin::symmetric(16, 9)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.label(RichText::new(title).font(look::strong(14.0)).color(LANDMARK));
        ui.label(RichText::new(text).font(look::font(12.5)).color(INK));
    });
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Event, Pos2, vec2};

    use super::*;
    use crate::paint::spot_id;
    use tapnotes_core::lookup::Notes;
    use std::cell::Cell;

    thread_local!(static HIDDEN: Cell<u32> = const { Cell::new(0) });

    /// The window without a window.
    struct Screen {
        app: Cheatsheet,
        ctx: egui::Context,
        frame: eframe::Frame,
        /// Every text of the last frame, and where it is.
        texts: Vec<(String, egui::Rect)>,
    }

    impl Screen {
        fn new() -> Screen {
            HIDDEN.set(0);
            let ctx = egui::Context::default();
            look::configure(&ctx);
            let app = Cheatsheet::new(Settings::default(), PathBuf::new(), || HIDDEN.set(HIDDEN.get() + 1));
            let mut screen = Screen { app, ctx, frame: eframe::Frame::_new_kittest(), texts: vec![] };
            screen.step(vec![]);
            screen
        }

        fn step(&mut self, events: Vec<egui::Event>) {
            let window = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(420.0, 600.0));
            let input = egui::RawInput { screen_rect: Some(window), events, ..Default::default() };
            let mut output = self.ctx.run_ui(input, |ui| eframe::App::ui(&mut self.app, ui, &mut self.frame));
            self.texts.clear();
            for shape in &output.shapes {
                collect(&shape.shape, &mut self.texts);
            }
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

        fn point(&mut self, at: Pos2) {
            self.step(vec![Event::PointerMoved(at)]);
            self.step(vec![]);
        }

        fn click(&mut self, at: Pos2) {
            self.point(at);
            let button = |pressed| Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            self.step(vec![button(true)]);
            self.step(vec![button(false)]);
            self.step(vec![]);
        }

        fn sees(&self, text: &str) -> bool {
            self.texts.iter().any(|t| t.0 == text)
        }

        fn tap(&mut self, text: &str) {
            let place = self.texts.iter().find(|t| t.0 == text).unwrap_or_else(|| panic!("{text}: {:?}", self.texts)).1;
            self.click(place.center());
        }

        fn spot(&self, picture: &str, note: i32) -> Pos2 {
            self.ctx.read_response(spot_id(picture, note)).expect("a note that is shown").rect.center()
        }
    }

    fn collect(shape: &egui::Shape, texts: &mut Vec<(String, egui::Rect)>) {
        match shape {
            egui::Shape::Text(t) => texts.push((t.galley.text().to_string(), t.visual_bounding_rect())),
            egui::Shape::Vec(all) => all.iter().for_each(|s| collect(s, texts)),
            _ => {}
        }
    }

    #[test]
    fn esc_hides_the_window() {
        let mut screen = Screen::new();
        assert_eq!(HIDDEN.get(), 0);
        screen.press(egui::Key::Escape);
        assert_eq!(HIDDEN.get(), 1);
    }

    #[test]
    fn a_note_is_looked_up_by_pointing_and_clicking() {
        let mut screen = Screen::new();
        assert!(screen.sees("Chưa chọn nốt nào."));
        // Only for as long as it is pointed at.
        screen.point(screen.spot("treble", 33));
        assert!(screen.sees("Trên Sol một bậc") && screen.sees("Khe 2, khoá Sol"));
        screen.point(Pos2::new(1.0, 1.0));
        assert!(screen.sees("Chưa chọn nốt nào."));
        screen.click(screen.spot("bass", 22));
        screen.point(Pos2::new(1.0, 1.0));
        assert!(screen.sees("Trên Đô một bậc"));
        // A key gives its note.
        screen.click(screen.spot("piano", 28));
        screen.point(Pos2::new(1.0, 1.0));
        assert!(screen.sees("Nốt mốc Đô giữa"));
        assert_eq!(screen.app.settings.notes.note, Some(28));
    }

    #[test]
    fn all_names_and_memory_aids_are_shown_when_asked_for() {
        let mut screen = Screen::new();
        let count = |screen: &Screen| screen.texts.iter().filter(|t| t.0 == "Mi").count();
        assert_eq!(count(&screen), 0);
        screen.tap("Hiện hết tên");
        assert_eq!(count(&screen), 4);
        screen.tap("Hiện hết tên");
        assert_eq!(count(&screen), 0);
        assert!(!screen.sees(Notes::AIDS[0].1));
        screen.tap("Mẹo nhớ");
        assert!(screen.sees(Notes::AIDS[0].1));
    }

    #[test]
    fn the_number_keys_change_tabs_and_each_keeps_its_choices() {
        let mut screen = Screen::new();
        screen.press(Key::Num2);
        assert!(screen.sees("Đô lên Mi"));
        screen.tap("Mi");
        screen.tap("5 giảm");
        assert!(screen.sees("Mi lên Si♭") && screen.sees("6 nửa cung"));
        // Faded: it would need a double sign.
        screen.tap("♭");
        assert!(screen.sees("Mi lên Si♭"));
        screen.press(Key::Num3);
        assert!(screen.sees("Đô trưởng (C)"));
        screen.tap("Thứ hoà thanh");
        screen.tap("La");
        assert!(screen.sees("La thứ hoà thanh (Am)") && screen.sees("Sol♯"));
        screen.press(Key::Num1);
        assert!(screen.sees("Chưa chọn nốt nào."));
        screen.tap("Quãng");
        assert!(screen.sees("Mi lên Si♭"));
        screen.press(Key::Num3);
        assert!(screen.sees("La thứ hoà thanh (Am)"));
    }

    #[test]
    fn a_chord_of_a_key_opens_in_its_own_tab() {
        let mut screen = Screen::new();
        screen.press(Key::Num4);
        assert!(screen.sees("Không có dấu hoá") && screen.sees("Song song: La thứ"));
        screen.tap("2♭");
        assert!(screen.sees("Si♭, Mi♭") && screen.sees("Bậc VII nâng: Fa♯"));
        // V of Sol thứ.
        screen.tap("Rê trưởng");
        assert_eq!(screen.app.settings.tab, Tab::Chords);
        assert!(screen.sees("Rê trưởng (D)") && screen.sees("Thể gốc, Rê thấp nhất"));
        screen.tap("Đảo 1");
        assert!(screen.sees("Đảo 1, Fa♯ thấp nhất"));
        screen.press(Key::Num4);
        assert!(screen.sees("Si♭, Mi♭"));
        screen.press(Key::Num5);
        assert!(screen.sees("Đảo 1, Fa♯ thấp nhất"));
    }
}
