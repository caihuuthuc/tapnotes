//! The editor window: lesson list on the left, the open lesson on the right.

use applog::applog;
use eframe::egui;
use tapnotes_core::audio::Engine;
use tapnotes_core::builtins;
use tapnotes_core::clock::TICKS_PER_QUARTER;
use tapnotes_core::file::{to_json, unique_name};
use tapnotes_core::lesson::{Hand, Lesson, Pitch};
use tapnotes_core::schedule::{Event, EventKind, Score};
use tapnotes_core::store::{LessonId, Store};
use tapnotes_core::timeline::fill_rests;

use crate::edit::{self, Editor, Resize, Tool};
use crate::{draw, staff};

/// Pixels from a notehead's centre that still select it.
const HIT_RADIUS: f32 = 8.0;

/// Font family that holds the music symbols (Segoe UI Symbol).
pub const MUSIC_FONT: &str = "music";

/// Which lesson to show.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Source {
    Builtin(usize),
    Saved(LessonId),
    New,
}

pub struct OpenLesson {
    pub source: Source,
    pub lesson: Lesson,
    pub dirty: bool,
}

impl OpenLesson {
    pub fn read_only(&self) -> bool {
        matches!(self.source, Source::Builtin(_))
    }

    pub fn id(&self) -> Option<LessonId> {
        match self.source {
            Source::Saved(id) => Some(id),
            _ => None,
        }
    }
}

/// An action that waits for the user to answer a question.
enum Pending {
    Switch(Source),
    /// The window is closing with unsaved changes.
    Close,
    Delete(LessonId, String),
    /// A new meter or bar count that drops notes.
    Resize(Lesson),
}

pub struct TapNotesApp {
    store: Result<Store, String>,
    builtins: Vec<Lesson>,
    saved: Vec<(LessonId, String)>,
    open: OpenLesson,
    pending: Option<Pending>,
    /// Last error shown in the red strip.
    error: Option<String>,
    editor: Editor,
    /// The hand the mouse was last over: tools apply to it.
    active_hand: Hand,
    /// The element being dragged up or down.
    dragging: Option<(Hand, usize)>,
    status: String,
    /// Sound of the note just placed; dropping it stops the sound.
    note_sound: Option<Engine>,
    /// "Nghe thử": the engine and the lesson it plays, with rests filled in.
    preview: Option<(Engine, Lesson)>,
    /// Why the last save failed, shown next to the name.
    name_error: Option<String>,
    /// Set once the user agreed to close; the next close request goes through.
    closing: bool,
}

/// An answer to a question with three buttons.
#[derive(Clone, Copy, PartialEq)]
enum Answer {
    Yes,
    No,
    Cancel,
}

fn empty_lesson(name: String) -> Lesson {
    Lesson { name, beats: 4, bars: 4, tempo: 80, left: vec![], right: vec![] }
}

impl TapNotesApp {
    pub fn new(store: Result<Store, String>) -> Self {
        let builtins = builtins::all();
        let open = OpenLesson { source: Source::Builtin(0), lesson: builtins[0].clone(), dirty: false };
        let mut app = TapNotesApp {
            store,
            builtins,
            saved: vec![],
            open,
            pending: None,
            error: None,
            editor: Editor::default(),
            active_hand: Hand::Right,
            dragging: None,
            status: String::new(),
            note_sound: None,
            preview: None,
            name_error: None,
            closing: false,
        };
        app.refresh();
        app
    }

    /// Reloads the list of saved lessons.
    fn refresh(&mut self) {
        let Ok(store) = &self.store else { return };
        match store.list() {
            Ok(list) => self.saved = list,
            Err(e) => {
                applog!(error, DB, 2, "cannot list lessons", P2("error", e.to_string()));
                self.error = Some(e.to_string());
            }
        }
    }

    /// Every name in use, built-in and saved, so a new name collides with neither.
    fn taken_names(&self) -> Vec<String> {
        self.builtins.iter().map(|l| l.name.clone()).chain(self.saved.iter().map(|(_, n)| n.clone())).collect()
    }

    /// Opens `source`, asking first when the open lesson has unsaved changes.
    fn request_open(&mut self, source: Source) {
        if self.open.dirty {
            self.pending = Some(Pending::Switch(source));
        } else {
            self.open_now(source);
        }
    }

