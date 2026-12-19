//! Kotlin-facing wrapper around the core metronome.

use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tapnotes_core::audio::Engine;
use tapnotes_core::builtins;
use tapnotes_core::lesson::Hand;
use tapnotes_core::timeline::onsets;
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

/// One note or rest. `label` is the pitch name, empty for a rest.
#[derive(uniffi::Record)]
pub struct FfiNote {
    pub start: u32,
    pub ticks: u32,
    pub label: String,
}

#[derive(uniffi::Record)]
pub struct FfiLesson {
    pub name: String,
    pub beats: u32,
    pub bars: u32,
    pub bar_ticks: u32,
    pub left: Vec<FfiNote>,
    pub right: Vec<FfiNote>,
}

#[uniffi::export]
pub fn builtin_lessons() -> Vec<FfiLesson> {
    builtins::all()
        .iter()
        .map(|l| {
            let hand = |h| {
                onsets(l.hand(h))
                    .into_iter()
                    .map(|(start, pitch, ticks)| FfiNote {
                        start,
                        ticks,
                        label: pitch.map(|p| p.name_vi()).unwrap_or_default(),
                    })
                    .collect()
            };
            FfiLesson {
                name: l.name.clone(),
                beats: l.beats as u32,
                bars: l.bars as u32,
                bar_ticks: l.bar_ticks(),
                left: hand(Hand::Left),
                right: hand(Hand::Right),
            }
        })
        .collect()
}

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

    /// Plays built-in lesson `index` once, with clicks, from beat 0, replacing any running engine.
    pub fn start_lesson(&self, index: u32, bpm: f64) -> Result<(), FfiError> {
        let lessons = builtins::all();
        let lesson = lessons.get(index as usize).ok_or_else(|| FfiError::Audio {
            reason: format!("no lesson {index}"),
        })?;
        let mut slot = self.engine.lock().unwrap();
        // Close the old stream before opening a new one.
        *slot = None;
        let engine = Engine::start(Score::from_lesson(lesson, true), bpm, 0.2)
            .map_err(|e| FfiError::Audio { reason: e.to_string() })?;
        *slot = Some(engine);
        Ok(())
    }

    /// True once a lesson has played to its end.
    pub fn finished(&self) -> bool {
        self.engine.lock().unwrap().as_ref().is_some_and(|e| e.finished())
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

/// Called once from `MainActivity` before any audio: gives cpal the JavaVM and app Context.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_io_tapnotes_app_MainActivity_initAndroid(
    env: *mut jni::sys::JNIEnv,
    _class: jni::sys::jclass,
    context: jni::sys::jobject,
) {
    let mut env = unsafe { jni::EnvUnowned::from_raw(env) };
    let _ = env
        .with_env(|env| -> jni::errors::Result<()> {
            let ctx = unsafe { jni::objects::JObject::from_raw(env, context) };
            let global = env.new_global_ref(ctx)?;
            let vm = env.get_java_vm()?;
            // Both stay alive for the process lifetime; ndk_context never frees them.
            unsafe {
                ndk_context::initialize_android_context(
                    vm.get_raw().cast(),
                    global.into_raw().cast(),
                )
            };
            Ok(())
        })
        .into_outcome();
}
