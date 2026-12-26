//! What there is to practise on a guitar: notes on the neck, chord shapes and strumming.

use std::sync::{Arc, Mutex};

use tapnotes_core::guitar::chord_shapes::{self, ChordShapes};
use tapnotes_core::guitar::places::{self, Places};
use tapnotes_core::guitar::strumming::{self, PATTERNS, Pattern};
use tapnotes_core::guitar::{Fret, STRINGS};
use tapnotes_core::lecture::Instrument;
use tapnotes_core::lesson::{Hand, Lesson};
use tapnotes_core::lesson_page;
use tapnotes_core::level::GOAL;
use tapnotes_core::path::{self, Path};
use tapnotes_core::progress::Progress;
use tapnotes_core::view::{Bar, Drawing};

use crate::path::{Step, advise};
use crate::reading::{Level, Pass};
use crate::speaker::Speaker;

#[uniffi::remote(Enum)]
pub enum Instrument {
    Piano,
    Guitar,
}

/// As it is shown, and as Kotlin keeps it for `load_instrument`.
#[uniffi::export]
pub fn instrument_name(instrument: Instrument) -> String {
    instrument.name().into()
}

/// The instrument chosen last time; the piano when there was none.
#[uniffi::export]
pub fn load_instrument(stored: Option<String>) -> Instrument {
    Instrument::load(stored.as_deref())
}

/// What `stored()` of each guitar exercise returned, where there is something.
#[derive(Default, uniffi::Record)]
pub struct GuitarStored {
    pub places: Option<String>,
    pub chord_shapes: Option<String>,
    pub strumming: Option<String>,
}

impl GuitarStored {
    fn path(&self) -> Path {
        Path::guitar(|exercise| match exercise {
            path::Exercise::Places => self.places.as_deref(),
            path::Exercise::ChordShapes => self.chord_shapes.as_deref(),
            path::Exercise::Strumming => self.strumming.as_deref(),
            _ => None,
        })
    }
}

/// The first step on the Path of the guitar not passed yet; `None` when all are.
#[uniffi::export]
pub fn next_guitar_step(stored: GuitarStored) -> Option<Step> {
    stored.path().next().map(Step::from)
}

/// The exercises of the guitar with levels.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Enum)]
pub enum GuitarTopic {
    Places,
    ChordShapes,
}

/// A picture for a topic.
#[uniffi::export]
pub fn guitar_picture(topic: GuitarTopic) -> Drawing {
    match topic {
        GuitarTopic::Places => places::picture(),
        GuitarTopic::ChordShapes => chord_shapes::picture(),
    }
}

#[uniffi::export]
pub fn strumming_picture() -> Drawing {
    strumming::picture()
}

/// "Dây 2, ngăn 1".
#[uniffi::export]
pub fn place_name(at: Fret) -> String {
    at.place()
}

/// The page that explains a level.
#[derive(uniffi::Record)]
pub struct GuitarGuide {
    pub drawings: Vec<Drawing>,
    /// They are chord diagrams, which stand side by side.
    pub diagrams: bool,
    pub text: String,
}

/// What to show now.
#[derive(uniffi::Record)]
pub struct GuitarCard {
    /// A written note.
    pub staff: Option<Drawing>,
    pub neck: Option<Drawing>,
    /// The chord diagram that is to be named.
    pub diagram: Option<Drawing>,
    /// The answer is a place on `neck`, for `answer_at`.
    pub finds: bool,
    /// The chord diagrams to pick from, one for each of `options`.
    pub diagrams: Vec<Drawing>,
    pub message: String,
    pub level: u32,
    pub title: String,
    pub points: u32,
    pub goal: u32,
    /// What the buttons say, or how the strings of each diagram are held.
    pub options: Vec<String>,
    /// The button to point out, once there was an answer.
    pub solution: Option<u32>,
    /// The wrong button or place pressed last, until the right one is.
    pub wrong: Option<u32>,
    /// Instead of a question, once the level is passed.
    pub pass: Option<Pass>,
    /// How long to wait after an answer before `next`.
    pub show_ms: u32,
}

enum Exercise {
    Places(Places),
    ChordShapes(ChordShapes),
}

impl Exercise {
    fn on_path(&self) -> path::Exercise {
        match self {
            Exercise::Places(_) => path::Exercise::Places,
            Exercise::ChordShapes(_) => path::Exercise::ChordShapes,
        }
    }
}

macro_rules! each {
    ($exercise:expr, $x:ident => $do:expr) => {
        match $exercise {
            Exercise::Places($x) => $do,
            Exercise::ChordShapes($x) => $do,
        }
    };
}

/// Kotlin keeps `stored()` and hands it back to `new`. Every `random` is in `0.0..1.0`.
#[derive(uniffi::Object)]
pub struct GuitarTrainer {
    exercise: Mutex<Exercise>,
    speaker: Speaker,
}

