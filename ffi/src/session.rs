//! One at a time: the Run of a lesson, the read-through of a piece, or the clicks of a calibration.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use tapnotes_core::audio::Playback;
use tapnotes_core::clock::{MAX_BPM, MIN_BPM};
use tapnotes_core::guitar::strumming::{self, Pattern};
use tapnotes_core::lesson::{Hand, Lesson};
use tapnotes_core::practice::{self, Latency, Source};
use tapnotes_core::render::{Mix, Sound, calibration_clicks};
use tapnotes_core::run::{Calibration, CalibrationFrame, ReadThroughFrame, ReadThrough, Run, RunFrame};
use tapnotes_core::tap::HandResult;
use tapnotes_core::view::{Bar, MARKED_ROW, marked_bars};

use crate::Shelf;

#[derive(uniffi::Enum)]
pub enum Frame {
    Idle,
    /// `count` is 3, 2, 1 while counting in, from 6 in 6/8; `tick` counts from the start of the lesson.
    Playing { count: Option<u32>, tick: Option<f64> },
    Done { report: Report },
    /// A piece of Sight-reading: `count` as in `Playing`, `bar` the one that is due, from 0.
    ReadThrough { count: Option<u32>, bar: u32 },
    /// The piece is over. There is nothing to report.
    Ended,
    /// `click` counts the clicks heard, warm-up included; `taps` those on the clicks to tap.
    Calibrating { click: u32, taps: u32 },
    Calibrated { ms: Option<f64> },
    Failed,
}

#[derive(uniffi::Record)]
pub struct Report {
    /// One for each hand that was practised.
    pub columns: Vec<Column>,
    pub latency: String,
    /// `None` when there was nothing to play.
    pub verdict: Option<String>,
    pub passed: bool,
}

/// One hand's results: the paragraphs, the summary first, then the graded notes. `offsets` says
/// the same as `bars` in words, one entry per note.
#[derive(uniffi::Record)]
pub struct Column {
    /// "Tay trái", or the exercise when it is tapped with either hand.
    pub title: String,
    pub lines: Vec<String>,
    pub offsets: Vec<String>,
    pub bars: Vec<Bar>,
    /// How high each of `bars` is.
    pub row: f64,
}

/// `pattern` is the strumming pattern that was run, if it was one.
fn column(lesson: &Lesson, pattern: Option<Pattern>, hand: Hand, result: &HandResult) -> Column {
    let (title, bars, row) = match (pattern, hand) {
        (Some(pattern), _) => ("Quạt dây", pattern.marked_bars(&result.offsets_ms), strumming::MARKED_ROW),
        (None, Hand::Left) => ("Tay trái", marked_bars(lesson, hand, &result.offsets_ms), MARKED_ROW),
        (None, Hand::Right) => ("Tay phải", marked_bars(lesson, hand, &result.offsets_ms), MARKED_ROW),
    };
    Column {
        title: title.into(),
        lines: practice::hand_lines(result),
        bars,
        row,
        offsets: result.offsets_ms.iter().map(|&o| practice::offset_text(o)).collect(),
    }
}

/// 0 is left, 1 is right; other integers are ignored.
pub(crate) fn hand_at(index: u32) -> Option<Hand> {
    [Hand::Left, Hand::Right].get(index as usize).copied()
}

/// What is going on over the sound.
enum Active {
    /// With the strumming pattern it is of, if it is one.
    Run(Run, Option<Pattern>),
    ReadThrough(ReadThrough),
    Calibration(Calibration),
}

impl Active {
    fn tap(&mut self, hand: u32, heard_secs: f64) {
        let Some(hand) = hand_at(hand) else {
            return;
        };
        match self {
            Active::Run(run, _) => run.tap(hand, heard_secs),
            Active::ReadThrough(_) => {}
            Active::Calibration(calibration) => calibration.tap(heard_secs),
        }
    }

