//! Plays the sounds of a Lecture through Web Audio, one at a time.

use std::cell::RefCell;
use std::time::Duration;

use leptos::prelude::*;
use tapnotes_core::lecture::{Held, Sound};
use wasm_bindgen::JsValue;
use web_sys::{AudioBufferSourceNode, AudioContext};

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

/// How often it is looked up which keys are down, and whether the sound is over.
const LOOK_EVERY: Duration = Duration::from_millis(25);

/// Starts `sound` and gives its source, its length in seconds, and what tells how many of them were heard.
/// Must be called straight from a click handler: iOS only unlocks audio there.
fn start(sound: &Sound) -> Result<(AudioBufferSourceNode, f64, impl Fn() -> f64 + 'static), JsValue> {
    let ctx = context()?;
    let _ = ctx.resume()?;
    let samples = sound.samples(ctx.sample_rate() as u32);
    let buffer = ctx.create_buffer(1, samples.len() as u32, ctx.sample_rate())?;
    buffer.copy_to_channel(&samples, 0)?;
    let source = ctx.create_buffer_source()?;
    source.set_buffer(Some(&buffer));
    source.connect_with_audio_node(&ctx.destination())?;
    source.start()?;
    let from = ctx.current_time();
    // Not in web-sys. A Bluetooth speaker may be a quarter of a second behind; it is known only once sound is out.
    let latency = |ctx: &AudioContext| {
        js_sys::Reflect::get(ctx, &"outputLatency".into()).ok().and_then(|l| l.as_f64()).unwrap_or(0.0)
    };
    Ok((source, buffer.duration(), move || ctx.current_time() - from - latency(&ctx)))
}

/// Which `Nghe` of a page a sound belongs to.
#[derive(Clone, Copy, PartialEq)]
pub enum Place {
    Section(usize),
    Passage(usize),
}

struct Playing {
    source: AudioBufferSourceNode,
    /// Shows the keys and waits for the end.
    timer: Option<IntervalHandle>,
}

/// What sounds on a page. It stops when the page is gone.
#[derive(Clone, Copy)]
pub struct Speaker {
    at: RwSignal<Option<Place>>,
    /// The keys that are down in what sounds.
    held: RwSignal<Held>,
    /// The last sound could not be played.
    failed: RwSignal<bool>,
    playing: StoredValue<Option<Playing>, LocalStorage>,
}

impl Speaker {
    pub fn new() -> Speaker {
        let speaker = Speaker {
            at: RwSignal::new(None),
            held: RwSignal::default(),
            failed: RwSignal::new(false),
            playing: StoredValue::new_local(None),
        };
        on_cleanup(move || speaker.silence());
        speaker
    }

    /// Ends the sound and its timer.
    fn silence(self) {
        if let Some(playing) = self.playing.try_update_value(Option::take).flatten() {
            let node: &web_sys::AudioScheduledSourceNode = playing.source.as_ref();
            let _ = node.stop();
            if let Some(timer) = playing.timer {
                timer.clear();
            }
        }
    }

    pub fn stop(self) {
        self.silence();
        self.at.set(None);
        self.held.set(Held::default());
    }

    /// The keys that are down in the sound of `place`.
    pub fn held(self, place: Place) -> Held {
        if self.at.get() == Some(place) { self.held.get() } else { Held::default() }
    }

    fn play(self, place: Place, sound: &Sound) {
        self.stop();
        let Ok((source, secs, passed)) = start(sound) else {
            self.failed.set(true);
            return;
        };
        self.failed.set(false);
        let sound = sound.clone();
        let look = move || {
            let now = passed();
            if now >= secs {
                self.stop();
                return;
            }
            let held = sound.held_at(now);
            if self.held.with_untracked(|h| *h != held) {
                self.held.set(held);
            }
        };
        let timer = set_interval_with_handle(look, LOOK_EVERY).ok();
        self.playing.set_value(Some(Playing { source, timer }));
        self.at.set(Some(place));
    }

    /// The button that plays `sound`, and stops it while it sounds.
    pub fn button(self, place: Place, sound: Sound) -> impl IntoView {
        let sounding = move || self.at.get() == Some(place);
        let press = move |_| {
            if self.at.get_untracked() == Some(place) { self.stop() } else { self.play(place, &sound) }
        };
        view! {
            <button class="listen" class:sounding=sounding on:click=press>
                {move || if sounding() { "■ Dừng" } else { "▶ Nghe" }}
            </button>
        }
    }

    pub fn notice(self) -> impl IntoView {
        move || {
            self.failed.get().then(|| view! {
                <p class="notice" role="alert">"Máy không phát được tiếng. Kiểm tra loa hoặc tai nghe rồi bấm Nghe lại."</p>
            })
        }
    }
}
