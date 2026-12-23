use leptos::ev;
use leptos::prelude::*;
use wasm_bindgen::JsValue;
use web_sys::Element;
use tapnotes_core::lesson::{Hand, Lesson};
use tapnotes_core::practice::{PASS_PERCENT, percent, verdict};
use tapnotes_core::run::{Calibration, CalibrationFrame, Run, RunFrame};

use crate::audio::Player;
use crate::drawer::Drawer;
use crate::library::{self, Library, Progress};
use crate::notes::NotesView;
use crate::home::HomeView;
use crate::reading::ReadingView;
use crate::results::{Results, ResultsView};
use crate::theory::TheoryView;
use crate::timing::{self, ClockSync, Latency};

#[derive(Clone, Copy, PartialEq)]
pub enum Page {
    Home,
    Rhythm,
    Reading,
    Theory,
}

#[derive(Clone, Copy)]
pub struct State {
    pub library: RwSignal<Library>,
    pub lesson_name: RwSignal<String>,
    pub lesson: Memo<Lesson>,
    pub bpm: RwSignal<u32>,
    /// The hand practised; `None` for both.
    pub only: RwSignal<Option<Hand>>,
    /// Play the lesson again and again until stopped.
    pub looping: RwSignal<bool>,
    /// The notes neither sound nor light up: the learner has to read them.
    pub clicks_only: RwSignal<bool>,
    pub progress: RwSignal<Progress>,
    pub drawer_open: RwSignal<bool>,
    pub page: RwSignal<Page>,
    /// The hand-calibrated delay, if any.
    pub manual_ms: RwSignal<Option<f64>>,
}

#[derive(Clone, Copy)]
pub enum CalibrationDialog {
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
    let only = RwSignal::new(match library::get("tapnotes.hand").as_deref() {
        Some("0") => Some(Hand::Left),
        Some("1") => Some(Hand::Right),
        _ => None,
    });
    Effect::new(move |_| {
        let stored = only.get().map_or(String::new(), |hand| (hand as usize).to_string());
        library::set("tapnotes.hand", &stored);
    });
    let looping = RwSignal::new(library::get("tapnotes.loop").as_deref() == Some("1"));
    Effect::new(move |_| {
        library::set("tapnotes.loop", if looping.get() { "1" } else { "" });
    });
    let clicks_only = RwSignal::new(library::get("tapnotes.clicks").as_deref() == Some("1"));
    Effect::new(move |_| {
        library::set("tapnotes.clicks", if clicks_only.get() { "1" } else { "" });
    });
    let progress = Progress::load(library::get("tapnotes.progress").as_deref());
    let manual_ms = library::get("tapnotes.latency_ms").and_then(|s| s.parse().ok());
    State {
        library,
        lesson_name,
        lesson,
        bpm,
        only,
        looping,
        clicks_only,
        progress: RwSignal::new(progress),
        drawer_open: RwSignal::new(false),
        page: RwSignal::new(Page::Home),
        manual_ms: RwSignal::new(manual_ms),
    }
}

/// What the sound now playing is for.
enum Active {
    Run(Run),
    Calibration(Calibration),
}

#[derive(Clone, Copy)]
struct Runner {
    /// Bumped whenever a run ends, so a frame loop left over from it stops.
    id: StoredValue<u32>,
    player: StoredValue<Option<Player>, LocalStorage>,
    active: StoredValue<Option<Active>>,
    sync: StoredValue<ClockSync>,
    /// Event timestamps of the taps of this run: left, right.
    taps: StoredValue<[Vec<f64>; 2]>,
    results: RwSignal<Option<Results>>,
    /// While looping: what the time before scored.
    last: RwSignal<Option<Results>>,
    looping: RwSignal<bool>,
    clicks_only: RwSignal<bool>,
    progress: RwSignal<Progress>,
    manual_ms: RwSignal<Option<f64>>,
    /// Set while the calibration clicks play, and afterwards until it is dismissed.
    calibration: RwSignal<Option<CalibrationDialog>>,
    running: RwSignal<bool>,
    /// 3, 2, 1 while counting in, from 6 in 6/8.
    count: RwSignal<Option<u32>>,
    /// Ticks from the start of the lesson of what is being heard.
    tick: RwSignal<Option<f64>>,
}

impl Runner {
    fn new(state: State) -> Runner {
        Runner {
            id: StoredValue::new(0),
            player: StoredValue::new_local(None),
            active: StoredValue::new(None),
            sync: StoredValue::new(ClockSync::default()),
            taps: StoredValue::new(Default::default()),
            results: RwSignal::new(None),
            last: RwSignal::new(None),
            looping: state.looping,
            clicks_only: state.clicks_only,
            progress: state.progress,
            manual_ms: state.manual_ms,
            calibration: RwSignal::new(None),
            running: RwSignal::new(false),
            count: RwSignal::new(None),
            tick: RwSignal::new(None),
        }
    }

