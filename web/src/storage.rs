//! What is kept in `localStorage`: only which Lectures are finished. The keys of the app before
//! the Lectures ("tapnotes.lessons", "tapnotes.progress" and others) are left as they are.

use leptos::prelude::*;
use tapnotes_core::lecture::{Finished, Lecture};

const KEY: &str = "tapnotes.lectures";

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

pub fn load() -> Finished {
    Finished::load(storage().and_then(|s| s.get_item(KEY).ok()?).as_deref())
}

/// `false` when the browser refused to store it (no storage, or quota exceeded).
pub fn finish(finished: RwSignal<Finished>, lecture: &Lecture) -> bool {
    finished.update(|f| {
        // Another tab may have finished more.
        f.join(load());
        f.finish(lecture);
    });
    let value = finished.with_untracked(Finished::to_stored);
    storage().is_some_and(|s| s.set_item(KEY, &value).is_ok())
}
