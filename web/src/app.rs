use leptos::ev;
use leptos::prelude::*;
use tapnotes_core::practice::CALIBRATION_LEAD_SECS;
use tapnotes_core::clock::TICKS_PER_QUARTER;
use wasm_bindgen::JsValue;
use web_sys::Element;
use tapnotes_core::lesson::{Hand, Lesson};
use tapnotes_core::render::COUNT_IN_BEATS;

use crate::audio::Player;
use crate::drawer::Drawer;
use crate::library::{self, Library};
use crate::notes::NotesView;
use crate::results::{Results, ResultsView};
use crate::timing::{self, ClockSync, Latency};

#[derive(Clone, Copy)]
pub struct State {
    pub library: RwSignal<Library>,
    pub lesson_name: RwSignal<String>,
    pub lesson: Memo<Lesson>,
    pub bpm: RwSignal<u32>,
    pub drawer_open: RwSignal<bool>,
    /// The hand-calibrated delay, if any.
    pub manual_ms: RwSignal<Option<f64>>,
}

#[derive(Clone, Copy)]
pub enum Calibration {
    Listening,
    /// `None` when there were too few taps.
    Done(Option<f64>),
}

fn load_state() -> State {
    let library = RwSignal::new(Library::load(library::get("tapnotes.lessons").as_deref()));
    let lesson_name = RwSignal::new(library::get("tapnotes.lesson").unwrap_or_default());
    // A name that is gone falls back to the first built-in lesson.
    let lesson = Memo::new(move |_| {
        library.with(|l| {
            lesson_name.with(|n| l.find(n)).unwrap_or(&l.builtins[0]).clone()
        })
    });
    let bpm = library::get("tapnotes.bpm").and_then(|s| library::parse_bpm(&s));
    let bpm = RwSignal::new(bpm.unwrap_or_else(|| lesson.get_untracked().tempo as u32));
    Effect::new(move |_| {
        library::set("tapnotes.lesson", &lesson_name.get());
    });
    Effect::new(move |_| {
        library::set("tapnotes.bpm", &bpm.get().to_string());
    });
    let manual_ms = library::get("tapnotes.latency_ms").and_then(|s| s.parse().ok());
    State {
        library,
        lesson_name,
        lesson,
        bpm,
        drawer_open: RwSignal::new(false),
        manual_ms: RwSignal::new(manual_ms),
    }
}

#[derive(Clone, Copy)]
struct Run {
    /// Bumped whenever a run ends, so a frame loop left over from it stops.
    id: StoredValue<u32>,
    player: StoredValue<Option<Player>, LocalStorage>,
    bpm: StoredValue<f64>,
    lesson: StoredValue<Option<Lesson>>,
    sync: StoredValue<ClockSync>,
    /// Event timestamps of the taps of this run: left, right.
    taps: StoredValue<[Vec<f64>; 2]>,
    results: RwSignal<Option<Results>>,
    manual_ms: RwSignal<Option<f64>>,
    /// Set while the calibration clicks play, and afterwards until it is dismissed.
    calibration: RwSignal<Option<Calibration>>,
    running: RwSignal<bool>,
    /// 3, 2, 1 while counting in.
    count: RwSignal<Option<u32>>,
    /// Ticks from the start of the lesson of what is being heard.
    tick: RwSignal<Option<f64>>,
}

impl Run {
    fn new(manual_ms: RwSignal<Option<f64>>) -> Run {
        Run {
            id: StoredValue::new(0),
            player: StoredValue::new_local(None),
            bpm: StoredValue::new(0.0),
            lesson: StoredValue::new(None),
            sync: StoredValue::new(ClockSync::default()),
            taps: StoredValue::new(Default::default()),
            results: RwSignal::new(None),
            manual_ms,
            calibration: RwSignal::new(None),
            running: RwSignal::new(false),
            count: RwSignal::new(None),
            tick: RwSignal::new(None),
        }
    }

    fn start(self, lesson: &Lesson, bpm: f64) {
        self.stop();
        self.bpm.set_value(bpm);
        self.lesson.set_value(Some(lesson.clone()));
        self.play(Player::start(lesson, bpm));
    }

