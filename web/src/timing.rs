//! Turns event timestamps into audio time; the rules themselves live in `tapnotes_core::practice`.

pub use tapnotes_core::practice::{
    CALIBRATION_CLICKS, CALIBRATION_GAP_SECS, Latency, Source, calibrate, choose_latency,
    note_times_ms, score,
};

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
}
