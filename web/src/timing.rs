//! Turns event timestamps into milliseconds from the start of the lesson.

use tapnotes_core::clock::Transport;
use tapnotes_core::lesson::{Hand, Lesson};
use tapnotes_core::tap::{HandResult, match_taps, median};
use tapnotes_core::timeline::onsets;

const MAX_WINDOW_MS: f64 = 250.0;

pub const CALIBRATION_CLICKS: usize = 8;
pub const CALIBRATION_GAP_SECS: f64 = 0.75;
/// Too few matched taps say nothing about the device.
const CALIBRATION_MIN_TAPS: usize = 4;
/// How far ahead of its click a tap still counts. The rest of the gap is for late ones, so
/// that a large delay is not read as an early tap on the next click.
const CALIBRATION_EARLY_MS: f64 = 150.0;
/// A device cannot be this far ahead: it is a delay past the window, seen on a later click.
const CALIBRATION_LOWEST_MS: f64 = -100.0;

/// Relates the audio clock to the clock of event timestamps.
#[derive(Default)]
pub struct ClockSync {
    offset: Option<f64>,
    last_ctx: f64,
}

impl ClockSync {
    /// A reading of both clocks at the same moment. Readings of a clock that has not moved
    /// since the last one are dropped.
    pub fn add(&mut self, ctx_secs: f64, perf_ms: f64) {
        if ctx_secs > self.last_ctx {
            self.last_ctx = ctx_secs;
            // The audio clock moves in steps, so a reading can only be behind: keep the
            // largest offset. A median would sit half a step low and make taps look early.
            let offset = ctx_secs - perf_ms / 1000.0;
            self.offset = Some(self.offset.map_or(offset, |o| o.max(offset)));
        }
    }

