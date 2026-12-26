//! Plays the sounds of a Lecture through Web Audio, one at a time.

use std::cell::RefCell;
use std::time::Duration;

use leptos::prelude::*;
use crate::icon::{self, icon};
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
fn start(sound: &Sound, speed: f64, repeat: bool) -> Result<(AudioBufferSourceNode, f64, impl Fn() -> f64 + 'static), JsValue> {
    let ctx = context()?;
    let _ = ctx.resume()?;
    let samples = sound.samples_at_speed(ctx.sample_rate() as u32, speed);
    let buffer = ctx.create_buffer(1, samples.len() as u32, ctx.sample_rate())?;
    buffer.copy_to_channel(&samples, 0)?;
    let source = ctx.create_buffer_source()?;
    source.set_loop(repeat);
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
    Example(usize),
}

struct Playing {
    source: AudioBufferSourceNode,
    sound: Sound,
    /// Shows the keys and waits for the end.
    timer: Option<IntervalHandle>,
}

/// What sounds on a page. It stops when the page is gone.
#[derive(Clone, Copy)]
pub struct Speaker {
    speed: RwSignal<f64>,
    repeat: RwSignal<bool>,
    elapsed: RwSignal<(f64, f64)>,
    at: RwSignal<Option<Place>>,
    /// The drawing whose key was tapped, while that key sounds.
    tapped: RwSignal<Option<usize>>,
    /// The keys that are down in what sounds.
    held: RwSignal<Held>,
    /// The last sound could not be played.
    failed: RwSignal<bool>,
    playing: StoredValue<Option<Playing>, LocalStorage>,
}

impl Speaker {
    pub fn new() -> Speaker {
        let speaker = Speaker {
            speed: RwSignal::new(1.0),
            repeat: RwSignal::new(false),
            elapsed: RwSignal::default(),
            at: RwSignal::new(None),
            tapped: RwSignal::new(None),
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
        self.tapped.set(None);
        self.held.set(Held::default());
    }

    /// The keys that are down in the sound of `place`.
    pub fn held(self, place: Place) -> Held {
        if self.at.get() == Some(place) { self.held.get() } else { Held::default() }
    }

    /// The drawing of `place` whose key sounds because it was tapped.
    pub fn tapped(self, place: Place) -> Option<usize> {
        self.tapped.get().filter(|_| self.at.get() == Some(place))
    }

    pub fn key(self, place: Place, drawing: usize, midi: i32) {
        self.play(place, &Sound::key(midi), false);
        self.tapped.set(Some(drawing));
    }

    fn play(self, place: Place, sound: &Sound, repeat: bool) {
        self.stop();
        let speed = self.speed.get_untracked();
        let Ok((source, secs, passed)) = start(sound, speed, repeat) else {
            self.failed.set(true);
            return;
        };
        self.failed.set(false);
        self.elapsed.set((0.0, secs));
        let heard = sound.clone();
        let look = move || {
            let now = passed();
            if now >= secs && !repeat {
                self.stop();
                return;
            }
            let now = now.max(0.0) % secs;
            self.elapsed.set((now, secs));
            let held = heard.held_at_speed(now, speed);
            if self.held.with_untracked(|h| *h != held) {
                self.held.set(held);
            }
        };
        let timer = set_interval_with_handle(look, LOOK_EVERY).ok();
        self.playing.set_value(Some(Playing { source, sound: sound.clone(), timer }));
        self.at.set(Some(place));
    }

    /// Plays the example that sounds from its start again, at the speed and repeat now chosen. A tapped key rings on.
    fn restart(self) {
        let Some(place) = self.at.get_untracked().filter(|_| self.tapped.get_untracked().is_none()) else { return };
        let sound = self.playing.with_value(|p| p.as_ref().map(|p| p.sound.clone()));
        if let Some(sound) = sound {
            self.play(place, &sound, self.repeat.get_untracked());
        }
    }

    /// The button that plays `sound`, and stops it while it sounds.
    pub fn button(self, place: Place, sound: Sound) -> impl IntoView {
        let sounding = move || self.at.get() == Some(place) && self.tapped.get().is_none();
        let sound = StoredValue::new(sound);
        let press = move |_| {
            if untrack(sounding) {
                self.stop();
            } else {
                sound.with_value(|s| self.play(place, s, self.repeat.get_untracked()));
            }
        };
        view! {
            <div class="player">
                <button class="listen" on:click=press>
                    <span><svg width="24" height="24" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                        <path d=move || if sounding() { "M5 5h14v14H5Z" } else { "M6 3L21 12 6 21Z" }/>
                    </svg></span>
                    {move || if sounding() { "Dừng" } else { "Nghe" }}
                </button>
                <progress aria-label="Tiến độ phát" max="1" value=move || {
                    if !sounding() { return 0.0; }
                    let (now, duration) = self.elapsed.get();
                    now / duration
                }/>
                <select aria-label="Tốc độ phát" prop:value=move || self.speed.get().to_string()
                    on:change=move |ev| {
                        self.speed.set(event_target_value(&ev).parse().unwrap_or(1.0));
                        self.restart();
                    }>
                    <option value="0.75">"0,75×"</option>
                    <option value="1" selected>"1×"</option>
                    <option value="1.25">"1,25×"</option>
                </select>
                <button aria-pressed=move || self.repeat.get().to_string() on:click=move |_| {
                    self.repeat.update(|v| *v = !*v);
                    self.restart();
                }>{icon(icon::REPEAT)}"Lặp"</button>
            </div>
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