    fn open_now(&mut self, source: Source) {
        let lesson = match source {
            Source::Builtin(i) => self.builtins[i].clone(),
            Source::New => empty_lesson(unique_name("Bài mới", &self.taken_names())),
            Source::Saved(id) => {
                let Ok(store) = &self.store else { return };
                match store.load(id) {
                    Ok(l) => l,
                    Err(e) => {
                        applog!(error, DB, 3, "cannot load lesson", P2("id", id.0), P2("error", e.to_string()));
                        self.error = Some(e.to_string());
                        return;
                    }
                }
            }
        };
        self.open = OpenLesson { source, lesson, dirty: source == Source::New };
        self.editor.selected = None;
        self.preview = None;
        self.name_error = None;
    }

    /// Saves the open lesson with rests filled in. False when it could not be saved.
    fn save(&mut self) -> bool {
        if self.open.read_only() {
            return false;
        }
        let mut lesson = self.open.lesson.clone();
        lesson.name = lesson.name.trim().to_string();
        fill_rests(&mut lesson);
        if self.builtins.iter().any(|b| b.name == lesson.name) {
            self.name_error = Some("Trùng tên với một bài có sẵn".into());
            return false;
        }
        let Ok(store) = &self.store else { return false };
        match store.save(self.open.id(), &lesson) {
            Ok(id) => {
                applog!(info, DB, 8, "lesson saved", P2("name", &lesson.name), P2("id", id.0));
                self.open = OpenLesson { source: Source::Saved(id), lesson, dirty: false };
                self.name_error = None;
                self.refresh();
                true
            }
            Err(e) => {
                applog!(warn, DB, 9, "lesson not saved", P2("name", &lesson.name), P2("error", e.to_string()));
                self.name_error = Some(e.to_string());
                false
            }
        }
    }

    /// Writes the open lesson to a `.tapnotes` file the user picks, saving it first.
    fn export(&mut self) {
        if self.open.dirty && !self.save() {
            return;
        }
        let Some(path) = rfd::FileDialog::new()
            .set_file_name(format!("{}.tapnotes", self.open.lesson.name))
            .add_filter("Bài TapNotes", &["tapnotes"])
            .save_file()
        else {
            return;
        };
        match std::fs::write(&path, to_json(&self.open.lesson)) {
            Ok(()) => applog!(info, FILE, 1, "lesson exported", P2("path", path.display().to_string())),
            Err(e) => {
                applog!(error, FILE, 2, "cannot export", P2("path", path.display().to_string()), P2("error", e.to_string()));
                self.error = Some(format!("Không ghi được file: {e}"));
            }
        }
    }

    fn toggle_preview(&mut self) {
        if self.preview.take().is_some() {
            return;
        }
        let mut lesson = self.open.lesson.clone();
        fill_rests(&mut lesson);
        let score = Score::from_lesson(&lesson, true);
        match Engine::start(score, lesson.tempo as f64, 0.2) {
            Ok(engine) => self.preview = Some((engine, lesson)),
            Err(e) => {
                applog!(error, AUD, 2, "cannot start preview", P2("error", e.to_string()));
                self.error = Some(format!("Không phát được âm thanh: {e}"));
            }
        }
    }

    /// Ends a finished or failed preview; returns the elements sounding now.
    fn preview_marks(&mut self) -> Vec<(Hand, usize)> {
        let Some((engine, lesson)) = &self.preview else { return vec![] };
        if engine.failed() {
            applog!(error, AUD, 3, "audio output failed during preview");
            self.error = Some("Âm thanh bị lỗi, đã dừng nghe thử".into());
            self.preview = None;
            return vec![];
        }
        if engine.finished() {
            self.preview = None;
            return vec![];
        }
        let tick = engine.now_tick();
        let mut on = Vec::new();
        for hand in [Hand::Right, Hand::Left] {
            for (i, el) in staff::elements(lesson.hand(hand)).iter().enumerate() {
                if el.pitch.is_some() && (el.tick as f64) <= tick && tick < (el.tick + el.ticks) as f64 {
                    on.push((hand, i));
                }
            }
        }
        on
    }