#[uniffi::export]
impl GuitarTrainer {
    #[uniffi::constructor]
    pub fn new(topic: GuitarTopic, stored: Option<String>, random: f64) -> Arc<GuitarTrainer> {
        let stored = stored.as_deref();
        let exercise = match topic {
            GuitarTopic::Places => Exercise::Places(Places::load(stored, random)),
            GuitarTopic::ChordShapes => Exercise::ChordShapes(ChordShapes::load(stored, random)),
        };
        Arc::new(GuitarTrainer { exercise: Mutex::new(exercise), speaker: Speaker::default() })
    }

    pub fn card(&self) -> GuitarCard {
        let exercise = self.exercise.lock().unwrap();
        let (staff, neck, finds, diagram, diagrams) = match &*exercise {
            Exercise::Places(x) => (x.staff(), x.neck(), x.finds(), None, Vec::new()),
            Exercise::ChordShapes(x) => (None, None, false, x.diagram(), x.diagrams()),
        };
        each!(&*exercise, x => GuitarCard {
            staff,
            neck,
            finds,
            diagram,
            diagrams,
            message: x.message(),
            level: x.level() as u32,
            title: x.title(),
            points: x.points(),
            goal: GOAL,
            options: x.options(),
            solution: x.solution(),
            wrong: x.wrong(),
            pass: x.passed().map(Pass::from),
            show_ms: x.sound().ms(),
        })
    }

    /// The page of the level that is open.
    pub fn guide(&self) -> GuitarGuide {
        let guide = each!(&*self.exercise.lock().unwrap(), x => x.guide());
        let diagrams = guide.drawings.iter().all(Drawing::is_diagram);
        GuitarGuide { diagrams, drawings: guide.drawings, text: guide.text.into() }
    }

    /// Plays the example on that page. How long to wait before `stop`, in ms.
    pub fn play_guide(&self) -> u32 {
        let sound = each!(&*self.exercise.lock().unwrap(), x => x.guide().sound);
        self.speaker.pluck(&sound);
        sound.ms()
    }

    pub fn levels(&self, stored: GuitarStored) -> Vec<Level> {
        let exercise = self.exercise.lock().unwrap();
        let rows = each!(&*exercise, x => x.rows());
        advise(&stored.path(), exercise.on_path(), rows.into_iter().map(Level::from).collect())
    }

    /// Where to go on once this level is passed; `None` at the end of the Path.
    pub fn after(&self, stored: GuitarStored) -> Option<Step> {
        let exercise = self.exercise.lock().unwrap();
        let index = each!(&*exercise, x => x.level());
        stored.path().after(path::Step { exercise: exercise.on_path(), index }).map(Step::from)
    }

    /// The level to go on with.
    pub fn current(&self) -> u32 {
        each!(&*self.exercise.lock().unwrap(), x => x.current() as u32)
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
        self.speaker.pluck(&each!(&*exercise, x => x.sound()));
        true
    }

    /// `answer` with a place on the neck.
    pub fn answer_at(&self, at: Fret, ms: f64) -> bool {
        let choice = match &*self.exercise.lock().unwrap() {
            Exercise::Places(x) if x.finds() && (1..=STRINGS).contains(&at.string) => x.choice_at(at),
            _ => return false,
        };
        self.answer(choice, ms)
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
        self.speaker.stop();
    }
}

/// A strumming pattern in the list.
#[derive(uniffi::Record)]
pub struct Strum {
    pub name: String,
    /// Its meter and strokes.
    pub about: String,
    /// The best tempo it was passed at.
    pub badge: Option<String>,
    /// What to learn before it, when its turn on the Path has not come.
    pub advice: Option<String>,
    pub tempo: u32,
    /// The upper number of its meter.
    pub meter: u8,
    pub bars: Vec<Bar>,
}

/// The strumming patterns and how far the learner got with them. Kotlin keeps `stored()` and hands it back to `new`.
#[derive(uniffi::Object)]
pub struct Strumming {
    progress: Mutex<Progress>,
}

const HAND: Option<Hand> = Some(Hand::Right);

fn lessons() -> Vec<Lesson> {
    PATTERNS.iter().map(Pattern::lesson).collect()
}

#[uniffi::export]
impl Strumming {
    #[uniffi::constructor]
    pub fn new(stored: Option<String>) -> Arc<Strumming> {
        Arc::new(Strumming { progress: Mutex::new(Progress::load(stored.as_deref())) })
    }

    pub fn patterns(&self, stored: GuitarStored) -> Vec<Strum> {
        let progress = self.progress.lock().unwrap();
        let path = stored.path();
        let strum = |(index, p): (usize, &Pattern)| {
            let lesson = p.lesson();
            Strum {
                name: p.name.into(),
                about: p.about(),
                badge: progress.badge(&lesson, HAND),
                advice: path.advice(path::Step { exercise: path::Exercise::Strumming, index }),
                tempo: lesson.tempo as u32,
                meter: lesson.meter.0,
                bars: p.bars(),
            }
        };
        PATTERNS.iter().enumerate().map(strum).collect()
    }

