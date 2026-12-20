//! One run at a time: a lesson, or the clicks of a calibration.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use tapnotes_core::practice::{CALIBRATION_CLICKS, CALIBRATION_GAP_SECS, CALIBRATION_LEAD_SECS, CALIBRATION_WARMUP};
use tapnotes_core::audio::Playback;
use tapnotes_core::clock::{MAX_BPM, MIN_BPM, TICKS_PER_QUARTER};
use tapnotes_core::lesson::{Hand, Lesson};
use tapnotes_core::practice::{self, Latency, Source};
use tapnotes_core::render::{COUNT_IN_BEATS, calibration_clicks, render};
use tapnotes_core::tap::HandResult;

use crate::Shelf;

/// Kept running this long after the sound, for a late tap on the last note.
const TAIL_SECS: f64 = 0.5;

#[derive(uniffi::Enum)]
pub enum Frame {
    Idle,
    /// `count` is 3, 2, 1 while counting in; `tick` counts from the start of the lesson.
    Playing { count: Option<u32>, tick: Option<f64> },
    Done { report: Report },
    /// `click` counts the clicks heard, warm-up included; `taps` those on the clicks to tap.
    Calibrating { click: u32, taps: u32 },
    Calibrated { ms: Option<f64> },
    Failed,
}

#[derive(uniffi::Record)]
pub struct Report {
    pub left: Column,
    pub right: Column,
    pub latency: String,
}

/// One hand's results: the paragraphs, then one entry per note.
#[derive(uniffi::Record)]
pub struct Column {
    pub lines: Vec<String>,
    pub offsets: Vec<String>,
}

fn column(hand: &HandResult) -> Column {
    Column {
        lines: practice::hand_lines(hand),
        offsets: hand.offsets_ms.iter().map(|&o| practice::offset_text(o)).collect(),
    }
}

/// A run without its sound: what was tapped, in seconds of the buffer as heard.
struct Take {
    /// `None` while calibrating.
    lesson: Option<Lesson>,
    bpm: f64,
    taps: [Vec<f64>; 2],
}

impl Take {
    fn new(lesson: Option<Lesson>, bpm: f64) -> Take {
        Take { lesson, bpm, taps: Default::default() }
    }

    fn tap(&mut self, hand: u32, heard_secs: f64) {
        if let Some(taps) = self.taps.get_mut(hand as usize) {
            taps.push(heard_secs);
        }
    }

    fn frame(&self, heard_secs: f64) -> Frame {
        if self.lesson.is_none() {
            let clicks = (CALIBRATION_WARMUP + CALIBRATION_CLICKS) as f64;
            let click = (heard_secs / CALIBRATION_GAP_SECS + 1.0).floor().clamp(0.0, clicks);
            // Half a gap of grace: a tap a little ahead of the first click still counts.
            let from = CALIBRATION_LEAD_SECS - CALIBRATION_GAP_SECS / 2.0;
            let taps = self.taps.iter().flatten().filter(|t| **t >= from).count();
            return Frame::Calibrating { click: click as u32, taps: taps as u32 };
        }
        let beats = heard_secs * self.bpm / 60.0 - COUNT_IN_BEATS as f64;
        let tick = beats * TICKS_PER_QUARTER as f64;
        let count = (tick < 0.0).then(|| ((-beats).ceil() as u32).min(COUNT_IN_BEATS));
        Frame::Playing { count, tick: (tick >= 0.0).then_some(tick) }
    }

    fn finish(&self, manual_ms: Option<f64>) -> Frame {
        let Some(lesson) = &self.lesson else {
            // Either half counts, from the first click that is there to be tapped.
            let taps: Vec<f64> = self.taps.iter().flatten()
                .map(|t| (t - CALIBRATION_LEAD_SECS) * 1000.0)
                .collect();
            return Frame::Calibrated { ms: practice::calibrate(&taps) };
        };
        // The player already accounts for the output delay, so only a calibrated one is left.
        let latency = match manual_ms {
            Some(ms) => Latency { ms, source: Source::Manual },
            None => Latency { ms: 0.0, source: Source::Unknown },
        };
        let start = COUNT_IN_BEATS as f64 * 60.0 / self.bpm;
        let [left, right] = [(Hand::Left, 0), (Hand::Right, 1)].map(|(hand, i)| {
            let taps: Vec<f64> =
                self.taps[i].iter().map(|t| (t - start) * 1000.0 - latency.ms).collect();
            let notes = practice::note_times_ms(lesson, hand, self.bpm);
            column(&practice::score(&notes, &taps, self.bpm))
        });
        Frame::Done { report: Report { left, right, latency: practice::latency_text(latency) } }
    }
}

