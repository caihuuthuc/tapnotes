//! The Path across the exercises, as Kotlin sees it.

use tapnotes_core::builtins;
use tapnotes_core::guitar::strumming::PATTERNS;
use tapnotes_core::path::{self, Exercise, Path};

use crate::guitar::GuitarTopic;
use crate::reading::Level;
use crate::theory::TheoryTopic;

/// What `stored()` of each exercise returned, where there is something.
#[derive(Default, uniffi::Record)]
pub struct Stored {
    /// `progress()` of the shelf.
    pub rhythm: Option<String>,
    pub reading: Option<String>,
    pub intervals: Option<String>,
    pub keys: Option<String>,
    pub chords: Option<String>,
    pub ear: Option<String>,
}

impl Stored {
    pub(crate) fn path(&self) -> Path {
        Path::load(|exercise| {
            let stored = match exercise {
                Exercise::Rhythm => &self.rhythm,
                Exercise::Reading => &self.reading,
                Exercise::Intervals => &self.intervals,
                Exercise::Keys => &self.keys,
                Exercise::Chords => &self.chords,
                Exercise::Ear => &self.ear,
                Exercise::Places | Exercise::ChordShapes | Exercise::Strumming => return None,
            };
            stored.as_deref()
        })
    }

    /// `levels` of `exercise` with the advice for those that are early.
    pub(crate) fn advise(&self, exercise: Exercise, levels: Vec<Level>) -> Vec<Level> {
        advise(&self.path(), exercise, levels)
    }

    pub(crate) fn after(&self, exercise: Exercise, level: usize) -> Option<Step> {
        self.path().after(path::Step { exercise, index: level }).map(Step::from)
    }
}

/// `levels` of `exercise` with what `path` advises for those that are early.
pub(crate) fn advise(path: &Path, exercise: Exercise, mut levels: Vec<Level>) -> Vec<Level> {
    for (index, row) in levels.iter_mut().enumerate() {
        row.advice = path.advice(path::Step { exercise, index });
    }
    levels
}

/// The built-in lesson at `index` as a step of the Path.
pub(crate) fn on_path(index: usize) -> path::Step {
    path::Step { exercise: Exercise::Rhythm, index }
}

/// The screen a step opens on.
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum Screen {
    Rhythm { lesson: String },
    Reading,
    Theory { topic: TheoryTopic },
    Ear,
    Guitar { topic: GuitarTopic },
    Strumming { pattern: String },
}

/// A level or lesson to go on with.
#[derive(uniffi::Record)]
pub struct Step {
    pub screen: Screen,
    /// Of an exercise with levels, from 0.
    pub level: u32,
    /// What the button that opens it says.
    pub text: String,
}

impl From<path::Next> for Step {
    fn from(n: path::Next) -> Step {
        let index = n.step.index;
        let screen = match n.step.exercise {
            Exercise::Rhythm => Screen::Rhythm { lesson: builtins::all().swap_remove(index).name },
            Exercise::Reading => Screen::Reading,
            Exercise::Intervals => Screen::Theory { topic: TheoryTopic::Intervals },
            Exercise::Keys => Screen::Theory { topic: TheoryTopic::Keys },
            Exercise::Chords => Screen::Theory { topic: TheoryTopic::Chords },
            Exercise::Ear => Screen::Ear,
            Exercise::Places => Screen::Guitar { topic: GuitarTopic::Places },
            Exercise::ChordShapes => Screen::Guitar { topic: GuitarTopic::ChordShapes },
            Exercise::Strumming => Screen::Strumming { pattern: PATTERNS[index].name.into() },
        };
        Step { screen, level: index as u32, text: n.text }
    }
}