    /// Plays one note for 0.4 s.
    fn play_note(&mut self, pitch: Pitch) {
        self.note_sound = None;
        let score = Score {
            events: vec![Event { tick: 0, kind: EventKind::Note { freq: pitch.freq(), ticks: TICKS_PER_QUARTER } }],
            length_ticks: TICKS_PER_QUARTER,
            looped: false,
        };
        match Engine::start(score, 150.0, 0.05) {
            Ok(engine) => self.note_sound = Some(engine),
            Err(e) => {
                applog!(error, AUD, 1, "cannot play note", P2("error", e.to_string()));
                self.error = Some(format!("Không phát được âm thanh: {e}"));
            }
        }
    }

    fn edited(&mut self) {
        self.open.dirty = true;
    }

    fn apply_resize(&mut self, beats: u8, bars: u8) {
        match edit::resize(&self.open.lesson, beats, bars) {
            Resize::Same(l) => {
                self.open.lesson = l;
                self.edited();
            }
            Resize::NeedsConfirm(l) => self.pending = Some(Pending::Resize(l)),
        }
        self.editor.selected = None;
    }

    /// Name, meter, bars and tempo.
    fn header(&mut self, ui: &mut egui::Ui) {
        let ro = self.open.read_only();
        ui.horizontal(|ui| {
            let name = egui::TextEdit::singleline(&mut self.open.lesson.name).desired_width(260.0);
            if ui.add_enabled(!ro, name).changed() {
                self.edited();
            }
            ui.add_enabled_ui(!ro, |ui| {
                let (beats, bars) = (self.open.lesson.beats, self.open.lesson.bars);
                let mut new_beats = beats;
                egui::ComboBox::from_id_salt("meter").selected_text(format!("{beats}/4")).width(60.0).show_ui(ui, |ui| {
                    for b in [2, 3, 4] {
                        ui.selectable_value(&mut new_beats, b, format!("{b}/4"));
                    }
                });
                let mut new_bars = bars;
                egui::ComboBox::from_id_salt("bars").selected_text(format!("{bars} ô")).width(60.0).show_ui(ui, |ui| {
                    for n in 1..=tapnotes_core::lesson::MAX_BARS {
                        ui.selectable_value(&mut new_bars, n, format!("{n} ô"));
                    }
                });
                if (new_beats, new_bars) != (beats, bars) {
                    self.apply_resize(new_beats, new_bars);
                }
                let tempo = egui::DragValue::new(&mut self.open.lesson.tempo).range(40..=200).suffix(" BPM");
                if ui.add(tempo).changed() {
                    self.edited();
                }
            });
            let play = if self.preview.is_some() { "■ Dừng" } else { "▶ Nghe thử" };
            if ui.button(play).clicked() {
                self.toggle_preview();
            }
            if ui.add_enabled(!ro && self.store.is_ok(), egui::Button::new("Lưu")).on_hover_text("Ctrl+S").clicked() {
                self.save();
            }
            if ui.button("Xuất bài").clicked() {
                self.export();
            }
            if let Some(e) = &self.name_error {
                ui.colored_label(egui::Color32::RED, e);
            }
        });
    }

