//! What the last run scored.

use leptos::prelude::*;
use tapnotes_core::lesson::{Hand, Lesson};
use tapnotes_core::practice::{Grade, hand_lines, latency_text, offset_text};
use tapnotes_core::tap::HandResult;
use tapnotes_core::view::{Bar, MARKED_ROW, MARKED_TOP, WIDTH, marked_bars};

use crate::notes::element;
use crate::timing::Latency;

#[derive(Clone)]
pub struct Results {
    /// The one that was played.
    pub lesson: Lesson,
    /// Left, right; `None` for a hand that was not practised.
    pub hands: [Option<HandResult>; 2],
    pub latency: Latency,
    pub passed: bool,
    /// `None` when there was nothing to play.
    pub verdict: Option<String>,
    /// `false` when a pass could not be stored.
    pub saved: bool,
}

/// One bar, each note in the colour of its grade.
pub fn row(bar: Bar) -> impl IntoView {
    let notes = bar.notes.iter().map(|n| {
        let class = match n.grade {
            Some(Grade::Good) => "note good",
            Some(Grade::Early) => "note early",
            Some(Grade::Late) => "note late",
            Some(Grade::Missed) => "note missed",
            None => "note",
        };
        view! { <g class=class>{n.shapes.iter().map(element).collect_view()}</g> }
    });
    view! {
        <svg viewBox=format!("0 {MARKED_TOP} {WIDTH} {MARKED_ROW}")>
            {notes.collect_view()}
            {bar.beams.iter().map(element).collect_view()}
        </svg>
    }
}

fn column(title: &'static str, lesson: &Lesson, hand: Hand, result: HandResult) -> impl IntoView + use<> {
    let lines = hand_lines(&result).into_iter().map(|l| view! { <p>{l}</p> }).collect_view();
    let offsets: Vec<String> = result.offsets_ms.iter().map(|&o| offset_text(o)).collect();
    let bars = (!offsets.is_empty()).then(|| {
        let rows = marked_bars(lesson, hand, &result.offsets_ms).into_iter().map(row).collect_view();
        view! { <div role="img" aria-label=offsets.join(", ")>{rows}</div> }
    });
    view! { <section><h2>{title}</h2>{lines}{bars}</section> }
}

#[component]
pub fn ResultsView(results: Results, on_again: Callback<()>, on_close: Callback<()>) -> impl IntoView {
    let now = || window().performance().map_or(0.0, |p| p.now());
    let shown_at = now();
    // A hand still tapping must not close the result it has not seen.
    let press = move |action: Callback<()>| {
        move |_| {
            if now() - shown_at >= 500.0 {
                action.run(());
            }
        }
    };
    let Results { lesson, hands: [left, right], latency, passed, verdict, saved } = results;
    view! {
        <div class="overlay results" role="dialog" aria-label="Kết quả">
            {verdict.map(|v| view! { <p class="verdict" class:passed=passed>{v}</p> })}
            <div class="columns">
                {left.map(|r| column("Tay trái", &lesson, Hand::Left, r))}
                {right.map(|r| column("Tay phải", &lesson, Hand::Right, r))}
            </div>
            {(!saved).then(|| view! { <p class="error" role="alert">"Không lưu được tiến độ trên máy này"</p> })}
            <p class="latency">{latency_text(latency)}</p>
            <div class="row">
                <button class="primary" on:click=press(on_again)>"Chạy lại"</button>
                <button class="step" on:click=press(on_close)>"Đóng"</button>
            </div>
        </div>
    }
}
