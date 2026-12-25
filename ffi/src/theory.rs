//! Music theory: what is on a staff, to be named. One trainer for every topic.

use std::sync::{Arc, Mutex};

use tapnotes_core::audio::Playback;
use tapnotes_core::chords::{self, Chords};
use tapnotes_core::intervals::{self, Intervals};
use tapnotes_core::keys::{self, Keys};
use tapnotes_core::level::GOAL;
use tapnotes_core::path;
use tapnotes_core::render::{render_notes, render_pairs};
use tapnotes_core::view::Drawing;

use crate::path::{Step, Stored};
use crate::reading::{Level, Pass};

/// How long the pairs of a page about intervals sound.
const GUIDE_MS: u32 = 2200;

#[derive(Clone, Copy, Debug, PartialEq, uniffi::Enum)]
pub enum TheoryTopic {
    Intervals,
    Keys,
    Chords,
}

/// A picture for a topic.
#[uniffi::export]
pub fn topic_picture(topic: TheoryTopic) -> Drawing {
    match topic {
        TheoryTopic::Intervals => intervals::picture(),
        TheoryTopic::Keys => keys::picture(),
        TheoryTopic::Chords => chords::picture(),
    }
}

/// The piano with notes marked.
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

impl From<keys::Guide> for Guide {
    fn from(g: keys::Guide) -> Guide {
        Guide { staff: g.staff, keyboard: g.keyboard.into(), text: g.text.into() }
    }
}

/// What to show now.
#[derive(uniffi::Record)]
pub struct TheoryCard {
    pub staff: Drawing,
    /// The staff needs the width of the screen, and no keyboard comes beside it.
    pub wide: bool,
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
    /// The international symbols of `options`; empty when they have none.
    pub symbols: Vec<String>,
    /// The button to point out, once there was an answer.
    pub solution: Option<u32>,
    /// The wrong button pressed last.
    pub wrong: Option<u32>,
    /// Instead of a question, once the level is passed.
    pub pass: Option<Pass>,
    /// How long to wait after an answer before `next`.
    pub show_ms: u32,
}

enum Exercise {
    Intervals(Intervals),
    Keys(Keys),
    Chords(Chords),
}

impl Exercise {
    fn on_path(&self) -> path::Exercise {
        match self {
            Exercise::Intervals(_) => path::Exercise::Intervals,
            Exercise::Keys(_) => path::Exercise::Keys,
            Exercise::Chords(_) => path::Exercise::Chords,
        }
    }
}

/// The same for every topic: their exercises have these functions in common.
macro_rules! each {
    ($exercise:expr, $x:ident => $do:expr) => {
        match $exercise {
            Exercise::Intervals($x) => $do,
            Exercise::Keys($x) => $do,
            Exercise::Chords($x) => $do,
        }
    };
}

/// Kotlin keeps `stored()` and hands it back to `new`. Every `random` is in `0.0..1.0`.
#[derive(uniffi::Object)]
pub struct TheoryTrainer {
    exercise: Mutex<Exercise>,
    sound: Mutex<Option<Playback>>,
}

impl TheoryTrainer {
    fn play(&self, make: impl FnOnce(u32) -> Vec<f32>) {
        let mut sound = self.sound.lock().unwrap();
        // Close the old stream before opening a new one. Without sound there is still the text.
        *sound = None;
        *sound = Playback::start(make).ok();
    }

    fn play_notes(&self, sound: &keys::Sound) {
        self.play(|sample_rate| render_notes(&sound.notes, sound.secs, sample_rate));
    }
}

#[uniffi::export]
impl TheoryTrainer {
    #[uniffi::constructor]
    pub fn new(topic: TheoryTopic, stored: Option<String>, random: f64) -> Arc<TheoryTrainer> {
        let stored = stored.as_deref();
        let exercise = match topic {
            TheoryTopic::Intervals => Exercise::Intervals(Intervals::load(stored, random)),
            TheoryTopic::Keys => Exercise::Keys(Keys::load(stored, random)),
            TheoryTopic::Chords => Exercise::Chords(Chords::load(stored, random)),
        };
        Arc::new(TheoryTrainer { exercise: Mutex::new(exercise), sound: Mutex::default() })
    }

    pub fn card(&self) -> TheoryCard {
        let exercise = self.exercise.lock().unwrap();
        let (wide, symbols, show_ms) = match &*exercise {
            Exercise::Intervals(_) => (false, Vec::new(), intervals::SHOW_MS),
            Exercise::Keys(x) => (x.wide(), x.symbols(), x.sound().ms()),
            Exercise::Chords(x) => (false, x.symbols(), x.sound().ms()),
        };
        each!(&*exercise, x => TheoryCard {
            staff: x.staff(),
            wide,
            keyboard: x.keyboard().map(Keyboard::from),
            message: x.message(),
            level: x.level() as u32,
            title: x.title(),
            points: x.points(),
            goal: GOAL,
            counting: x.counting(),
            options: x.options(),
            symbols,
            solution: x.solution(),
            wrong: x.wrong(),
            pass: x.passed().map(Pass::from),
            show_ms,
        })
    }

    /// The page of the level that is open.
    pub fn guide(&self) -> Guide {
        each!(&*self.exercise.lock().unwrap(), x => x.guide().into())
    }