    fn start(self, lesson: &Lesson, only: Option<Hand>, bpm: f64) {
        self.stop();
        self.play_lesson(lesson, only, bpm);
    }

    fn play_lesson(self, lesson: &Lesson, only: Option<Hand>, bpm: f64) {
        self.play(Player::start(lesson, bpm, self.clicks_only.get_untracked()), |sound_secs| {
            Active::Run(Run::new(lesson.clone(), only, bpm, sound_secs))
        });
    }

    fn calibrate(self) {
        self.stop();
        self.play(Player::start_clicks(), |sound_secs| {
            Active::Calibration(Calibration::new(sound_secs))
        });
        if self.running.get_untracked() {
            self.calibration.set(Some(CalibrationDialog::Listening));
        }
    }

    fn play(self, player: Result<Player, JsValue>, active: impl FnOnce(f64) -> Active) {
        let Ok(player) = player else {
            let _ = window().alert_with_message("Không phát được âm thanh");
            return;
        };
        self.active.set_value(Some(active(player.duration())));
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
        self.last.set(None);
        self.calibration.set(None);
        self.count.set(None);
        self.tick.set(None);
    }

    /// Ends the run at the learner's wish. A loop leaves the last full time to look at.
    fn halt(self) {
        if self.running.get_untracked() {
            let last = self.last.get_untracked();
            self.stop();
            self.results.set(last);
        }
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

    /// The taps of `hand`, in audio seconds after `start_at`.
    fn taps_after(self, hand: usize, start_at: f64) -> Vec<f64> {
        self.sync.with_value(|sync| {
            self.taps.with_value(|t| {
                t[hand]
                    .iter()
                    .filter_map(|&stamp| sync.audio_secs(stamp))
                    .map(|secs| secs - start_at)
                    .collect()
            })
        })
    }

    /// Hands the taps over, ends the run and shows what came out of it.
    fn finish(self) {
        let Some((start_at, latency)) = self.player.with_value(|p| {
            p.as_ref().map(|p| (p.start_at(), self.latency(p)))
        }) else {
            return;
        };
        let taps = [0, 1].map(|hand| self.taps_after(hand, start_at));
        let active = self.active.try_update_value(Option::take).flatten();
        self.stop();
        match active {
            Some(Active::Run(mut run)) => {
                for (hand, taps) in [Hand::Left, Hand::Right].into_iter().zip(taps) {
                    taps.into_iter().for_each(|secs| run.tap(hand, secs));
                }
                let hands = run.finish(latency.ms);
                let (lesson, only, bpm) = (run.lesson().clone(), run.only(), run.bpm());
                let percent = percent(&hands);
                let passed = percent.is_some_and(|p| p >= PASS_PERCENT);
                let saved = !passed
                    || library::change_progress(self.progress, |p| p.pass(&lesson.name, only, bpm as u32));
                let results = Results {
                    lesson,
                    hands,
                    latency,
                    passed,
                    verdict: percent.map(verdict),
                    saved,
                };
                if self.looping.get_untracked() {
                    self.play_lesson(&results.lesson, only, bpm);
                }
                // Not running if there is no loop, or no sound for it.
                let shown = if self.running.get_untracked() { self.last } else { self.results };
                shown.set(Some(results));
            }
            // Either half counts while calibrating.
            Some(Active::Calibration(mut measurement)) => {
                taps.into_iter().flatten().for_each(|secs| measurement.tap(secs));
                self.calibration.set(Some(CalibrationDialog::Done(measurement.finish())));
            }
            None => {}
        }
    }

    fn next_frame(self, id: u32) {
        request_animation_frame(move || self.frame(id));
    }

    fn frame(self, id: u32) {
        if self.id.get_value() != id {
            return;
        }
        let Some((secs, delay_ms)) = self.player.with_value(|p| {
            let p = p.as_ref()?;
            if let Some(perf) = window().performance() {
                self.sync.update_value(|s| s.add(p.now(), perf.now()));
            }
            Some((p.now() - p.start_at(), self.latency(p).ms))
        }) else {
            return;
        };
        let Some(frame) = self.active.with_value(|a| {
            a.as_ref().map(|a| match a {
                Active::Run(run) => Ok(run.frame(secs, delay_ms)),
                Active::Calibration(measurement) => Err(measurement.frame(secs)),
            })
        }) else {
            return;
        };
        match frame {
            Ok(RunFrame::Playing { count, tick }) => {
                self.count.set(count);
                self.tick.set(tick);
                self.next_frame(id);
            }
            // Calibration shows nothing that moves here: only its end matters.
            Err(CalibrationFrame::Listening { .. }) => self.next_frame(id),
            Ok(RunFrame::Over) | Err(CalibrationFrame::Over) => self.finish(),
        }
    }
}

#[component]
pub fn App() -> impl IntoView {
    let state = load_state();
    let run = Runner::new(state);
    Effect::new(move |_| {
        if state.drawer_open.get() {
            run.stop();
        }
    });
    // A result belongs to the lesson and the hands it was scored on.
    Effect::new(move |_| {
        state.lesson_name.track();
        state.only.track();
        state.page.track();
        run.results.set(None);
    });
    window_event_listener(ev::visibilitychange, move |_| {
        if document().hidden() {
            run.halt();
        }
    });
    let start = move || {
        let (only, bpm) = (state.only.get_untracked(), state.bpm.get_untracked());
        run.start(&state.lesson.get_untracked(), only, bpm as f64);
    };
    let toggle = move |_| {
        if run.running.get_untracked() {
            run.halt();
        } else {
            start();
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
    let off = move |hand| state.only.get().is_some_and(|only| only != hand);
    let elsewhere = move || state.page.get() != Page::Rhythm;
    view! {
        <main class="zones" hidden=elsewhere>
            <div class="zone left" class:off=move || off(Hand::Left) on:pointerdown=touch(0)><NotesView lesson=state.lesson hand=Hand::Left tick=tick bpm=state.bpm dark=state.clicks_only /></div>
            <div class="zone right" class:off=move || off(Hand::Right) on:pointerdown=touch(1)><NotesView lesson=state.lesson hand=Hand::Right tick=tick bpm=state.bpm dark=state.clicks_only /></div>
        </main>
        <header class="bar" hidden=elsewhere>
            <button class="menu" aria-label="Menu" on:click=move |_| state.drawer_open.set(true)>
                "≡"
            </button>
            <button class="run" class:running=move || run.running.get() on:click=toggle>
                {move || if run.running.get() { "■ Dừng" } else { "▶ Chạy" }}
            </button>
            {move || {
                let meter = state.lesson.with(|l| l.meter());
                view! {
                    <div class="meter" role="img" aria-label=format!("Nhịp {meter}")>
                        <span>{meter.0}</span>
                        <span>{meter.unit()}</span>
                    </div>
                }
            }}
        </header>
        {move || run.count.get().map(|n| view! { 
            <div class="count" class:weak=!state.lesson.with(|l| l.meter().strong_count(n))>
                {n}
                {move || run.last.get().and_then(|r| r.verdict).map(|v| view! { <p>"Lần trước: " {v}</p> })}
            </div>
        })}
        {move || run.results.get().map(|results| view! {
            <ResultsView results=results on_again=Callback::new(move |()| start())
                on_close=Callback::new(move |()| run.results.set(None)) />
        })}
        {move || run.calibration.get().map(|c| {
            let cancel = move |_| run.stop();
            match c {
                CalibrationDialog::Listening => view! {
                    <div class="overlay calibrating">
                        <p>"Nghe 4 tiếng cao, rồi gõ theo từng tiếng tiếp theo"</p>
                        <button class="step" on:click=cancel>"Huỷ"</button>
                    </div>
                }.into_any(),
                CalibrationDialog::Done(Some(ms)) => view! {
                    <div class="overlay" role="dialog">
                        <p>{format!("Độ trễ: {} ms", ms.round())}</p>
                        <button class="primary" on:click=move |_| save(ms.round())>"Lưu"</button>
                        <button class="step" on:click=cancel>"Huỷ"</button>
                    </div>
                }.into_any(),
                CalibrationDialog::Done(None) => view! {
                    <div class="overlay" role="dialog">
                        <p>"Chưa đo được, hãy gõ đúng theo từng tiếng click"</p>
                        <button class="primary" on:click=move |_| run.calibrate()>"Thử lại"</button>
                        <button class="step" on:click=cancel>"Huỷ"</button>
                    </div>
                }.into_any(),
            }
        })}
        {move || match state.page.get() {
            Page::Home => view! { <HomeView state=state /> }.into_any(),
            Page::Reading => view! {
                <ReadingView on_home=Callback::new(move |()| state.page.set(Page::Home)) />
            }.into_any(),
            Page::Theory => view! {
                <TheoryView on_home=Callback::new(move |()| state.page.set(Page::Home)) />
            }.into_any(),
            Page::Rhythm => ().into_any(),
        }}
        <Drawer state=state on_calibrate=calibrate />
    }
}
