//! What the exercises made of levels share: the list, the bar over a question, and a passed level.

use leptos::prelude::*;
use tapnotes_core::level::{GOAL, LevelRow, Pass};
use tapnotes_core::view::Drawing;

use crate::notes::element;

pub fn now() -> f64 {
    window().performance().map_or(0.0, |p| p.now())
}

/// A page's back button and title.
pub fn heading(back: &'static str, title: impl IntoView + 'static, on_back: impl Fn() + 'static) -> impl IntoView {
    view! {
        <div class="row top">
            <button class="step" on:click=move |_| on_back()>{back}</button>
            <h1>{title}</h1>
        </div>
    }
}

pub fn level_cards(rows: Vec<LevelRow>, current: usize, on_pick: impl Fn(usize) + Copy + 'static) -> impl IntoView {
    let cards = rows.into_iter().enumerate().map(|(i, row)| {
        view! {
            <button class="level" class:on=i == current on:click=move |_| on_pick(i)>
                <span class="number">{i + 1}</span>
                <span class="title">{row.title}</span>
                <span class="about">{row.about}</span>
                <span class="state">{row.state}</span>
            </button>
        }
    });
    view! { <div class="levels">{cards.collect_view()}</div> }
}

/// The title of the level and its points.
pub fn climb(
    title: impl Fn() -> String + Send + 'static,
    points: impl Fn() -> u32 + Copy + Send + Sync + 'static,
) -> impl IntoView {
    view! {
        <div class="row climb">
            <span class="title">{title}</span>
            <progress max=GOAL value=points aria-label="Tiến độ"></progress>
            <span class="points">{move || format!("{}/{GOAL}", points())}</span>
        </div>
    }
}

pub fn pass_view(
    pass: Pass,
    level: usize,
    on_start: impl Fn(usize) + Copy + 'static,
    on_levels: impl Fn() + 'static,
) -> impl IntoView {
    view! {
        <div class="pass">
            <p class="verdict passed" role="status">{pass.title}</p>
            <p class="stars">{pass.stars}</p>
            <p>{pass.mean}</p>
            <p class="latency">{pass.hint}</p>
            <div class="row">
                {pass.next.map(|next| view! {
                    <button class="primary" on:click=move |_| on_start(level + 1)>{next}</button>
                })}
                <button class="step" on:click=move |_| on_start(level)>"Làm lại"</button>
                <button class="step" on:click=move |_| on_levels()>"Các cấp"</button>
            </div>
        </div>
    }
}

/// `drawing` as wide or high as there is room for.
pub fn picture(drawing: &Drawing) -> impl IntoView + use<> {
    view! {
        <svg viewBox=format!("0 0 {} {}", drawing.width, drawing.height) aria-hidden="true">
            {drawing.shapes.iter().map(element).collect_view()}
        </svg>
    }
}
