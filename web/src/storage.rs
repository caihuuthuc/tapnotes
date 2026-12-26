//! What is kept in `localStorage`: which Lectures are finished, the chosen instrument and the volume. The keys of the app before
//! the Lectures ("tapnotes.lessons", "tapnotes.progress" and others) are left as they are.

use leptos::prelude::*;
use tapnotes_core::lecture::{Finished, Instrument, Lecture};

const KEY: &str = "tapnotes.lectures";
const INSTRUMENT_KEY: &str = "tapnotes.instrument";
const VOLUME_KEY: &str = "tapnotes.volume";

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

pub fn instrument() -> Instrument {
    Instrument::load(storage().and_then(|s| s.get_item(INSTRUMENT_KEY).ok()?).as_deref())
}

/// Where the browser stores nothing the choice lasts until the page is closed.
pub fn choose(instrument: Instrument) {
    if let Some(storage) = storage() {
        let _ = storage.set_item(INSTRUMENT_KEY, instrument.name());
    }
}

/// From 0 to 1, full when none was chosen.
pub fn volume() -> f32 {
    let stored = storage().and_then(|s| s.get_item(VOLUME_KEY).ok()?);
    stored.and_then(|v| v.parse().ok()).filter(|v| (0.0..=1.0).contains(v)).unwrap_or(1.0)
}

/// As `choose`.
pub fn set_volume(volume: f32) {
    if let Some(storage) = storage() {
        let _ = storage.set_item(VOLUME_KEY, &volume.to_string());
    }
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
