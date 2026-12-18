//! Kotlin-facing wrapper around the core metronome.

use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tapnotes_core::audio::Engine;
use tapnotes_core::schedule::Score;
use tapnotes_core::clock::{TICKS_PER_QUARTER, offset_to_grid_ms};

uniffi::setup_scaffolding!();

#[derive(Debug, uniffi::Error)]
pub enum FfiError {
    Audio { reason: String },
}

impl fmt::Display for FfiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FfiError::Audio { reason } => write!(f, "{reason}"),
        }
    }
}

impl std::error::Error for FfiError {}

#[derive(uniffi::Object)]
pub struct Metronome {
    engine: Mutex<Option<Engine>>,
}

#[uniffi::export]
impl Metronome {
    #[uniffi::constructor]
    pub fn new() -> Arc<Metronome> {
        Arc::new(Metronome {
            engine: Mutex::new(None),
        })
    }

    /// Starts from beat 0, replacing any running engine.
    pub fn start(&self, bpm: f64) -> Result<(), FfiError> {
        let mut slot = self.engine.lock().unwrap();
        // Close the old stream before opening a new one.
        *slot = None;
        let engine = Engine::start(Score::metronome(4), bpm, 0.2).map_err(|e| FfiError::Audio {
            reason: e.to_string(),
        })?;
        *slot = Some(engine);
        Ok(())
    }

    pub fn stop(&self) {
        *self.engine.lock().unwrap() = None;
    }

    pub fn set_bpm(&self, bpm: f64) {
        if let Some(engine) = self.engine.lock().unwrap().as_ref() {
            engine.set_bpm(bpm);
        }
    }

    /// The tick heard now, or NaN when stopped. Ticks are negative before beat 0.
    pub fn now_tick(&self) -> f64 {
        self.engine
            .lock()
            .unwrap()
            .as_ref()
            .map_or(f64::NAN, |e| e.now_tick())
    }

    /// Signed ms from a tap made `age_ms` ago to the nearest beat; NaN when stopped.
    pub fn tap_offset_ms(&self, age_ms: i64) -> f64 {
        let slot = self.engine.lock().unwrap();
        let Some(engine) = slot.as_ref() else {
            return f64::NAN;
        };
        let age = Duration::from_millis(age_ms.max(0) as u64);
        let now = Instant::now();
        let host = now.checked_sub(age).unwrap_or(now);
        offset_to_grid_ms(engine.tick_at_host(host), TICKS_PER_QUARTER, engine.bpm())
    }

    pub fn output_latency_ms(&self) -> f64 {
        self.engine
            .lock()
            .unwrap()
            .as_ref()
            .map_or(0.0, |e| e.output_latency().as_secs_f64() * 1000.0)
    }

    pub fn failed(&self) -> bool {
        self.engine
            .lock()
            .unwrap()
            .as_ref()
            .is_some_and(|e| e.failed())
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tap_while_stopped_is_nan() {
        let m = Metronome::new();
        assert!(m.tap_offset_ms(0).is_nan());
        assert!(m.now_tick().is_nan());
        m.stop();
        m.stop(); // stopping twice is fine
    }

    #[test]
    fn start_twice_keeps_one_engine() {
        let m = Metronome::new();
        if m.start(100.0).is_err() {
            return; // no audio device on this machine
        }
        m.start(120.0).unwrap();
        assert!(!m.now_tick().is_nan());
        m.stop();
        assert!(m.now_tick().is_nan());
    }
}
