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
                    <div class="label">{if i == 0 { "Bắt đầu" } else { "Đang học" }}</div>
                    <h2>{title}</h2>
                    <button class="primary" on:click=move |_| on_open.run(i)>{if i == 0 { "Vào bài học" } else { "Học tiếp" }}{icon(icon::ARROW)}</button>
                </div>
                <svg viewBox="0 0 700 270" aria-hidden="true">
                    <circle cx="365" cy="130" r="108" fill="#d75937"/>
                    <path fill="var(--paper)" transform=if instrument == Instrument::Guitar { "translate(-38 -29)" } else { "" }
                        d="M110 123v38c0 11-19 13-19 4q0-8 16-8v-34Z M203 62l30-9v30c0 9-17 12-17 4q0-8 14-7v-17l-24 7v22c0 9-17 12-17 4q0-8 14-7Z"/>
                    {if instrument == Instrument::Piano {
                        view! { <g stroke="var(--ink)" stroke-width="2">
                            <path fill="var(--paper)" d="M0 270L130 158C340 165 418 44 710 44V166C415 151 355 294 0 290Z"/>
                            {(0..15).map(|i| {
                                let x = 130 + i * 40;
                                let y = 101.0 + 57.0 * (i as f64 * 0.22).cos();
                                view! { <g transform=format!("translate({x} {y}) skewX({})", i*2-44)>
                                    <path d="M0 2V122"/>
                                    {matches!(i%7,1|2|4|5|6).then(|| view! { <path fill="var(--ink)" d="M-10 -7H10V67H-10Z"/> })}
                                </g> }
                            }).collect_view()}
                        </g> }.into_any()
                    } else {
                        view! { <g transform="translate(121 191) rotate(-15)" fill="var(--paper)">
                            <path d="M0 0C0-69 58-105 121-69C165-44 169-67 206-67C282-67 282 67 206 67C169 67 165 44 121 69C58 105 0 69 0 0Z"/>
                            <circle cx="151" cy="0" r="37" fill="var(--sun)" stroke="var(--ink)" stroke-width="3"/>
                            <circle cx="151" cy="0" r="30" fill="var(--ink)"/>
                            <path fill="var(--red)" d="M159 45Q189 39 196 22H235Q213 71 159 45Z"/>
                            <rect x="66" y="-32" width="19" height="64" rx="5" fill="var(--ink)"/>
                            <path d="M195-20L450-15L464-23H542V23H464L450 15L195 20Z"/>
                            <path fill="var(--ink)" d="M199-16L447-11V11L199 16Z"/>
                            <path stroke="var(--sun)" stroke-width="2" d="M212-16V16M228-15V15M246-15V15M266-14V14M288-14V14M312-13V13M339-13V13M369-12V12M402-12V12"/>
                            {(0..6).map(|i| {
                                let x = 477 + (i%3)*25;
                                let side = if i < 3 { -1 } else { 1 };
                                view! {
                                    <rect x=x-6 y=side*28-6 width="12" height="12" rx="4" fill="var(--sun)"/>
                                    <circle cx=x cy=side*11 r="5" fill="var(--ink)"/>
                                    <g transform=format!("translate(0 {})",4*i-10)>
                                        <path d="M76 0H447" stroke="var(--ink)" stroke-width="1.5"/>
                                        <path d="M76 0H85M122 0H180M199 0H447" stroke="var(--paper)" stroke-width="1"/>
                                    </g>
                                }
                            }).collect_view()}
                        </g> }.into_any()
                    }}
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
                    view! { <span class="done" role="img" aria-label="Đã học">{icon(icon::CHECK)}</span> }.into_any()
                } else { icon(if next == Some(i) { icon::ARROW } else { icon::NEXT }).into_any() }}
            </button></li>
        }).collect_view();
        view! { <ol>{rows}</ol> }
    });
    // The selected part is folded in. Only where parts fold.
    let folded = RwSignal::new(false);
    let parts = lectures.with_value(|all| {
        all.chunk_by(|a,b| a.part == b.part).enumerate().map(|(index,group)| {
            let part = group[0].part;
            let name = part.split_once(". ").map_or(part, |(_, name)| name);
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
                    <span>{format!("{:02}",index+1)}</span>{name}
                    <small>{if count == group.len() {
                        view! { <span class="done" role="img" aria-label="Đã học">{icon(icon::CHECK)}</span> }.into_any()
                    } else { format!("{count}/{}",group.len()).into_any() }}</small>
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
                <aside><h1>"Lộ trình học"</h1><nav aria-label="Các phần">{parts}</nav></aside>
                <div class="course">{course}</div>
            </div>
        </main>
    }
}
