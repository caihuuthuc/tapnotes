//! One play-through of a lesson, and the calibration that measures the delay it takes off.
//! All `secs` count from the start of the sound buffer, by the adapter's clock.

use crate::lesson::{Hand, Lesson};
use crate::practice::{
    CALIBRATION_CLICKS, CALIBRATION_GAP_SECS, CALIBRATION_LEAD_SECS, CALIBRATION_WARMUP, calibrate,
    note_times_ms, score,
};
use crate::tap::HandResult;

/// The sound is followed by this much more, for a late tap on the last note.
const TAIL_SECS: f64 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RunFrame {
    /// `count` is 3, 2, 1 while counting in, from 6 in 6/8; `tick` counts from the start of the lesson.
    Playing { count: Option<u32>, tick: Option<f64> },
    Over,
}

pub struct Run {
    lesson: Lesson,
    /// The hand practised; `None` for both. The other one still sounds but is not scored.
    only: Option<Hand>,
    bpm: f64,
    sound_secs: f64,
    /// Left, right.
    taps: [Vec<f64>; 2],
}

impl Run {
    /// `sound_secs` is the length of the rendered buffer.
    pub fn new(lesson: Lesson, only: Option<Hand>, bpm: f64, sound_secs: f64) -> Run {
        Run { lesson, only, bpm, sound_secs, taps: Default::default() }
    }

    pub fn lesson(&self) -> &Lesson {
        &self.lesson
    }

    pub fn only(&self) -> Option<Hand> {
        self.only
    }

    pub fn bpm(&self) -> f64 {
        self.bpm
    }

    /// `delay_ms` is the delay still to take off `secs`.
    pub fn frame(&self, secs: f64, delay_ms: f64) -> RunFrame {
        let heard = secs - delay_ms / 1000.0;
        if heard > self.sound_secs + TAIL_SECS {
            return RunFrame::Over;
        }
        let meter = self.lesson.meter;
        let tick = meter.transport(self.bpm, meter.count_in_secs(self.bpm)).tick_at(heard);
        let left = -tick / meter.count_ticks() as f64;
        let count = (tick < 0.0).then(|| (left.ceil() as u32).min(meter.count_in()));
        RunFrame::Playing { count, tick: (tick >= 0.0).then_some(tick) }
    }

    /// A tap of one hand.
    pub fn tap(&mut self, hand: Hand, secs: f64) {
        self.taps[hand as usize].push(secs);
    }

    /// The results, left then right; `None` for a hand that is not practised.
    pub fn finish(&self, delay_ms: f64) -> [Option<HandResult>; 2] {
        let meter = self.lesson.meter;
        let start = meter.count_in_secs(self.bpm);
        let click_ms = meter.click_secs(self.bpm) * 1000.0;
        [(Hand::Left, 0), (Hand::Right, 1)].map(|(hand, i)| {
            if self.only.is_some_and(|only| only != hand) {
                return None;
            }
            let taps: Vec<f64> =
                self.taps[i].iter().map(|t| (t - start) * 1000.0 - delay_ms).collect();
            Some(score(&note_times_ms(&self.lesson, hand, self.bpm), &taps, click_ms))
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadThroughFrame {
    /// `count` is as in `RunFrame`; `bar` is the one that is due, the first during the count-in.
    Playing { count: Option<u32>, bar: u32 },
    Over,
}

/// The read-through of a piece. It takes no taps and leaves no result.
pub struct ReadThrough(Run);

impl ReadThrough {
    /// `sound_secs` is the length of the sound.
    pub fn new(piece: Lesson, bpm: f64, sound_secs: f64) -> ReadThrough {
        ReadThrough(Run::new(piece, None, bpm, sound_secs))
    }

    /// `delay_ms` is the delay still to take off `secs`.
    pub fn frame(&self, secs: f64, delay_ms: f64) -> ReadThroughFrame {
        match self.0.frame(secs, delay_ms) {
            RunFrame::Playing { count, tick } => {
                let bar = (tick.unwrap_or(0.0) / self.0.lesson.bar_ticks() as f64) as u32;
                // The sound of the last note goes on past the last bar.
                ReadThroughFrame::Playing { count, bar: bar.min(self.0.lesson.bars as u32 - 1) }
            }
            RunFrame::Over => ReadThroughFrame::Over,
        }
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
    use crate::lesson::Meter;
    use crate::clock::TICKS_PER_QUARTER;
    use crate::{builtins, songs};

    fn run() -> Run {
        Run::new(builtins::all()[4].clone(), None, 60.0, 10.0)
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
    fn a_read_through_tells_the_bar_that_is_due_and_ends_with_nothing() {
        // 32 bars of 4/4 at 60 BPM: a count-in of 3 s, then 4 s for each bar.
        let mut long = songs::all()[0].clone();
        (long.left, long.right) = (vec![long.left; 4].concat(), vec![long.right; 4].concat());
        long.bars = 32;
        let sound_secs = 3.0 + 32.0 * 4.0 + 0.2;
        let r = ReadThrough::new(long, 60.0, sound_secs);
        let playing = |count, bar| ReadThroughFrame::Playing { count, bar };
        assert_eq!(r.frame(0.5, 0.0), playing(Some(3), 0));
        assert_eq!(r.frame(3.0, 0.0), playing(None, 0));
        // Marked as it begins: not before, not after.
        assert_eq!(r.frame(6.99, 0.0), playing(None, 0));
        assert_eq!(r.frame(7.01, 0.0), playing(None, 1));
        assert_eq!(r.frame(3.0 + 31.0 * 4.0 + 0.01, 0.0), playing(None, 31));
        // The last one stays until its sound has died away.
        assert_eq!(r.frame(sound_secs + 0.1, 0.0), playing(None, 31));
        assert_eq!(r.frame(sound_secs + 0.6, 0.0), ReadThroughFrame::Over);
        // What is heard later is marked later.
        assert_eq!(r.frame(7.1, 200.0), playing(None, 0));
        assert_eq!(r.frame(7.21, 200.0), playing(None, 1));
    }

    #[test]
    fn a_read_through_in_six_eight_goes_by_its_two_beats() {
        // 60 dotted quarters a minute: 2 s for the count-in from 6, and 2 s for each bar.
        let piece = builtins::all().into_iter().find(|l| l.meter == Meter(6) && l.bars > 1).unwrap();
        let r = ReadThrough::new(piece, 60.0, 60.0);
        let playing = |count, bar| ReadThroughFrame::Playing { count, bar };
        assert_eq!(r.frame(0.1, 0.0), playing(Some(6), 0));
        assert_eq!(r.frame(3.9, 0.0), playing(None, 0));
        assert_eq!(r.frame(4.1, 0.0), playing(None, 1));
    }

    #[test]
    fn delay_is_taken_off_taps() {
        let mut r = run();
        r.tap(Hand::Right, 3.080);
        let [Some(left), Some(right)] = r.finish(80.0) else { panic!("both hands are scored") };
        assert!(right.offsets_ms[0].unwrap().abs() < 1e-6);
        assert_eq!((left.extra, right.extra), (0, 0));
    }

    #[test]
    fn only_the_practised_hand_is_scored() {
        let run = |only| Run::new(builtins::all()[4].clone(), Some(only), 60.0, 10.0);
        let mut r = run(Hand::Right);
        r.tap(Hand::Left, 3.0);
        r.tap(Hand::Right, 3.0);
        let [None, Some(right)] = r.finish(0.0) else { panic!("only the right hand is scored") };
        assert_eq!((right.missed(), right.extra), (7, 0));
        assert!(matches!(run(Hand::Left).finish(0.0), [Some(_), None]));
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