    /// Audio time at an event timestamp; `None` until the audio clock has moved.
    pub fn audio_secs(&self, perf_ms: f64) -> Option<f64> {
        self.offset.map(|o| o + perf_ms / 1000.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Manual,
    Auto,
    Unknown,
}

#[derive(Clone, Copy, Debug)]
pub struct Latency {
    pub ms: f64,
    pub source: Source,
}

/// The delay to take off a tap: the calibrated one, else what the browser reports, else none.
pub fn choose_latency(
    manual_ms: Option<f64>,
    output_secs: Option<f64>,
    base_secs: Option<f64>,
) -> Latency {
    if let Some(ms) = manual_ms {
        return Latency { ms, source: Source::Manual };
    }
    // Without an output latency the browser has told us nothing worth showing as a number.
    match output_secs.filter(|o| o.is_finite() && *o > 0.0) {
        Some(out) => Latency { ms: (out + base_secs.unwrap_or(0.0)) * 1000.0, source: Source::Auto },
        None => Latency { ms: 0.0, source: Source::Unknown },
    }
}

/// When each note of `hand` is due, in ms from the start of the lesson.
pub fn note_times_ms(lesson: &Lesson, hand: Hand, bpm: f64) -> Vec<f64> {
    let transport = Transport::new(bpm, 0.0);
    onsets(lesson.hand(hand))
        .into_iter()
        .filter(|(_, pitch, _)| pitch.is_some())
        .map(|(tick, _, _)| transport.secs_at(tick as f64) * 1000.0)
        .collect()
}

/// Scores one hand. Taps before the lesson belong to the count-in and are ignored: nearer
/// to its last click (one beat early) than to the first beat, or more than a window early.
pub fn score(notes_ms: &[f64], taps_ms: &[f64], bpm: f64) -> HandResult {
    let from = -MAX_WINDOW_MS.min(30_000.0 / bpm);
    let taps: Vec<f64> = taps_ms.iter().copied().filter(|t| *t >= from).collect();
    match_taps(notes_ms, &taps, MAX_WINDOW_MS)
}

/// The device delay: the median offset of taps against the clicks. `taps_ms` counts from
/// the first click, with no delay taken off.
pub fn calibrate(taps_ms: &[f64]) -> Option<f64> {
    let gap_ms = CALIBRATION_GAP_SECS * 1000.0;
    // Matching windows are centred, so match against the middle of each click's window.
    let shift = gap_ms / 2.0 - CALIBRATION_EARLY_MS;
    let middles: Vec<f64> =
        (0..CALIBRATION_CLICKS).map(|i| i as f64 * gap_ms + shift).collect();
    let matched = match_taps(&middles, taps_ms, gap_ms / 2.0);
    let first_missed = matched.offsets_ms[0].is_none();
    let offsets: Vec<f64> = matched.offsets_ms.into_iter().flatten().map(|o| o + shift).collect();
    // No tap for the first click but one past the last click's window: every tap is a whole
    // click or more behind, and the offsets above are measured against the wrong clicks.
    let past_the_end = CALIBRATION_CLICKS as f64 * gap_ms - CALIBRATION_EARLY_MS;
    let shifted = first_missed && taps_ms.iter().any(|t| *t >= past_the_end);
    if offsets.len() < CALIBRATION_MIN_TAPS || shifted {
        return None;
    }
    median(&offsets).filter(|ms| *ms >= CALIBRATION_LOWEST_MS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_sync_takes_the_freshest_reading_and_ignores_a_stalled_clock() {
        let mut c = ClockSync::default();
        assert_eq!(c.audio_secs(0.0), None);
        c.add(0.0, 500.0); // context not running yet
        c.add(0.0, 516.0);
        c.add(1.0, 2000.0);
        c.add(1.0, 2200.0); // stalled
        c.add(1.5, 2500.0);
        // The audio clock moves in steps: these three readings are 12 ms old.
        c.add(1.6, 2612.0);
        c.add(1.7, 2712.0);
        c.add(1.8, 2812.0);
        assert!((c.audio_secs(3000.0).unwrap() - 2.0).abs() < 1e-9);
    }

    #[test]
    fn manual_latency_replaces_the_reported_one() {
        let l = choose_latency(Some(120.0), Some(0.04), Some(0.01));
        assert_eq!((l.ms, l.source), (120.0, Source::Manual));
        let l = choose_latency(None, Some(0.04), Some(0.01));
        assert!((l.ms - 50.0).abs() < 1e-9 && l.source == Source::Auto);
    }

    #[test]
    fn missing_or_zero_output_latency_is_unknown() {
        for output in [None, Some(0.0), Some(f64::NAN)] {
            let l = choose_latency(None, output, Some(0.01));
            assert_eq!((l.ms, l.source), (0.0, Source::Unknown));
        }
    }

    #[test]
    fn count_in_taps_are_not_extra() {
        let r = score(&[0.0, 1000.0], &[-2000.0, -1000.0, 5.0, 995.0], 60.0);
        assert_eq!((r.extra, r.missed()), (0, 0));
    }

    #[test]
    fn note_times_skip_rests() {
        let lesson = &tapnotes_core::builtins::all()[3]; // quarter, quarter rest, ...
        let t = note_times_ms(lesson, Hand::Right, 60.0);
        assert_eq!(&t[..2], &[0.0, 2000.0]);
    }

    #[test]
    fn calibration_is_the_median_offset() {
        let taps: Vec<f64> =
            (0..8).map(|i| i as f64 * 750.0 + if i == 0 { 300.0 } else { 80.0 }).collect();
        assert_eq!(calibrate(&taps), Some(80.0));
    }

    #[test]
    fn too_few_taps_give_no_value() {
        assert_eq!(calibrate(&[80.0, 830.0, 1580.0]), None);
        assert_eq!(calibrate(&[]), None);
    }

    #[test]
    fn late_count_in_taps_are_not_extra_at_a_fast_tempo() {
        // 200 BPM: the last count-in click is at -300 ms.
        let r = score(&[0.0, 300.0], &[-200.0, 0.0, 300.0], 200.0);
        assert_eq!((r.extra, r.offsets_ms), (0, vec![Some(0.0), Some(0.0)]));
    }

    #[test]
    fn taps_during_leading_rests_are_extra() {
        let r = score(&[2000.0], &[0.0, 2000.0], 60.0);
        assert_eq!(r.extra, 1);
    }

    #[test]
    fn calibration_measures_a_large_delay_as_positive() {
        let taps: Vec<f64> = (0..8).map(|i| i as f64 * 750.0 + 450.0).collect();
        assert_eq!(calibrate(&taps), Some(450.0));
    }

    #[test]
    fn a_delay_too_large_to_measure_is_not_read_as_an_early_tap() {
        let taps: Vec<f64> = (0..8).map(|i| i as f64 * 750.0 + 623.0).collect();
        assert_eq!(calibrate(&taps), None);
    }

    #[test]
    fn a_delay_of_more_than_one_click_is_refused() {
        for delay in [680.0, 800.0, 950.0] {
            // Recording stops half a second after the last click's gap.
            let taps: Vec<f64> =
                (0..8).map(|i| i as f64 * 750.0 + delay).filter(|t| *t < 6500.0).collect();
            assert_eq!(calibrate(&taps), None, "delay {delay}");
        }
    }

    #[test]
    fn missing_the_first_click_still_measures() {
        let taps: Vec<f64> = (1..8).map(|i| i as f64 * 750.0 + 80.0).collect();
        assert_eq!(calibrate(&taps), Some(80.0));
    }
}
