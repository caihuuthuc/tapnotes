//! Training the ear: two notes or a chord are heard, to be named.

use std::sync::{Arc, Mutex};

use tapnotes_core::audio::Playback;
use tapnotes_core::ear::{self, Ear, NOTE_SECS};
use tapnotes_core::lesson::Pitch;
use tapnotes_core::level::GOAL;
use tapnotes_core::path::Exercise;
use tapnotes_core::render::render_notes;
use tapnotes_core::view::Drawing;

use crate::path::{Step, Stored};
use crate::reading::{Level, Pass};
use crate::theory::Guide;

/// One of the staves after an answer.
#[derive(uniffi::Record)]
pub struct AnswerStaff {
    pub staff: Drawing,
    pub label: String,
    /// What was asked, not what was chosen wrongly.
    pub right: bool,
}

impl From<ear::AnswerStaff> for AnswerStaff {
    fn from(h: ear::AnswerStaff) -> AnswerStaff {
        AnswerStaff { staff: h.staff, label: h.label, right: h.right }
    }
}

/// What to show now.
#[derive(uniffi::Record)]
pub struct EarCard {
    /// Empty while the question is open.
    pub staves: Vec<AnswerStaff>,
    pub message: String,
    pub level: u32,
    pub title: String,
    pub points: u32,
    pub goal: u32,
    /// What the buttons say.
    pub options: Vec<String>,
    /// The button to point out, once there was an answer.
    pub solution: Option<u32>,
    /// The wrong button pressed last.
    pub wrong: Option<u32>,
    /// Instead of a question, once the level is passed.
    pub pass: Option<Pass>,
    /// A right answer is to be followed by `play`, which then lets a chord be heard note by note.
    pub resounds: bool,
    /// How long to wait after an answer before `next`.
    pub show_ms: u32,
}

/// Kotlin keeps `stored()` and hands it back to `new`. Every `random` is in `0.0..1.0`. What plays
/// returns how long it sounds, in ms; `None` when there is no sound.
#[derive(uniffi::Object)]
pub struct EarTrainer {
    ear: Mutex<Ear>,
    sound: Mutex<Option<Playback>>,
}

impl EarTrainer {
    fn sound(&self, make: impl FnOnce(u32) -> Vec<f32>) -> Option<u32> {
        let mut sound = self.sound.lock().unwrap();
        // Close the old stream before opening a new one.
        *sound = None;
        *sound = Playback::start(make).ok();
        sound.as_ref().map(|s| (s.duration_secs() * 1000.0) as u32)
    }

    fn notes(&self, notes: &[(u32, Pitch)]) -> Option<u32> {
        self.sound(|sample_rate| render_notes(notes, NOTE_SECS, sample_rate))
    }
}

#[uniffi::export]
impl EarTrainer {
    #[uniffi::constructor]
    pub fn new(stored: Option<String>, random: f64) -> Arc<EarTrainer> {
        Arc::new(EarTrainer { ear: Mutex::new(Ear::load(stored.as_deref(), random)), sound: Mutex::default() })
    }

    pub fn card(&self) -> EarCard {
        let x = self.ear.lock().unwrap();
        EarCard {
            staves: x.staves().into_iter().map(AnswerStaff::from).collect(),
            message: x.message(),
            level: x.level() as u32,
            title: x.title(),
            points: x.points(),
            goal: GOAL,
            options: x.options(),
            solution: x.solution(),
            wrong: x.wrong(),
            pass: x.passed().map(Pass::from),
            resounds: x.resounds(),
            show_ms: x.show_ms(),
        }
    }

    /// The page of the level that is open.
    pub fn guide(&self) -> Guide {
        self.ear.lock().unwrap().guide().into()
    }

    /// Plays the examples on that page.
    pub fn play_guide(&self) -> Option<u32> {
        let sound = self.ear.lock().unwrap().guide().sound;
        self.sound(|sample_rate| render_notes(&sound.notes, sound.secs, sample_rate))
    }

    /// Plays the question, after an answer as the answer is to be heard.
    pub fn play(&self) -> Option<u32> {
        let notes = self.ear.lock().unwrap().sound();
        self.notes(&notes)
    }