    fn calibrate(self) {
        self.stop();
        self.lesson.set_value(None);
        self.play(Player::start_clicks());
        if self.running.get_untracked() {
            self.calibration.set(Some(Calibration::Listening));
        }
    }

    fn play(self, player: Result<Player, JsValue>) {
        let Ok(player) = player else {
            let _ = window().alert_with_message("Không phát được âm thanh");
            return;
        };
        self.player.set_value(Some(player));
        self.sync.set_value(ClockSync::default());
        self.taps.set_value(Default::default());
        self.results.set(None);
        self.running.set(true);
        self.next_frame(self.id.get_value());
    }

    fn stop(self) {
        self.id.update_value(|id| *id += 1);
        self.player.update_value(|p| {
            if let Some(p) = p.take() {
                p.stop();
            }
        });
        self.running.set(false);
        self.calibration.set(None);
        self.count.set(None);
        self.tick.set(None);
    }

    fn tap(self, hand: usize, stamp_ms: f64) {
        if self.running.get_untracked() {
            self.taps.update_value(|t| t[hand].push(stamp_ms));
        }
    }

    fn latency(self, player: &Player) -> Latency {
        let (output, base) = player.reported_latency();
        timing::choose_latency(self.manual_ms.get_untracked(), output, base)
    }

    /// The taps of `hand`, in ms after audio time `zero_secs`.
    fn taps_after(self, hand: usize, zero_secs: f64) -> Vec<f64> {
        self.sync.with_value(|sync| {
            self.taps.with_value(|t| {
                t[hand]
                    .iter()
                    .filter_map(|&stamp| sync.audio_secs(stamp))
                    .map(|secs| (secs - zero_secs) * 1000.0)
                    .collect()
            })
        })
    }

    /// Either half counts while calibrating.
    fn measure(self) -> Option<f64> {
        let start_at = self.player.with_value(|p| p.as_ref().map(Player::start_at))?;
        let zero = start_at + CALIBRATION_LEAD_SECS;
        let mut taps = self.taps_after(0, zero);
        taps.extend(self.taps_after(1, zero));
        timing::calibrate(&taps)
    }

    fn score(self) -> Option<Results> {
        let bpm = self.bpm.get_value();
        let (start_at, latency) = self.player.with_value(|p| {
            p.as_ref().map(|p| (p.start_at(), self.latency(p)))
        })?;
        let lesson_start = start_at + COUNT_IN_BEATS as f64 * 60.0 / bpm;
        let lesson = self.lesson.get_value()?;
        let [left, right] = [(Hand::Left, 0), (Hand::Right, 1)].map(|(hand, i)| {
            let taps: Vec<f64> =
                self.taps_after(i, lesson_start).into_iter().map(|t| t - latency.ms).collect();
            timing::score(&timing::note_times_ms(&lesson, hand, bpm), &taps, bpm)
        });
        Some(Results { hands: [left, right], latency })
    }

    fn next_frame(self, id: u32) {
        request_animation_frame(move || self.frame(id));
    }

    fn frame(self, id: u32) {
        if self.id.get_value() != id {
            return;
        }
        let ticks_per_sec = self.bpm.get_value() / 60.0 * TICKS_PER_QUARTER as f64;
        let calibrating = self.lesson.with_value(Option::is_none);
        let Some((tick, over)) = self.player.with_value(|p| {
            let p = p.as_ref()?;
            if let Some(perf) = window().performance() {
                self.sync.update_value(|s| s.add(p.now(), perf.now()));
            }
            let elapsed = p.now() - p.start_at();
            let heard = elapsed - self.latency(p).ms / 1000.0;
            let lead = (COUNT_IN_BEATS * TICKS_PER_QUARTER) as f64;
            // Half a second more than the sound, for a late tap on the last note.
            Some((heard * ticks_per_sec - lead, elapsed > p.duration() + 0.5))
        }) else {
            return;
        };
        if over {
            if calibrating {
                let measured = self.measure();
                self.stop();
                self.calibration.set(Some(Calibration::Done(measured)));
            } else {
                let results = self.score();
                self.stop();
                self.results.set(results);
            }
            return;
        }
        if calibrating {
            self.next_frame(id);
            return;
        }
        let beats_left = (-tick / TICKS_PER_QUARTER as f64).ceil() as u32;
        self.count.set((tick < 0.0).then(|| beats_left.min(COUNT_IN_BEATS)));
        self.tick.set((tick >= 0.0).then_some(tick));
        self.next_frame(id);
    }
}