    /// How many patterns are passed.
    pub fn passed_label(&self) -> String {
        self.progress.lock().unwrap().passed_label(&lessons(), "kiểu")
    }

    /// As `Shelf.reminds`, before a pattern.
    pub fn reminds(&self, calibrated: bool, reminded: bool) -> bool {
        lesson_page::reminds_to_calibrate(&self.progress.lock().unwrap(), calibrated, reminded)
    }

    /// The pattern was passed at `bpm`.
    pub fn pass(&self, name: String, bpm: u32) {
        if Pattern::named(&name).is_some() {
            self.progress.lock().unwrap().pass(&name, HAND, bpm);
        }
    }

    pub fn stored(&self) -> String {
        self.progress.lock().unwrap().to_stored()
    }

    /// Where to go on once the pattern is passed; `None` at the end of the Path.
    pub fn after(&self, name: String, stored: GuitarStored) -> Option<Step> {
        let index = PATTERNS.iter().position(|p| p.name == name)?;
        stored.path().after(path::Step { exercise: path::Exercise::Strumming, index }).map(Step::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Screen;
    use tapnotes_core::view::Shape;

    fn passed(count: usize) -> Option<String> {
        let levels = vec![r#"{"points":0,"stars":1,"answers":0,"ms":0.0}"#; count].join(",");
        Some(format!(r#"{{"level":0,"levels":[{levels}],"seen":[]}}"#))
    }

    #[test]
    fn a_note_is_found_by_its_place() {
        let x = GuitarTrainer::new(GuitarTopic::Places, None, 0.0);
        assert!(x.start(0, 0.0) && !x.start(0, 0.0));
        let card = (0..100).map(|i| { x.start(0, i as f64 / 100.0); x.card() }).find(|c| c.finds).unwrap();
        assert!(card.staff.is_some() && card.options.is_empty());
        assert!(!x.next(0.0) && !x.answer_at(Fret { string: 9, fret: 0 }, 1.0));
        let right = [0, 1, 3].into_iter().find(|&fret| {
            assert!(x.answer_at(Fret { string: 1, fret }, 100.0));
            x.card().wrong.is_none()
        });
        assert!(right.is_some() && !x.answer_at(Fret { string: 1, fret: 0 }, 1.0));
        let lit = x.card().neck.unwrap().shapes.into_iter().filter(|s| matches!(s, Shape::Fret { on: true, .. })).count();
        assert_eq!(lit, 1);
        assert!(x.next(0.5));
    }

    #[test]
    fn a_chord_is_named_or_picked() {
        let x = GuitarTrainer::new(GuitarTopic::ChordShapes, None, 0.0);
        let cards: Vec<GuitarCard> = (0..50).map(|i| { x.start(1, i as f64 / 50.0); x.card() }).collect();
        assert!(cards.iter().all(|c| c.options.len() == 4 && !c.finds && c.diagram.is_some() == c.diagrams.is_empty()));
        assert!(cards.iter().any(|c| c.diagrams.len() == 4) && cards.iter().any(|c| c.diagram.is_some()));
        assert!(x.guide().drawings.len() == 4 && x.guide().diagrams);
    }

    #[test]
    fn a_step_opens_the_exercise_it_is_of() {
        let next = |s| next_guitar_step(s).map(|s| (s.screen, s.level));
        assert_eq!(next(GuitarStored::default()), Some((Screen::Guitar { topic: GuitarTopic::Places }, 0)));
        let places = || passed(11);
        let stored = GuitarStored { places: places(), ..Default::default() };
        assert_eq!(next(stored), Some((Screen::Guitar { topic: GuitarTopic::ChordShapes }, 0)));
        let stored = || GuitarStored { places: places(), chord_shapes: passed(7), strumming: None };
        assert_eq!(next(stored()), Some((Screen::Strumming { pattern: PATTERNS[0].name.into() }, 0)));

        let strums = Strumming::new(None);
        strums.pass(PATTERNS[0].name.into(), 70);
        let stored = GuitarStored { strumming: Some(strums.stored()), ..stored() };
        let after = strums.after(PATTERNS[0].name.into(), stored).unwrap();
        assert_eq!(after.screen, Screen::Strumming { pattern: PATTERNS[1].name.into() });
        assert_eq!(strums.passed_label(), "Đã qua 1/12 kiểu");
        let rows = strums.patterns(GuitarStored::default());
        assert_eq!((rows[0].badge.as_deref(), rows[0].bars.len()), (Some("✓ 70 BPM"), 4));
        assert!(rows[2].advice.is_some());
    }

    #[test]
    fn the_instrument_is_remembered_by_its_name() {
        for i in Instrument::ALL {
            assert_eq!(load_instrument(Some(instrument_name(i))), i);
        }
        assert_eq!(load_instrument(None), Instrument::Piano);
    }
}
