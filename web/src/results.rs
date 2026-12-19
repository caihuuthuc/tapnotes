//! What the last run scored.

use leptos::prelude::*;
use tapnotes_core::tap::HandResult;

use tapnotes_core::practice::{hand_lines, latency_text, offset_text};

use crate::timing::Latency;

#[derive(Clone)]
pub struct Results {
    /// Left, right.
    pub hands: [HandResult; 2],
    pub latency: Latency,
}

fn column(title: &'static str, hand: HandResult) -> impl IntoView {
    let lines = hand_lines(&hand).into_iter().map(|l| view! { <p>{l}</p> }).collect_view();
    let notes = hand.offsets_ms.iter().map(|&o| view! { <li>{offset_text(o)}</li> }).collect_view();
    let list = (!hand.offsets_ms.is_empty()).then(|| view! { <ol>{notes}</ol> });
    view! { <section><h2>{title}</h2>{lines}{list}</section> }
}

#[component]
pub fn ResultsView(results: Results, on_close: Callback<()>) -> impl IntoView {
    let now = || window().performance().map_or(0.0, |p| p.now());
    let shown_at = now();
    // A hand still tapping must not close the result it has not seen.
    let close = move |_| {
        if now() - shown_at >= 500.0 {
            on_close.run(());
        }
    };
    let [left, right] = results.hands;
    view! {
        <div class="overlay results" role="dialog" aria-label="Kết quả">
            <div class="columns">{column("Tay trái", left)}{column("Tay phải", right)}</div>
            <p class="latency">{latency_text(results.latency)}</p>
            <button class="primary" on:click=close>"Đóng"</button>
        </div>
    }
}