    /// Plays the example on that page. How long to wait before `stop`, in ms.
    pub fn play_guide(&self) -> u32 {
        let sound = match &*self.exercise.lock().unwrap() {
            Exercise::Intervals(x) => {
                self.play(|sample_rate| render_pairs(&x.guide().sound, sample_rate));
                return GUIDE_MS;
            }
            Exercise::Keys(x) => x.guide().sound,
            Exercise::Chords(x) => x.guide().sound,
        };
        self.play_notes(&sound);
        sound.ms()
    }

    pub fn levels(&self, stored: Stored) -> Vec<Level> {
        let exercise = self.exercise.lock().unwrap();
        let rows = each!(&*exercise, x => x.rows());
        stored.advise(exercise.on_path(), rows.into_iter().map(Level::from).collect())
    }

    /// Where to go on once this level is passed; `None` at the end of the Path.
    pub fn after(&self, stored: Stored) -> Option<Step> {
        let exercise = self.exercise.lock().unwrap();
        stored.after(exercise.on_path(), each!(&*exercise, x => x.level()))
    }

    /// The level to go on with.
    pub fn current(&self) -> u32 {
        each!(&*self.exercise.lock().unwrap(), x => x.current() as u32)
    }

    /// Where the learner is: "cấp 3/7".
    pub fn place(&self) -> String {
        each!(&*self.exercise.lock().unwrap(), x => x.place())
    }

    pub fn stored(&self) -> String {
        each!(&*self.exercise.lock().unwrap(), x => x.to_stored())
    }

    /// `true` the first time: the page of the level comes before the question.
    pub fn start(&self, level: u32, random: f64) -> bool {
        self.stop();
        each!(&mut *self.exercise.lock().unwrap(), x => x.start(level as usize, random))
    }

    /// Takes the answer `ms` after the question was shown, and plays what was asked about. `false`
    /// when it was already right: nothing changed.
    pub fn answer(&self, choice: u32, ms: f64) -> bool {
        let mut exercise = self.exercise.lock().unwrap();
        if each!(&*exercise, x => x.is_right()) {
            return false;
        }
        each!(&mut *exercise, x => x.answer(choice, ms));
        match &*exercise {
            Exercise::Intervals(x) => self.play(|sample_rate| render_pairs(&[x.pitches()], sample_rate)),
            Exercise::Keys(x) => self.play_notes(&x.sound()),
            Exercise::Chords(x) => self.play_notes(&x.sound()),
        }
        true
    }

    /// Goes on if this question was answered right.
    pub fn next(&self, random: f64) -> bool {
        each!(&mut *self.exercise.lock().unwrap(), x => {
            let right = x.is_right();
            x.next(random);
            right
        })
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
        let x = TheoryTrainer::new(TheoryTopic::Intervals, None, 0.0);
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
        assert_eq!((x.card().solution, x.current(), x.levels(Stored::default()).len()), (None, 2, 7));
        assert!(x.card().keyboard.is_none());
    }

    #[test]
    fn going_on_does_not_cut_off_the_example() {
        let x = TheoryTrainer::new(TheoryTopic::Intervals, None, 0.0);
        x.start(0, 0.0);
        x.play_guide();
        // `None` on a computer without sound, where this cannot fail.
        let playing = x.sound.lock().unwrap().is_some();
        x.next(0.5);
        assert_eq!(x.sound.lock().unwrap().is_some(), playing);
    }

    #[test]
    fn chords_have_symbols_and_a_seventh_waits_for_its_fourth_note() {
        let x = TheoryTrainer::new(TheoryTopic::Chords, None, 0.0);
        x.start(2, 0.0);
        let triad = x.card();
        assert_eq!((triad.options.len(), triad.symbols.len(), triad.counting), (7, 7, false));
        let times: std::collections::BTreeSet<u32> = (0..20)
            .map(|i| {
                x.start(4, i as f64 / 20.0);
                x.card().show_ms
            })
            .collect();
        // Three or four notes of 0.5 s, then the chord.
        assert_eq!(times.into_iter().collect::<Vec<_>>(), [triad.show_ms, triad.show_ms + 500]);
        let back = TheoryTrainer::new(TheoryTopic::Chords, Some(x.stored()), 0.0);
        assert_eq!((back.card().title.as_str(), back.levels(Stored::default()).len()), ("Cấp 5 · Bảy át", 7));
    }

    #[test]
    fn keys_have_symbols_and_wait_for_their_scale() {
        let x = TheoryTrainer::new(TheoryTopic::Keys, None, 0.0);
        x.start(0, 0.0);
        let pair = x.card().show_ms;
        x.start(5, 0.0);
        let card = x.card();
        assert_eq!((card.options.len(), card.symbols.len(), card.wide), (9, 9, false));
        assert!(pair < card.show_ms);
        x.start(6, 0.0);
        assert!(x.card().wide && x.card().symbols.is_empty());
        let back = TheoryTrainer::new(TheoryTopic::Keys, Some(x.stored()), 0.0);
        assert_eq!((back.card().title, back.levels(Stored::default())[0].title.as_str()), (x.card().title, "Cung và nửa cung"));
    }
}