/// The first step on the Path not passed yet; `None` when all are.
#[uniffi::export]
pub fn next_step(stored: Stored) -> Option<Step> {
    stored.path().next().map(Step::from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EarTrainer, Reader, Shelf, TheoryTrainer};

    /// Progress with a star for the first `passed` of `count` levels, and points for the one after.
    fn stored(passed: usize, count: usize) -> Option<String> {
        let level = |i| {
            let (stars, points) = ((i < passed) as u32, if i == passed { 3 } else { 0 });
            format!(r#"{{"points":{points},"stars":{stars},"answers":{points},"ms":0.0}}"#)
        };
        let levels: Vec<_> = (0..count).map(level).collect();
        Some(format!(r#"{{"level":{},"levels":[{}],"seen":{:?}}}"#, passed.max(1) - 1, levels.join(","), vec![true; count]))
    }

    /// Progress with the first `passed` lessons passed with both hands.
    fn lessons(passed: usize) -> Option<String> {
        let shelf = Shelf::new(None, None, None);
        for lesson in builtins::all().into_iter().take(passed) {
            shelf.pass(lesson.name, None, 40);
        }
        Some(shelf.progress())
    }

    #[test]
    fn a_step_says_which_screen_and_level_to_open() {
        let next = |s| next_step(s).map(|s| (s.screen, s.level, s.text));
        let first = Screen::Rhythm { lesson: "Nốt đen, tay phải".into() };
        assert_eq!(next(Stored::default()), Some((first, 0, "Luyện nhịp · Nốt đen, tay phải".into())));
        let s = Stored { rhythm: lessons(4), ..Default::default() };
        assert_eq!(next(s), Some((Screen::Reading, 0, "Đọc nốt · Cấp 1 · Khoá Sol".into())));
        // Every field reaches its own exercise.
        let mut s = Stored { rhythm: lessons(32), reading: stored(8, 8), ..Default::default() };
        s.intervals = stored(7, 7);
        s.ear = stored(7, 10);
        s.keys = stored(1, 7);
        let step = next_step(s).unwrap();
        assert_eq!((step.screen, step.level), (Screen::Theory { topic: TheoryTopic::Keys }, 1));
        let seven = || stored(7, 7);
        let s = Stored {
            rhythm: lessons(32),
            reading: stored(8, 8),
            intervals: seven(),
            keys: seven(),
            chords: seven(),
            ear: stored(9, 10),
        };
        let step = next_step(s).unwrap();
        assert_eq!((step.screen, step.level), (Screen::Ear, 9));
    }

    #[test]
    fn the_trainers_give_the_advice_and_the_step_after_their_level() {
        let four = || Stored { rhythm: lessons(32), reading: stored(4, 8), ..Default::default() };
        let reader = Reader::new(stored(4, 8), 0.0);
        let levels = reader.levels(four());
        assert_eq!(levels[3].advice, None);
        assert_eq!(levels[4].advice.as_deref(), Some("Nên học trước: Quãng cấp 1"));
        assert_eq!((levels[4].points.as_deref(), levels[5].points.as_deref()), (Some("3/20"), None));
        let after = reader.after(four()).unwrap();
        assert_eq!((after.screen, after.level), (Screen::Theory { topic: TheoryTopic::Intervals }, 0));

        for topic in [TheoryTopic::Intervals, TheoryTopic::Keys, TheoryTopic::Chords] {
            let trainer = TheoryTrainer::new(topic, None, 0.0);
            let early = trainer.levels(Stored { rhythm: lessons(4), ..Default::default() });
            assert!(early.iter().all(|l| l.advice.as_deref() == Some("Nên học trước: Đọc nốt cấp 1")));
            assert_eq!(trainer.after(Stored { rhythm: lessons(4), ..Default::default() }).unwrap().screen, Screen::Reading);
        }
        let ear = EarTrainer::new(stored(1, 10), 0.0);
        let mut s = four();
        s.intervals = stored(2, 7);
        s.ear = stored(1, 10);
        let after = ear.after(s).unwrap();
        assert_eq!((after.screen, after.level), (Screen::Reading, 4));
        assert!(ear.levels(four())[1].advice.is_some());
    }

    #[test]
    fn the_shelf_gives_the_advice_the_count_and_the_step_after_a_lesson() {
        let shelf = Shelf::new(None, lessons(5), None);
        let own = shelf.import(tapnotes_core::file::to_json(&shelf.lesson(""))).unwrap();
        let s = || Stored { rhythm: Some(shelf.progress()), ..Default::default() };
        let rows = shelf.rows(Some(0), s());
        assert_eq!((rows[4].advice.as_deref(), rows[5].advice.as_deref()), (None, Some("Nên học trước: Đọc nốt cấp 1")));
        assert_eq!((&rows[32].name, rows[32].advice.as_deref()), (&own, None));
        assert_eq!(shelf.passed_label(), "Đã qua 5/32 bài");

        let after = shelf.after("Móc đơn, tay trái".into(), s()).unwrap();
        assert_eq!((after.screen, after.level), (Screen::Reading, 0));
        let read = Stored { reading: stored(4, 8), ..s() };
        let after = shelf.after("Móc đơn, tay trái".into(), read).unwrap();
        assert_eq!(after.screen, Screen::Rhythm { lesson: "Nốt tròn và nốt trắng".into() });
        // Imported lessons are not on the Path.
        assert!(shelf.after(own, s()).is_none());
    }
}
