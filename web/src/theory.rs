//! Music theory: a list of topics, then the levels of one. So far intervals only.

use leptos::ev;
use leptos::prelude::*;
use std::time::Duration;
use tapnotes_core::intervals::{self, Intervals, Keyboard, SHOW_MS};
use tapnotes_core::lesson::Pitch;

use crate::audio::{self, Player};
use crate::levels::{climb, heading, level_cards, now, pass_view, picture};
use crate::library;

pub const KEY: &str = "tapnotes.intervals";

#[derive(Clone, Copy, PartialEq)]
enum View {
    Topics,
    Levels,
    /// The page that explains the level.
    Guide,
    Question,
}

fn keyboard(k: &Keyboard) -> impl IntoView + use<> {
    view! {
        <div class="keyboard">
            <p>{k.caption.clone()}</p>
            {picture(&k.drawing)}
        </div>
    }
}

#[component]
pub fn TheoryView(on_home: Callback<()>) -> impl IntoView {
    let intervals = RwSignal::new(Intervals::load(library::get(KEY).as_deref(), js_sys::Math::random()));
    let shown = RwSignal::new(View::Topics);
    let asked_at = StoredValue::new(now());
    // How long the question had been on screen when the page covered it.
    let spent = StoredValue::new(0.0);
    let sound = StoredValue::new_local(None::<Player>);
    let silence = move || {
        sound.update_value(|s| {
            if let Some(s) = s.take() {
                s.stop();
            }
        })
    };
    let play = move |pairs: &[[Pitch; 2]]| {
        silence();
        sound.set_value(audio::play_pairs(pairs).ok());
    };
    on_cleanup(silence);
    let saved = RwSignal::new(true);
    let store = move || saved.set(library::set(KEY, &intervals.with_untracked(Intervals::to_stored)));
    let ask = move || {
        silence();
        asked_at.set_value(now() - spent.get_value());
        shown.set(View::Question);
    };
    let going_on = StoredValue::new(None::<TimeoutHandle>);
    let start = move |level: usize| {
        // It was for the question on screen before.
        if let Some(timer) = going_on.try_update_value(Option::take).flatten() {
            timer.clear();
        }
        let first = intervals.try_update(|x| x.start(level, js_sys::Math::random())).unwrap_or(false);
        spent.set_value(0.0);
        store();
        if first { shown.set(View::Guide) } else { ask() }
    };
    let explain = move || {
        spent.set_value(now() - asked_at.get_value());
        shown.set(View::Guide);
    };
    let to_levels = move || {
        silence();
        shown.set(View::Levels);
    };
    let answer = move |choice: u32| {
        // Pressed again while the right answer is on show.
        if intervals.with_untracked(Intervals::is_right) {
            return;
        }
        let ms = now() - asked_at.get_value();
        let right = intervals.try_update(|x| x.answer(choice, ms)).unwrap_or(false);
        play(&[intervals.with_untracked(Intervals::pitches)]);
        store();
        if right {
            // The page may be closed by then.
            let timer = set_timeout_with_handle(
                move || {
                    if intervals.try_update(|x| x.next(js_sys::Math::random())).is_some() {
                        asked_at.set_value(now());
                        spent.set_value(0.0);
                    }
                },
                Duration::from_millis(SHOW_MS as u64),
            );
            going_on.set_value(timer.ok());
        }
    };
    let passed = Memo::new(move |_| intervals.with(Intervals::passed));
    let count = Memo::new(move |_| intervals.with(|x| x.options().len() as u32));
    // The number of a button presses it, where one digit is enough for all of them.
    let keys = window_event_listener(ev::keydown, move |ev| {
        let asking = shown.get_untracked() == View::Question && passed.with_untracked(Option::is_none);
        if !asking || ev.repeat() || ev.ctrl_key() || ev.meta_key() || ev.alt_key() {
            return;
        }
        let count = count.get_untracked();
        if let Ok(n) = ev.key().parse::<u32>()
            && count < 10
            && (1..=count).contains(&n)
        {
            answer(n - 1);
        }
    });
    on_cleanup(move || keys.remove());

    let topics = move || {
        view! {
            {heading("‹ Trang chủ", "Nhạc lý", move || on_home.run(()))}
            <div class="cards">
                <button class="card" on:click=move |_| to_levels()>
                    <span class="picture">{picture(&intervals::picture())}</span>
                    <span class="title">"Quãng"</span>
                    <span>"Hai nốt cách nhau bao xa"</span>
                    <span class="next">"Đang ở " {intervals.with_untracked(Intervals::place)}</span>
                </button>
            </div>
        }
    };
    let list = move || {
        let (rows, current) = intervals.with_untracked(|x| (x.rows(), x.current()));
        view! {
            {heading("‹ Nhạc lý", "Quãng", move || shown.set(View::Topics))}
            {level_cards(rows, current, start)}
        }
    };
    let guide = move || {
        let (title, guide) = intervals.with_untracked(|x| (x.title(), x.guide()));
        let pairs = guide.sound;
        view! {
            {heading("‹ Các cấp", title, to_levels)}
            <div class="guide">
                <div class="pictures">
                    {picture(&guide.staff)}
                    {keyboard(&guide.keyboard)}
                </div>
                <div class="words">
                    <p>{guide.text}</p>
                    <div class="row">
                        <button class="step" on:click=move |_| play(&pairs)>"Nghe thử"</button>
                        <button class="primary" on:click=move |_| ask()>"Bắt đầu"</button>
                    </div>
                </div>
            </div>
        }
    };
    let question = move || {
        let buttons = move || {
            let count = count.get();
            // Buttons in a row, in landscape and in portrait.
            let many = count > 8;
            let wide = if many { count.div_ceil(2) } else { count };
            let narrow = match count {
                4 => 2,
                5 => 5,
                _ => 4,
            };
            let button = move |i: u32| view! {
                <button class="step" class:solution=move || intervals.with(|x| x.solution() == Some(i))
                    class:wrong=move || intervals.with(|x| x.wrong() == Some(i))
                    on:click=move |_| answer(i)>
                    // While a level with fewer answers opens, the last buttons have nothing to say.
                    {move || intervals.with(|x| x.options().get(i as usize).cloned())}
                </button>
            };
            view! {
                <div class="choices" class:many=many class:digits=move || intervals.with(Intervals::counting)
                    style=format!("--wide: {wide}; --narrow: {narrow}")>
                    {(0..count).map(button).collect_view()}
                </div>
            }
        };
        view! {
            <div class="row top">
                <button class="step" on:click=move |_| to_levels()>"‹ Các cấp"</button>
                {climb(move || intervals.with(Intervals::title), move || intervals.with(Intervals::points))}
                <button class="step help" aria-label="Xem lại giải thích" on:click=move |_| explain()>"?"</button>
            </div>
            <div class="asked">
                {move || intervals.with(|x| picture(&x.staff()))}
                {move || intervals.with(Intervals::keyboard).map(|k| keyboard(&k))}
            </div>
            <p class="said" class:error=move || intervals.with(|x| x.wrong().is_some())
                role="status">{move || intervals.with(Intervals::message)}</p>
            {buttons}
        }
    };
    view! {
        <div class="overlay reading theory" role="dialog" aria-label="Nhạc lý">
            {move || match (shown.get(), passed.get()) {
                (View::Topics, _) => topics().into_any(),
                (View::Levels, _) => list().into_any(),
                (View::Guide, _) => guide().into_any(),
                (View::Question, Some(pass)) => {
                    pass_view(pass, intervals.with_untracked(Intervals::level), start, to_levels).into_any()
                }
                (View::Question, None) => question().into_any(),
            }}
            {move || (!saved.get()).then(|| view! { <p class="error" role="alert">"Không lưu được tiến độ trên máy này"</p> })}
        </div>
    }
}
