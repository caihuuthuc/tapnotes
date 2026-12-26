//! What the Android app sees of `tapnotes-core`. Kotlin draws and takes touches; every rule is here
//! or in core.

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex};

use tapnotes_core::file::FileError;
use tapnotes_core::guitar::Fret;
use tapnotes_core::lesson::{Hand, Lesson, Meter};
use tapnotes_core::lesson_page::{self, Count, SeenPages};
use tapnotes_core::library::Library;
use tapnotes_core::practice::{self, Grade};
use tapnotes_core::progress::Progress;
use tapnotes_core::sheet::{self, BarArea, StaffSystem};
use tapnotes_core::view::{self, Bar, Drawing, Look, Note, Shape};

#[cfg(target_os = "android")]
mod android;
mod ear;
mod guitar;
mod path;
mod reading;
mod session;
mod speaker;
mod theory;

pub use ear::{AnswerStaff, EarCard, EarTrainer};
pub use guitar::{
    GuitarCard, GuitarGuide, GuitarStored, GuitarTopic, GuitarTrainer, Strum, Strumming, guitar_picture, instrument_name,
    load_instrument, next_guitar_step, place_name, strumming_picture,
};
pub use path::{Screen, Step, Stored, next_step};
pub use reading::{Card, Level, Pass, Reader};
pub use session::{Column, Frame, Report, Session};
pub use theory::{Guide, Keyboard, TheoryCard, TheoryTopic, TheoryTrainer, topic_picture};

uniffi::setup_scaffolding!();

#[uniffi::remote(Enum)]
pub enum Shape {
    Fill { d: String, x: f64, y: f64 },
    Stroke { d: String, x: f64, y: f64, width: f64 },
    Line { x1: f64, y1: f64, x2: f64, y2: f64, width: f64 },
    StaffLine { x1: f64, x2: f64, y: f64, width: f64 },
    Rect { x: f64, y: f64, w: f64, h: f64 },
    Dot { cx: f64, cy: f64, r: f64 },
    PianoKey { x: f64, y: f64, w: f64, h: f64, black: bool, on: bool, midi: i32 },
    Fret { x: f64, y: f64, w: f64, h: f64, on: bool, at: Fret },
    Mark { cx: f64, cy: f64, r: f64 },
    Text { x: f64, y: f64, size: f64, text: String },
}

#[uniffi::remote(Record)]
pub struct Fret {
    pub string: u8,
    pub fret: u8,
}

#[uniffi::remote(Record)]
pub struct Drawing {
    pub shapes: Vec<Shape>,
    pub width: f64,
    pub height: f64,
}

#[uniffi::remote(Enum)]
pub enum Grade {
    Good,
    Early,
    Late,
    Missed,
}

#[uniffi::remote(Record)]
pub struct Note {
    pub start: u32,
    pub end: u32,
    pub rest: bool,
    pub downbeat: bool,
    pub grade: Option<Grade>,
    pub shapes: Vec<Shape>,
}

#[uniffi::remote(Record)]
pub struct Bar {
    pub notes: Vec<Note>,
    pub beams: Vec<Shape>,
}

/// A label under the notes of a page.
#[uniffi::remote(Record)]
pub struct Count {
    pub x: f64,
    pub label: String,
    pub strong: bool,
}

/// The page that explains a lesson.
#[derive(uniffi::Record)]
pub struct LessonPage {
    /// `None` for a hand that only rests.
    pub left: Option<Bar>,
    pub right: Option<Bar>,
    pub counts: Vec<Count>,
    pub text: String,
}

#[uniffi::remote(Record)]
pub struct BarArea {
    pub bar: u32,
    pub x: f64,
    pub width: f64,
}

#[uniffi::remote(Record)]
pub struct StaffSystem {
    pub drawing: Drawing,
    pub bars: Vec<BarArea>,
}

#[uniffi::remote(Record)]
pub struct Look {
    pub y: f64,
    pub opacity: f64,
}

#[derive(Debug, uniffi::Error)]
pub enum FfiError {
    BadFile { reason: String },
}

impl fmt::Display for FfiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FfiError::BadFile { reason } => write!(f, "{reason}"),
        }
    }
}

impl std::error::Error for FfiError {}

impl From<FileError> for FfiError {
    fn from(e: FileError) -> FfiError {
        FfiError::BadFile { reason: e.to_string() }
    }
}

#[derive(uniffi::Record)]
pub struct Row {
    pub name: String,
    pub tempo: u32,
    pub deletable: bool,
    /// The best tempo it was passed at.
    pub badge: Option<String>,
    /// What to learn before it, when its turn on the Path has not come.
    pub advice: Option<String>,
}

#[derive(uniffi::Record)]
pub struct Meta {
    pub name: String,
    pub tempo: u32,
    /// The upper number of the time signature, over `unit`.
    pub meter: u8,
    pub unit: u8,
    pub bars: u32,
}

