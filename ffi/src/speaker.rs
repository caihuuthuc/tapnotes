//! What an exercise plays, one sound at a time.

use std::sync::Mutex;

use tapnotes_core::audio::Playback;
use tapnotes_core::keys::Sound;
use tapnotes_core::render::{pluck_notes, render_notes};

#[derive(Default)]
pub(crate) struct Speaker(Mutex<Option<Playback>>);

impl Speaker {
    /// Returns how long it sounds, in ms; `None` when there is no sound.
    pub fn play(&self, sound: &Sound) -> Option<u32> {
        self.start(|sample_rate| render_notes(&sound.notes, sound.secs, sample_rate))
    }

    /// `play` on a guitar.
    pub fn pluck(&self, sound: &Sound) -> Option<u32> {
        self.start(|sample_rate| pluck_notes(&sound.notes, sound.secs, sample_rate))
    }

    fn start(&self, sound: impl FnOnce(u32) -> Vec<f32>) -> Option<u32> {
        let mut playing = self.0.lock().unwrap();
        // Close the old stream before opening a new one.
        *playing = None;
        *playing = Playback::start(sound).ok();
        playing.as_ref().map(|p| (p.duration_secs() * 1000.0) as u32)
    }

    /// Ends the sound. Until then the device is kept open, even when all was heard.
    pub fn stop(&self) {
        *self.0.lock().unwrap() = None;
    }

    /// Whether the sound broke off, as when the device is gone.
    pub fn lost(&self) -> bool {
        self.0.lock().unwrap().as_ref().is_some_and(Playback::failed)
    }

    #[cfg(test)]
    pub fn is_open(&self) -> bool {
        self.0.lock().unwrap().is_some()
    }
}
