//! Musical time on top of audio-stream time.
//!
//! "secs" is always audio-stream time: frames played divided by the sample rate.

pub const TICKS_PER_QUARTER: u32 = 12;
pub const MIN_BPM: f64 = 40.0;
pub const MAX_BPM: f64 = 200.0;

/// Maps stream seconds to ticks at a fixed tempo.
#[derive(Clone, Debug)]
pub struct Transport {
    bpm: f64,
    beat_ticks: u32,
    anchor_secs: f64,
}

impl Transport {
    /// `bpm` counts beats of `beat_ticks`. Tick 0 falls at `start_secs`.
    pub fn new(bpm: f64, beat_ticks: u32, start_secs: f64) -> Transport {
        Transport {
            bpm: clamp_bpm(bpm),
            beat_ticks,
            anchor_secs: start_secs,
        }
    }

    pub fn bpm(&self) -> f64 {
        self.bpm
    }

    pub fn tick_at(&self, secs: f64) -> f64 {
        (secs - self.anchor_secs) * self.ticks_per_sec()
    }

    pub fn secs_at(&self, tick: f64) -> f64 {
        self.anchor_secs + tick / self.ticks_per_sec()
    }

    fn ticks_per_sec(&self) -> f64 {
        self.bpm / 60.0 * self.beat_ticks as f64
    }
}

fn clamp_bpm(bpm: f64) -> f64 {
    bpm.clamp(MIN_BPM, MAX_BPM)
}

#[cfg(test)]
mod tests {
    use super::*;
    const E: f64 = 1e-9;

    #[test]
    fn tick_zero_at_start() {
        assert!((Transport::new(120.0, TICKS_PER_QUARTER, 2.0).tick_at(2.0)).abs() < E);
    }

    #[test]
    fn quarter_is_twelve_ticks() {
        let t = Transport::new(120.0, TICKS_PER_QUARTER, 0.0);
        assert!((t.tick_at(0.5) - 12.0).abs() < E);
        assert!((t.secs_at(24.0) - 1.0).abs() < E);
    }

    #[test]
    fn bpm_is_clamped() {
        assert_eq!(Transport::new(300.0, TICKS_PER_QUARTER, 0.0).bpm(), 200.0);
        assert_eq!(Transport::new(10.0, TICKS_PER_QUARTER, 0.0).bpm(), 40.0);
    }
}
