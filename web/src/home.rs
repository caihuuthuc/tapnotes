//! The course, grouped by part.

use leptos::prelude::*;
use crate::icon::{self, icon};
use tapnotes_core::lecture::{Finished, Instrument, Lecture};

/// Up to this width the Lectures of a part fold out under it, as in `style.css`.
const NARROW: f64 = 850.0;

#[component]
pub fn HomeView(
    instrument: Instrument,
    lectures: StoredValue<Vec<Lecture>>,
    finished: RwSignal<Finished>,
    on_open: Callback<usize>,
) -> impl IntoView {
    let done = finished.get_untracked();
    let next = lectures.with_value(|all| done.next(all));
    let selected = RwSignal::new(lectures.with_value(|all| all[next.unwrap_or(0)].part));
    let hero = next.map(|i| {
        let title = lectures.with_value(|all| all[i].title);
        view! {
            <div class="hero">
                <div>
                    <div class="label">{format!("{}   /   Bài {:02}", if i == 0 { "Bắt đầu" } else { "Tiếp tục học" }, i+1)}</div>
                    <h2>{title}</h2>
                    <button class="primary" on:click=move |_| on_open.run(i)>"Vào bài học"{icon(icon::ARROW)}</button>
                </div>
                <svg viewBox="0 0 550 290" aria-hidden="true">
                    <circle cx="308" cy="145" r="125" fill="var(--sun)"/>
                    {(0..5).map(|i| view! {
                        <path d="M0 129 C180 191 294 -84 550 21" transform=format!("translate(0 {})",45+26*i)
                            fill="none" stroke="var(--paper)" stroke-width="2"/>
                    }).collect_view()}
                    <path transform="translate(269 31) scale(1.6)" fill="var(--ink)" d="M20.281 103.367C1.281 92.292 18.381 68.296 37.381 79.371C58.281 92.292 44.981 116.287 24.081 114.442C3.181 112.596 -8.219 90.446 6.981 68.296C16.481 53.529 46.881 35.071 37.381 12.921C24.081 22.15 22.181 38.762 25.981 57.221L39.281 121.825C44.981 151.358 6.981 145.821 10.781 127.362C12.681 116.287 27.881 119.979 25.981 129.208C25.031 134.746 20.281 136.591 16.481 134.746C24.081 143.975 40.231 140.283 36.431 121.825L23.131 57.221C18.381 35.071 16.481 12.921 35.481 0C56.381 25.842 37.381 51.683 20.281 66.45C-6.319 88.6 6.981 110.75 24.081 111.673C44.981 112.596 48.781 86.754 29.781 85.831C20.281 84.908 12.681 94.137 21.231 101.89L20.281 103.367Z"/>
                    <path fill="var(--paper)" d="M112 155v-70h4v72c0 20-36 28-36 10 0-11 21-19 32-12 M482 99v-70h4v72c0 20-36 28-36 10 0-11 21-19 32-12"/>
                </svg>
            </div>
        }
    });
    let done = StoredValue::new(done);
    let rows = move |part: &'static str| lectures.with_value(|all| {
        let rows = all.iter().enumerate().filter(|(_,l)| l.part==part).map(|(i,l)| view! {
            <li><button class="lesson" class:next=next==Some(i) on:click=move |_| on_open.run(i)>
                <small>{format!("{:02}", i+1)}</small>
                <span>{l.title}<small>{l.about}</small></span>
                {if done.with_value(|d| d.has(l)) {
                    view! { <span class="done">{icon(icon::CHECK)}"Đã học"</span> }.into_any()
                } else { icon(icon::ARROW).into_any() }}
            </button></li>
        }).collect_view();
        view! { <ol>{rows}</ol> }
    });
    // The selected part is folded in. Only where parts fold.
    let folded = RwSignal::new(false);
    let parts = lectures.with_value(|all| {
        all.chunk_by(|a,b| a.part == b.part).map(|group| {
            let part = group[0].part;
            let count = group.iter().filter(|l| done.with_value(|d| d.has(l))).count();
            let open = move || selected.get()==part && !folded.get();
            let button = NodeRef::<leptos::html::Button>::new();
            let top = move || button.get_untracked().map_or(0.0, |b| b.get_bounding_client_rect().top());
            let press = move |_| {
                let narrow = window().inner_width().ok().and_then(|w| w.as_f64()).is_some_and(|w| w <= NARROW);
                folded.set(narrow && open());
                let before = top();
                selected.set(part);
                // A part above may have folded in: the one pressed stays under the finger.
                request_animation_frame(move || window().scroll_by_with_x_and_y(0.0, top() - before));
            };
            view! {
                <button class="part" node_ref=button aria-pressed=move || (selected.get()==part).to_string()
                    aria-expanded=move || open().to_string() on:click=press>
                    {part}<small>{format!("{count}/{}",group.len())}</small>
                    <span class="fold">{move || icon(if open() { icon::UP } else { icon::DOWN })}</span>
                </button>
                {move || open().then(|| view! { <div class="fold">{rows(part)}</div> })}
            }
        }).collect_view()
    });
    let course = move || view! { <h2>{selected.get()}</h2>{rows(selected.get())} };
    view! {
        <main class="page home">
            {hero}
            <div class="columns">
                <aside><h1>{format!("Giáo trình {}", instrument.name().to_lowercase())}</h1><nav aria-label="Các phần">{parts}</nav></aside>
                <div class="course">{course}</div>
            </div>
        </main>
    }
}
