//! Plays a rendered lesson through Web Audio.

use std::cell::RefCell;

use tapnotes_core::lesson::Lesson;
use tapnotes_core::render::render;
use tapnotes_core::synth::click;
use wasm_bindgen::JsValue;
use web_sys::{AudioBufferSourceNode, AudioContext};

use crate::timing::{CALIBRATION_CLICKS, CALIBRATION_GAP_SECS};

thread_local! {
    /// One per page: browsers limit how many may exist.
    static CONTEXT: RefCell<Option<AudioContext>> = const { RefCell::new(None) };
}

fn context() -> Result<AudioContext, JsValue> {
    CONTEXT.with_borrow_mut(|slot| {
        if slot.is_none() {
            play_when_silenced();
            *slot = Some(AudioContext::new()?);
        }
        Ok(slot.clone().expect("just filled"))
    })
}

/// iOS mutes Web Audio with the ringer switch unless the page says it is playback.
/// Browsers without `navigator.audioSession` are left alone.
fn play_when_silenced() {
    let Some(window) = web_sys::window() else { return };
    if let Ok(session) = js_sys::Reflect::get(&window.navigator(), &"audioSession".into())
        && session.is_object()
    {
        let _ = js_sys::Reflect::set(&session, &"type".into(), &"playback".into());
    }
}

/// A lesson scheduled on the audio clock.
pub struct Player {
    ctx: AudioContext,
    source: AudioBufferSourceNode,
    start_at: f64,
    duration: f64,
}

impl Player {
    /// Must be called straight from a tap handler: iOS only unlocks audio there.
    pub fn start(lesson: &Lesson, bpm: f64) -> Result<Player, JsValue> {
        let ctx = context()?;
        let _ = ctx.resume()?;
        let samples = render(lesson, bpm, ctx.sample_rate() as u32);
        Player::play(ctx, &samples)
    }

    /// The calibration clicks, evenly spaced, the first at `start_at`. Same rule as `start`.
    pub fn start_clicks() -> Result<Player, JsValue> {
        let ctx = context()?;
        let _ = ctx.resume()?;
        let sr = ctx.sample_rate();
        let gap = (CALIBRATION_GAP_SECS * sr as f64) as usize;
        let one = click(false, sr as u32);
        let mut samples = vec![0.0f32; gap * CALIBRATION_CLICKS];
        for beat in samples.chunks_mut(gap) {
            beat[..one.len()].copy_from_slice(&one);
        }
        Player::play(ctx, &samples)
    }

    fn play(ctx: AudioContext, samples: &[f32]) -> Result<Player, JsValue> {
        let buffer = ctx.create_buffer(1, samples.len() as u32, ctx.sample_rate())?;
        buffer.copy_to_channel(samples, 0)?;
        let source = ctx.create_buffer_source()?;
        source.set_buffer(Some(&buffer));
        source.connect_with_audio_node(&ctx.destination())?;
        let start_at = ctx.current_time() + 0.1;
        source.start_with_when(start_at)?;
        Ok(Player { ctx, source, start_at, duration: buffer.duration() })
    }

    /// The audio clock, in seconds.
    pub fn now(&self) -> f64 {
        self.ctx.current_time()
    }

    /// Audio time of the first count-in click.
    pub fn start_at(&self) -> f64 {
        self.start_at
    }

    pub fn duration(&self) -> f64 {
        self.duration
    }

    pub fn stop(&self) {
        let node: &web_sys::AudioScheduledSourceNode = self.source.as_ref();
        let _ = node.stop();
    }

    pub fn reported_latency(&self) -> (Option<f64>, Option<f64>) {
        latency_of(&self.ctx)
    }
}

/// `(outputLatency, baseLatency)` in seconds, where the browser reports them.
fn latency_of(ctx: &AudioContext) -> (Option<f64>, Option<f64>) {
    let read = |key: &str| js_sys::Reflect::get(ctx, &key.into()).ok()?.as_f64();
    (read("outputLatency"), read("baseLatency"))
}

/// The same, once something has played; `None` before that.
pub fn context_latency() -> Option<(Option<f64>, Option<f64>)> {
    CONTEXT.with_borrow(|slot| slot.as_ref().map(latency_of))
}
