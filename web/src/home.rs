//! The first page: what to practise.

use leptos::prelude::*;
use tapnotes_core::intervals::{self, Intervals};
use tapnotes_core::lesson::Hand;
use tapnotes_core::reading::Reading;
use tapnotes_core::view::{STAFF_HEIGHT, STAFF_WIDTH, bars};

use crate::app::{Page, State};
use crate::levels::picture;
use crate::library;
use crate::notes::element;
use crate::{reading, results, theory};

#[component]
pub fn HomeView(state: State) -> impl IntoView {
    let State { lesson, page, .. } = state;
    let reader = Reading::load(library::get(reading::KEY).as_deref(), 0.0);
    let intervals = Intervals::load(library::get(theory::KEY).as_deref(), 0.0);
    view! {
        <div class="overlay home">
            <h1>"TapNotes"</h1>
            <div class="cards">
                <button class="card" on:click=move |_| page.set(Page::Rhythm)>
                    <span class="picture" aria-hidden="true">
                        {move || lesson.with(|l| bars(l, Hand::Right).into_iter().next().map(results::row))}
                    </span>
                    <span class="title">"Luyện nhịp"</span>
                    <span>"Gõ theo bài bằng hai tay"</span>
                    <span class="next">"Tiếp: " {move || lesson.with(|l| l.name.clone())}</span>
                </button>
                <button class="card" on:click=move |_| page.set(Page::Reading)>
                    <span class="picture" aria-hidden="true">
                        <svg viewBox=format!("0 0 {STAFF_WIDTH} {STAFF_HEIGHT}")>
                            {reader.shapes().iter().map(element).collect_view()}
                        </svg>
                    </span>
                    <span class="title">"Đọc nốt"</span>
                    <span>"Nhìn khuông, gọi tên nốt"</span>
                    <span class="next">{reader.summary()}</span>
                </button>
                <button class="card" on:click=move |_| page.set(Page::Theory)>
                    <span class="picture">{picture(&intervals::picture())}</span>
                    <span class="title">"Nhạc lý"</span>
                    <span>"Hai nốt cách nhau bao xa"</span>
                    <span class="next">"Quãng: " {intervals.place()}</span>
                </button>
            </div>
        </div>
    }
}
