//! What is in the window.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use applog::applog;
use eframe::egui::{
    self, Color32, CursorIcon, Frame, Key, Margin, Pos2, Rect, ResizeDirection, RichText, Sense, Ui, ViewportCommand,
    WindowLevel,
};
use serde::{Deserialize, Serialize};
use tapnotes_core::keys::Sound;
use tapnotes_core::lookup::Lang;

use crate::guide::Guide;
use crate::look::{self, BORDER, EDGE, FAILURE, FAILURE_TINT, INK, LANDMARK, LANDMARK_TINT};
use crate::paint::Masks;
use crate::settings::Settings;
use crate::sound::{Player, device};
use crate::{shell, widgets};

/// How long after the last change to write the settings: moving the window changes them all the time.
const SAVE_AFTER: Duration = Duration::from_secs(1);

/// Of the window.
pub fn title(lang: Lang) -> &'static str {
    lang.pick("TapNotes · Bảng tra", "TapNotes · Cheatsheet")
}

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
    Guitar,
}

impl Tab {
    /// From left to right, each with the key that opens it.
    const ALL: [(Tab, [&str; 2], Key); 6] = [
        (Tab::Notes, ["Nốt", "Notes"], Key::Num1),
        (Tab::Intervals, ["Quãng", "Intervals"], Key::Num2),
        (Tab::Scales, ["Gam", "Scales"], Key::Num3),
        (Tab::Keys, ["Giọng", "Keys"], Key::Num4),
        (Tab::Chords, ["Hợp âm", "Chords"], Key::Num5),
        (Tab::Guitar, ["Guitar", "Guitar"], Key::Num6),
    ];
}

pub struct Cheatsheet {
    pub settings: Settings,
    pub masks: Masks,
    /// The note pointed at, which is shown instead of the chosen one.
    pub pointed: Option<i32>,
    pub player: Player,
    /// Whether the memory aids are unfolded.
    aids: bool,
    /// What stands in place of the tab.
    guide: Option<Guide>,
    /// Whether the mouse button that is down has moved the window already, or resizes it.
    held: bool,
    /// As in the file, and when `settings` last became different from them.
    saved: Settings,
    changed: Option<(Settings, Instant)>,
    file: PathBuf,
    hide: fn(),
}

impl Cheatsheet {
    pub fn new(settings: Settings, file: PathBuf, hide: fn()) -> Cheatsheet {
        Cheatsheet {
            saved: settings.clone(),
            settings,
            masks: Masks::default(),
            pointed: None,
            player: Player::new(device),
            aids: false,
            guide: None,
            held: false,
            changed: None,
            file,
            hide,
        }
    }

    /// What `Nghe` plays; `None` in a tab without it.
    fn sound(&self) -> Option<Sound> {
        match self.settings.tab {
            Tab::Notes | Tab::Keys => None,
            Tab::Intervals => Some(self.settings.intervals.sound()),
            Tab::Scales => Some(self.settings.scales.sound()),
            Tab::Chords => Some(self.settings.chords.sound()),
            Tab::Guitar => Some(self.settings.guitar.sound()),
        }
    }

