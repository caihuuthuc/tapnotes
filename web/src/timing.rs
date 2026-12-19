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

/// Relates the audio clock to the clock of event timestamps.
#[derive(Default)]
pub struct ClockSync {
    offsets: Vec<f64>,
    last_ctx: f64,
}

impl ClockSync {
    /// A reading of both clocks at the same moment. Readings of a clock that has not moved
    /// since the last one are dropped.
    pub fn add(&mut self, ctx_secs: f64, perf_ms: f64) {
        if ctx_secs > self.last_ctx {
            self.last_ctx = ctx_secs;
            self.offsets.push(ctx_secs - perf_ms / 1000.0);
        }
    }

    /// Audio time at an event timestamp; `None` until the audio clock has moved.
    pub fn audio_secs(&self, perf_ms: f64) -> Option<f64> {
        median(&self.offsets).map(|o| o + perf_ms / 1000.0)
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

/// Scores one hand. Taps before the first note's window belong to the count-in and are ignored.
pub fn score(notes_ms: &[f64], taps_ms: &[f64]) -> HandResult {
    let from = notes_ms.first().copied().unwrap_or(0.0) - MAX_WINDOW_MS;
    let taps: Vec<f64> = taps_ms.iter().copied().filter(|t| *t >= from).collect();
    match_taps(notes_ms, &taps, MAX_WINDOW_MS)
}

/// The device delay: the median offset of taps against the clicks. `taps_ms` counts from
/// the first click, with no delay taken off.
pub fn calibrate(taps_ms: &[f64]) -> Option<f64> {
    let gap_ms = CALIBRATION_GAP_SECS * 1000.0;
    let clicks: Vec<f64> = (0..CALIBRATION_CLICKS).map(|i| i as f64 * gap_ms).collect();
    // Half the gap: the widest window that keeps the clicks apart.
    let matched = match_taps(&clicks, taps_ms, gap_ms / 2.0);
    let offsets: Vec<f64> = matched.offsets_ms.into_iter().flatten().collect();
    if offsets.len() < CALIBRATION_MIN_TAPS { None } else { median(&offsets) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_sync_uses_the_median_and_ignores_a_stalled_clock() {
        let mut c = ClockSync::default();
        assert_eq!(c.audio_secs(0.0), None);
        c.add(0.0, 500.0); // context not running yet
        c.add(0.0, 516.0);
        c.add(1.0, 2000.0);
        c.add(1.0, 2200.0); // stalled
        c.add(1.5, 2500.0);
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
        let r = score(&[0.0, 1000.0], &[-2000.0, -1000.0, 5.0, 995.0]);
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
}