/// A piece in the list of Sight-reading.
#[derive(uniffi::Record)]
pub struct Piece {
    pub name: String,
    /// Its meter and number of bars.
    pub about: String,
    /// Its own BPM.
    pub tempo: u32,
    /// The upper number of its meter.
    pub meter: u8,
    /// Whether it is a Song, else it was imported.
    pub song: bool,
}

/// The lessons on this device and how far the learner got with them. Kotlin keeps `stored()`,
/// `progress()` and `pages()` and hands them back to `new`.
#[derive(uniffi::Object)]
pub struct Shelf {
    library: Mutex<Library>,
    progress: Mutex<Progress>,
    pages: Mutex<SeenPages>,
}

impl Shelf {
    /// The lesson called `name`, else the first built-in one.
    pub(crate) fn lesson(&self, name: &str) -> Lesson {
        let library = self.library.lock().unwrap();
        library.find(name).unwrap_or(&library.builtins[0]).clone()
    }

    /// The piece for Sight-reading called `name`.
    pub(crate) fn piece(&self, name: &str) -> Option<Lesson> {
        self.library.lock().unwrap().piece(name).cloned()
    }
}

#[uniffi::export]
impl Shelf {
    #[uniffi::constructor]
    pub fn new(stored: Option<String>, progress: Option<String>, pages: Option<String>) -> Arc<Shelf> {
        let library = Library::load(stored.as_deref());
        let mut progress = Progress::load(progress.as_deref());
        for (from, to) in &library.renamed {
            progress.rename(from, to);
        }
        Arc::new(Shelf {
            library: Mutex::new(library),
            progress: Mutex::new(progress),
            pages: Mutex::new(SeenPages::load(pages.as_deref())),
        })
    }

    /// The lessons that got another name in `new`, old name to new. When there are any, `stored()`
    /// and `progress()` are to be kept together.
    pub fn renamed(&self) -> HashMap<String, String> {
        self.library.lock().unwrap().renamed.clone().into_iter().collect()
    }

    /// The lesson for a learner who never chose one.
    pub fn first(&self, practised_before: bool) -> String {
        self.library.lock().unwrap().first(practised_before).name.clone()
    }

    /// The page that explains the lesson, if there is one.
    pub fn page(&self, name: String) -> Option<LessonPage> {
        let page = lesson_page::page(&self.lesson(&name))?;
        Some(LessonPage { left: page.left, right: page.right, counts: page.counts, text: page.text.into() })
    }

    /// `true` when the page is to open by itself, which is once.
    pub fn open_page(&self, name: String) -> bool {
        self.pages.lock().unwrap().open(&self.lesson(&name))
    }

    pub fn pages(&self) -> String {
        self.pages.lock().unwrap().to_stored()
    }

    /// Whether the reminder to calibrate comes before the lesson. `reminded` is whether it came before.
    pub fn reminds(&self, name: String, calibrated: bool, reminded: bool) -> bool {
        let lesson = self.lesson(&name);
        let (library, progress) = (self.library.lock().unwrap(), self.progress.lock().unwrap());
        lesson_page::reminds(&library, &lesson, &progress, calibrated, reminded)
    }

    /// `only` is the hand practised, 0 (left) or 1 (right), else both.
    pub fn rows(&self, only: Option<u32>, stored: Stored) -> Vec<Row> {
        let only = only.and_then(session::hand_at);
        let library = self.library.lock().unwrap();
        let progress = self.progress.lock().unwrap();
        let path = stored.path();
        let row = |l: &Lesson, deletable, advice| Row {
            name: l.name.clone(),
            tempo: l.tempo as u32,
            deletable,
            badge: progress.badge(l, only),
            advice,
        };
        let advice = |index| path.advice(path::on_path(index));
        let builtins = library.builtins.iter().enumerate().map(|(i, l)| row(l, false, advice(i)));
        builtins.chain(library.imported.iter().map(|l| row(l, true, None))).collect()
    }

    /// How many built-in lessons are passed.
    pub fn passed_label(&self) -> String {
        let library = self.library.lock().unwrap();
        self.progress.lock().unwrap().passed_label(&library.builtins, "bài")
    }

    /// Where to go on once the lesson is passed; `None` at the end of the Path and for an imported lesson.
    pub fn after(&self, name: String, stored: Stored) -> Option<Step> {
        let lesson = self.lesson(&name);
        let index = self.library.lock().unwrap().builtins.iter().position(|l| l.name == lesson.name)?;
        stored.path().after(path::on_path(index)).map(Step::from)
    }

