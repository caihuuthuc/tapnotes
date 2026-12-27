//! Plays the sounds of a Lecture through Web Audio, one at a time.

use std::cell::RefCell;
use std::time::Duration;

use leptos::prelude::*;
use crate::icon::{self, icon};
use crate::storage;
use tapnotes_core::lecture::{Example, LISTEN, Place, Playback, Player, SPEEDS, STOP};
use tapnotes_core::view::Spot;
use wasm_bindgen::JsValue;
use web_sys::{AudioBufferSourceNode, AudioContext, GainNode};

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

/// Starts `playback` and gives its source, its length in seconds, and what tells how many of them were heard.
/// Must be called straight from a click handler: iOS only unlocks audio there.
fn start(playback: &Playback, repeat: bool, volume: f32) -> Result<(AudioBufferSourceNode, GainNode, f64, impl Fn() -> f64 + 'static), JsValue> {
    let ctx = context()?;
    let _ = ctx.resume()?;
    let samples = playback.samples(ctx.sample_rate() as u32);
    let buffer = ctx.create_buffer(1, samples.len() as u32, ctx.sample_rate())?;
    buffer.copy_to_channel(&samples, 0)?;
    let source = ctx.create_buffer_source()?;
    source.set_loop(repeat);
    source.set_buffer(Some(&buffer));
    let gain = ctx.create_gain()?;
    gain.gain().set_value(volume);
    source.connect_with_audio_node(&gain)?;
    gain.connect_with_audio_node(&ctx.destination())?;
    source.start()?;
    let from = ctx.current_time();
    // Not in web-sys. A Bluetooth speaker may be a quarter of a second behind; it is known only once sound is out.
    let latency = |ctx: &AudioContext| {
        js_sys::Reflect::get(ctx, &"outputLatency".into()).ok().and_then(|l| l.as_f64()).unwrap_or(0.0)
    };
    Ok((source, gain, buffer.duration(), move || ctx.current_time() - from - latency(&ctx)))
}

struct Playing {
    source: AudioBufferSourceNode,
    gain: GainNode,
    /// Shows the keys and waits for the end.
    timer: Option<IntervalHandle>,
}

/// What sounds on a page. It stops when the page is gone.
#[derive(Clone, Copy)]
pub struct Speaker {
    player: RwSignal<Player>,
    volume: RwSignal<f32>,
    elapsed: RwSignal<(f64, f64)>,
    /// The keys that are down in what sounds, each with the drawing it is on.
    lit: RwSignal<Vec<(usize, Spot)>>,
    /// The last sound could not be played.
    failed: RwSignal<bool>,
    playing: StoredValue<Option<Playing>, LocalStorage>,
}

impl Speaker {
    /// `volume` is that of the whole app.
    pub fn new(volume: RwSignal<f32>) -> Speaker {
        let speaker = Speaker {
            player: RwSignal::default(),
            volume,
            elapsed: RwSignal::default(),
            lit: RwSignal::default(),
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
        self.change(Player::stop);
    }

    /// The keys that are down in the sound of `place`, each with the drawing it is on.
    pub fn lit(self, place: Place) -> Vec<(usize, Spot)> {
        if self.player.with(|p| p.place() == Some(place)) { self.lit.get() } else { Vec::new() }
    }

    pub fn key(self, place: Place, example: &Example, drawing: usize, key: Spot) {
        self.change(|p| p.tap(place, example, drawing, key));
    }

    /// Makes heard what `change` makes of the player, when it says that this is something else now.
    fn change(self, change: impl FnOnce(&mut Player) -> bool) {
        if !self.player.try_update(change).unwrap_or(false) {
            return;
        }
        self.silence();
        self.lit.set(Vec::new());
        let playing = self.player.with_untracked(|p| p.playing().map(|(playback, repeat)| (playback.clone(), repeat)));
        let Some((playback, repeat)) = playing else { return };
        let Ok((source, gain, secs, passed)) = start(&playback, repeat, self.volume.get_untracked()) else {
            self.failed.set(true);
            self.stop();
            return;
        };
        self.failed.set(false);
        self.elapsed.set((0.0, secs));
        let look = move || {
            let now = passed();
            if now >= secs && !repeat {
                self.stop();
                return;
            }
            let now = now.max(0.0) % secs;
            self.elapsed.set((now, secs));
            let lit = playback.lit(now);
            if self.lit.with_untracked(|l| *l != lit) {
                self.lit.set(lit);
            }
        };
        let timer = set_interval_with_handle(look, LOOK_EVERY).ok();
        self.playing.set_value(Some(Playing { source, gain, timer }));
    }

    /// The button that plays `example`, and stops it while it sounds.
    pub fn button(self, place: Place, example: Example) -> impl IntoView {
        let sounding = move || self.player.with(|p| p.plays(place));
        let example = StoredValue::new(example);
        let press = move |_| example.with_value(|e| self.change(|p| p.press(place, e)));
        view! {
            <div class="player">
                <button class="listen" on:click=press>
                    <span><svg width="24" height="24" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                        <path d=move || if sounding() { "M5 5h14v14H5Z" } else { "M6 3L21 12 6 21Z" }/>
                    </svg></span>
                    {move || if sounding() { STOP } else { LISTEN }}
                </button>
                <progress aria-label="Tiến độ phát" max="1" value=move || {
                    if !sounding() { return 0.0; }
                    let (now, duration) = self.elapsed.get();
                    now / duration
                }/>
                <select aria-label="Tốc độ phát" prop:value=move || self.player.with(Player::speed).to_string()
                    on:change=move |ev| {
                        let speed = event_target_value(&ev).parse().unwrap_or(1.0);
                        self.change(|p| p.set_speed(speed));
                    }>
                    {SPEEDS.map(|(speed, label)| view! {
                        <option value=speed.to_string() selected=self.player.with_untracked(Player::speed) == speed>{label}</option>
                    }).collect_view()}
                </select>
                <button aria-pressed=move || self.player.with(Player::repeat).to_string() on:click=move |_| {
                    self.change(Player::toggle_repeat);
                } aria-label="Lặp">{icon(icon::REPEAT)}</button>
                <label class="volume">
                    {icon("M3 9h4l5-5v16l-5-5H3ZM16 8q4 4 0 8M19 5q7 7 0 14")}
                    <input type="range" min="0" max="1" step="0.01" aria-label="Âm lượng"
                        prop:value=move || self.volume.get().to_string()
                        on:input=move |ev| {
                            let volume = event_target_value(&ev).parse().unwrap_or(1.0);
                            self.volume.set(volume);
                            storage::set_volume(volume);
                            self.playing.with_value(|p| {
                                if let Some(p) = p { p.gain.gain().set_value(volume); }
                            });
                        }/>
                </label>
            </div>
        }
    }

    pub fn notice(self) -> impl IntoView {
        move || {
            self.failed.get().then(|| view! {
                <p class="notice" role="alert">{format!("Máy không phát được tiếng. Kiểm tra loa hoặc tai nghe rồi bấm {LISTEN} một lần nữa.")}</p>
            })
        }
    }
}