#[component]
pub fn App() -> impl IntoView {
    let state = load_state();
    let run = Run::new(state.manual_ms);
    Effect::new(move |_| {
        if state.drawer_open.get() {
            run.stop();
        }
    });
    // A result belongs to the lesson it was scored on.
    Effect::new(move |_| {
        state.lesson_name.track();
        run.results.set(None);
    });
    window_event_listener(ev::visibilitychange, move |_| {
        if document().hidden() {
            run.stop();
        }
    });
    let toggle = move |_| {
        if run.running.get_untracked() {
            run.stop();
        } else {
            run.start(&state.lesson.get_untracked(), state.bpm.get_untracked() as f64);
        }
    };
    window_event_listener(ev::keydown, move |ev| {
        let typing = event_target::<Element>(&ev).tag_name() == "INPUT";
        if typing || ev.repeat() || ev.ctrl_key() || ev.meta_key() || ev.alt_key() {
            return;
        }
        match ev.key().to_ascii_lowercase().as_str() {
            "f" => run.tap(0, ev.time_stamp()),
            "j" => run.tap(1, ev.time_stamp()),
            _ => {}
        }
    });
    let touch = move |hand| {
        move |ev: ev::PointerEvent| {
            ev.prevent_default();
            run.tap(hand, ev.time_stamp());
        }
    };
    let calibrate = Callback::new(move |()| {
        state.drawer_open.set(false);
        run.calibrate();
    });
    let save = move |ms: f64| {
        if library::set("tapnotes.latency_ms", &ms.to_string()) {
            state.manual_ms.set(Some(ms));
        } else {
            let _ = window().alert_with_message("Không lưu được độ trễ trên máy này");
        }
        run.calibration.set(None);
    };
    let tick = run.tick;
    view! {
        <main class="zones">
            <div class="zone left" on:pointerdown=touch(0)><NotesView lesson=state.lesson hand=Hand::Left tick=tick bpm=state.bpm /></div>
            <div class="zone right" on:pointerdown=touch(1)><NotesView lesson=state.lesson hand=Hand::Right tick=tick bpm=state.bpm /></div>
        </main>
        <header class="bar">
            <button class="menu" aria-label="Menu" on:click=move |_| state.drawer_open.set(true)>
                "≡"
            </button>
            <button class="run" class:running=move || run.running.get() on:click=toggle>
                {move || if run.running.get() { "■ Dừng" } else { "▶ Chạy" }}
            </button>
        </header>
        {move || run.count.get().map(|n| view! { <div class="count">{n}</div> })}
        {move || run.results.get().map(|results| view! {
            <ResultsView results=results on_close=Callback::new(move |_| run.results.set(None)) />
        })}
        {move || run.calibration.get().map(|c| {
            let cancel = move |_| run.stop();
            match c {
                Calibration::Listening => view! {
                    <div class="overlay calibrating">
                        <p>"Nghe 4 tiếng cao, rồi gõ theo từng tiếng tiếp theo"</p>
                        <button class="step" on:click=cancel>"Huỷ"</button>
                    </div>
                }.into_any(),
                Calibration::Done(Some(ms)) => view! {
                    <div class="overlay" role="dialog">
                        <p>{format!("Độ trễ: {} ms", ms.round())}</p>
                        <button class="primary" on:click=move |_| save(ms.round())>"Lưu"</button>
                        <button class="step" on:click=cancel>"Huỷ"</button>
                    </div>
                }.into_any(),
                Calibration::Done(None) => view! {
                    <div class="overlay" role="dialog">
                        <p>"Chưa đo được, hãy gõ đúng theo từng tiếng click"</p>
                        <button class="primary" on:click=move |_| run.calibrate()>"Thử lại"</button>
                        <button class="step" on:click=cancel>"Huỷ"</button>
                    </div>
                }.into_any(),
            }
        })}
        <Drawer state=state on_calibrate=calibrate />
    }
}
