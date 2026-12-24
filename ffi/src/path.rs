//! The Path across the exercises, as Kotlin sees it.

use tapnotes_core::path::{self, Exercise, Path};

use crate::reading::Level;
use crate::theory::TheoryTopic;

/// What `stored()` of each exercise returned, where there is something.
#[derive(Default, uniffi::Record)]
pub struct Stored {
    pub reading: Option<String>,
    pub intervals: Option<String>,
    pub keys: Option<String>,
    pub chords: Option<String>,
    pub ear: Option<String>,
}

impl Stored {
    fn path(&self) -> Path {
        Path::load(|exercise| {
            let stored = match exercise {
                Exercise::Reading => &self.reading,
                Exercise::Intervals => &self.intervals,
                Exercise::Keys => &self.keys,
                Exercise::Chords => &self.chords,
                Exercise::Ear => &self.ear,
            };
            stored.as_deref()
        })
    }

    /// `levels` of `exercise` with the advice for those that are early.
    pub(crate) fn advise(&self, exercise: Exercise, mut levels: Vec<Level>) -> Vec<Level> {
        let path = self.path();
        for (level, row) in levels.iter_mut().enumerate() {
            row.advice = path.advice(path::Step { exercise, level });
        }
        levels
    }

    pub(crate) fn after(&self, exercise: Exercise, level: usize) -> Option<Step> {
        self.path().after(path::Step { exercise, level }).map(Step::from)
    }
}

/// The screen a step opens on.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Enum)]
pub enum Screen {
    Reading,
    Theory { topic: TheoryTopic },
    Ear,
}

/// A level to go on with.
#[derive(uniffi::Record)]
pub struct Step {
    pub screen: Screen,
    pub level: u32,
    /// What the button that opens it says.
    pub text: String,
}

impl From<path::Next> for Step {
    fn from(n: path::Next) -> Step {
        let screen = match n.step.exercise {
            Exercise::Reading => Screen::Reading,
            Exercise::Intervals => Screen::Theory { topic: TheoryTopic::Intervals },
            Exercise::Keys => Screen::Theory { topic: TheoryTopic::Keys },
            Exercise::Chords => Screen::Theory { topic: TheoryTopic::Chords },
            Exercise::Ear => Screen::Ear,
        };
        Step { screen, level: n.step.level as u32, text: n.text }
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
    use crate::{EarTrainer, Reader, TheoryTrainer};

    /// Progress with a star for the first `passed` of `count` levels, and points for the one after.
    fn stored(passed: usize, count: usize) -> Option<String> {
        let level = |i| {
            let (stars, points) = ((i < passed) as u32, if i == passed { 3 } else { 0 });
            format!(r#"{{"points":{points},"stars":{stars},"answers":{points},"ms":0.0}}"#)
        };
        let levels: Vec<_> = (0..count).map(level).collect();
        Some(format!(r#"{{"level":{},"levels":[{}],"seen":{:?}}}"#, passed.max(1) - 1, levels.join(","), vec![true; count]))
    }

    #[test]
    fn a_step_says_which_screen_and_level_to_open() {
        let next = |s| next_step(s).map(|s| (s.screen, s.level, s.text));
        assert_eq!(next(Stored::default()), Some((Screen::Reading, 0, "Đọc nốt · Cấp 1 · Khoá Sol".into())));
        // Every field reaches its own exercise.
        let mut s = Stored { reading: stored(8, 8), ..Default::default() };
        s.intervals = stored(7, 7);
        s.ear = stored(7, 10);
        s.keys = stored(1, 7);
        let step = next_step(s).unwrap();
        assert_eq!((step.screen, step.level), (Screen::Theory { topic: TheoryTopic::Keys }, 1));
        let seven = || stored(7, 7);
        let s =
            Stored { reading: stored(8, 8), intervals: seven(), keys: seven(), chords: seven(), ear: stored(9, 10) };
        let step = next_step(s).unwrap();
        assert_eq!((step.screen, step.level), (Screen::Ear, 9));
    }

    #[test]
    fn the_trainers_give_the_advice_and_the_step_after_their_level() {
        let four = || Stored { reading: stored(4, 8), ..Default::default() };
        let reader = Reader::new(stored(4, 8), 0.0);
        let levels = reader.levels(four());
        assert_eq!(levels[3].advice, None);
        assert_eq!(levels[4].advice.as_deref(), Some("Nên học trước: Quãng cấp 1"));
        assert_eq!((levels[4].points.as_deref(), levels[5].points.as_deref()), (Some("3/20"), None));
        let after = reader.after(four()).unwrap();
        assert_eq!((after.screen, after.level), (Screen::Theory { topic: TheoryTopic::Intervals }, 0));

        for topic in [TheoryTopic::Intervals, TheoryTopic::Keys, TheoryTopic::Chords] {
            let trainer = TheoryTrainer::new(topic, None, 0.0);
            let early = trainer.levels(Stored::default());
            assert!(early.iter().all(|l| l.advice.as_deref() == Some("Nên học trước: Đọc nốt cấp 1")));
            assert_eq!(trainer.after(Stored::default()).unwrap().screen, Screen::Reading);
        }
        let ear = EarTrainer::new(stored(1, 10), 0.0);
        let mut s = four();
        s.intervals = stored(2, 7);
        s.ear = stored(1, 10);
        let after = ear.after(s).unwrap();
        assert_eq!((after.screen, after.level), (Screen::Reading, 4));
        assert!(ear.levels(four())[1].advice.is_some());
    }
}
