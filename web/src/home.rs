//! The first page: the Lectures in their order, part by part.

use leptos::prelude::*;
use tapnotes_core::lecture::{Finished, Lecture};

#[component]
pub fn HomeView(
    lectures: StoredValue<Vec<Lecture>>,
    finished: RwSignal<Finished>,
    on_open: Callback<usize>,
) -> impl IntoView {
    let next = lectures.with_value(|all| finished.with(|f| f.next(all)));
    let card = |(i, lecture): (usize, &Lecture)| {
        let done = finished.with(|f| f.has(lecture));
        let state = if done { "✓ Đã học xong" } else if next == Some(i) { "Bài giảng tiếp theo" } else { "" };
        view! {
            <li>
                <button class="lecture" class:next=next == Some(i) on:click=move |_| on_open.run(i)>
                    <span class="number">{i + 1}</span>
                    <span class="what">
                        <span class="title">{lecture.title}</span>
                        <span class="about">{lecture.about}</span>
                    </span>
                    <span class="state" class:done=done>{state}</span>
                </button>
            </li>
        }
    };
    let part = |lectures: &[(usize, &Lecture)]| {
        view! {
            <h2>{lectures[0].1.part}</h2>
            <ol class="lectures">{lectures.iter().copied().map(card).collect_view()}</ol>
        }
    };
    let parts = lectures.with_value(|all| {
        let numbered: Vec<_> = all.iter().enumerate().collect();
        numbered.chunk_by(|a, b| a.1.part == b.1.part).map(part).collect_view()
    });
    view! {
        <main class="page home">
            <h1>"TapNotes"</h1>
            <p>"Bài giảng nhạc lý cho người mới, mỗi bài giảng có hướng dẫn tập đàn. Phần luyện tập ở trong app Android."</p>
            {parts}
        </main>
    }
}
