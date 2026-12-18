//! Musical time on top of audio-stream time.
//!
//! "secs" is always audio-stream time: frames played divided by the sample rate.

pub const TICKS_PER_QUARTER: u32 = 12;
pub const MIN_BPM: f64 = 40.0;
pub const MAX_BPM: f64 = 200.0;

/// Maps stream seconds to ticks at a tempo that can change while running.
#[derive(Clone, Debug)]
pub struct Transport {
    bpm: f64,
    anchor_secs: f64,
    anchor_tick: f64,
}

impl Transport {
    /// Tick 0 falls at `start_secs`.
    pub fn new(bpm: f64, start_secs: f64) -> Transport {
        Transport {
            bpm: clamp_bpm(bpm),
            anchor_secs: start_secs,
            anchor_tick: 0.0,
        }
    }

    pub fn bpm(&self) -> f64 {
        self.bpm
    }

    pub fn tick_at(&self, secs: f64) -> f64 {
        self.anchor_tick + (secs - self.anchor_secs) * self.ticks_per_sec()
    }

    pub fn secs_at(&self, tick: f64) -> f64 {
        self.anchor_secs + (tick - self.anchor_tick) / self.ticks_per_sec()
    }

    /// Changes tempo at `at_secs` without moving the position heard at that moment.
    pub fn set_bpm(&mut self, bpm: f64, at_secs: f64) {
        self.anchor_tick = self.tick_at(at_secs);
        self.anchor_secs = at_secs;
        self.bpm = clamp_bpm(bpm);
    }

    fn ticks_per_sec(&self) -> f64 {
        self.bpm / 60.0 * TICKS_PER_QUARTER as f64
    }
}

fn clamp_bpm(bpm: f64) -> f64 {
    bpm.clamp(MIN_BPM, MAX_BPM)
}

/// Signed distance in ms from `tick` to the nearest multiple of `grid_ticks`; negative is early.
pub fn offset_to_grid_ms(tick: f64, grid_ticks: u32, bpm: f64) -> f64 {
    let grid = grid_ticks as f64;
    let off_ticks = tick - (tick / grid).round() * grid;
    off_ticks * 60_000.0 / (bpm * TICKS_PER_QUARTER as f64)
}

#[cfg(test)]
mod tests {
    use super::*;
    const E: f64 = 1e-9;

    #[test]
    fn tick_zero_at_start() {
        assert!((Transport::new(120.0, 2.0).tick_at(2.0)).abs() < E);
    }

    #[test]
    fn quarter_is_twelve_ticks() {
        let t = Transport::new(120.0, 0.0);
        assert!((t.tick_at(0.5) - 12.0).abs() < E);
        assert!((t.secs_at(24.0) - 1.0).abs() < E);
    }

    #[test]
    fn set_bpm_keeps_position() {
        let mut t = Transport::new(60.0, 0.0);
        t.set_bpm(120.0, 1.0);
        assert!((t.tick_at(1.0) - 12.0).abs() < E);
        assert!((t.tick_at(1.5) - 24.0).abs() < E);
        assert!((t.secs_at(24.0) - 1.5).abs() < E);
    }

    #[test]
    fn bpm_is_clamped() {
        assert_eq!(Transport::new(300.0, 0.0).bpm(), 200.0);
        let mut t = Transport::new(10.0, 0.0);
        assert_eq!(t.bpm(), 40.0);
        t.set_bpm(500.0, 0.0);
        assert_eq!(t.bpm(), 200.0);
    }

    #[test]
    fn offset_sign_and_size() {
        // 60 BPM: one tick = 1000/12 ms, so 0.6 tick = 50 ms.
        assert!((offset_to_grid_ms(12.6, 12, 60.0) - 50.0).abs() < 1e-6);
        assert!((offset_to_grid_ms(11.4, 12, 60.0) + 50.0).abs() < 1e-6);
        assert!(offset_to_grid_ms(24.0, 12, 60.0).abs() < 1e-6);
    }
}
