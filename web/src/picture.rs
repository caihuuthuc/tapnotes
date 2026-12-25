//! Drawings of `tapnotes_core::view` as SVG.

use std::collections::BTreeSet;

use leptos::prelude::*;
use tapnotes_core::view::{Drawing, Shape};

fn element(shape: &Shape, down: Memo<BTreeSet<i32>>) -> AnyView {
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
        &Shape::PianoKey { x, y, w, h, black, on, midi } => {
            let is_down = move || down.with(|d| d.contains(&midi));
            view! { <rect class="key" class:black=black class:on=on class:down=is_down x=x y=y width=w height=h /> }
                .into_any()
        }
        &Shape::Mark { cx, cy, r } => view! { <circle class="mark" cx=cx cy=cy r=r /> }.into_any(),
        Shape::Text { x, y, size, text } => view! {
            <text x=*x y=*y font-size=*size text-anchor="middle" fill="currentColor">{text.clone()}</text>
        }
        .into_any(),
    }
}

/// `drawing` with every unit `scale` pixels wide, or smaller where there is no room for it. The keys
/// with the MIDI numbers `down` are shown pressed.
pub fn picture(drawing: &Drawing, scale: f64, down: Memo<BTreeSet<i32>>) -> impl IntoView + use<> {
    view! {
        <svg viewBox=format!("0 0 {} {}", drawing.width, drawing.height)
            style=format!("width: {}px", drawing.width * scale) aria-hidden="true">
            {drawing.shapes.iter().map(|s| element(s, down)).collect_view()}
        </svg>
    }
}