    /// `Done`, `Ended` and `Calibrated` end it.
    fn frame(&self, heard_secs: f64, manual_ms: Option<f64>) -> Frame {
        match self {
            Active::ReadThrough(read) => match read.frame(heard_secs, manual_ms.unwrap_or(0.0)) {
                ReadThroughFrame::Playing { count, bar } => Frame::ReadThrough { count, bar },
                ReadThroughFrame::Over => Frame::Ended,
            },
            Active::Run(run, pattern) => {
                // The player already accounts for the output delay, so only a calibrated one is left.
                let latency = match manual_ms {
                    Some(ms) => Latency { ms, source: Source::Manual },
                    None => Latency { ms: 0.0, source: Source::Unknown },
                };
                match run.frame(heard_secs, latency.ms) {
                    RunFrame::Playing { count, tick } => Frame::Playing { count, tick },
                    RunFrame::Over => {
                        let hands = run.finish(latency.ms);
                        let percent = practice::percent(&hands);
                        let results = [Hand::Left, Hand::Right].into_iter().zip(hands);
                        let columns = results
                            .filter_map(|(hand, r)| Some(column(run.lesson(), *pattern, hand, &r?)))
                            .collect();
                        let latency = practice::latency_text(latency);
                        Frame::Done { report: Report {
                            columns,
                            latency,
                            verdict: percent.map(practice::verdict),
                            passed: percent.is_some_and(|p| p >= practice::PASS_PERCENT),
                        } }
                    }
                }
            }
            Active::Calibration(calibration) => match calibration.frame(heard_secs) {
                CalibrationFrame::Listening { click, taps } => Frame::Calibrating { click, taps },
                CalibrationFrame::Over => Frame::Calibrated { ms: calibration.finish() },
            },
        }
    }
}

#[derive(uniffi::Object, Default)]
pub struct Session {
    running: Mutex<Option<(Playback, Active)>>,
}

impl Session {
    /// `active` is given the length of the sound.
    fn run<S: Sound + 'static>(&self, sound: impl FnOnce(u32) -> S, active: impl FnOnce(f64) -> Active) -> bool {
        let mut running = self.running.lock().unwrap();
        // Close the old stream before opening a new one.
        *running = None;
        match Playback::start(sound) {
            Ok(playback) => {
                let active = active(playback.duration_secs());
                *running = Some((playback, active));
                true
            }
            Err(_) => false,
        }
    }
}

#[uniffi::export]
impl Session {
    #[uniffi::constructor]
    pub fn new() -> Arc<Session> {
        Arc::default()
    }

    /// `only` is the hand practised, 0 (left) or 1 (right), else both. `clicks_only` leaves the
    /// notes silent. `false` when no sound can be played.
    pub fn start(
        &self,
        shelf: Arc<Shelf>,
        name: String,
        bpm: u32,
        only: Option<u32>,
        clicks_only: bool,
    ) -> bool {
        let only = only.and_then(hand_at);
        let lesson = shelf.lesson(&name);
        let bpm = bpm.clamp(MIN_BPM as u32, MAX_BPM as u32) as f64;
        self.run(
            |sample_rate| Mix::lesson(&lesson, bpm, sample_rate, clicks_only),
            |sound_secs| Active::Run(Run::new(lesson.clone(), only, bpm, sound_secs), None),
        )
    }

    /// As `start`, a strumming pattern: it is tapped with hand 1.
    pub fn strum(&self, pattern: String, bpm: u32, clicks_only: bool) -> bool {
        let Some(pattern) = Pattern::named(&pattern) else { return false };
        let bpm = bpm.clamp(MIN_BPM as u32, MAX_BPM as u32) as f64;
        self.run(
            |sample_rate| pattern.mix(bpm, sample_rate, clicks_only),
            |sound_secs| Active::Run(Run::new(pattern.lesson(), Some(Hand::Right), bpm, sound_secs), Some(pattern)),
        )
    }

    /// Plays the lesson at its own tempo, to listen to. How long that takes in ms; `None` without sound.
    pub fn listen(&self, shelf: Arc<Shelf>, name: String) -> Option<u32> {
        let tempo = shelf.lesson(&name).tempo as u32;
        self.start(shelf, name, tempo, None, false).then_some(())?;
        let running = self.running.lock().unwrap();
        running.as_ref().map(|(playback, _)| (playback.duration_secs() * 1000.0) as u32)
    }

    /// Starts the read-through of a piece: with `notes` those of the hand `only`, or of both, sound too,
    /// else only the clicks. `false` when there is no such piece or no sound can be played.
    pub fn read_through(&self, shelf: Arc<Shelf>, name: String, bpm: u32, only: Option<u32>, notes: bool) -> bool {
        let Some(piece) = shelf.piece(&name) else { return false };
        let shown = only.and_then(hand_at).map_or(vec![Hand::Left, Hand::Right], |hand| vec![hand]);
        let hands = if notes { shown } else { vec![] };
        let bpm = bpm.clamp(MIN_BPM as u32, MAX_BPM as u32) as f64;
        self.run(
            |sample_rate| Mix::hands(&piece, bpm, sample_rate, &hands),
            |sound_secs| Active::ReadThrough(ReadThrough::new(piece.clone(), bpm, sound_secs)),
        )
    }