#[derive(uniffi::Object, Default)]
pub struct Session {
    running: Mutex<Option<(Playback, Take)>>,
}

impl Session {
    fn run(&self, take: Take, samples: impl FnOnce(u32) -> Vec<f32>) -> bool {
        let mut running = self.running.lock().unwrap();
        // Close the old stream before opening a new one.
        *running = None;
        match Playback::start(samples) {
            Ok(playback) => {
                *running = Some((playback, take));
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

    /// `false` when no sound can be played.
    pub fn start(&self, shelf: Arc<Shelf>, name: String, bpm: u32) -> bool {
        let lesson = shelf.lesson(&name);
        let bpm = bpm.clamp(MIN_BPM as u32, MAX_BPM as u32) as f64;
        let take = Take::new(Some(lesson.clone()), bpm);
        self.run(take, |sample_rate| render(&lesson, bpm, sample_rate))
    }

    pub fn calibrate(&self) -> bool {
        self.run(Take::new(None, 0.0), calibration_clicks)
    }

    pub fn stop(&self) {
        *self.running.lock().unwrap() = None;
    }

    /// A tap of hand 0 (left) or 1 (right) made `age_ms` ago.
    pub fn tap(&self, hand: u32, age_ms: i64) {
        if let Some((playback, take)) = self.running.lock().unwrap().as_mut() {
            let heard = playback.heard_secs(Duration::from_millis(age_ms.max(0) as u64));
            take.tap(hand, heard);
        }
    }

    /// Call once a frame. The end of a run is reported once.
    pub fn frame(&self, manual_ms: Option<f64>) -> Frame {
        let mut running = self.running.lock().unwrap();
        let Some((playback, take)) = running.as_ref() else {
            return Frame::Idle;
        };
        let heard = playback.heard_secs(Duration::ZERO);
        let frame = if playback.failed() {
            Frame::Failed
        } else if heard > playback.duration_secs() + TAIL_SECS {
            take.finish(manual_ms)
        } else {
            return take.frame(heard);
        };
        *running = None;
        frame
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tapnotes_core::builtins;

    fn take() -> Take {
        Take::new(Some(builtins::all()[0].clone()), 60.0)
    }

    #[test]
    fn counts_in_then_plays() {
        let t = take();
        assert!(matches!(t.frame(0.5), Frame::Playing { count: Some(3), tick: None }));
        assert!(matches!(t.frame(2.5), Frame::Playing { count: Some(1), tick: None }));
        assert!(matches!(t.frame(3.0), Frame::Playing { count: None, tick: Some(x) } if x == 0.0));
    }

    #[test]
    fn manual_latency_is_taken_off_taps() {
        let mut t = take();
        t.tap(1, 3.080);
        t.tap(7, 3.0);
        let Frame::Done { report } = t.finish(Some(80.0)) else { panic!("not done") };
        assert_eq!(report.right.offsets[0], "0");
    }

    #[test]
    fn calibration_takes_either_hand() {
        let mut t = Take::new(None, 0.0);
        for i in 0..8u32 {
            t.tap(i % 2, CALIBRATION_LEAD_SECS + i as f64 * 0.75 + 0.08);
        }
        assert!(matches!(t.finish(None), Frame::Calibrated { ms: Some(ms) } if (ms - 80.0).abs() < 1e-6));
    }

    #[test]
    fn calibration_reports_clicks_heard_and_taps_counted() {
        let mut t = Take::new(None, 0.0);
        t.tap(0, 0.8); // while listening: not counted
        t.tap(1, CALIBRATION_LEAD_SECS + 0.1);
        assert!(matches!(t.frame(0.0), Frame::Calibrating { click: 1, taps: 1 }));
        assert!(matches!(t.frame(3.1), Frame::Calibrating { click: 5, taps: 1 }));
        assert!(matches!(t.frame(20.0), Frame::Calibrating { click: 12, .. }));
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