    /// Plays the last wrong answer to this question.
    pub fn play_wrong(&self) -> Option<u32> {
        let notes = self.ear.lock().unwrap().wrong_sound()?;
        self.notes(&notes)
    }

    /// Plays the last wrong answer to this question, then the right one.
    pub fn play_both(&self) -> Option<u32> {
        let notes = self.ear.lock().unwrap().both_sounds()?;
        self.notes(&notes)
    }

    /// Whether the sound broke off, as when the device is gone.
    pub fn lost(&self) -> bool {
        self.sound.lock().unwrap().as_ref().is_some_and(Playback::failed)
    }

    pub fn levels(&self, stored: Stored) -> Vec<Level> {
        let rows = self.ear.lock().unwrap().rows();
        stored.advise(Exercise::Ear, rows.into_iter().map(Level::from).collect())
    }

    /// Where to go on once this level is passed; `None` at the end of the Path.
    pub fn after(&self, stored: Stored) -> Option<Step> {
        stored.after(Exercise::Ear, self.ear.lock().unwrap().level())
    }

    /// The level to go on with.
    pub fn current(&self) -> u32 {
        self.ear.lock().unwrap().current() as u32
    }

    /// Where the learner is: "cấp 3/10".
    pub fn place(&self) -> String {
        self.ear.lock().unwrap().place()
    }

    pub fn stored(&self) -> String {
        self.ear.lock().unwrap().to_stored()
    }

    /// `true` the first time: the page of the level comes before the question.
    pub fn start(&self, level: u32, random: f64) -> bool {
        self.stop();
        self.ear.lock().unwrap().start(level as usize, random)
    }

    /// Takes the answer `ms` after the first playing ended, negative before that. `false` when
    /// nothing changed: it was already right, or the question broke off before it was heard.
    pub fn answer(&self, choice: u32, ms: f64) -> bool {
        let mut x = self.ear.lock().unwrap();
        if x.is_right() || (x.solution().is_none() && self.lost()) {
            return false;
        }
        x.answer(choice, ms);
        true
    }

    /// Goes on if this question was answered right.
    pub fn next(&self, random: f64) -> bool {
        let mut x = self.ear.lock().unwrap();
        let right = x.is_right();
        x.next(random);
        right
    }

    /// Ends the sound. Until then the device is kept open, even when all was heard.
    pub fn stop(&self) {
        *self.sound.lock().unwrap() = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_miss_shows_and_plays_what_was_chosen() {
        let x = EarTrainer::new(None, 0.0);
        assert!(x.start(2, 0.0) && !x.start(2, 0.0));
        assert!(x.card().staves.is_empty() && x.play_both().is_none() && !x.next(0.5));
        // One of two answers is wrong; pressing both finds it.
        assert!(x.answer(0, 0.0));
        let first = x.card();
        let right = first.solution.unwrap();
        if first.wrong.is_some() {
            assert_eq!(first.staves.iter().map(|s| s.right).collect::<Vec<_>>(), [false, true]);
            // `None` on a computer without sound.
            assert_eq!(x.play_both().is_some(), x.play().is_some());
            assert!(x.answer(right, 0.0));
        }
        assert!(!x.answer(right, 0.0) && x.next(0.5));
        assert!(x.card().staves.is_empty());
    }

    #[test]
    fn a_chord_is_shown_for_as_long_as_it_sounds_after_the_answer() {
        let x = EarTrainer::new(None, 0.0);
        x.start(7, 0.0);
        let before = x.play();
        x.answer(0, 0.0);
        let card = x.card();
        assert!(card.resounds && card.staves.iter().any(|s| s.right));
        if let (Some(before), Some(after)) = (before, x.play()) {
            assert!(before < after && after <= card.show_ms, "{before} {after} {}", card.show_ms);
        }
        x.start(2, 0.0);
        assert!(!x.card().resounds);
    }

    #[test]
    fn a_question_takes_as_long_as_its_two_notes() {
        let x = EarTrainer::new(None, 0.0);
        x.start(2, 0.0);
        if let Some(ms) = x.play() {
            assert!((1200..1500).contains(&ms), "{ms}");
        }
    }
}
