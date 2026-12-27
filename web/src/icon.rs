//! Small controls inherit the colour of their visible label.
use leptos::prelude::*;

pub const BACK: &str = "M14 5l-7 7 7 7";
pub const NEXT: &str = "M9 5l7 7-7 7";
pub const ARROW: &str = "M3 12h18m-7-7 7 7-7 7";
pub const DOWN: &str = "M5 9l7 7 7-7";
pub const UP: &str = "M5 15l7-7 7 7";
pub const LIST: &str = "M8 5h13M8 12h13M8 19h13M3 5h.1M3 12h.1M3 19h.1";
pub const CHECK: &str = "M4 12l5 5L20 6";
pub const REPEAT: &str = "M3 10V8a3 3 0 013-3h14m-4-4 4 4-4 4M21 14v2a3 3 0 01-3 3H4m4-4-4 4 4 4";

pub fn icon(path: &'static str) -> impl IntoView {
    view! {
        <svg class="icon" width="21" height="21" viewBox="0 0 24 24" fill="none"
            stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d=path/>
        </svg>
    }
}