    /// What there is to read in Sight-reading: the Songs, then what was imported.
    pub fn pieces(&self) -> Vec<Piece> {
        let library = self.library.lock().unwrap();
        let piece = |l: &Lesson, song| Piece {
            name: l.name.clone(),
            about: format!("{} · {} ô nhịp", l.meter, l.bars),
            tempo: l.tempo as u32,
            meter: l.meter.0,
            song,
        };
        let songs = library.songs.iter().map(|l| piece(l, true));
        songs.chain(library.imported.iter().map(|l| piece(l, false))).collect()
    }

    /// The systems of a piece, from the first to the last; none when there is no such piece. `only` is as in `rows`,
    /// `names` whether the notes are named, `width` that of the screen in dp.
    pub fn sheet(&self, name: String, only: Option<u32>, names: bool, width: f64) -> Vec<StaffSystem> {
        let only = only.and_then(session::hand_at);
        let library = self.library.lock().unwrap();
        library.piece(&name).map_or_else(Vec::new, |piece| sheet::sheet(piece, only, names, width))
    }

    /// Adds a `.tapnotes` file and returns the name it was saved under.
    pub fn import(&self, text: String) -> Result<String, FfiError> {
        Ok(self.library.lock().unwrap().import(&text)?)
    }

    pub fn remove(&self, name: String) {
        self.library.lock().unwrap().remove(&name);
        self.progress.lock().unwrap().remove(&name);
    }

    /// The lesson was passed at `bpm`; `only` as in `rows`.
    pub fn pass(&self, name: String, only: Option<u32>, bpm: u32) {
        self.progress.lock().unwrap().pass(&name, only.and_then(session::hand_at), bpm);
    }

    pub fn progress(&self) -> String {
        self.progress.lock().unwrap().to_stored()
    }

    pub fn stored(&self) -> String {
        self.library.lock().unwrap().to_stored()
    }

    pub fn meta(&self, name: String) -> Meta {
        let l = self.lesson(&name);
        Meta { meter: l.meter.0, unit: l.meter.unit(), bars: l.bars as u32, tempo: l.tempo as u32, name: l.name }
    }

    /// What to tell before a run that cannot be scored; `only` as in `rows`.
    pub fn no_notes_for(&self, name: String, only: Option<u32>) -> Option<String> {
        practice::no_notes_for(&self.lesson(&name), only.and_then(session::hand_at))
    }

    /// What to draw for hand 0 (left) or 1 (right).
    pub fn bars(&self, name: String, hand: u32) -> Vec<Bar> {
        view::bars(&self.lesson(&name), if hand == 0 { Hand::Left } else { Hand::Right })
    }
}

/// The measures of a row and of the view over the rows.
#[derive(uniffi::Record)]
pub struct Geometry {
    pub width: f64,
    pub row: f64,
    pub view_top: f64,
    pub view: f64,
    pub marked_top: f64,
    pub marked_row: f64,
    /// Of `beat_note`.
    pub beat_width: f64,
    pub beat_height: f64,
}

#[uniffi::export]
pub fn geometry() -> Geometry {
    Geometry {
        width: view::WIDTH,
        row: view::ROW,
        view_top: view::VIEW_TOP,
        view: view::VIEW,
        marked_top: view::MARKED_TOP,
        marked_row: view::MARKED_ROW,
        beat_width: view::BEAT_WIDTH,
        beat_height: view::BEAT_HEIGHT,
    }
}

/// How many clicks a calibration plays: to listen to first, then to tap.
#[derive(uniffi::Record)]
pub struct ClickCounts {
    pub warmup: u32,
    pub tapped: u32,
}

#[uniffi::export]
pub fn click_counts() -> ClickCounts {
    ClickCounts {
        warmup: practice::CALIBRATION_WARMUP as u32,
        tapped: practice::CALIBRATION_CLICKS as u32,
    }
}

#[uniffi::export]
pub fn current_bar(tick: Option<f64>, bpm: u32, meter: u8, bars: u32) -> u32 {
    view::current_bar(tick, bpm as f64, Meter(meter), bars)
}

/// The note BPM counts in `meter`.
#[uniffi::export]
pub fn beat_note(meter: u8) -> Vec<Shape> {
    view::beat_note(Meter(meter))
}

#[uniffi::export]
pub fn tempo_label(meter: u8) -> String {
    practice::tempo_label(Meter(meter))
}

/// Whether the count-in number `count` stands out.
#[uniffi::export]
pub fn strong_count(meter: u8, count: u32) -> bool {
    Meter(meter).strong_count(count)
}

#[uniffi::export]
pub fn look(place: i64) -> Look {
    view::look(place)
}

#[uniffi::export]
pub fn step_bpm(bpm: u32, up: bool) -> u32 {
    practice::step_bpm(bpm, up)
}

#[uniffi::export]
pub fn parse_bpm(text: String) -> Option<u32> {
    practice::parse_bpm(&text)
}

#[uniffi::export]
pub fn latency_label(manual_ms: Option<f64>) -> String {
    practice::latency_label(manual_ms)
}

