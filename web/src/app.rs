use leptos::prelude::*;

use crate::library::Library;

#[component]
pub fn App() -> impl IntoView {
    let library = Library::load(crate::library::get("tapnotes.lessons").as_deref());
    let names = library.builtins.iter().chain(&library.imported).map(|l| l.name.clone());
    view! { <ul>{names.map(|n| view! { <li>{n}</li> }).collect_view()}</ul> }
}