    pub fn calibrate(&self) -> bool {
        self.run(calibration_clicks, |secs| Active::Calibration(Calibration::new(secs)))
    }

    pub fn stop(&self) {
        *self.running.lock().unwrap() = None;
    }

    /// A tap of hand 0 (left) or 1 (right) made `age_ms` ago.
    pub fn tap(&self, hand: u32, age_ms: i64) {
        if let Some((playback, active)) = self.running.lock().unwrap().as_mut() {
            let heard = playback.heard_secs(Duration::from_millis(age_ms.max(0) as u64));
            active.tap(hand, heard);
        }
    }

    /// Call once a frame. The end of a run is reported once.
    pub fn frame(&self, manual_ms: Option<f64>) -> Frame {
        let mut running = self.running.lock().unwrap();
        let Some((playback, active)) = running.as_ref() else {
            return Frame::Idle;
        };
        let frame = if playback.failed() {
            Frame::Failed
        } else {
            active.frame(playback.heard_secs(Duration::ZERO), manual_ms)
        };
        if !matches!(frame, Frame::Playing { .. } | Frame::ReadThrough { .. } | Frame::Calibrating { .. }) {
            *running = None;
        }
        frame
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tapnotes_core::builtins;
    use tapnotes_core::practice::CALIBRATION_LEAD_SECS;

    fn run() -> Active {
        Active::Run(Run::new(builtins::all()[4].clone(), None, 60.0, 10.0), None)
    }

    #[test]
    fn manual_delay_shifts_the_count_in_the_highlight_and_the_end() {
        let r = run();
        assert!(matches!(r.frame(3.1, None), Frame::Playing { count: None, tick: Some(_) }));
        assert!(matches!(r.frame(3.1, Some(200.0)), Frame::Playing { count: Some(1), tick: None }));
        assert!(matches!(r.frame(10.6, None), Frame::Done { .. }));
        assert!(matches!(r.frame(10.6, Some(200.0)), Frame::Playing { .. }));
    }

    #[test]
    fn manual_delay_is_taken_off_taps() {
        let mut r = run();
        r.tap(1, 3.080);
        r.tap(7, 3.0); // ignored
        let Frame::Done { report } = r.frame(20.0, Some(80.0)) else { panic!("not done") };
        assert_eq!(report.columns[1].offsets[0], "0");
    }

    #[test]
    fn a_piece_tells_its_bar_and_ends_without_a_report() {
        // 60 BPM: a count-in of 3 s, then 4 s for each bar.
        let piece = Shelf::new(None, None, None).piece("Khúc hoan ca").unwrap();
        let mut r = Active::ReadThrough(ReadThrough::new(piece, 60.0, 67.5));
        r.tap(1, 3.0); // there is nothing to tap
        assert!(matches!(r.frame(0.5, None), Frame::ReadThrough { count: Some(3), bar: 0 }));
        assert!(matches!(r.frame(7.1, None), Frame::ReadThrough { count: None, bar: 1 }));
        assert!(matches!(r.frame(7.1, Some(200.0)), Frame::ReadThrough { count: None, bar: 0 }));
        assert!(matches!(r.frame(68.1, None), Frame::Ended));
    }

    #[test]
    fn what_is_no_piece_does_not_run() {
        let (session, shelf) = (Session::new(), Shelf::new(None, None, None));
        // A Built-in lesson is not for Sight-reading.
        let built_in = shelf.lesson("").name;
        assert!(!session.read_through(shelf, built_in, 60, None, false));
        assert!(matches!(session.frame(None), Frame::Idle));
    }

    #[test]
    fn calibration_takes_either_hand_and_no_delay() {
        let mut c = Active::Calibration(Calibration::new(9.0));
        for i in 0..8u32 {
            c.tap(i % 2, CALIBRATION_LEAD_SECS + i as f64 * 0.75 + 0.08);
        }
        c.tap(7, CALIBRATION_LEAD_SECS); // ignored
        assert!(matches!(c.frame(9.5, Some(200.0)), Frame::Calibrating { click: 12, taps: 8 }));
        assert!(matches!(c.frame(9.6, Some(200.0)), Frame::Calibrated { ms: Some(ms) } if (ms - 80.0).abs() < 1e-6));
    }

    #[test]
    fn idle_session_ignores_taps_and_stop() {
        let s = Session::new();
        s.tap(0, -5);
        s.tap(7, 0);
        s.stop();
        assert!(matches!(s.frame(None), Frame::Idle));
    }
}
