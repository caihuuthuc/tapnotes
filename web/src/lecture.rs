//! One Lecture: what it teaches from top to bottom, then its Piano guide.

use leptos::prelude::*;
use tapnotes_core::lecture::{Lecture, Passage, Section, keyboard_of};
use tapnotes_core::view::{Drawing, Shape};

use crate::audio::{Place, Speaker};
use crate::picture::picture;

/// Pixels for a unit of a drawing.
const SCALE: f64 = 1.9;
/// For more than two keyboards of a section: two of them stand side by side, and all in sight while they sound.
const SMALL: f64 = 1.33;

/// `drawings`, the keys of the sound at `place` going down as it is heard.
fn pictures(speaker: Speaker, place: Place, drawings: Vec<Drawing>) -> impl IntoView {
    let is_piano = |d: &Drawing| d.shapes.iter().any(|s| matches!(s, Shape::PianoKey { .. }));
    let many = matches!(place, Place::Section(_)) && drawings.iter().filter(|d| is_piano(d)).count() > 2;
    let drawings = StoredValue::new(drawings);
    let shown = move |i: usize| {
        let down = Memo::new(move |_| {
            let held = speaker.held(place);
            let here = drawings.with_value(|d| keyboard_of(d, &held) == Some(i));
            if here { held.keys } else { Default::default() }
        });
        drawings.with_value(|d| picture(&d[i], if many && is_piano(&d[i]) { SMALL } else { SCALE }, down))
    };
    view! { <div class="pictures">{(0..drawings.with_value(Vec::len)).map(shown).collect_view()}</div> }
}

fn section(speaker: Speaker, i: usize, section: Section) -> impl IntoView {
    let Section { title, text, drawings, sound } = section;
    view! {
        <section>
            <h2>{title}</h2>
            <p>{text}</p>
            {pictures(speaker, Place::Section(i), drawings)}
            {sound.map(|s| speaker.button(Place::Section(i), s))}
        </section>
    }
}

fn guide(speaker: Speaker, passages: Vec<Passage>) -> impl IntoView {
    let count = passages.len();
    let passages = StoredValue::new(passages);
    let at = RwSignal::new(0);
    let go = move |to: usize| {
        speaker.stop();
        at.set(to);
    };
    view! {
        <section class="guide">
            <h2>"Hướng dẫn tập đàn"</h2>
            {move || {
                let i = at.get();
                let passage = passages.with_value(|p| p[i].clone());
                let drawings = std::iter::once(passage.staff()).chain(passage.keyboards()).collect();
                view! {
                    <p class="where">{format!("Đoạn {}/{count} · {}", i + 1, passage.hand_name())}</p>
                    <p class="how">{passage.text}</p>
                    {pictures(speaker, Place::Passage(i), drawings)}
                    {speaker.button(Place::Passage(i), passage.sound())}
                }
            }}
            <div class="row">
                <button class="nav" disabled=move || at.get() == 0 on:click=move |_| go(at.get_untracked() - 1)>
                    "‹ Đoạn trước"
                </button>
                <button class="nav" disabled=move || at.get() + 1 == count on:click=move |_| go(at.get_untracked() + 1)>
                    "Đoạn sau ›"
                </button>
            </div>
        </section>
    }
}

#[component]
pub fn LectureView(
    lecture: Lecture,
    /// "Bài giảng 2/6".
    number: String,
    /// The title of the Lecture after this one.
    next: Option<&'static str>,
    on_home: Callback<()>,
    /// The learner says that they are through.
    on_finish: Callback<()>,
) -> impl IntoView {
    let speaker = Speaker::new();
    let sections = lecture.sections.into_iter().enumerate().map(|(i, s)| section(speaker, i, s)).collect_view();
    view! {
        <main class="page">
            <button class="nav" on:click=move |_| on_home.run(())>"‹ Các bài giảng"</button>
            <p class="where">{number}</p>
            <h1>{lecture.title}</h1>
            {sections}
            {guide(speaker, lecture.guide)}
            <button class="primary" on:click=move |_| on_finish.run(())>
                {next.map_or("Đã học xong".to_string(), |title| format!("Đã học xong, sang bài giảng: {title}"))}
            </button>
            {speaker.notice()}
        </main>
    }
}