    /// Note values, rest, accidentals, triplet, delete.
    fn toolbar(&mut self, ui: &mut egui::Ui) {
        let ro = self.open.read_only();
        let hand = self.selected_hand().unwrap_or(self.active_hand);
        ui.add_enabled_ui(!ro, |ui| {
            ui.horizontal(|ui| {
                for (tool, label) in [
                    (Tool::Whole, "Tròn"),
                    (Tool::Half, "Trắng"),
                    (Tool::Quarter, "Đen"),
                    (Tool::Eighth, "Móc đơn"),
                    (Tool::Sixteenth, "Móc kép"),
                ] {
                    let fits = Editor { tool, ..self.editor }.can_add(&self.open.lesson, hand);
                    let b = egui::Button::selectable(self.editor.tool == tool, label);
                    if ui.add_enabled(fits, b).clicked() {
                        self.editor.tool = tool;
                    }
                }
                let dot = egui::Button::selectable(self.editor.dotted, " · ").min_size(egui::vec2(28.0, 0.0));
                if ui.add(dot).on_hover_text("Chấm dôi").clicked() {
                    self.editor.dotted = !self.editor.dotted;
                }
                ui.separator();
                let rest = egui::Button::selectable(self.editor.rest_mode, "Dấu lặng");
                if ui.add(rest).clicked() {
                    match self.editor.selected {
                        Some(at) => {
                            edit::toggle_rest(&mut self.open.lesson, at);
                            self.edited();
                        }
                        None => self.editor.rest_mode = !self.editor.rest_mode,
                    }
                }
                ui.separator();
                let note = self.editor.selected.filter(|&at| edit::pitch_at(&self.open.lesson, at).is_some());
                for (alter, label, tip) in [(1, "♯", "Thăng"), (-1, "♭", "Giáng"), (0, "♮", "Bình")] {
                    let b = egui::Button::new(egui::RichText::new(label).size(18.0));
                    if ui.add_enabled(note.is_some(), b).on_hover_text(tip).clicked()
                        && let Some(at) = note
                    {
                        edit::set_alter(&mut self.open.lesson, at, alter);
                        self.edited();
                        if let Some(p) = edit::pitch_at(&self.open.lesson, at) {
                            self.play_note(p);
                        }
                    }
                }
                ui.separator();
                let fits = Editor { tool: Tool::Triplet, ..self.editor }.can_add(&self.open.lesson, hand);
                let b = egui::Button::selectable(self.editor.tool == Tool::Triplet, "Chùm ba");
                if ui.add_enabled(fits, b).clicked() {
                    self.editor.tool = Tool::Triplet;
                }
                ui.separator();
                let has = !self.open.lesson.hand(hand).is_empty();
                if ui.add_enabled(has, egui::Button::new("Xóa nốt cuối")).clicked() {
                    edit::delete_last(&mut self.open.lesson, hand);
                    self.editor.selected = None;
                    self.edited();
                }
            });
        });
    }

    fn selected_hand(&self) -> Option<Hand> {
        self.editor.selected.map(|(h, _)| h)
    }

    /// "Tay phải · Ô 1 · Phách 3 · Sol4" for a tick of a hand.
    fn describe(&self, hand: Hand, tick: u32, pitch: Option<Pitch>) -> String {
        let bar = self.open.lesson.bar_ticks();
        let hand = if hand == Hand::Right { "Tay phải" } else { "Tay trái" };
        let name = pitch.map_or("Dấu lặng".to_string(), |p| p.name_vi());
        format!("{hand} · Ô {} · Phách {} · {name}", tick / bar + 1, tick % bar / TICKS_PER_QUARTER + 1)
    }

    /// Saves a copy of the open lesson under a free name and opens it.
    fn copy_open(&mut self) {
        let mut copy = self.open.lesson.clone();
        copy.name = unique_name(&copy.name, &self.taken_names());
        let Ok(store) = &self.store else { return };
        match store.save(None, &copy) {
            Ok(id) => {
                applog!(info, DB, 4, "lesson copied", P2("name", &copy.name), P2("id", id.0));
                self.refresh();
                self.open = OpenLesson { source: Source::Saved(id), lesson: copy, dirty: false };
            }
            Err(e) => {
                applog!(error, DB, 5, "cannot copy lesson", P2("name", &copy.name), P2("error", e.to_string()));
                self.error = Some(e.to_string());
            }
        }
    }

    fn delete_now(&mut self, id: LessonId) {
        let Ok(store) = &self.store else { return };
        match store.delete(id) {
            Ok(()) => {
                applog!(info, DB, 6, "lesson deleted", P2("id", id.0));
                self.refresh();
                self.open_now(Source::Builtin(0));
            }
            Err(e) => {
                applog!(error, DB, 7, "cannot delete lesson", P2("id", id.0), P2("error", e.to_string()));
                self.error = Some(e.to_string());
            }
        }
    }

