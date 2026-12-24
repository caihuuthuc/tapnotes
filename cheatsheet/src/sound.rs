//! The sound of what a tab shows. It lasts no longer than what it belongs to.

use std::time::Duration;

use applog::applog;
use eframe::egui;
use tapnotes_core::audio::{AudioError, Playback};
use tapnotes_core::keys::Sound;
use tapnotes_core::render::render_notes;

/// Dropping it stops the sound.
pub trait Playing {
    fn over(&self) -> bool;
    fn failed(&self) -> bool;
}

impl Playing for Playback {
    fn over(&self) -> bool {
        self.heard_secs(Duration::ZERO) >= self.duration_secs()
    }

    fn failed(&self) -> bool {
        Playback::failed(self)
    }
}

type Play = fn(&Sound) -> Result<Box<dyn Playing>, AudioError>;

/// Plays through the speakers.
pub fn device(sound: &Sound) -> Result<Box<dyn Playing>, AudioError> {
    let playback = Playback::start(|sample_rate| render_notes(&sound.notes, sound.secs, sample_rate))?;
    Ok(Box::new(playback))
}

enum State {
    Playing(Box<dyn Playing>),
    Failed,
}

pub struct Player {
    play: Play,
    now: Option<(Sound, State)>,
}

impl Player {
    pub fn new(play: Play) -> Player {
        Player { play, now: None }
    }

    /// Plays `sound` from its beginning, also when it is sounding already.
    pub fn start(&mut self, sound: Sound) {
        self.now = None;
        let state = match (self.play)(&sound) {
            Ok(playing) => State::Playing(playing),
            Err(e) => {
                applog!(warn, APP, 5, "cannot play", P2("error", e.to_string()));
                State::Failed
            }
        };
        self.now = Some((sound, state));
    }

    pub fn stop(&mut self) {
        self.now = None;
    }

    /// Whether what was last asked for could not be played.
    pub fn failed(&self) -> bool {
        matches!(self.now, Some((_, State::Failed)))
    }

    /// Lets the sound go on if it is still `shown`, the one that belongs to what the window shows.
    pub fn keep(&mut self, ctx: &egui::Context, shown: Option<Sound>) {
        let Some((sound, state)) = &mut self.now else { return };
        if shown.as_ref() != Some(sound) {
            self.now = None;
            ctx.request_repaint();
            return;
        }
        let State::Playing(playing) = state else { return };
        if playing.failed() {
            applog!(warn, APP, 6, "sound broke off");
            *state = State::Failed;
            ctx.request_repaint();
        } else if playing.over() {
            self.now = None;
        } else {
            // To look again: nothing else would wake the window.
            ctx.request_repaint_after(Duration::from_millis(200));
        }
    }
}