    /// Once the window is out of sight.
    fn hidden(&mut self) {
        self.player.stop();
        self.save();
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

    fn open(&mut self, tab: Tab) {
        self.settings.tab = tab;
        self.guide = None;
    }

    fn speak(&mut self, ctx: &egui::Context, lang: Lang) {
        self.settings.lang = lang;
        shell::set_lang(lang);
        ctx.send_viewport_cmd(ViewportCommand::Title(title(lang).into()));
    }

    /// Under the button that opens it.
    fn menu(&mut self, ui: &mut Ui) {
        let button = widgets::menu(ui);
        let frame = Frame::new().fill(Color32::WHITE).stroke((1.0, BORDER)).corner_radius(10).inner_margin(5);
        egui::Popup::menu(&button).frame(frame).width(150.0).show(|ui| {
            for guide in [Guide::Help, Guide::About] {
                if widgets::item(ui, guide.name(self.settings.lang)).clicked() {
                    self.guide = Some(guide);
                }
            }
            // Named in the language it changes to, for who cannot read this one.
            let (name, other) = self.settings.lang.pick(("English", Lang::En), ("Tiếng Việt", Lang::Vi));
            if widgets::item(ui, name).clicked() {
                self.speak(ui.ctx(), other);
            }
        });
    }

    fn header(&mut self, ui: &mut Ui) {
        let lang = self.settings.lang;
        ui.horizontal(|ui| {
            // Six tabs and three buttons in the narrowest window.
            ui.spacing_mut().item_spacing.x = 1.0;
            for (tab, [vi, en], _) in Tab::ALL {
                let open = self.guide.is_none() && self.settings.tab == tab;
                if widgets::tab(ui, lang.pick(vi, en), open).clicked() {
                    self.open(tab);
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                if widgets::close(ui, lang).clicked() {
                    (self.hide)();
                }
                if widgets::pin(ui, self.settings.pinned, lang).clicked() {
                    self.settings.pinned = !self.settings.pinned;
                    ui.ctx().send_viewport_cmd(ViewportCommand::WindowLevel(level(self.settings.pinned)));
                }
                self.menu(ui);
            });
        });
        // Right under the tabs, from edge to edge.
        let y = ui.min_rect().bottom();
        ui.painter().hline(ui.max_rect().x_range().expand(SIDE as f32), y, (1.0, BORDER));
    }

    /// The window has no frame of Windows: its edges resize it, and dragging any other place moves it.
    fn frame(&mut self, ui: &Ui) {
        let window = ui.max_rect();
        let back = ui.interact(window, egui::Id::unique("back"), Sense::drag());
        let (at, pressed, dragged) =
            ui.input(|i| (i.pointer.hover_pos(), i.pointer.primary_pressed(), i.pointer.is_decidedly_dragging()));
        if pressed {
            self.held = false;
        }
        let edge = at.filter(|_| pressed || !back.dragged()).and_then(|at| edge(window, at));
        if let Some((direction, cursor)) = edge {
            ui.ctx().set_cursor_icon(cursor);
            if pressed {
                self.held = true;
                ui.ctx().send_viewport_cmd(ViewportCommand::BeginResize(direction));
            }
        } else if back.dragged() && dragged && !self.held {
            // Once: Windows keeps the release of the button to itself.
            self.held = true;
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
    }

    fn keys(&mut self, ui: &Ui) {
        // An open menu closes itself with this key.
        let escape = ui.input(|i| i.key_pressed(Key::Escape)) && !egui::Popup::is_any_open(ui.ctx());
        if escape && self.guide.take().is_none() {
            (self.hide)();
        }
        for (tab, _, key) in Tab::ALL {
            if ui.input(|i| i.key_pressed(key)) {
                self.open(tab);
            }
        }
    }

    fn page(&mut self, ui: &mut Ui) {
        let lang = self.settings.lang;
        if shell::hot_key_taken() {
            notice(
                ui,
                (LANDMARK, LANDMARK_TINT),
                lang.pick("Ctrl+Alt+N đang được chương trình khác dùng.", "Another program uses Ctrl+Alt+N."),
                lang.pick("Mở bảng tra bằng biểu tượng ở khay hệ thống.", "Open the Cheatsheet with its icon in the system tray."),
            );
        }
        if let Some(guide) = self.guide {
            self.player.stop();
            if guide.show(ui, lang) {
                self.guide = None;
            }
            return;
        }
        if self.player.failed() {
            let title = lang.pick("Máy không phát được tiếng.", "No sound could be played.");
            let what = lang.pick(
                "Kiểm tra loa hoặc tai nghe rồi bấm Nghe lại.",
                "Check your speakers or headphones, then press Listen again.",
            );
            notice(ui, (FAILURE, FAILURE_TINT), title, what);
        }
        let aids = match self.settings.tab {
            Tab::Notes => self.notes(ui),
            Tab::Intervals => self.intervals(ui),
            Tab::Scales => self.scales(ui),
            Tab::Keys => self.keys_of(ui),
            Tab::Chords => self.chords(ui),
            Tab::Guitar => self.guitar(ui),
        };
        self.player.keep(ui.ctx(), self.sound());
        ui.add_space(4.0);
        widgets::aids(ui, &mut self.aids, aids, lang);
    }
}

/// Which edge or corner of `window` is at `at`, and the cursor for it.
fn edge(window: Rect, at: Pos2) -> Option<(ResizeDirection, CursorIcon)> {
    use ResizeDirection::*;
    let (left, right) = (at.x < window.left() + EDGE, at.x > window.right() - EDGE);
    let (top, bottom) = (at.y < window.top() + EDGE, at.y > window.bottom() - EDGE);
    Some(match (left, right, top, bottom) {
        (true, _, true, _) => (NorthWest, CursorIcon::ResizeNwSe),
        (_, true, _, true) => (SouthEast, CursorIcon::ResizeNwSe),
        (_, true, true, _) => (NorthEast, CursorIcon::ResizeNeSw),
        (true, _, _, true) => (SouthWest, CursorIcon::ResizeNeSw),
        (true, ..) => (West, CursorIcon::ResizeHorizontal),
        (_, true, ..) => (East, CursorIcon::ResizeHorizontal),
        (_, _, true, _) => (North, CursorIcon::ResizeVertical),
        (.., true) => (South, CursorIcon::ResizeVertical),
        _ => return None,
    })
}

/// Between the edge of the window and what is in it.
const SIDE: i8 = 16;

impl eframe::App for Cheatsheet {
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if let Some(guide) = shell::asked_for() {
            self.guide = Some(guide);
        }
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
        if shell::visible() { self.save_later(ctx) } else { self.hidden() }
    }

    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.keys(ui);
        let page = Frame::new().fill(Color32::WHITE);
        egui::CentralPanel::default().frame(page).show(ui, |ui| {
            self.frame(ui);
            ui.spacing_mut().item_spacing.y = 0.0;
            let sides = |top, bottom| Frame::new().inner_margin(Margin { left: SIDE, right: SIDE, top, bottom });
            sides(8, 0).show(ui, |ui| self.header(ui));
            egui::ScrollArea::vertical().auto_shrink(false).id_salt((self.settings.tab as u8, self.guide.map(|g| g as u8))).show(ui, |ui| {
                sides(10, 12).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 8.0;
                    self.page(ui);
                });
            });
        });
    }
}