    fn lesson_list(&mut self, ui: &mut egui::Ui) {
        let mut clicked = None;
        egui::ScrollArea::vertical().auto_shrink(false).max_height(ui.available_height() - 70.0).show(ui, |ui| {
            ui.strong("Bài có sẵn");
            for (i, l) in self.builtins.iter().enumerate() {
                let s = Source::Builtin(i);
                if ui.selectable_label(self.open.source == s, format!("{}. {}", i + 1, l.name)).clicked() {
                    clicked = Some(s);
                }
            }
            ui.add_space(8.0);
            ui.strong("Bài của tôi");
            if self.open.source == Source::New {
                let _ = ui.selectable_label(true, format!("{} (chưa lưu)", self.open.lesson.name));
            }
            for (id, name) in &self.saved {
                let s = Source::Saved(*id);
                if ui.selectable_label(self.open.source == s, name).clicked() {
                    clicked = Some(s);
                }
            }
        });
        if let Some(s) = clicked.filter(|s| *s != self.open.source) {
            self.request_open(s);
        }

        ui.separator();
        let has_store = self.store.is_ok();
        if ui.add_enabled(has_store, egui::Button::new("+ Bài mới")).clicked() {
            self.request_open(Source::New);
        }
        ui.horizontal(|ui| {
            let copy_label = if self.open.read_only() { "Sao chép để sửa" } else { "Sao chép" };
            if ui.add_enabled(has_store && !self.open.dirty, egui::Button::new(copy_label)).clicked() {
                self.copy_open();
            }
            if let Some(id) = self.open.id()
                && ui.button("Xóa").clicked()
            {
                self.pending = Some(Pending::Delete(id, self.open.lesson.name.clone()));
            }
        });
    }

    fn staff(&mut self, ui: &mut egui::Ui) {
        let lesson = &self.open.lesson;
        let width = ui.available_width();
        let probe = draw::layout_for(egui::Rect::from_min_size(ui.cursor().min, egui::vec2(width, 0.0)), lesson.bars);
        let height = draw::rows(&probe, lesson.bars) as f32 * staff::SYSTEM_HEIGHT + 20.0;
        let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click_and_drag());
        let lay = draw::layout_for(rect, lesson.bars);
        let editable = !self.open.read_only();
        let heads = draw::heads(lesson, &lay);
        // A click can arrive in the same frame the pointer jumps in, before any hover.
        let pointer = response.hover_pos().or(response.interact_pointer_pos());
        let head_at = |pos: egui::Pos2| {
            heads.iter().find(|(_, _, c)| c.distance(pos) <= HIT_RADIUS).map(|&(h, i, _)| (h, i))
        };
        let mut marks = draw::Marks::default();

        if let Some(pos) = pointer
            && let Some((row, hand, offset)) = lay.pick(pos.y)
            && row < draw::rows(&lay, lesson.bars)
        {
            self.active_hand = hand;
            let diatonic = staff::clamp_to_range(hand, staff::diatonic_at(hand, offset));
            let next: u32 = lesson.hand(hand).iter().map(|i| i.ticks()).sum();
            if let Some(at) = head_at(pos) {
                let el = staff::elements(lesson.hand(at.0))[at.1];
                self.status = self.describe(at.0, el.tick, el.pitch);
            } else if editable && self.editor.can_add(lesson, hand) {
                let pitch = (!self.editor.rest_mode).then(|| Pitch::from_diatonic(diatonic, 0));
                self.status = self.describe(hand, next, pitch);
                marks.ghost = Some(draw::Ghost {
                    hand,
                    tick: next,
                    offset: staff::step_offset(hand, diatonic),
                    rest: self.editor.rest_mode,
                });
            }
        }

        // Dragging a note up or down changes its step.
        if editable && response.drag_started() {
            self.dragging = response.interact_pointer_pos().and_then(head_at);
            self.editor.selected = self.dragging.or(self.editor.selected);
        }
        if let (Some(at), Some(pos)) = (self.dragging, response.interact_pointer_pos())
            && response.dragged()
        {
            let base = lay.staff_bottom(0, at.0);
            let el = staff::elements(self.open.lesson.hand(at.0))[at.1];
            let (row, _) = lay.x_of(el.tick, self.open.lesson.bar_ticks());
            let offset = ((base + row as f32 * staff::SYSTEM_HEIGHT - pos.y) / (staff::LINE_GAP / 2.0)).round() as i32;
            let before = edit::pitch_at(&self.open.lesson, at);
            edit::set_pitch(&mut self.open.lesson, at, staff::diatonic_at(at.0, offset));
            let after = edit::pitch_at(&self.open.lesson, at);
            if before != after {
                self.edited();
                self.status = self.describe(at.0, el.tick, after);
            }
        }
        if response.drag_stopped()
            && let Some(at) = self.dragging.take()
            && let Some(p) = edit::pitch_at(&self.open.lesson, at)
        {
            self.play_note(p);
        }

