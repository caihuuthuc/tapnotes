//! What the last run scored.

use leptos::prelude::*;
use tapnotes_core::tap::HandResult;

use crate::timing::{Latency, Source};

#[derive(Clone)]
pub struct Results {
    /// Left, right.
    pub hands: [HandResult; 2],
    pub latency: Latency,
}

fn offset_text(offset: Option<f64>) -> String {
    match offset.map(|o| o.round() as i64) {
        None => "bỏ".to_string(),
        Some(ms) if ms > 0 => format!("+{ms}"),
        Some(ms) if ms < 0 => format!("−{}", -ms),
        Some(_) => "0".to_string(),
    }
}

fn latency_text(latency: Latency) -> String {
    let ms = latency.ms.round();
    match latency.source {
        Source::Auto => format!("Độ trễ ước lượng: {ms} ms (tự động)"),
        Source::Manual => format!("Độ trễ đã hiệu chỉnh: {ms} ms"),
        Source::Unknown => "Chưa hiệu chỉnh, số ms có thể lệch cả chục ms".to_string(),
    }
}

fn column(title: &'static str, hand: HandResult) -> impl IntoView {
    let body = if hand.offsets_ms.is_empty() {
        view! { <p>"Không có nốt"</p><p>{format!("Thừa {}", hand.extra)}</p> }.into_any()
    } else {
        let mean = hand
            .mean_abs_ms()
            .map(|m| view! { <p>{format!("Lệch trung bình {} ms", m.round())}</p> });
        let trend = hand.bias_ms().map(|b| {
            let ms = b.round() as i64;
            let text = match ms {
                1.. => format!("Xu hướng: trễ {ms} ms"),
                0 => "Xu hướng: 0 ms".to_string(),
                _ => format!("Xu hướng: sớm {} ms", -ms),
            };
            view! { <p>{text}</p> }
        });
        let notes = hand.offsets_ms.iter().map(|&o| view! { <li>{offset_text(o)}</li> });
        view! {
            {mean}
            {trend}
            <p>{format!("Bỏ {} · Thừa {}", hand.missed(), hand.extra)}</p>
            <ol>{notes.collect_view()}</ol>
        }
        .into_any()
    };
    view! { <section><h2>{title}</h2>{body}</section> }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offsets_are_signed_whole_milliseconds() {
        assert_eq!(offset_text(Some(12.4)), "+12");
        assert_eq!(offset_text(Some(-8.4)), "−8");
        assert_eq!(offset_text(Some(-0.2)), "0");
        assert_eq!(offset_text(None), "bỏ");
    }
}
