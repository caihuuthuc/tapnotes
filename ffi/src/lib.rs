//! What the Android app sees of `tapnotes-core`. Kotlin draws and takes touches; every rule is here
//! or in core.

use std::fmt;
use std::sync::{Arc, Mutex};

use tapnotes_core::file::FileError;
use tapnotes_core::lesson::{Hand, Lesson, Meter};
use tapnotes_core::library::Library;
use tapnotes_core::practice::{self, Grade};
use tapnotes_core::progress::Progress;
use tapnotes_core::view::{self, Bar, Drawing, Look, Note, Shape};

#[cfg(target_os = "android")]
mod android;
mod ear;
mod intervals;
mod reading;
mod session;

pub use ear::{AnswerStaff, EarCard, EarTrainer};
pub use intervals::{Guide, IntervalCard, IntervalTrainer, Keyboard};
pub use reading::{Card, Level, Pass, Reader};
pub use session::{Column, Frame, Report, Session};

uniffi::setup_scaffolding!();

#[uniffi::remote(Enum)]
pub enum Shape {
    Fill { d: String, x: f64, y: f64 },
    Stroke { d: String, x: f64, y: f64, width: f64 },
    Line { x1: f64, y1: f64, x2: f64, y2: f64, width: f64 },
    StaffLine { x1: f64, x2: f64, y: f64, width: f64 },
    Rect { x: f64, y: f64, w: f64, h: f64 },
    Dot { cx: f64, cy: f64, r: f64 },
    PianoKey { x: f64, y: f64, w: f64, h: f64, black: bool, on: bool },
    Mark { cx: f64, cy: f64, r: f64 },
    Text { x: f64, y: f64, size: f64, text: String },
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
}

#[derive(uniffi::Record)]
pub struct Meta {
    pub name: String,
    pub tempo: u32,
    /// The time signature: `beats` over `unit`.
    pub beats: u8,
    pub unit: u8,
    pub bars: u32,
}

/// The lessons on this device and how far the learner got with them. Kotlin keeps `stored()` and
/// `progress()` and hands them back to `new`.
#[derive(uniffi::Object)]
pub struct Shelf {
    library: Mutex<Library>,
    progress: Mutex<Progress>,
}

impl Shelf {
    /// The lesson called `name`, else the first built-in one.
    pub(crate) fn lesson(&self, name: &str) -> Lesson {
        let library = self.library.lock().unwrap();
        library.find(name).unwrap_or(&library.builtins[0]).clone()
    }
}

#[uniffi::export]
impl Shelf {
    #[uniffi::constructor]
    pub fn new(stored: Option<String>, progress: Option<String>) -> Arc<Shelf> {
        Arc::new(Shelf {
            library: Mutex::new(Library::load(stored.as_deref())),
            progress: Mutex::new(Progress::load(progress.as_deref())),
        })
    }

    /// `only` is the hand practised, 0 (left) or 1 (right), else both.
    pub fn rows(&self, only: Option<u32>) -> Vec<Row> {
        let only = only.and_then(session::hand_at);
        let library = self.library.lock().unwrap();
        let progress = self.progress.lock().unwrap();
        let row = |l: &Lesson, deletable| Row {
            name: l.name.clone(),
            tempo: l.tempo as u32,
            deletable,
            badge: progress.badge(l, only),
        };
        let builtins = library.builtins.iter().map(|l| row(l, false));
        builtins.chain(library.imported.iter().map(|l| row(l, true))).collect()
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
        Meta { beats: l.beats, unit: l.meter().unit(), bars: l.bars as u32, tempo: l.tempo as u32, name: l.name }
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
pub fn current_bar(tick: Option<f64>, bpm: u32, beats: u8, bars: u32) -> u32 {
    view::current_bar(tick, bpm as f64, Meter(beats), bars)
}

/// The note BPM counts in the meter `beats`.
#[uniffi::export]
pub fn beat_note(beats: u8) -> Vec<Shape> {
    view::beat_note(Meter(beats))
}

#[uniffi::export]
pub fn tempo_label(beats: u8) -> String {
    practice::tempo_label(Meter(beats))
}

/// Whether the count-in number `count` stands out.
#[uniffi::export]
pub fn strong_count(beats: u8, count: u32) -> bool {
    Meter(beats).strong_count(count)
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

/// A picture for the topic of intervals.
#[uniffi::export]
pub fn interval_picture() -> Drawing {
    tapnotes_core::intervals::picture()
}

/// A loudspeaker, for ear training.
#[uniffi::export]
pub fn ear_picture() -> Drawing {
    tapnotes_core::ear::picture()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shelf_survives_junk() {
        let shelf = Shelf::new(Some("not json".into()), Some("junk".into()));
        assert!(shelf.import("{".into()).is_err());
        assert_eq!(shelf.meta("gone".into()).name, shelf.rows(None)[0].name);
        assert!(shelf.stored().contains("not json"));
        shelf.pass(shelf.meta("gone".into()).name, Some(1), 80);
        assert!(shelf.rows(Some(1))[0].badge.is_some() && shelf.rows(None)[0].badge.is_none());
    }
}
