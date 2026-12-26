use leptos::prelude::*;
use tapnotes_core::lecture::{self, Instrument};

use crate::home::HomeView;
use crate::lecture::LectureView;
use crate::storage;

#[component]
pub fn App() -> impl IntoView {
    let courses = Instrument::ALL.map(|i| (i, StoredValue::new(lecture::all(i))));
    let instrument = RwSignal::new(storage::instrument());
    let course = move || {
        let chosen = instrument.get();
        courses.into_iter().find(|c| c.0 == chosen).expect("every instrument has a course").1
    };
    let finished = RwSignal::new(storage::load());
    let open = RwSignal::new(None::<usize>);
    let unsaved = RwSignal::new(false);
    let volume = RwSignal::new(storage::volume());
    Effect::new(move |_| {
        open.track();
        window().scroll_to_with_x_and_y(0.0, 0.0);
    });
    let choose = move |chosen| {
        open.set(None);
        storage::choose(chosen);
        instrument.set(chosen);
    };
    let finish = move |i: usize| {
        let lectures = untrack(course);
        unsaved.set(!lectures.with_value(|all| storage::finish(finished, &all[i])));
        open.set(Some(i + 1).filter(|&next| next < lectures.with_value(Vec::len)));
    };
    let total = move || course().with_value(Vec::len);
    let count = move || course().with_value(|all| finished.with(|f| all.iter().filter(|l| f.has(l)).count()));
    view! {
        <header>
            <div class="page topbar">
                <button class="logo" on:click=move |_| open.set(None)>
                    <img src="./icons/icon-192.png" width="48" height="48" alt=""/>
                    "TapNotes"
                </button>
                <select class="instruments" aria-label="Nhạc cụ" on:change=move |ev| {
                    choose(Instrument::load(Some(&event_target_value(&ev))));
                }>
                    {Instrument::ALL.map(|i| view! {
                        <option value=i.name() selected=instrument.get_untracked()==i>{format!("{} cơ bản", i.name())}</option>
                    }).collect_view()}
                </select>
                <div class="progress">
                    <progress aria-label="Số bài đã học" max=total value=count style=move || format!("--total:{}",total())/>
                    {move || format!("{}/{} bài",count(),total())}
                </div>
            </div>
        </header>
        {move || unsaved.get().then(|| view! {
            <p class="notice top" role="alert">"Không lưu được trên máy này là đã học xong bài giảng nào."</p>
        })}
        {move || match open.get() {
            None => view! {
                {move || view! { <HomeView instrument=instrument.get() lectures=course() finished=finished on_open=Callback::new(move |i| open.set(Some(i))) /> }}
            }.into_any(),
            Some(i) => {
                let (lecture, next, count) =
                    course().with_value(|all| (all[i].clone(), all.get(i + 1).map(|l| l.title), all.len()));
                view! {
                    <LectureView instrument=instrument.get_untracked() lecture=lecture number=format!("Bài {:02} / {count}", i + 1) next=next volume=volume
                        on_home=Callback::new(move |()| open.set(None)) on_finish=Callback::new(move |()| finish(i)) />
                }.into_any()
            }
        }}
    }
}
