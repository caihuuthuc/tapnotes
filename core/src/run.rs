//! One play-through of a lesson, and the calibration that measures the delay it takes off.
//! All `secs` count from the start of the sound buffer, by the adapter's clock.

use crate::clock::TICKS_PER_QUARTER;
use crate::lesson::{Hand, Lesson};
use crate::practice::{
    CALIBRATION_CLICKS, CALIBRATION_GAP_SECS, CALIBRATION_LEAD_SECS, CALIBRATION_WARMUP, calibrate,
    note_times_ms, score,
};
use crate::render::COUNT_IN_BEATS;
use crate::tap::HandResult;

/// The sound is followed by this much more, for a late tap on the last note.
const TAIL_SECS: f64 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RunFrame {
    /// `count` is 3, 2, 1 while counting in; `tick` counts from the start of the lesson.
    Playing { count: Option<u32>, tick: Option<f64> },
    Over,
}

pub struct Run {
    lesson: Lesson,
    bpm: f64,
    sound_secs: f64,
    /// Left, right.
    taps: [Vec<f64>; 2],
}

impl Run {
    /// `sound_secs` is the length of the rendered buffer.
    pub fn new(lesson: Lesson, bpm: f64, sound_secs: f64) -> Run {
        Run { lesson, bpm, sound_secs, taps: Default::default() }
    }

    /// `delay_ms` is the delay still to take off `secs`.
    pub fn frame(&self, secs: f64, delay_ms: f64) -> RunFrame {
        let heard = secs - delay_ms / 1000.0;
        if heard > self.sound_secs + TAIL_SECS {
            return RunFrame::Over;
        }
        let beats = heard * self.bpm / 60.0 - COUNT_IN_BEATS as f64;
        let tick = beats * TICKS_PER_QUARTER as f64;
        let count = (tick < 0.0).then(|| ((-beats).ceil() as u32).min(COUNT_IN_BEATS));
        RunFrame::Playing { count, tick: (tick >= 0.0).then_some(tick) }
    }

    /// A tap of hand 0 (left) or 1 (right); other hands are ignored.
    pub fn tap(&mut self, hand: usize, secs: f64) {
        if let Some(taps) = self.taps.get_mut(hand) {
            taps.push(secs);
        }
    }

    /// The results, left then right.
    pub fn finish(&self, delay_ms: f64) -> [HandResult; 2] {
        let start = COUNT_IN_BEATS as f64 * 60.0 / self.bpm;
        [(Hand::Left, 0), (Hand::Right, 1)].map(|(hand, i)| {
            let taps: Vec<f64> =
                self.taps[i].iter().map(|t| (t - start) * 1000.0 - delay_ms).collect();
            score(&note_times_ms(&self.lesson, hand, self.bpm), &taps, self.bpm)
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalibrationFrame {
    /// `click` counts the clicks heard, warm-up included; `taps` those on the clicks to tap.
    Listening { click: u32, taps: u32 },
    Over,
}

/// Tapping along to the clicks. It takes no delay: it measures it.
pub struct Calibration {
    sound_secs: f64,
    taps: Vec<f64>,
}

impl Calibration {
    /// `sound_secs` is the length of the rendered clicks.
    pub fn new(sound_secs: f64) -> Calibration {
        Calibration { sound_secs, taps: Vec::new() }
    }

    /// A tap of either hand.
    pub fn tap(&mut self, secs: f64) {
        self.taps.push(secs);
    }

    pub fn frame(&self, secs: f64) -> CalibrationFrame {
        if secs > self.sound_secs + TAIL_SECS {
            return CalibrationFrame::Over;
        }
        let clicks = (CALIBRATION_WARMUP + CALIBRATION_CLICKS) as f64;
        let click = (secs / CALIBRATION_GAP_SECS + 1.0).floor().clamp(0.0, clicks);
        // Half a gap of grace: a tap a little ahead of the first click still counts.
        let from = CALIBRATION_LEAD_SECS - CALIBRATION_GAP_SECS / 2.0;
        let taps = self.taps.iter().filter(|t| **t >= from).count();
        CalibrationFrame::Listening { click: click as u32, taps: taps as u32 }
    }

    /// The delay in ms; `None` when the taps do not give one.
    pub fn finish(&self) -> Option<f64> {
        // Counted from the first click that is there to be tapped.
        let taps: Vec<f64> =
            self.taps.iter().map(|t| (t - CALIBRATION_LEAD_SECS) * 1000.0).collect();
        calibrate(&taps)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builtins;

    fn run() -> Run {
        Run::new(builtins::all()[0].clone(), 60.0, 10.0)
    }

    fn playing(count: Option<u32>, tick: Option<f64>) -> RunFrame {
        RunFrame::Playing { count, tick }
    }

    #[test]
    fn counts_in_then_plays() {
        let r = run();
        assert_eq!(r.frame(-0.1, 0.0), playing(Some(3), None));
        assert_eq!(r.frame(0.5, 0.0), playing(Some(3), None));
        assert_eq!(r.frame(2.5, 0.0), playing(Some(1), None));
        assert_eq!(r.frame(3.0, 0.0), playing(None, Some(0.0)));
    }

    #[test]
    fn delay_shifts_the_count_in_and_the_highlight() {
        let r = run();
        assert_eq!(r.frame(1.1, 200.0), playing(Some(3), None));
        assert_eq!(r.frame(3.1, 200.0), playing(Some(1), None));
        assert_eq!(r.frame(4.2, 200.0), playing(None, Some(TICKS_PER_QUARTER as f64)));
    }

    #[test]
    fn is_over_once_the_tail_has_been_heard() {
        let r = run();
        assert_ne!(r.frame(10.5, 0.0), RunFrame::Over);
        assert_eq!(r.frame(10.6, 0.0), RunFrame::Over);
        assert_ne!(r.frame(10.6, 200.0), RunFrame::Over);
        assert_eq!(r.frame(10.8, 200.0), RunFrame::Over);
    }

    #[test]
    fn delay_is_taken_off_taps() {
        let mut r = run();
        r.tap(1, 3.080);
        r.tap(7, 3.0);
        let [left, right] = r.finish(80.0);
        assert!(right.offsets_ms[0].unwrap().abs() < 1e-6);
        assert_eq!((left.extra, right.extra), (0, 0));
    }

    #[test]
    fn calibration_measures_the_raw_delay() {
        let mut c = Calibration::new(9.0);
        for i in 0..8 {
            c.tap(CALIBRATION_LEAD_SECS + i as f64 * 0.75 + 0.08);
        }
        assert!((c.finish().unwrap() - 80.0).abs() < 1e-6);
    }

    #[test]
    fn calibration_reports_clicks_heard_and_taps_counted_until_over() {
        let listening = |click, taps| CalibrationFrame::Listening { click, taps };
        let mut c = Calibration::new(9.0);
        c.tap(0.8); // while listening: not counted
        c.tap(CALIBRATION_LEAD_SECS + 0.1);
        assert_eq!(c.frame(0.0), listening(1, 1));
        assert_eq!(c.frame(3.1), listening(5, 1));
        assert_eq!(c.frame(9.5), listening(12, 1));
        assert_eq!(c.frame(9.6), CalibrationFrame::Over);
    }
}
