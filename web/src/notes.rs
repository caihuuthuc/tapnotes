//! One hand's rhythm as SVG; the geometry lives in `tapnotes_core::view`. The bar being played is
//! the bright one.

use leptos::prelude::*;
use tapnotes_core::lesson::{Hand, Lesson};
use tapnotes_core::view::{Bar, ROW, Shape, VIEW, VIEW_TOP, WIDTH, bars, current_bar, look};

pub fn element(shape: &Shape) -> AnyView {
    match shape {
        Shape::Fill { d, x, y } => {
            view! { <path d=d.clone() transform=format!("translate({x} {y})") fill="currentColor" /> }
                .into_any()
        }
        Shape::Stroke { d, x, y, width } => view! {
            <path d=d.clone() transform=format!("translate({x} {y})") fill="none" stroke="currentColor"
                stroke-width=*width stroke-linecap="round" stroke-linejoin="round" />
        }
        .into_any(),
        &Shape::Line { x1, y1, x2, y2, width } => {
            view! { <line x1=x1 y1=y1 x2=x2 y2=y2 stroke="currentColor" stroke-width=width /> }.into_any()
        }
        &Shape::StaffLine { x1, x2, y, width } => {
            view! { <line class="staff-line" x1=x1 y1=y x2=x2 y2=y stroke-width=width /> }.into_any()
        }
        &Shape::Rect { x, y, w, h } => view! { <rect x=x y=y width=w height=h fill="currentColor" /> }.into_any(),
        &Shape::Dot { cx, cy, r } => view! { <circle cx=cx cy=cy r=r fill="currentColor" /> }.into_any(),
        &Shape::PianoKey { x, y, w, h, black, on } => {
            view! { <rect class="key" class:black=black class:on=on x=x y=y width=w height=h /> }.into_any()
        }
        &Shape::Mark { cx, cy, r } => view! { <circle class="mark" cx=cx cy=cy r=r /> }.into_any(),
        Shape::Text { x, y, size, text } => view! {
            <text x=*x y=*y font-size=*size text-anchor="middle" fill="currentColor">{text.clone()}</text>
        }
        .into_any(),
    }
}

/// The elements of each bar.
fn draw(bars: Vec<Bar>, tick: Signal<Option<f64>>, dark: Signal<bool>) -> Vec<Vec<AnyView>> {
    bars.into_iter()
        .map(|bar| {
            let mut out: Vec<AnyView> = bar
                .notes
                .into_iter()
                .map(|n| {
                    let (start, end, rest, downbeat) = (n.start as f64, n.end as f64, n.rest, n.downbeat);
                    let sounding = move || !rest && !dark.get() && tick.get().is_some_and(|t| t >= start && t < end);
                    let shapes = n.shapes.iter().map(element).collect_view();
                    view! {
                        <g class="note" class:on=sounding class:down=move || downbeat && sounding()>
                            {shapes}
                        </g>
                    }
                    .into_any()
                })
                .collect();
            out.extend(bar.beams.iter().map(element));
            out
        })
        .collect()
}

#[component]
pub fn NotesView(
    lesson: Memo<Lesson>,
    hand: Hand,
    #[prop(into)] tick: Signal<Option<f64>>,
    #[prop(into)] bpm: Signal<u32>,
    /// Sounding notes do not light up.
    #[prop(into)] dark: Signal<bool>,
) -> impl IntoView {
    let current = Memo::new(move |_| {
        let (meter, bars) = lesson.with(|l| (l.meter(), l.bars as u32));
        current_bar(tick.get(), bpm.get() as f64, meter, bars)
    });
    // Rebuilt only for another lesson: a new bar only moves what is there, so that CSS can glide it.
    let rows = move || {
        lesson
            .with(|l| {
                draw(bars(l, hand), tick, dark)
            })
            .into_iter()
            .enumerate()
            .map(|(n, shapes)| {
                let style = move || {
                    let l = look(n as i64 - current.get() as i64);
                    format!("transform: translate(0px, {}px); opacity: {}", l.y - ROW / 2.0, l.opacity)
                };
                view! { <g class="bar-row" style=style>{shapes}</g> }
            })
            .collect_view()
    };
    view! {
        <svg class="notes" role="img"
            aria-label=match hand { Hand::Left => "Tay trái", Hand::Right => "Tay phải" }
            viewBox=format!("0 {VIEW_TOP} {WIDTH} {VIEW}")
            preserveAspectRatio="xMidYMid meet">
            {rows}
        </svg>
    }
}
