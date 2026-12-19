use leptos::prelude::*;
use tapnotes_core::lesson::{Hand, Lesson};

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

#[component]
pub fn App() -> impl IntoView {
    let state = load_state();
    let tick = RwSignal::new(None::<f64>);
    view! {
        <main class="zones">
            <div class="zone left"><NotesView lesson=state.lesson hand=Hand::Left tick=tick /></div>
            <div class="zone right"><NotesView lesson=state.lesson hand=Hand::Right tick=tick /></div>
        </main>
        <header class="bar">
            <button class="menu" aria-label="Menu" on:click=move |_| state.drawer_open.set(true)>
                "≡"
            </button>
            <button class="run">"▶ Chạy"</button>
        </header>
        <Drawer state=state />
    }
}
