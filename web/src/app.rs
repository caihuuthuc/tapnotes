use leptos::prelude::*;
use crate::icon::{self, icon};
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
    Effect::new(move |_| {
        open.track();
        window().scroll_to_with_x_and_y(0.0, 0.0);
    });
    let choose = move |chosen| {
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
                    <img src="./icons/icon-192.png" width="44" height="44" alt=""/>
                    "TapNotes"
                </button>
                {move || open.get().map(|i| view! {
                    <button class="back" on:click=move |_| open.set(None)>{icon(icon::BACK)}"Giáo trình"
                        <span>{course().with_value(|all| format!("   /   {}",all[i].part))}</span>
                    </button>
                })}
                <div class="progress">
                    {move || format!("Đã học {} / {} bài",count(),total())}
                    <progress aria-label="Số bài đã học" max=total value=count/>
                </div>
            </div>
        </header>
        {move || unsaved.get().then(|| view! {
            <p class="notice top" role="alert">"Không lưu được trên máy này là đã học xong bài giảng nào."</p>
        })}
        {move || match open.get() {
            None => view! {
                <div class="page instruments" role="group" aria-label="Nhạc cụ">
                    {Instrument::ALL.map(|i| view! {
                        <button aria-pressed=move || (instrument.get()==i).to_string() on:click=move |_| choose(i)>{i.name()}</button>
                    }).collect_view()}
                </div>
                // On its own, so that the button just pressed stays and keeps the focus.
                {move || view! { <HomeView instrument=instrument.get() lectures=course() finished=finished on_open=Callback::new(move |i| open.set(Some(i))) /> }}
            }.into_any(),
            Some(i) => {
                let (lecture, next, count) =
                    course().with_value(|all| (all[i].clone(), all.get(i + 1).map(|l| l.title), all.len()));
                view! {
                    <LectureView instrument=instrument.get_untracked() lecture=lecture number=format!("Bài {:02} / {count}", i + 1) next=next
                        on_home=Callback::new(move |()| open.set(None)) on_finish=Callback::new(move |()| finish(i)) />
                }.into_any()
            }
        }}
    }
}