/// A loudspeaker, for ear training.
#[uniffi::export]
pub fn ear_picture() -> Drawing {
    tapnotes_core::ear::picture()
}

/// The start of a Song on two staves, for sight-reading.
#[uniffi::export]
pub fn sheet_picture() -> Drawing {
    sheet::picture()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shelf_survives_junk() {
        let shelf = Shelf::new(Some("not json".into()), Some("junk".into()), Some("junk".into()));
        assert!(shelf.import("{".into()).is_err());
        assert_eq!(shelf.meta("gone".into()).name, shelf.rows(None, Stored::default())[0].name);
        assert!(shelf.stored().contains("not json"));
        shelf.pass(shelf.meta("gone".into()).name, Some(1), 80);
        let rows = |only| shelf.rows(only, Stored::default());
        assert!(rows(Some(1))[0].badge.is_some() && rows(None)[0].badge.is_none());
    }

    #[test]
    fn pieces_are_the_songs_and_what_was_imported() {
        let shelf = Shelf::new(None, None, None);
        let songs = shelf.pieces();
        assert!(songs.iter().all(|p| p.song));
        assert_eq!((songs[0].name.as_str(), songs[0].about.as_str()), ("Kìa con bướm vàng", "4/4 · 8 ô nhịp"));
        assert_eq!((songs[1].tempo, songs[1].meter), (90, 4));
        // The Songs are neither in the list of Rhythm practice nor in its count.
        let rows = shelf.rows(None, Stored::default());
        assert!(rows.len() == 32 && songs.iter().all(|p| rows.iter().all(|r| r.name != p.name)));
        assert_eq!(shelf.passed_label(), "Đã qua 0/32 bài");

        let mut own = shelf.lesson("");
        own.name = songs[0].name.clone();
        let name = shelf.import(tapnotes_core::file::to_json(&own)).unwrap();
        assert_eq!(name, "Kìa con bướm vàng (2)");
        let pieces = shelf.pieces();
        assert_eq!(pieces.len(), songs.len() + 1);
        assert!(pieces.last().is_some_and(|p| p.name == name && !p.song));
        let bars = |systems: Vec<StaffSystem>| systems.iter().map(|s| s.bars.len()).sum::<usize>();
        assert_eq!(bars(shelf.sheet(name, None, false, 700.0)), 4);
    }

    #[test]
    fn the_sheet_follows_the_hand_the_names_and_the_width() {
        let shelf = Shelf::new(None, None, None);
        let sheet = |only, names, width| shelf.sheet("Khúc hoan ca".into(), only, names, width);
        let lines = |only| {
            let shapes = &sheet(only, false, 700.0)[0].drawing.shapes;
            shapes.iter().filter(|s| matches!(s, Shape::StaffLine { .. })).count()
        };
        assert_eq!([None, Some(0), Some(1)].map(lines), [10, 5, 5]);
        assert_ne!(sheet(Some(0), false, 700.0), sheet(Some(1), false, 700.0));
        let named = |names| {
            let is_name = |s: &Shape| matches!(s, Shape::Text { text, .. } if text == "Mi");
            sheet(None, names, 700.0)[0].drawing.shapes.iter().any(is_name)
        };
        assert!(named(true) && !named(false));
        assert!(sheet(None, false, 400.0).len() > sheet(None, false, 700.0).len());
        assert!(shelf.sheet("gone".into(), None, false, 700.0).is_empty());
    }

    #[test]
    fn a_renamed_lesson_keeps_its_progress_and_a_page_opens_once() {
        let shelf = Shelf::new(None, None, None);
        let name = shelf.first(false);
        let mut own = shelf.lesson("");
        own.name = "Của tôi".into();
        shelf.import(tapnotes_core::file::to_json(&own)).unwrap();
        // As the file of an earlier version had it.
        let stored = shelf.stored().replace("Của tôi", &name);
        let shelf = Shelf::new(Some(stored), Some(format!(r#"{{"{name}":[0,0,90]}}"#)), None);
        let new_name = format!("{name} (2)");
        assert_eq!(shelf.renamed(), HashMap::from([(name.clone(), new_name.clone())]));
        let badge = |name: &str| shelf.rows(None, Stored::default()).into_iter().find(|r| r.name == name).unwrap().badge;
        assert_eq!((badge(&name), badge(&new_name)), (None, Some("✓ 90 BPM".into())));
        assert!(shelf.page(new_name.clone()).is_none() && !shelf.open_page(new_name));
        // Its owner passed a lesson.
        assert!(!shelf.reminds(name.clone(), false, false));

        assert!(shelf.open_page(name.clone()));
        let after = Shelf::new(None, None, Some(shelf.pages()));
        assert!(!after.open_page(name.clone()) && after.page(name.clone()).is_some());
        assert!(after.reminds(name, false, false));
    }
}
