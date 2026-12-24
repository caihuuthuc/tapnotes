//! The editor window: lesson list on the left, the open lesson on the right.

use applog::applog;
use eframe::egui::{self, Button, Color32, Frame, RichText, Stroke, Ui, vec2};
use tapnotes_core::audio::{AudioError, Playback};
use tapnotes_core::builtins;
use tapnotes_core::clock::{TICKS_PER_QUARTER, Transport};
use tapnotes_core::file::{to_json, unique_name};
use tapnotes_core::lesson::{Duration, Hand, Lesson, Meter, Pitch};
use tapnotes_core::practice::tempo_label;
use tapnotes_core::render::Mix;
use tapnotes_core::schedule::{Event, EventKind, Score};
use tapnotes_core::store::{LessonId, Store};
use tapnotes_core::timeline::fill_rests;

use crate::draw::{ACCENT, INK, TINT};
use crate::edit::{self, Editor, Resize, Tool};
use crate::{draw, staff};

const CANVAS: Color32 = Color32::from_rgb(243, 245, 248);
const MUTED: Color32 = Color32::from_rgb(91, 101, 123);
const BORDER: Color32 = Color32::from_rgb(222, 226, 235);

pub fn configure(ctx: &egui::Context) {
    ctx.options_mut(|o| o.zoom_with_keyboard = false);
    ctx.global_style_mut(|style| {
        style.spacing.button_padding = vec2(10.0, 5.0);
        style.spacing.item_spacing = vec2(7.0, 6.0);
        style.spacing.interact_size.y = 29.0;
        for text in [egui::TextStyle::Button, egui::TextStyle::Body] {
            style.text_styles.insert(text, egui::FontId::proportional(14.0));
        }
        let v = &mut style.visuals;
        v.panel_fill = Color32::WHITE;
        v.window_fill = Color32::WHITE;
        v.selection.bg_fill = TINT;
        v.selection.stroke = Stroke::new(1.5, ACCENT);
        v.widgets.noninteractive.fg_stroke.color = MUTED;
        v.widgets.noninteractive.bg_stroke.color = BORDER;
        v.widgets.inactive.weak_bg_fill = CANVAS;
        v.widgets.inactive.fg_stroke.color = INK;
        v.widgets.hovered.weak_bg_fill = TINT;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
        v.widgets.active.weak_bg_fill = TINT;
        v.widgets.active.fg_stroke.color = ACCENT;
    });
}

fn primary(label: &str) -> Button<'_> {
    Button::new(RichText::new(label).strong().color(Color32::WHITE))
        .fill(ACCENT)
        .corner_radius(7)
        .min_size(vec2(98.0, 34.0))
}

/// Pixels from a notehead's centre that still select it.
const HIT_RADIUS: f32 = 8.0;

/// Font family that holds the music symbols (Segoe UI Symbol).
pub const MUSIC_FONT: &str = "music";

/// Silence before a preview, while the device opens.
const PREVIEW_LEAD_SECS: f64 = 0.2;

fn play(score: Score, transport: Transport) -> Result<Playback, AudioError> {
    Playback::start(|sample_rate| Mix::score(&score, &transport, sample_rate))
}

/// The time of a preview: what is heard and what lights up.
fn preview_transport(lesson: &Lesson) -> Transport {
    lesson.meter().transport(lesson.tempo as f64, PREVIEW_LEAD_SECS)
}

/// "Phách 2", and in 6/8 "Phách 2 · Đếm 5", for a tick in a bar.
fn beat_name(meter: Meter, tick: u32) -> String {
    let beat = format!("Phách {}", tick / meter.beat_ticks() + 1);
    if !meter.is_six_eight() {
        return beat;
    }
    let half = if tick.is_multiple_of(meter.count_ticks()) { "" } else { "&" };
    format!("{beat} · Đếm {}{half}", tick / meter.count_ticks() + 1)
}

/// The note BPM counts and an equals sign, before the tempo.
fn beat_equals(ui: &mut Ui, meter: Meter) {
    let (rect, note) = ui.allocate_exact_size(vec2(20.0, 29.0), egui::Sense::hover());
    draw::beat_note(ui.painter(), rect.center(), meter.beat());
    note.on_hover_text(tempo_label(meter));
    ui.label("=");
}

