//! The lesson library and `localStorage`.

pub use tapnotes_core::library::Library;
pub use tapnotes_core::practice::{parse_bpm, step_bpm};
pub use tapnotes_core::progress::Progress;

use leptos::prelude::*;

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

pub fn get(key: &str) -> Option<String> {
    storage()?.get_item(key).ok()?
}

/// Changes the progress and stores it; `false` as in `set`.
pub fn change_progress(progress: RwSignal<Progress>, change: impl FnOnce(&mut Progress)) -> bool {
    progress.update(|p| {
        // Another tab may have added to it.
        if let Some(stored) = get("tapnotes.progress") {
            *p = Progress::load(Some(&stored));
        }
        change(p);
    });
    set("tapnotes.progress", &progress.with_untracked(Progress::to_stored))
}

/// `false` when the browser refused to store it (no storage, or quota exceeded).
// shortcut: localStorage (~5 MB); move to IndexedDB if lessons outgrow it
pub fn set(key: &str, value: &str) -> bool {
    storage().is_some_and(|s| s.set_item(key, value).is_ok())
}
