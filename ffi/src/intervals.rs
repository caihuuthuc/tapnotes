//! Learning intervals: two notes on a staff, to be named.

use std::sync::{Arc, Mutex};

use tapnotes_core::audio::Playback;
use tapnotes_core::intervals::{self, Intervals, SHOW_MS};
use tapnotes_core::lesson::Pitch;
use tapnotes_core::level::GOAL;
use tapnotes_core::render::render_pairs;
use tapnotes_core::view::Drawing;

use crate::reading::{Level, Pass};

/// The pairs of a page sound for 2.1 s; the rest is for the delay of the device.
pub(crate) const GUIDE_MS: u32 = 2600;

/// The piano with the two notes marked.
#[derive(uniffi::Record)]
pub struct Keyboard {
    pub drawing: Drawing,
    pub caption: String,
}

impl From<intervals::Keyboard> for Keyboard {
    fn from(k: intervals::Keyboard) -> Keyboard {
        Keyboard { drawing: k.drawing, caption: k.caption }
    }
}

/// The page that explains a level.
#[derive(uniffi::Record)]
pub struct Guide {
    pub staff: Drawing,
    pub keyboard: Keyboard,
    pub text: String,
}

impl From<intervals::Guide> for Guide {
    fn from(g: intervals::Guide) -> Guide {
        Guide { staff: g.staff, keyboard: g.keyboard.into(), text: g.text.into() }
    }
}

/// What to show now.
#[derive(uniffi::Record)]
pub struct IntervalCard {
    pub staff: Drawing,
    /// Only after a wrong answer.
    pub keyboard: Option<Keyboard>,
    pub message: String,
    pub level: u32,
    pub title: String,
    pub points: u32,
    pub goal: u32,
    /// The buttons are numbers alone.
    pub counting: bool,
    /// What the buttons say.
    pub options: Vec<String>,
    /// The button to point out, once there was an answer.
    pub solution: Option<u32>,
    /// The wrong button pressed last.
    pub wrong: Option<u32>,
    /// Instead of a question, once the level is passed.
    pub pass: Option<Pass>,
    /// How long to wait after an answer before `next`.
    pub show_ms: u32,
}

/// Kotlin keeps `stored()` and hands it back to `new`. Every `random` is in `0.0..1.0`.
#[derive(uniffi::Object)]
pub struct IntervalTrainer {
    intervals: Mutex<Intervals>,
    sound: Mutex<Option<Playback>>,
}

impl IntervalTrainer {
    fn play(&self, pairs: &[[Pitch; 2]]) {
        let mut sound = self.sound.lock().unwrap();
        // Close the old stream before opening a new one. Without sound there is still the text.
        *sound = None;
        *sound = Playback::start(|sample_rate| render_pairs(pairs, sample_rate)).ok();
    }
}

#[uniffi::export]
impl IntervalTrainer {
    #[uniffi::constructor]
    pub fn new(stored: Option<String>, random: f64) -> Arc<IntervalTrainer> {
        let intervals = Mutex::new(Intervals::load(stored.as_deref(), random));
        Arc::new(IntervalTrainer { intervals, sound: Mutex::default() })
    }

    pub fn card(&self) -> IntervalCard {
        let x = self.intervals.lock().unwrap();
        IntervalCard {
            staff: x.staff(),
            keyboard: x.keyboard().map(Keyboard::from),
            message: x.message(),
            level: x.level() as u32,
            title: x.title(),
            points: x.points(),
            goal: GOAL,
            counting: x.counting(),
            options: x.options(),
            solution: x.solution(),
            wrong: x.wrong(),
            pass: x.passed().map(Pass::from),
            show_ms: SHOW_MS,
        }
    }

    /// The page of the level that is open.
    pub fn guide(&self) -> Guide {
        self.intervals.lock().unwrap().guide().into()
    }

    /// Plays the pairs on that page. How long to wait before `stop`, in ms.
    pub fn play_guide(&self) -> u32 {
        let guide = self.intervals.lock().unwrap().guide();
        self.play(&guide.sound);
        GUIDE_MS
    }

    pub fn levels(&self) -> Vec<Level> {
        self.intervals.lock().unwrap().rows().into_iter().map(Level::from).collect()
    }

    /// The level to go on with.
    pub fn current(&self) -> u32 {
        self.intervals.lock().unwrap().current() as u32
    }

    /// Where the learner is: "cấp 3/7".
    pub fn place(&self) -> String {
        self.intervals.lock().unwrap().place()
    }

    pub fn stored(&self) -> String {
        self.intervals.lock().unwrap().to_stored()
    }

    /// `true` the first time: the page of the level comes before the question.
    pub fn start(&self, level: u32, random: f64) -> bool {
        self.stop();
        self.intervals.lock().unwrap().start(level as usize, random)
    }

    /// Takes the answer `ms` after the question was shown, and plays the notes. `false` when it
    /// was already right: nothing changed.
    pub fn answer(&self, choice: u32, ms: f64) -> bool {
        let mut x = self.intervals.lock().unwrap();
        if x.is_right() {
            return false;
        }
        x.answer(choice, ms);
        self.play(&[x.pitches()]);
        true
    }

    /// Goes on if this question was answered right.
    pub fn next(&self, random: f64) -> bool {
        let mut x = self.intervals.lock().unwrap();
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
    fn goes_on_only_after_the_right_answer() {
        let x = IntervalTrainer::new(None, 0.0);
        assert!(x.start(2, 0.0) && !x.start(2, 0.0));
        assert!(!x.next(0.5));
        let right = (0..4).find(|&i| {
            x.answer(i, 100.0);
            x.card().wrong.is_none()
        });
        let card = x.card();
        assert_eq!((card.solution, card.wrong, card.options.len()), (right, None, 4));
        assert!(!x.answer(0, 100.0));
        assert!(x.next(0.5));
        assert_eq!((x.card().solution, x.current(), x.levels().len()), (None, 2, 7));
        assert!(x.card().keyboard.is_none());
    }
    #[test]
    fn going_on_does_not_cut_off_the_example() {
        let x = IntervalTrainer::new(None, 0.0);
        x.start(0, 0.0);
        x.play_guide();
        // `None` on a computer without sound, where this cannot fail.
        let playing = x.sound.lock().unwrap().is_some();
        x.next(0.5);
        assert_eq!(x.sound.lock().unwrap().is_some(), playing);
    }
}