/// The file name offered on export: a lesson name may hold what Windows forbids in one.
fn export_file_name(name: &str) -> String {
    let forbidden = |c: char| c.is_control() || r#"\/:*?"<>|"#.contains(c);
    format!("{}.tapnotes", name.replace(forbidden, "-"))
}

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
    /// Throw away the unsaved changes of the open lesson.
    Discard,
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
    note_sound: Option<Playback>,
    /// "Nghe thử": the playback and the lesson it plays, with rests filled in.
    /// Also how many elements each hand (left, right) has before what is played.
    preview: Option<(Playback, Lesson, [usize; 2])>,
    /// The bar being played alone, if the preview is one bar.
    preview_bar: Option<u8>,
    /// The bar the context menu acts on.
    menu_bar: Option<u8>,
    /// Why the last save failed, shown next to the name.
    name_error: Option<String>,
    /// Set once the user agreed to close; the next close request goes through.
    closing: bool,
    zoom: f32,
    collapsed: bool,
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
            menu_bar: None,
            preview_bar: None,
            name_error: None,
            closing: false,
            zoom: 1.0,
            collapsed: false,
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
        self.status.clear();
        self.active_hand = Hand::Right;
        self.editor.activate(&self.open.lesson, 0);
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
            .set_title("Xuất bài TapNotes")
            .set_file_name(export_file_name(&self.open.lesson.name))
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
        self.start_preview(self.open.lesson.clone(), [0, 0]);
        self.preview_bar = None;
    }

    /// Plays one bar, or stops it when it is the one playing.
    fn toggle_bar(&mut self, bar: u8) {
        let playing = self.preview.take().is_some() && self.preview_bar == Some(bar);
        if !playing {
            let (one, first) = edit::bar_lesson(&self.open.lesson, bar);
            self.start_preview(one, first);
            self.preview_bar = Some(bar);
        }
    }

    /// Plays `lesson`, whose elements start at `first` (left, right) in the open lesson.
    fn start_preview(&mut self, mut lesson: Lesson, first: [usize; 2]) {
        fill_rests(&mut lesson);
        let score = Score::from_lesson(&lesson, true);
        match play(score, preview_transport(&lesson)) {
            Ok(playback) => self.preview = Some((playback, lesson, first)),
            Err(e) => {
                applog!(error, AUD, 2, "cannot start preview", P2("error", e.to_string()));
                self.error = Some(format!("Không phát được âm thanh: {e}"));
            }
        }
    }

    /// Ends a finished or failed preview; returns the elements sounding now.
    fn preview_marks(&mut self) -> Vec<(Hand, usize)> {
        let Some((playback, lesson, first)) = &self.preview else { return vec![] };
        if playback.failed() {
            applog!(error, AUD, 3, "audio output failed during preview");
            self.error = Some("Âm thanh bị lỗi, đã dừng nghe thử".into());
            self.preview = None;
            return vec![];
        }
        let heard = playback.heard_secs(std::time::Duration::ZERO);
        if heard >= playback.duration_secs() {
            self.preview = None;
            return vec![];
        }
        let tick = preview_transport(lesson).tick_at(heard);
        let mut on = Vec::new();
        for (hand, first) in [(Hand::Left, first[0]), (Hand::Right, first[1])] {
            for (i, el) in staff::elements(lesson.hand(hand)).iter().enumerate() {
                if el.pitch.is_some() && (el.tick as f64) <= tick && tick < (el.tick + el.ticks) as f64 {
                    on.push((hand, first + i));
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
        };
        match play(score, Transport::new(150.0, TICKS_PER_QUARTER, 0.05)) {
            Ok(playback) => self.note_sound = Some(playback),
            Err(e) => {
                applog!(error, AUD, 1, "cannot play note", P2("error", e.to_string()));
                self.error = Some(format!("Không phát được âm thanh: {e}"));
            }
        }
    }

    fn edited(&mut self) {
        edit::drop_loose_ties(&mut self.open.lesson);
        self.open.dirty = true;
    }

    /// Puts each hand back after its last note in its bar, after the notes changed under it.
    fn refresh_cursors(&mut self) {
        for hand in [Hand::Left, Hand::Right] {
            let bar = self.editor.bar(hand);
            self.editor.activate_hand(&self.open.lesson, hand, bar);
        }
    }

    fn apply_resize(&mut self, beats: u8, bars: u8) {
        match edit::resize(&self.open.lesson, beats, bars) {
            Resize::Same(l) => {
                self.open.lesson = l;
                self.refresh_cursors();
                self.edited();
            }
            Resize::NeedsConfirm(l) => self.pending = Some(Pending::Resize(l)),
        }
        self.editor.selected = None;
    }

    /// Name, meter, bars and tempo.
    fn header(&mut self, ui: &mut Ui, narrow: bool) {
        let ro = self.open.read_only();
        ui.horizontal(|ui| {
            if self.collapsed && !narrow && ui.button("☰").on_hover_text("Mở thư viện").clicked() {
                self.collapsed = false;
            }
            let width = (ui.available_width() - if ro { 196.0 } else { 248.0 }).max(110.0);
            if ro {
                let title = RichText::new(&self.open.lesson.name).size(22.0).strong().color(INK);
                ui.allocate_ui(vec2(width, 36.0), |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.add(egui::Label::new(title).truncate()).on_hover_text(&self.open.lesson.name);
                });
            } else {
                let name = egui::TextEdit::singleline(&mut self.open.lesson.name)
                    .font(egui::FontId::proportional(if width < 420.0 { 17.0 } else { 21.0 }))
                    .hint_text("Tên bài")
                    .desired_width(width - 12.0);
                if ui.add(name).on_hover_text(&self.open.lesson.name).changed() {
                    self.edited();
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Xuất bài").on_hover_text("Xuất tệp .tapnotes").clicked() {
                    self.export();
                }
                if !ro && ui.add_enabled(self.store.is_ok(), Button::new("Lưu")).on_hover_text("Ctrl+S").clicked() {
                    self.save();
                }
                let play = if self.preview.is_some() { "■  Dừng" } else { "▶  Nghe thử" };
                if ui.add(primary(play)).clicked() {
                    self.toggle_preview();
                }
            });
        });
        if let Some(e) = &self.name_error {
            ui.colored_label(Color32::DARK_RED, e);
        }
        ui.horizontal_wrapped(|ui| {
            let (beats, bars) = (self.open.lesson.beats, self.open.lesson.bars);
            let meter = self.open.lesson.meter();
            if ro {
                ui.label(format!("{meter}    ·    {bars} ô nhịp    ·"));
                beat_equals(ui, meter);
                ui.label(format!("{} BPM", self.open.lesson.tempo));
                ui.separator();
                ui.label("Chỉ xem");
                if ui
                    .add_enabled(
                        self.store.is_ok(),
                        Button::new(RichText::new("Sao chép để sửa").color(ACCENT)).fill(TINT),
                    )
                    .clicked()
                {
                    self.copy_open();
                }
            } else {
                let (mut new_beats, mut count) = (beats, bars);
                egui::ComboBox::from_id_salt("meter").selected_text(meter.to_string()).width(68.0).show_ui(
                    ui,
                    |ui| {
                        for m in Meter::ALL {
                            ui.selectable_value(&mut new_beats, m.0, m.to_string());
                        }
                    },
                );
                egui::ComboBox::from_id_salt("bars").selected_text(format!("{bars} ô nhịp")).width(96.0).show_ui(
                    ui,
                    |ui| {
                        for n in 1..=tapnotes_core::lesson::MAX_BARS {
                            ui.selectable_value(&mut count, n, format!("{n} ô nhịp"));
                        }
                    },
                );
                if (new_beats, count) != (beats, bars) {
                    self.apply_resize(new_beats, count);
                }
                beat_equals(ui, self.open.lesson.meter());
                let tempo = egui::DragValue::new(&mut self.open.lesson.tempo).range(40..=200).suffix(" BPM");
                if ui.add(tempo).on_hover_text("Kéo hoặc bấm để nhập tốc độ").changed() {
                    self.edited();
                }
                if self.open.dirty {
                    ui.separator();
                    ui.label("Chưa lưu");
                    if ui.button("Bỏ thay đổi").clicked() {
                        self.pending = Some(Pending::Discard);
                    }
                }
            }
        });
    }

    fn toolbar(&mut self, ui: &mut Ui) {
        let hand = self.selected_hand().unwrap_or(self.active_hand);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for (tool, duration, label) in [
                (Tool::Whole, Duration::Whole, "Tròn"),
                (Tool::Half, Duration::Half, "Trắng"),
                (Tool::Quarter, Duration::Quarter, "Đen"),
                (Tool::Eighth, Duration::Eighth, "Móc đơn"),
                (Tool::Sixteenth, Duration::Sixteenth, "Móc kép"),
            ] {
                let dotted = self.editor.dotted && matches!(tool, Tool::Half | Tool::Quarter | Tool::Eighth);
                let fits = Editor { tool, dotted, ..self.editor }.can_add(&self.open.lesson, hand);
                let selected = self.editor.tool == tool;
                let b = Button::new("")
                    .fill(if selected { TINT } else { Color32::TRANSPARENT })
                    .corner_radius(7)
                    .min_size(vec2(65.0, 66.0));
                let r = ui.add_enabled(fits, b).on_disabled_hover_text("Ô nhịp không còn đủ chỗ");
                r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, fits, selected, label));
                let color = if !fits {
                    Color32::from_gray(156)
                } else if selected || r.hovered() {
                    ACCENT
                } else {
                    INK
                };
                let center = r.rect.center();
                draw::tool_note(ui.painter(), center + vec2(0.0, -10.0), duration, color);
                ui.painter().text(
                    center + vec2(0.0, 21.0),
                    egui::Align2::CENTER_CENTER,
                    label,
                    egui::FontId::proportional(13.0),
                    color,
                );
                if r.clicked() {
                    self.editor.tool = tool;
                    self.editor.dotted = dotted;
                }
            }
            ui.separator();
            if ui
                .add_enabled(
                    matches!(self.editor.tool, Tool::Half | Tool::Quarter | Tool::Eighth),
                    Button::selectable(self.editor.dotted, "Chấm dôi"),
                )
                .clicked()
            {
                self.editor.dotted = !self.editor.dotted;
            }
            let fits = Editor { tool: Tool::Triplet, ..self.editor }.can_add(&self.open.lesson, hand);
            let on = self.editor.tool == Tool::Triplet;
            // Stays clickable while chosen, so it can always be turned off.
            if ui
                .add_enabled(fits || on, Button::selectable(on, "Chùm ba"))
                .on_disabled_hover_text(if self.open.lesson.meter().is_six_eight() {
                    "Nhịp 6/8 không dùng chùm ba: một phách đã có ba móc đơn"
                } else {
                    "Cần một phách trống từ đầu phách"
                })
                .clicked()
            {
                self.editor.tool = if on { Tool::Quarter } else { Tool::Triplet };
                self.editor.dotted = false;
            }
            if ui.add(Button::selectable(self.editor.rest_mode, "Dấu lặng")).clicked() {
                if let Some(at) = self.editor.selected {
                    edit::toggle_rest(&mut self.open.lesson, at);
                    self.edited();
                } else {
                    self.editor.rest_mode = !self.editor.rest_mode;
                }
            }
            let tie = self.editor.selected.filter(|&at| edit::can_tie(&self.open.lesson, at));
            let on = tie.is_some_and(|at| edit::is_tied(&self.open.lesson, at));
            if ui
                .add_enabled(tie.is_some(), Button::selectable(on, "Dấu nối"))
                .on_hover_text("Nối với nốt liền trước")
                .on_disabled_hover_text("Chọn một nốt có nốt khác liền trước")
                .clicked()
                && let Some(at) = tie
            {
                edit::toggle_tie(&mut self.open.lesson, at);
                self.edited();
            }
            ui.separator();
            let note = self.editor.selected.filter(|&at| edit::pitch_at(&self.open.lesson, at).is_some());
            for (alter, label, tip) in [(1, "♯", "Thăng"), (-1, "♭", "Giáng"), (0, "♮", "Bình")] {
                let b = Button::new(RichText::new(label).size(19.0));
                if ui
                    .add_enabled(note.is_some(), b)
                    .on_hover_text(tip)
                    .on_disabled_hover_text("Chọn nốt để đặt dấu")
                    .clicked()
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
            if ui
                .button("Xóa nốt cuối")
                .on_hover_text(format!(
                    "Ô {} · {}",
                    self.editor.bar(hand) + 1,
                    if hand == Hand::Right { "Tay phải" } else { "Tay trái" }
                ))
                .clicked()
            {
                self.editor.delete_last(&mut self.open.lesson, hand);
                self.edited();
            }
        });
    }

    fn selected_hand(&self) -> Option<Hand> {
        self.editor.selected.map(|(h, _)| h)
    }

    /// "Tay phải · Ô 1 · Phách 3 · Sol4", with the count too in 6/8, for a tick of a hand.
    fn describe(&self, hand: Hand, tick: u32, pitch: Option<Pitch>) -> String {
        let bar = self.open.lesson.bar_ticks();
        let hand = if hand == Hand::Right { "Tay phải" } else { "Tay trái" };
        let name = pitch.map_or("Dấu lặng".to_string(), |p| p.name_vi());
        format!("{hand} · Ô {} · {} · {name}", tick / bar + 1, beat_name(self.open.lesson.meter(), tick % bar))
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

    fn lesson_list(&mut self, ui: &mut Ui, compact: bool) {
        if !compact {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(34.0, 34.0), egui::Sense::hover());
                ui.painter().rect_filled(rect, 10.0, ACCENT);
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "♫",
                    egui::FontId::new(24.0, egui::FontFamily::Name(MUSIC_FONT.into())),
                    Color32::WHITE,
                );
                ui.label(RichText::new("TapNotes").size(22.0).strong().color(INK));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("‹").on_hover_text("Thu gọn thư viện").clicked() {
                        self.collapsed = true;
                    }
                });
            });
            ui.add_space(10.0);
        }
        if ui
            .add_enabled(self.store.is_ok(), primary("＋  Bài mới").min_size(vec2(ui.available_width(), 36.0)))
            .clicked()
        {
            self.request_open(Source::New);
            if compact {
                ui.close();
            }
        }
        ui.add_space(8.0);
        let mut clicked = None;
        let mut copy = false;
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            library_section(ui, "Bài luyện nhịp", self.builtins.len(), |ui| {
                for (i, lesson) in self.builtins.iter().enumerate() {
                    if let Some((title, _)) = builtins::GROUPS.iter().find(|(_, first)| *first == i) {
                        ui.add_space(4.0);
                        ui.label(RichText::new(*title).size(13.0).strong().color(MUTED));
                    }
                    let source = Source::Builtin(i);
                    let label = format!("{:02}    {}", i + 1, lesson.name);
                    if lesson_row(ui, &label, self.open.source == source) {
                        clicked = Some(source);
                    }
                }
            });
            ui.add_space(10.0);
            let count = self.saved.len() + usize::from(self.open.source == Source::New);
            library_section(ui, "Bài của tôi", count, |ui| {
                if self.open.source == Source::New {
                    lesson_row(ui, &format!("{} · Chưa lưu", self.open.lesson.name), true);
                } else if self.saved.is_empty() {
                    ui.label(RichText::new("Chưa có bài đã lưu").size(13.0).color(MUTED));
                }
                for (id, name) in &self.saved {
                    let source = Source::Saved(*id);
                    if self.open.source == source {
                        ui.horizontal(|ui| {
                            ui.allocate_ui(vec2(ui.available_width() - 46.0, 32.0), |ui| {
                                lesson_row(ui, name, true);
                            });
                            ui.menu_button("⋯", |ui| {
                                if ui.add_enabled(!self.open.dirty, Button::new("Sao chép")).clicked() {
                                    copy = true;
                                    ui.close();
                                }
                                if ui.button("Xóa bài").clicked() {
                                    self.pending = Some(Pending::Delete(*id, name.clone()));
                                    ui.close();
                                }
                            });
                        });
                    } else if lesson_row(ui, name, false) {
                        clicked = Some(source);
                    }
                }
            });
        });
        if copy {
            self.copy_open();
        }
        if let Some(s) = clicked.filter(|s| *s != self.open.source) {
            self.request_open(s);
            if compact {
                ui.close();
            }
        }
    }

    fn score_page(&mut self, ui: &mut Ui) {
        // Keep drawing and pointer positions in staff coordinates, even when scrolled.
        let width = (ui.available_width() / self.zoom).max(draw::MIN_WIDTH);
        let layout =
            draw::layout_for(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 0.0)), self.open.lesson.bars);
        let height = draw::rows(&layout, self.open.lesson.bars) as f32 * staff::SYSTEM_HEIGHT + 20.0;
        let size = vec2(width, height);
        let (_, page) = ui.allocate_space(size * self.zoom);
        let layer = egui::LayerId::new(ui.layer_id().order, ui.scope_id().with("score"));
        let transform = egui::emath::TSTransform::new(page.min.to_vec2(), self.zoom);
        ui.ctx().set_sublayer(ui.layer_id(), layer);
        ui.ctx().set_transform_layer(layer, transform);
        let mut score = ui.new_child(
            egui::UiBuilder::new().layer_id(layer).max_rect(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
        );
        score.set_clip_rect(transform.inverse() * page.intersect(ui.clip_rect()));
        self.staff(&mut score, layout);
    }

    fn staff(&mut self, ui: &mut Ui, lay: staff::Layout) {
        let lesson = &self.open.lesson;
        let (_, response) = ui.allocate_exact_size(ui.available_size(), egui::Sense::click_and_drag());
        let editable = !self.open.read_only();
        let heads = draw::heads(lesson, &lay);
        // A click can arrive in the same frame the pointer jumps in, before any hover.
        let pointer = response.hover_pos().or(response.interact_pointer_pos());
        let head_at = |pos: egui::Pos2| {
            heads.iter().find(|(_, _, c)| c.distance(pos) <= HIT_RADIUS).map(|&(h, i, _)| (h, i))
        };
        // The bar under a point, if any.
        let bars = lesson.bars;
        let bar_at = move |pos: egui::Pos2| {
            let (row, _, _) = lay.pick(pos.y)?;
            let col = ((pos.x - lay.left_margin) / lay.bar_width).floor();
            let bar = row as f32 * lay.bars_per_row as f32 + col;
            (col >= 0.0 && col < lay.bars_per_row as f32 && bar < bars as f32).then_some(bar as u8)
        };
        let mut marks = draw::Marks::default();
        let mut hover_bar = None;
        self.status.clear();

        if let Some(pos) = pointer
            && let Some((row, hand, offset)) = lay.pick(pos.y)
            && row < draw::rows(&lay, lesson.bars)
        {
            let in_staff = pos.y >= lay.system_top(row) + 2.0 * staff::LINE_GAP
                && pos.y < lay.count_y(row) - staff::LINE_GAP;
            if in_staff {
                self.active_hand = hand;
            }
            hover_bar = bar_at(pos);
            let diatonic = staff::clamp_to_range(hand, staff::diatonic_at(hand, offset));
            let next = self.editor.next_tick(lesson, hand);
            let hit = head_at(pos).filter(|&(h, index)| {
                let el = staff::elements(lesson.hand(h))[index];
                !(editable && h == hand && el.pitch.is_none() && el.tick == next
                    && hover_bar == Some(self.editor.bar(hand)) && self.editor.can_add(lesson, hand))
            });
            if let Some(at) = hit {
                let el = staff::elements(lesson.hand(at.0))[at.1];
                self.status = self.describe(at.0, el.tick, el.pitch);
            } else if editable && let Some(bar) = hover_bar && bar != self.editor.bar(hand) {
                let name = if hand == Hand::Right { "tay phải" } else { "tay trái" };
                self.status = format!("Bấm để sửa ô {} của {name}", bar + 1);
            } else if editable && in_staff && hover_bar.is_some() && self.editor.can_add(lesson, hand) {
                let pitch = (!self.editor.rest_mode).then(|| Pitch::from_diatonic(diatonic, 0));
                self.status = self.describe(hand, next, pitch);
                marks.ghost = Some(draw::Ghost {
                    hand,
                    tick: next,
                    offset: staff::step_offset(hand, diatonic),
                    rest: self.editor.rest_mode,
                    // A triplet of rests is one beat of rest.
                    dur: self.editor.duration().unwrap_or(if self.editor.rest_mode {
                        tapnotes_core::lesson::Duration::Quarter
                    } else {
                        tapnotes_core::lesson::Duration::Eighth
                    }),
                    triplet: self.editor.tool == Tool::Triplet && !self.editor.rest_mode,
                });
            }
        }

        // Dragging a note up or down changes its step.
        if editable && response.drag_started() {
            let origin = ui.input(|i| i.pointer.press_origin());
            let to_staff = ui.ctx().layer_transform_from_global(ui.layer_id()).unwrap_or_default();
            self.dragging = origin.and_then(|pos| head_at(to_staff * pos));
            if let Some(at) = self.dragging {
                self.editor.select(lesson, at);
            }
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
            if let Some(at) = head_at(pos).filter(|_| marks.ghost.is_none()) {
                // Always select: a short drag also ends in a click.
                self.editor.select(&self.open.lesson, at);
            } else if editable
                && let Some(bar) = hover_bar
                && let Some((_, hand, _)) = lay.pick(pos.y)
                && bar != self.editor.bar(hand)
            {
                self.editor.activate_hand(&self.open.lesson, hand, bar);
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

        if response.secondary_clicked() {
            self.menu_bar = response.interact_pointer_pos().and_then(bar_at);
        }
        let can_grow = self.open.lesson.bars < tapnotes_core::lesson::MAX_BARS;
        let menu_bar = self.menu_bar;
        response.context_menu(|ui| {
            if let Some(bar) = menu_bar
                && editable
                && ui.button(format!("Xóa nốt trong ô {}", bar + 1)).clicked()
            {
                edit::clear_bar(&mut self.open.lesson, bar);
                self.refresh_cursors();
                self.editor.selected = None;
                self.edited();
                ui.close();
            }
            if editable && ui.add_enabled(can_grow, egui::Button::new("Thêm ô nhịp")).clicked() {
                edit::add_bar(&mut self.open.lesson);
                self.editor.activate(&self.open.lesson, self.open.lesson.bars - 1);
                self.open.dirty = true;
                ui.close();
            }
        });

        // A play button under each bar.
        for bar in 0..self.open.lesson.bars {
            let playing = self.preview.is_some() && self.preview_bar == Some(bar);
            let button = Button::new(RichText::new(if playing { "■" } else { "▶" })
                .size(12.0).color(if playing { draw::PLAYING } else { ACCENT })).fill(TINT).corner_radius(10);
            let hint = if playing { "Dừng".to_string() } else { format!("Nghe ô {}", bar + 1) };
            if ui.put(lay.play_button_rect(bar), button).on_hover_text(hint).clicked() {
                self.toggle_bar(bar);
            }
        }

        marks.active_bars = editable.then(|| [self.editor.bar(Hand::Left), self.editor.bar(Hand::Right)]);
        marks.selected = self.editor.selected;
        marks.playing = self.preview_marks();
        if self.preview.is_some() {
            ui.ctx().request_repaint();
        }
        draw::draw(ui.painter(), &self.open.lesson, &lay, &marks);
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(pending) = &self.pending else { return };
        let (title, detail, action) = match pending {
            Pending::Switch(_) | Pending::Close => (
                "Lưu thay đổi?",
                format!("Bài «{}» có thay đổi chưa lưu.", self.open.lesson.name),
                "Lưu bài",
            ),
            Pending::Discard => (
                "Bỏ thay đổi?",
                format!("Các chỉnh sửa chưa lưu của bài «{}» sẽ bị bỏ.", self.open.lesson.name),
                "Bỏ thay đổi",
            ),
            Pending::Delete(_, name) => (
                "Xóa bài khỏi thư viện?",
                format!("Bài «{name}» sẽ bị xóa vĩnh viễn."),
                "Xóa bài",
            ),
            Pending::Resize(lesson) => (
                "Thay đổi khuôn nhạc?",
                format!("Chuyển sang nhịp {} với {} ô sẽ xóa một số nốt đã soạn.", lesson.meter(), lesson.bars),
                "Áp dụng",
            ),
        };
        let saving = matches!(pending, Pending::Switch(_) | Pending::Close);
        let mut answer = None;
        let frame = Frame::window(&ctx.global_style()).inner_margin(22).corner_radius(14)
            .fill(Color32::WHITE).stroke(Stroke::new(1.0, BORDER));
        egui::Modal::new(egui::Id::unique("confirm"))
            .frame(frame)
            .backdrop_color(Color32::from_black_alpha(90))
            .show(ctx, |ui| {
                ui.set_width(360.0);
                ui.label(RichText::new(title).size(21.0).strong().color(INK));
                ui.add_space(3.0);
                ui.add(egui::Label::new(RichText::new(detail).size(15.0).color(MUTED)).wrap());
                ui.add_space(14.0);
                ui.separator();
                ui.add_space(6.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let confirm = if saving { primary(action) } else { primary(action).fill(Color32::from_rgb(174, 52, 59)) };
                    if ui.add(confirm).clicked() {
                        answer = Some(Answer::Yes);
                    }
                    if ui.add_sized([65.0, 34.0], Button::new("Hủy")).clicked() {
                        answer = Some(Answer::Cancel);
                    }
                    if saving {
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            if ui.add(Button::new("Không lưu").frame(false)).clicked() {
                                answer = Some(Answer::No);
                            }
                        });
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
            Pending::Discard => self.open_now(self.open.source),
            Pending::Resize(l) => {
                self.open.lesson = l;
                self.refresh_cursors();
                self.edited();
            }
        }
    }
}

fn library_section(ui: &mut Ui, title: &str, count: usize, body: impl FnOnce(&mut Ui)) {
    ui.scope(|ui| {
        ui.visuals_mut().collapsing_header_frame = true;
        let label = RichText::new(title).size(15.0).strong().color(INK);
        let total = RichText::new(count.to_string()).size(13.0).color(MUTED);
        egui::CollapsingHeader::new((label, egui::Atom::grow(), total))
            .id_salt(title)
            .default_open(true)
            .show_unindented(ui, |ui| {
                ui.add_space(3.0);
                body(ui);
            });
    });
}

fn lesson_row(ui: &mut Ui, name: &str, active: bool) -> bool {
    let text = RichText::new(name).color(if active { ACCENT } else { INK });
    let row = Button::selectable(active, (text, egui::Atom::grow()))
        .truncate()
        .fill(if active { TINT } else { Color32::TRANSPARENT })
        .corner_radius(6);
    ui.add_sized([ui.available_width(), 32.0], row).on_hover_text(name).clicked()
}

impl eframe::App for TapNotesApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if ctx.input(|i| i.viewport().close_requested()) && self.open.dirty && !self.closing {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.pending = Some(Pending::Close);
        }
        let delta = ctx.input_mut(|i| {
            if i.consume_key(egui::Modifiers::COMMAND, egui::Key::Num0) {
                return 1.0 / self.zoom;
            }
            if i.consume_key(egui::Modifiers::COMMAND, egui::Key::Plus)
                || i.consume_key(egui::Modifiers::COMMAND, egui::Key::Equals)
            {
                return 1.1;
            }
            if i.consume_key(egui::Modifiers::COMMAND, egui::Key::Minus) {
                return 1.0 / 1.1;
            }
            i.zoom_delta()
        });
        self.zoom = (self.zoom * delta).clamp(0.5, 3.0);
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
        let narrow = ui.available_width() < 855.0;
        if !self.collapsed && !narrow {
            egui::Panel::left("lessons")
                .exact_size(258.0)
                .resizable(false)
                .frame(Frame::new().fill(Color32::WHITE).inner_margin(14))
                .show(ui, |ui| self.lesson_list(ui, false));
        }
        egui::Panel::bottom("status").resizable(false).frame(Frame::new().fill(Color32::WHITE).inner_margin(8)).show(
            ui,
            |ui| {
                ui.horizontal(|ui| {
                    if narrow {
                        ui.menu_button("☰  Bài", |ui| {
                            ui.set_width(260.0);
                            ui.set_max_height(340.0);
                            self.lesson_list(ui, true);
                        });
                    }
                    let info = if !self.status.is_empty() {
                        self.status.clone()
                    } else if let Some((hand, index)) = self.editor.selected {
                        let el = staff::elements(self.open.lesson.hand(hand))[index];
                        self.describe(hand, el.tick, el.pitch)
                    } else if self.open.read_only() {
                        "Bài luyện nhịp  ·  Chỉ xem".to_owned()
                    } else {
                        format!(
                            "{}   ·   Ô {}   ·   Bấm chuột phải để thêm hoặc xóa nội dung ô",
                            if self.active_hand == Hand::Right { "Tay phải" } else { "Tay trái" },
                            self.editor.bar(self.active_hand) + 1
                        )
                    };
                    ui.allocate_ui(vec2(ui.available_width() - 177.0, 30.0), |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.add(egui::Label::new(info).truncate());
                    });
                    if ui.button("−").on_hover_text("Thu nhỏ bản nhạc (Ctrl+−)").clicked() {
                        self.zoom = (self.zoom / 1.1).max(0.5);
                    }
                    if ui
                        .add_sized([66.0, 30.0], Button::new(format!("{:.0}%", self.zoom * 100.0)))
                        .on_hover_text("Về 100% (Ctrl+0)")
                        .clicked()
                    {
                        self.zoom = 1.0;
                    }
                    if ui.button("+").on_hover_text("Phóng to bản nhạc (Ctrl++ hoặc Ctrl+lăn chuột)").clicked()
                    {
                        self.zoom = (self.zoom * 1.1).min(3.0);
                    }
                });
            },
        );
        egui::CentralPanel::default_margins().frame(Frame::new().fill(CANVAS)).show(ui, |ui| {
            Frame::new().fill(Color32::WHITE).inner_margin(16).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                self.header(ui, narrow);
                if !self.open.read_only() {
                    ui.separator();
                    self.toolbar(ui);
                }
            });
            Frame::new().inner_margin(18).show(ui, |ui| {
                egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
                    Frame::new()
                        .fill(Color32::WHITE)
                        .stroke(Stroke::new(1.0, BORDER))
                        .corner_radius(10)
                        .inner_margin(18)
                        .show(ui, |ui| self.score_page(ui));
                });
            });
        });
        self.dialogs(&ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tapnotes_core::lesson::Element;

    #[test]
    fn the_status_line_names_the_beat_and_in_six_eight_the_count() {
        assert_eq!(beat_name(Meter(4), 30), "Phách 3");
        assert_eq!(beat_name(Meter(6), 12), "Phách 1 · Đếm 3");
        assert_eq!(beat_name(Meter(6), 24), "Phách 2 · Đếm 5");
        assert_eq!(beat_name(Meter(6), 27), "Phách 2 · Đếm 5&");
    }

    #[test]
    fn a_preview_of_six_eight_keeps_time_with_its_beats() {
        for (tempo, bar) in [(60, 2.0), (200, 0.6)] {
            let l = Lesson { beats: 6, tempo, ..empty_lesson("T".into()) };
            assert!((preview_transport(&l).tick_at(PREVIEW_LEAD_SECS + bar) - 36.0).abs() < 1e-6);
        }
    }

    #[test]
    fn export_name_has_nothing_windows_forbids() {
        assert_eq!(export_file_name("Nhịp 3/4: trái phách 1"), "Nhịp 3-4- trái phách 1.tapnotes");
        assert_eq!(export_file_name("a\\b*c?d\"e<f>g|h\ti"), "a-b-c-d-e-f-g-h-i.tapnotes");
    }

    /// The window without a window: what is on it, and the mouse and keys that a person would use.
    struct Screen {
        app: TapNotesApp,
        ctx: egui::Context,
        frame: eframe::Frame,
        time: f64,
        /// Every text drawn last, with where it may be seen.
        texts: Vec<(String, egui::Rect, egui::Rect)>,
    }

    impl Screen {
        fn new(app: TapNotesApp) -> Screen {
            let ctx = egui::Context::default();
            crate::install_fonts(&ctx);
            configure(&ctx);
            let mut screen = Screen { app, ctx, frame: eframe::Frame::_new_kittest(), time: 0.0, texts: vec![] };
            screen.step(vec![]);
            screen
        }

        fn step(&mut self, events: Vec<egui::Event>) {
            fn texts(shape: &egui::Shape, clip: egui::Rect, out: &mut Vec<(String, egui::Rect, egui::Rect)>) {
                match shape {
                    egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| texts(s, clip, out)),
                    egui::Shape::Text(t) => out.push((t.galley.text().into(), shape.visual_bounding_rect(), clip)),
                    _ => {}
                }
            }
            self.time += 0.05;
            let window = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1280.0, 800.0));
            let input = egui::RawInput { screen_rect: Some(window), time: Some(self.time), events, ..Default::default() };
            let mut output = self.ctx.run_ui(input, |ui| eframe::App::ui(&mut self.app, ui, &mut self.frame));
            // Nothing is painted, and egui wants to be told so.
            output.textures_delta.clear();
            self.texts.clear();
            for s in &output.shapes {
                texts(&s.shape, s.clip_rect, &mut self.texts);
            }
        }

        /// The middle of `text`, when it is in view.
        fn find(&self, text: &str) -> Option<egui::Pos2> {
            self.texts.iter().find(|(t, at, clip)| t == text && clip.contains(at.center())).map(|(_, at, _)| at.center())
        }

        fn click(&mut self, pos: egui::Pos2, button: egui::PointerButton) {
            self.step(vec![egui::Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                self.step(vec![egui::Event::PointerButton { pos, button, pressed, modifiers: egui::Modifiers::NONE }]);
            }
            // A menu is measured first and drawn after.
            self.step(vec![]);
            self.step(vec![]);
        }

        /// Turns the wheel over the notes until `text` is in view.
        fn scroll_to(&mut self, text: &str) -> egui::Pos2 {
            for _ in 0..200 {
                self.step(vec![
                    egui::Event::PointerMoved(egui::pos2(760.0, 500.0)),
                    egui::Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: vec2(0.0, -100.0),
                        phase: egui::TouchPhase::Move,
                        source: egui::MouseWheelSource::Wheel,
                        modifiers: egui::Modifiers::NONE,
                    },
                ]);
                if self.find(text).is_some() {
                    // The scrolling runs out.
                    (0..20).for_each(|_| self.step(vec![]));
                    return self.find(text).expect("still in view");
                }
            }
            panic!("{text} never came into view");
        }
    }

    #[test]
    fn a_whole_song_is_scrolled_through_lengthened_and_saved() {
        // applog writes to the working directory.
        let dir = std::env::temp_dir().join("tapnotes-desktop-screen-test");
        std::fs::create_dir_all(&dir).unwrap();
        std::env::set_current_dir(&dir).unwrap();
        let _ = std::fs::remove_file("tapnotes.db");
        let store = Store::open(&dir.join("tapnotes.db")).unwrap();
        let song = tapnotes_core::text::parse(&["1/C4 2/E4 3/G4 4/E4"; 31].join("|"), "Dài", 4, 40).unwrap();
        let id = store.save(None, &song).unwrap();
        let mut app = TapNotesApp::new(Ok(store));
        app.request_open(Source::Saved(id));
        let mut screen = Screen::new(app);

        assert!(screen.find("Ô 1").is_some() && screen.find("Ô 31").is_none());
        let bar = screen.scroll_to("Ô 31");
        screen.click(bar + vec2(60.0, 60.0), egui::PointerButton::Secondary);
        let add = screen.find("Thêm ô nhịp").expect("the menu of the bar");
        screen.click(add, egui::PointerButton::Primary);
        let bar = screen.scroll_to("Ô 32");
        screen.click(bar + vec2(150.0, 60.0), egui::PointerButton::Primary);
        let save = egui::Event::Key {
            key: egui::Key::S,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        };
        screen.step(vec![save]);

        let mut app = screen.app;
        assert!(!app.open.dirty, "{:?}", app.name_error);
        app.request_open(Source::Builtin(0));
        app.request_open(Source::Saved(id));
        let notes = app.open.lesson.right.iter().filter(|i| i.elements().iter().any(|e| matches!(e, Element::Note(_))));
        assert_eq!((app.open.lesson.bars, notes.count()), (32, 31 * 4 + 1));
    }
}
