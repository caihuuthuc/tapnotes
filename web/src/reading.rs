//! Reading notes: pick a level, then name one note on a staff after another.

use leptos::ev;
use leptos::prelude::*;
use std::time::Duration;
use tapnotes_core::reading::{GOAL, Pass, Reading, SHOW_MS};
use tapnotes_core::view::{STAFF_HEIGHT, STAFF_WIDTH};

use crate::audio;
use crate::library;
use crate::notes::element;

pub const KEY: &str = "tapnotes.reading";

fn now() -> f64 {
    window().performance().map_or(0.0, |p| p.now())
}

#[component]
pub fn ReadingView(on_home: Callback<()>) -> impl IntoView {
    let reading = RwSignal::new(Reading::load(library::get(KEY).as_deref(), js_sys::Math::random()));
    // A level is open, not the list.
    let open = RwSignal::new(false);
    let asked_at = StoredValue::new(now());
    let saved = RwSignal::new(true);
    let store = move || saved.set(library::set(KEY, &reading.with_untracked(Reading::to_stored)));
    let start = move |level: usize| {
        reading.update(|r| r.start(level, js_sys::Math::random()));
        asked_at.set_value(now());
        store();
        open.set(true);
    };
    let answer = move |name: u32| {
        // Pressed again while the right answer is on show.
        if reading.with_untracked(Reading::is_right) {
            return;
        }
        let ms = now() - asked_at.get_value();
        let right = reading.try_update(|r| r.answer(name, ms)).unwrap_or(false);
        let _ = audio::play_note(reading.with_untracked(Reading::pitch));
        store();
        if right {
            // The page may be closed by then.
            set_timeout(
                move || {
                    if reading.try_update(|r| r.next(js_sys::Math::random())).is_some() {
                        asked_at.set_value(now());
                    }
                },
                Duration::from_millis(SHOW_MS as u64),
            );
        }
    };
    let passed = Memo::new(move |_| reading.with(Reading::passed));
    // 1 to 7 name the note, up and down go from ♭ to ♯.
    let keys = window_event_listener(ev::keydown, move |ev| {
        let asking = open.get_untracked() && passed.with_untracked(Option::is_none);
        if !asking || ev.repeat() || ev.ctrl_key() || ev.meta_key() || ev.alt_key() {
            return;
        }
        let turn = |by| reading.update(|r| r.choose_sign(r.sign().unwrap_or(0) + by));
        match ev.key().as_str() {
            "ArrowUp" => turn(1),
            "ArrowDown" => turn(-1),
            key => {
                if let Some(n @ 1..=7) = key.parse::<u32>().ok() {
                    answer(n - 1);
                }
            }
        }
    });
    on_cleanup(move || keys.remove());

    let list = move || {
        let current = reading.with_untracked(Reading::current);
        let cards = reading.with_untracked(Reading::rows).into_iter().enumerate().map(|(i, row)| {
            view! {
                <button class="level" class:on=i == current on:click=move |_| start(i)>
                    <span class="number">{i + 1}</span>
                    <span class="title">{row.title}</span>
                    <span class="about">{row.about}</span>
                    <span class="state">{row.state}</span>
                </button>
            }
        });
        view! {
            <div class="row top">
                <button class="step" on:click=move |_| on_home.run(())>"‹ Trang chủ"</button>
                <h1>"Đọc nốt"</h1>
            </div>
            <div class="levels">{cards.collect_view()}</div>
        }
    };
    let result = move |pass: Pass| {
        let level = reading.with_untracked(Reading::level);
        view! {
            <div class="pass">
                <p class="verdict passed" role="status">{pass.title}</p>
                <p class="stars">{pass.stars}</p>
                <p>{pass.mean}</p>
                <p class="latency">{pass.hint}</p>
                <div class="row">
                    {pass.next.map(|next| view! {
                        <button class="primary" on:click=move |_| start(level + 1)>{next}</button>
                    })}
                    <button class="step" on:click=move |_| start(level)>"Làm lại"</button>
                    <button class="step" on:click=move |_| open.set(false)>"Các bậc"</button>
                </div>
            </div>
        }
    };
    let sign = move |label: &'static str, value: i8| {
        view! {
            <button class="step" aria-pressed=move || reading.with(|r| r.sign() == Some(value)).to_string()
                on:click=move |_| reading.update(|r| r.choose_sign(value))>{label}</button>
        }
    };
    let signs = Memo::new(move |_| reading.with(|r| r.sign().is_some()));
    let question = move || {
        let names = (0..7).map(|name: u32| {
            view! {
                <button class="step" class:solution=move || reading.with(|r| r.solution() == Some(name))
                    class:wrong=move || reading.with(|r| r.wrong() == Some(name))
                    on:click=move |_| answer(name)>
                    {move || reading.with(|r| r.names().swap_remove(name as usize))}
                </button>
            }
        });
        view! {
            <div class="row top">
                <button class="step" on:click=move |_| open.set(false)>"‹ Các bậc"</button>
                <div class="row climb">
                    <span class="title">{move || reading.with(Reading::title)}</span>
                    <progress max=GOAL value=move || reading.with(Reading::points) aria-label="Tiến độ"></progress>
                    <span class="points">{move || format!("{}/{GOAL}", reading.with(Reading::points))}</span>
                </div>
            </div>
            <svg viewBox=format!("0 0 {STAFF_WIDTH} {STAFF_HEIGHT}") aria-hidden="true">
                {move || reading.with(|r| r.shapes().iter().map(element).collect_view())}
            </svg>
            <p class="said" class:error=move || reading.with(|r| r.solution().is_some() && !r.is_right())
                role="status">{move || reading.with(Reading::message)}</p>
            {move || signs.get().then(|| view! {
                <div class="row signs" role="group" aria-label="Dấu">
                    {sign("♭ Giáng", -1)}
                    {sign("Thường", 0)}
                    {sign("♯ Thăng", 1)}
                </div>
            })}
            <div class="row names">{names.collect_view()}</div>
        }
    };
    view! {
        <div class="overlay reading" role="dialog" aria-label="Đọc nốt">
            {move || match (open.get(), passed.get()) {
                (false, _) => list().into_any(),
                (true, Some(pass)) => result(pass).into_any(),
                (true, None) => question().into_any(),
            }}
            {move || (!saved.get()).then(|| view! { <p class="error" role="alert">"Không lưu được tiến độ trên máy này"</p> })}
        </div>
    }
}
