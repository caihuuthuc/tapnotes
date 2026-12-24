//! Reading notes: one on a staff, to be named.

use std::sync::{Arc, Mutex};

use tapnotes_core::audio::Playback;
use tapnotes_core::level::{self, GOAL, LevelRow};
use tapnotes_core::path::Exercise;
use tapnotes_core::reading::{Reading, SHOW_MS};
use tapnotes_core::render::{render_note, render_notes};
use tapnotes_core::view::{STAFF_HEIGHT, STAFF_WIDTH, Shape};

use crate::path::{Step, Stored};
use crate::theory::Guide;

/// A level in the list.
#[derive(uniffi::Record)]
pub struct Level {
    pub title: String,
    pub about: String,
    pub state: String,
    /// "7/20"; `None` without points.
    pub points: Option<String>,
    /// What to learn first; the level still opens.
    pub advice: Option<String>,
}

/// What to show for a level just passed.
#[derive(uniffi::Record)]
pub struct Pass {
    pub title: String,
    pub stars: String,
    pub mean: String,
    pub hint: Option<String>,
}

impl From<LevelRow> for Level {
    fn from(l: LevelRow) -> Level {
        Level { title: l.title.into(), about: l.about.into(), state: l.state, points: l.points, advice: None }
    }
}

impl From<level::Pass> for Pass {
    fn from(p: level::Pass) -> Pass {
        Pass { title: p.title, stars: p.stars, mean: p.mean, hint: p.hint }
    }
}

/// What to show now.
#[derive(uniffi::Record)]
pub struct Card {
    pub shapes: Vec<Shape>,
    pub width: f64,
    pub height: f64,
    pub message: String,
    pub level: u32,
    pub title: String,
    pub points: u32,
    pub goal: u32,
    /// What the seven buttons say, from C.
    pub names: Vec<String>,
    /// The name to point out, once there was an answer.
    pub solution: Option<u32>,
    /// The wrong name pressed last.
    pub wrong: Option<u32>,
    /// Named wrongly, and not right yet.
    pub missed: bool,
    /// The sign chosen, -1 (flat) to 1 (sharp); `None` on the levels without signs.
    pub sign: Option<i32>,
    /// Instead of a question, once the level is passed.
    pub pass: Option<Pass>,
    /// How long to wait after an answer before `next`.
    pub show_ms: u32,
}

/// Kotlin keeps `stored()` and hands it back to `new`. Every `random` is in `0.0..1.0`.
#[derive(uniffi::Object)]
pub struct Reader {
    reading: Mutex<Reading>,
    sound: Mutex<Option<Playback>>,
}

impl Reader {
    fn play(&self, make: impl FnOnce(u32) -> Vec<f32>) {
        let mut sound = self.sound.lock().unwrap();
        // Close the old stream before opening a new one. Without sound there is still the text.
        *sound = None;
        *sound = Playback::start(make).ok();
    }
}

#[uniffi::export]
impl Reader {
    #[uniffi::constructor]
    pub fn new(stored: Option<String>, random: f64) -> Arc<Reader> {
        let reading = Mutex::new(Reading::load(stored.as_deref(), random));
        Arc::new(Reader { reading, sound: Mutex::default() })
    }

    pub fn card(&self) -> Card {
        let r = self.reading.lock().unwrap();
        Card {
            shapes: r.shapes(),
            width: STAFF_WIDTH,
            height: STAFF_HEIGHT,
            message: r.message(),
            level: r.level() as u32,
            title: r.title(),
            points: r.points(),
            goal: GOAL,
            names: r.names(),
            solution: r.solution(),
            wrong: r.wrong(),
            missed: r.solution().is_some() && !r.is_right(),
            sign: r.sign().map(i32::from),
            pass: r.passed().map(Pass::from),
            show_ms: SHOW_MS,
        }
    }

    pub fn levels(&self, stored: Stored) -> Vec<Level> {
        let rows = self.reading.lock().unwrap().rows();
        stored.advise(Exercise::Reading, rows.into_iter().map(Level::from).collect())
    }

    /// Where to go on once this level is passed; `None` at the end of the Path.
    pub fn after(&self, stored: Stored) -> Option<Step> {
        stored.after(Exercise::Reading, self.reading.lock().unwrap().level())
    }

    /// The level to go on with.
    pub fn current(&self) -> u32 {
        self.reading.lock().unwrap().current() as u32
    }

    pub fn summary(&self) -> String {
        self.reading.lock().unwrap().summary()
    }

    pub fn stored(&self) -> String {
        self.reading.lock().unwrap().to_stored()
    }

    /// `true` the first time: the page of the level comes before the note.
    pub fn start(&self, level: u32, random: f64) -> bool {
        self.stop();
        let mut r = self.reading.lock().unwrap();
        r.start(level as usize, random);
        r.see()
    }

    /// The page of the level that is open.
    pub fn guide(&self) -> Guide {
        self.reading.lock().unwrap().guide().into()
    }

    /// Plays the notes on that page. How long to wait before `stop`, in ms.
    pub fn play_guide(&self) -> u32 {
        let sound = self.reading.lock().unwrap().guide().sound;
        self.play(|sample_rate| render_notes(&sound.notes, sound.secs, sample_rate));
        sound.ms()
    }

    pub fn choose_sign(&self, sign: i32) {
        self.reading.lock().unwrap().choose_sign(sign.signum() as i8);
    }

    /// Takes the name `ms` after the note was shown, and plays the note. `false` when the note
    /// was already named right: nothing changed.
    pub fn answer(&self, name: u32, ms: f64) -> bool {
        let mut r = self.reading.lock().unwrap();
        if r.is_right() {
            return false;
        }
        r.answer(name, ms);
        self.play(|sample_rate| render_note(r.pitch(), sample_rate));
        true
    }

    /// Goes on if this note was named right.
    pub fn next(&self, random: f64) -> bool {
        let mut r = self.reading.lock().unwrap();
        let right = r.is_right();
        r.next(random);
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
    fn goes_on_only_after_the_right_name() {
        let r = Reader::new(None, 0.0); // C4
        assert!(!r.next(0.5));
        r.answer(3, 100.0);
        assert!(!r.next(0.5));
        let card = r.card();
        assert_eq!((card.solution, card.wrong, card.missed), (Some(0), Some(3), true));
        r.answer(0, 100.0);
        assert!(!r.answer(1, 100.0));
        assert!(r.next(0.5));
        assert_eq!((r.card().solution, r.card().sign, r.card().names.len()), (None, None, 7));
        assert!(r.start(5, 0.0) && !r.start(5, 0.0));
        r.choose_sign(-1);
        assert_eq!((r.card().sign, r.current(), r.levels(Stored::default()).len()), (Some(-1), 5, 8));
    }
}
