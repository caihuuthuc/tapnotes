//! One run at a time: a lesson, or the clicks of a calibration.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use tapnotes_core::audio::Playback;
use tapnotes_core::clock::{MAX_BPM, MIN_BPM};
use tapnotes_core::lesson::Hand;
use tapnotes_core::practice::{self, Latency, Source};
use tapnotes_core::render::{calibration_clicks, render};
use tapnotes_core::run::{Calibration, CalibrationFrame, Run, RunFrame};
use tapnotes_core::tap::HandResult;

use crate::Shelf;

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

/// What is going on over the sound.
enum Active {
    Run(Run),
    Calibration(Calibration),
}

impl Active {
    fn tap(&mut self, hand: u32, heard_secs: f64) {
        // 0 is left, 1 is right; other integers are ignored.
        let Some(&hand) = [Hand::Left, Hand::Right].get(hand as usize) else {
            return;
        };
        match self {
            Active::Run(run) => run.tap(hand, heard_secs),
            Active::Calibration(calibration) => calibration.tap(heard_secs),
        }
    }

    /// `Done` and `Calibrated` end it.
    fn frame(&self, heard_secs: f64, manual_ms: Option<f64>) -> Frame {
        match self {
            Active::Run(run) => {
                // The player already accounts for the output delay, so only a calibrated one is left.
                let latency = match manual_ms {
                    Some(ms) => Latency { ms, source: Source::Manual },
                    None => Latency { ms: 0.0, source: Source::Unknown },
                };
                match run.frame(heard_secs, latency.ms) {
                    RunFrame::Playing { count, tick } => Frame::Playing { count, tick },
                    RunFrame::Over => {
                        let [left, right] = run.finish(latency.ms).map(|hand| column(&hand));
                        let latency = practice::latency_text(latency);
                        Frame::Done { report: Report { left, right, latency } }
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
    fn run(&self, samples: impl FnOnce(u32) -> Vec<f32>, active: impl FnOnce(f64) -> Active) -> bool {
        let mut running = self.running.lock().unwrap();
        // Close the old stream before opening a new one.
        *running = None;
        match Playback::start(samples) {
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

    /// `false` when no sound can be played.
    pub fn start(&self, shelf: Arc<Shelf>, name: String, bpm: u32) -> bool {
        let lesson = shelf.lesson(&name);
        let bpm = bpm.clamp(MIN_BPM as u32, MAX_BPM as u32) as f64;
        self.run(
            |sample_rate| render(&lesson, bpm, sample_rate),
            |sound_secs| Active::Run(Run::new(lesson.clone(), bpm, sound_secs)),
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
        if !matches!(frame, Frame::Playing { .. } | Frame::Calibrating { .. }) {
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
        Active::Run(Run::new(builtins::all()[0].clone(), 60.0, 10.0))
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
        assert_eq!(report.right.offsets[0], "0");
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
