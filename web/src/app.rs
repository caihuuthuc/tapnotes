use leptos::ev;
use leptos::prelude::*;
use tapnotes_core::clock::TICKS_PER_QUARTER;
use tapnotes_core::lesson::{Hand, Lesson};

use crate::audio::{COUNT_IN_BEATS, Player};
use crate::drawer::Drawer;
use crate::library::{self, Library};
use crate::notes::NotesView;

#[derive(Clone, Copy)]
pub struct State {
    pub library: RwSignal<Library>,
    pub lesson_name: RwSignal<String>,
    pub lesson: Memo<Lesson>,
    pub bpm: RwSignal<u32>,
    pub drawer_open: RwSignal<bool>,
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
    State { library, lesson_name, lesson, bpm, drawer_open: RwSignal::new(false) }
}

#[derive(Clone, Copy)]
struct Run {
    /// Bumped whenever a run ends, so a frame loop left over from it stops.
    id: StoredValue<u32>,
    player: StoredValue<Option<Player>, LocalStorage>,
    bpm: StoredValue<f64>,
    running: RwSignal<bool>,
    /// 3, 2, 1 while counting in.
    count: RwSignal<Option<u32>>,
    /// Ticks from the start of the lesson of what is being heard.
    tick: RwSignal<Option<f64>>,
}

impl Run {
    fn new() -> Run {
        Run {
            id: StoredValue::new(0),
            player: StoredValue::new_local(None),
            bpm: StoredValue::new(0.0),
            running: RwSignal::new(false),
            count: RwSignal::new(None),
            tick: RwSignal::new(None),
        }
    }

    fn start(self, lesson: &Lesson, bpm: f64) {
        self.stop();
        let Ok(player) = Player::start(lesson, bpm) else {
            let _ = window().alert_with_message("Không phát được âm thanh");
            return;
        };
        self.player.set_value(Some(player));
        self.bpm.set_value(bpm);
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
        self.count.set(None);
        self.tick.set(None);
    }

    fn next_frame(self, id: u32) {
        request_animation_frame(move || self.frame(id));
    }

    fn frame(self, id: u32) {
        if self.id.get_value() != id {
            return;
        }
        let ticks_per_sec = self.bpm.get_value() / 60.0 * TICKS_PER_QUARTER as f64;
        let Some((tick, over)) = self.player.with_value(|p| {
            let p = p.as_ref()?;
            let elapsed = p.now() - p.start_at();
            let heard = elapsed - p.reported_latency().0.unwrap_or(0.0);
            let lead = (COUNT_IN_BEATS * TICKS_PER_QUARTER) as f64;
            // Half a second more than the sound, for a late tap on the last note.
            Some((heard * ticks_per_sec - lead, elapsed > p.duration() + 0.5))
        }) else {
            return;
        };
        if over {
            self.stop();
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
    let run = Run::new();
    Effect::new(move |_| {
        if state.drawer_open.get() {
            run.stop();
        }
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
    let tick = run.tick;
    view! {
        <main class="zones">
            <div class="zone left"><NotesView lesson=state.lesson hand=Hand::Left tick=tick /></div>
            <div class="zone right"><NotesView lesson=state.lesson hand=Hand::Right tick=tick /></div>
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
        <Drawer state=state />
    }
}