fn notice(ui: &mut Ui, (color, tint): (Color32, Color32), title: &str, text: &str) {
    Frame::new().fill(tint).corner_radius(10).inner_margin(Margin::symmetric(16, 9)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.label(RichText::new(title).font(look::strong(14.0)).color(color));
        ui.label(RichText::new(text).font(look::font(12.5)).color(INK));
    });
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use eframe::egui::Event;
    use tapnotes_core::audio::AudioError;
    use tapnotes_core::lookup::Notes;

    use super::*;
    use crate::paint::spot_id;
    use crate::sound::Playing;

    thread_local! {
        static HIDDEN: Cell<u32> = const { Cell::new(0) };
        /// Whether there is no sound device.
        static BROKEN: Cell<bool> = const { Cell::new(false) };
        /// Sounds ever started, and those there are now.
        static STARTED: Cell<u32> = const { Cell::new(0) };
        static PLAYING: Cell<u32> = const { Cell::new(0) };
        static OVER: Cell<bool> = const { Cell::new(false) };
    }

    struct Fake;

    impl Playing for Fake {
        fn over(&self) -> bool {
            OVER.get()
        }

        fn failed(&self) -> bool {
            BROKEN.get()
        }
    }

    impl Drop for Fake {
        fn drop(&mut self) {
            PLAYING.set(PLAYING.get() - 1);
        }
    }

    /// The window without a window.
    struct Screen {
        app: Cheatsheet,
        ctx: egui::Context,
        frame: eframe::Frame,
        /// Every text of the last frame, and where it is.
        texts: Vec<(String, egui::Rect)>,
        /// What the last frame asked of the window.
        asked: Vec<ViewportCommand>,
    }

    impl Screen {
        fn new() -> Screen {
            // Where the log goes: not into the repository.
            static ELSEWHERE: std::sync::Once = std::sync::Once::new();
            ELSEWHERE.call_once(|| {
                let dir = std::env::temp_dir().join("tapnotes-cheatsheet-unit-tests");
                std::fs::create_dir_all(&dir).and_then(|_| std::env::set_current_dir(&dir)).unwrap();
            });
            HIDDEN.set(0);
            let ctx = egui::Context::default();
            look::configure(&ctx);
            let mut app = Cheatsheet::new(Settings::default(), PathBuf::new(), || HIDDEN.set(HIDDEN.get() + 1));
            app.player = Player::new(|_, _| {
                if BROKEN.get() {
                    return Err(AudioError::NoDevice);
                }
                STARTED.set(STARTED.get() + 1);
                PLAYING.set(PLAYING.get() + 1);
                Ok(Box::new(Fake))
            });
            let mut screen = Screen { app, ctx, frame: eframe::Frame::_new_kittest(), texts: vec![], asked: vec![] };
            screen.step(vec![]);
            screen
        }

        fn step(&mut self, events: Vec<egui::Event>) {
            let window = egui::Rect::from_min_size(egui::Pos2::ZERO, Settings::default().size.into());
            let input = egui::RawInput { screen_rect: Some(window), events, ..Default::default() };
            let mut output = self.ctx.run_ui(input, |ui| eframe::App::ui(&mut self.app, ui, &mut self.frame));
            self.texts.clear();
            for shape in &output.shapes {
                collect(&shape.shape, &mut self.texts);
            }
            self.asked = output.viewport_output.remove(&egui::ViewportId::ROOT).map_or(vec![], |v| v.commands);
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

        /// Presses the mouse and gives what that asks of the window.
        fn hold(&mut self, at: Pos2) -> Vec<ViewportCommand> {
            self.point(at);
            self.step(vec![button(at, true)]);
            std::mem::take(&mut self.asked)
        }

        fn drag(&mut self, to: Pos2) {
            self.step(vec![Event::PointerMoved(to)]);
        }

        fn release(&mut self, at: Pos2) {
            self.step(vec![button(at, false)]);
            self.step(vec![]);
        }

        fn click(&mut self, at: Pos2) {
            self.hold(at);
            self.release(at);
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

    fn button(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE }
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
    fn the_window_is_moved_by_what_is_no_button_and_resized_by_its_edges() {
        let mut screen = Screen::new();
        let (w, h) = Settings::default().size;
        let label = screen.texts.iter().find(|t| t.0 == Notes::hint(Lang::Vi)).unwrap().1.center();
        let button = screen.texts.iter().find(|t| t.0 == "Quãng").unwrap().1.center();
        let note = screen.spot("treble", 33);
        use ResizeDirection::*;
        for (at, asked) in [
            (Pos2::new(2.0, h / 2.0), vec![ViewportCommand::BeginResize(West)]),
            (Pos2::new(w - 2.0, h / 2.0), vec![ViewportCommand::BeginResize(East)]),
            (Pos2::new(w / 2.0, h - 2.0), vec![ViewportCommand::BeginResize(South)]),
            (Pos2::new(w - 2.0, h - 2.0), vec![ViewportCommand::BeginResize(SouthEast)]),
            (Pos2::new(2.0, 2.0), vec![ViewportCommand::BeginResize(NorthWest)]),
        ] {
            assert_eq!(screen.hold(at), asked, "{at:?}");
            screen.drag(at + egui::vec2(20.0, 0.0));
            assert_eq!(screen.asked, [], "{at:?}");
            screen.release(at);
        }
        for at in [Pos2::new(w / 2.0, 7.0), Pos2::new(8.0, h / 2.0), label, button, note] {
            assert_eq!(screen.hold(at), [], "{at:?}");
            screen.drag(at + egui::vec2(20.0, 0.0));
            assert_eq!(screen.asked, [ViewportCommand::StartDrag], "{at:?}");
            screen.drag(at + egui::vec2(40.0, 0.0));
            assert_eq!(screen.asked, [], "{at:?}");
            screen.release(at + egui::vec2(40.0, 0.0));
        }
        // Dragging is no click.
        assert_eq!((screen.app.settings.tab, screen.app.settings.notes.note), (Tab::Notes, None));
        // The cross: right of the pin, in the row of the tabs.
        screen.click(Pos2::new(w - 33.0, 30.0));
        assert_eq!(HIDDEN.get(), 1);
    }

    #[test]
    fn the_menu_opens_help_and_about_and_changes_the_language() {
        let mut screen = Screen::new();
        let menu = Pos2::new(Settings::default().size.0 - 107.0, 30.0);
        screen.click(menu);
        screen.tap("Trợ giúp");
        assert!(screen.sees("Phím tắt") && !screen.sees(Notes::hint(Lang::Vi)));
        // Esc only closes the page.
        screen.press(Key::Escape);
        assert!(!screen.sees("Phím tắt") && HIDDEN.get() == 0);
        // Nor does it hide the window while the menu is open.
        screen.click(menu);
        screen.press(Key::Escape);
        screen.step(vec![]);
        assert!(!screen.sees("Giới thiệu") && HIDDEN.get() == 0);
        screen.click(menu);
        screen.tap("Giới thiệu");
        assert!(screen.sees(&format!("Phiên bản {}", env!("CARGO_PKG_VERSION"))));
        screen.tap("Đóng");
        assert!(screen.sees(Notes::hint(Lang::Vi)));
        screen.click(menu);
        screen.tap("English");
        assert!(screen.asked.is_empty() && screen.sees("Notes") && screen.sees(Notes::hint(Lang::En)));
        // Not a word of Vietnamese is left anywhere.
        for (tab, _, key) in Tab::ALL {
            screen.press(key);
            for guide in [None, Some(Guide::Help), Some(Guide::About)] {
                screen.app.guide = guide;
                screen.step(vec![]);
                screen.step(vec![]);
                for (text, _) in &screen.texts {
                    assert!(text.chars().all(|c| c.is_ascii() || "♯♭♮½°·✕–".contains(c)), "{tab:?} {guide:?}: {text}");
                }
            }
        }
        screen.press(Key::Num5);
        assert!(screen.sees("C major (C)") && screen.sees("Root position, C lowest") && screen.sees("Listen"));
        screen.click(menu);
        screen.tap("Tiếng Việt");
        assert!(screen.sees("Đô trưởng (C)"));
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

    #[test]
    fn a_note_and_a_chord_are_looked_up_on_the_neck() {
        let mut screen = Screen::new();
        screen.press(Key::Num6);
        assert!(screen.sees("Đô (C4)") && screen.sees("Dây 5, ngăn 3") && screen.sees("Dây 6, ngăn 8"));
        screen.tap("C5");
        assert!(screen.sees("Dây 2, ngăn 1") && !screen.sees("Dây 5, ngăn 3"));
        screen.tap("Trưởng");
        assert!(screen.sees("Đô trưởng (C)") && screen.sees("Có dây buông") && screen.sees("Chặn ngăn 3"));
        assert!(!screen.sees("C5"));
        // The tabs and the buttons beside them have room for each other.
        for lang in [Lang::Vi, Lang::En] {
            screen.app.settings.lang = lang;
            screen.step(vec![]);
            let guitar = screen.texts.iter().find(|t| t.0 == "Guitar").unwrap().1;
            assert!(guitar.right() + 8.0 <= Settings::default().size.0 - 125.0, "{lang:?} {guitar:?}");
        }
    }

    #[test]
    fn a_sound_starts_when_asked_for_and_goes_with_its_choice() {
        let mut screen = Screen::new();
        for tab in [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6] {
            screen.press(tab);
        }
        assert_eq!(STARTED.get(), 0);
        type Leave = fn(&mut Screen);
        let leaves: [Leave; 5] = [
            |s| s.tap("Rê"),
            |s| s.tap("Khoá Fa"),
            |s| s.press(Key::Num4),
            |s| s.press(Key::Num2),
            |s| s.app.hidden(),
        ];
        for (i, leave) in leaves.into_iter().enumerate() {
            screen.press(Key::Num5);
            screen.tap("Nghe");
            assert_eq!(PLAYING.get(), 1, "{i}");
            // Neither time nor the mouse stops it.
            screen.point(Pos2::new(1.0, 1.0));
            assert_eq!(PLAYING.get(), 1, "{i}");
            leave(&mut screen);
            assert_eq!(PLAYING.get(), 0, "{i}");
        }
        for tab in [Key::Num2, Key::Num3, Key::Num6] {
            screen.press(tab);
            let before = STARTED.get();
            screen.tap("Nghe");
            screen.tap("Nghe");
            assert_eq!((STARTED.get() - before, PLAYING.get()), (2, 1));
        }
        OVER.set(true);
        screen.step(vec![]);
        assert_eq!(PLAYING.get(), 0);
        assert!(!screen.app.player.failed());
    }

    #[test]
    fn without_a_sound_device_the_window_says_so_and_keeps_working() {
        const FAILED: &str = "Máy không phát được tiếng.";
        let mut screen = Screen::new();
        screen.press(Key::Num2);
        BROKEN.set(true);
        screen.tap("Nghe");
        assert!(screen.sees(FAILED));
        screen.tap("Rê");
        assert!(screen.sees("Rê lên Fa♯") && !screen.sees(FAILED));
        // One that is unplugged while it sounds.
        BROKEN.set(false);
        screen.tap("Nghe");
        assert!(!screen.sees(FAILED));
        BROKEN.set(true);
        screen.step(vec![]);
        screen.step(vec![]);
        assert!(screen.sees(FAILED) && PLAYING.get() == 0);
        BROKEN.set(false);
        screen.tap("Nghe");
        assert!(!screen.sees(FAILED) && PLAYING.get() == 1);
    }
}