        if response.clicked()
            && let Some(pos) = response.interact_pointer_pos()
        {
            if let Some(at) = head_at(pos) {
                // Always select: a short drag also ends in a click.
                self.editor.selected = Some(at);
            } else if let Some(ghost) = marks.ghost {
                let diatonic = staff::diatonic_at(ghost.hand, ghost.offset);
                let played = self.editor.add(&mut self.open.lesson, ghost.hand, diatonic);
                self.edited();
                if let Some(p) = played {
                    self.play_note(p);
                }
            } else {
                self.editor.selected = None;
            }
        }

        if editable {
            let can_grow = self.open.lesson.bars < tapnotes_core::lesson::MAX_BARS;
            response.context_menu(|ui| {
                if ui.add_enabled(can_grow, egui::Button::new("Thêm ô nhịp")).clicked() {
                    edit::add_bar(&mut self.open.lesson);
                    self.open.dirty = true;
                    ui.close();
                }
            });
        }

        marks.highlight.extend(self.editor.selected);
        marks.highlight.extend(self.preview_marks());
        if self.preview.is_some() {
            ui.ctx().request_repaint();
        }
        draw::draw(ui.painter(), &self.open.lesson, &lay, &marks);
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(pending) = &self.pending else { return };
        let (text, yes, no) = match pending {
            Pending::Switch(_) | Pending::Close => ("Bài đang mở có thay đổi chưa lưu.".to_string(), "Lưu", Some("Không lưu")),
            Pending::Delete(_, name) => (format!("Xóa bài «{name}»? Không thể hoàn tác."), "Xóa", None),
            Pending::Resize(_) => ("Một số nốt sẽ bị xóa. Tiếp tục?".to_string(), "Tiếp tục", None),
        };
        let mut answer = None;
        egui::Modal::new(egui::Id::unique("confirm")).show(ctx, |ui| {
            ui.label(text);
            ui.horizontal(|ui| {
                if ui.button(yes).clicked() {
                    answer = Some(Answer::Yes);
                }
                if let Some(no) = no
                    && ui.button(no).clicked()
                {
                    answer = Some(Answer::No);
                }
                if ui.button("Hủy").clicked() {
                    answer = Some(Answer::Cancel);
                }
            });
        });
        let Some(answer) = answer else { return };
        let Some(pending) = self.pending.take() else { return };
        if answer == Answer::Cancel {
            return;
        }
        // "Lưu" first saves; a failed save keeps the question's action from running.
        let unsaved = matches!(pending, Pending::Switch(_) | Pending::Close);
        if unsaved && answer == Answer::Yes && !self.save() {
            return;
        }
        match pending {
            Pending::Switch(s) => self.open_now(s),
            Pending::Close => {
                self.closing = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Pending::Delete(id, _) => self.delete_now(id),
            Pending::Resize(l) => {
                self.open.lesson = l;
                self.edited();
            }
        }
    }
}

impl eframe::App for TapNotesApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if ctx.input(|i| i.viewport().close_requested()) && self.open.dirty && !self.closing {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.pending = Some(Pending::Close);
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::S)) {
            self.save();
        }
        if let Err(e) = &self.store {
            let msg = format!("Không mở được dữ liệu: {e}. Vẫn xem được bài có sẵn.");
            egui::Panel::top("db-error").show(ui, |ui| ui.colored_label(egui::Color32::RED, msg));
        }
        if let Some(e) = self.error.clone() {
            egui::Panel::top("error").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.colored_label(egui::Color32::RED, e);
                    if ui.small_button("✕").clicked() {
                        self.error = None;
                    }
                });
            });
        }
        egui::Panel::left("lessons").default_size(260.0).show(ui, |ui| self.lesson_list(ui));
        egui::Panel::bottom("status").show(ui, |ui| ui.label(&self.status));
        egui::CentralPanel::default_margins().show(ui, |ui| {
            self.header(ui);
            ui.add_space(4.0);
            self.toolbar(ui);
            if self.open.read_only() {
                ui.label("Bài có sẵn: chỉ xem. Bấm «Sao chép để sửa» để soạn.");
            }
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| self.staff(ui));
        });
        self.dialogs(&ctx);
    }
}
