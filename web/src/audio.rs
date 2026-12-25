//! Plays the sounds of a Lecture through Web Audio, one at a time.

use std::cell::RefCell;
use std::time::Duration;

use leptos::prelude::*;
use tapnotes_core::lecture::Sound;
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

/// Starts `sound` and gives its source and its length in seconds. Must be called straight from a
/// click handler: iOS only unlocks audio there.
fn start(sound: &Sound) -> Result<(AudioBufferSourceNode, f64), JsValue> {
    let ctx = context()?;
    let _ = ctx.resume()?;
    let samples = sound.samples(ctx.sample_rate() as u32);
    let buffer = ctx.create_buffer(1, samples.len() as u32, ctx.sample_rate())?;
    buffer.copy_to_channel(&samples, 0)?;
    let source = ctx.create_buffer_source()?;
    source.set_buffer(Some(&buffer));
    source.connect_with_audio_node(&ctx.destination())?;
    source.start()?;
    Ok((source, buffer.duration()))
}

/// Which `Nghe` of a page a sound belongs to.
#[derive(Clone, Copy, PartialEq)]
pub enum Place {
    Section(usize),
    Passage(usize),
}

struct Playing {
    source: AudioBufferSourceNode,
    ends: Option<TimeoutHandle>,
}

/// What sounds on a page. It stops when the page is gone.
#[derive(Clone, Copy)]
pub struct Speaker {
    at: RwSignal<Option<Place>>,
    /// The last sound could not be played.
    failed: RwSignal<bool>,
    playing: StoredValue<Option<Playing>, LocalStorage>,
}

impl Speaker {
    pub fn new() -> Speaker {
        let speaker =
            Speaker { at: RwSignal::new(None), failed: RwSignal::new(false), playing: StoredValue::new_local(None) };
        on_cleanup(move || speaker.silence());
        speaker
    }

    /// Ends the sound and the timer waiting for its end.
    fn silence(self) {
        if let Some(playing) = self.playing.try_update_value(Option::take).flatten() {
            let node: &web_sys::AudioScheduledSourceNode = playing.source.as_ref();
            let _ = node.stop();
            if let Some(timer) = playing.ends {
                timer.clear();
            }
        }
    }

    pub fn stop(self) {
        self.silence();
        self.at.set(None);
    }

    fn play(self, place: Place, sound: &Sound) {
        self.stop();
        let Ok((source, secs)) = start(sound) else {
            self.failed.set(true);
            return;
        };
        self.failed.set(false);
        let ends = set_timeout_with_handle(move || self.stop(), Duration::from_secs_f64(secs)).ok();
        self.playing.set_value(Some(Playing { source, ends }));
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
