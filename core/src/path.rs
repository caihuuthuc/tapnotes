//! The Path: the one order in which a beginner is advised to learn, across the exercises.

use std::ops::RangeInclusive;

use Exercise::*;

use crate::level::{LevelRow, title};
use crate::{chords, ear, intervals, keys, reading};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exercise {
    Reading,
    Intervals,
    Keys,
    Chords,
    Ear,
}

/// A level of an exercise. `level` counts from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub exercise: Exercise,
    pub level: usize,
}

/// A step to go on with, and what the button that opens it says.
#[derive(Clone, Debug, PartialEq)]
pub struct Next {
    pub step: Step,
    pub text: String,
}

/// Stage by stage, and within a stage in this order. Levels count from 1 here, as on screen.
const STAGES: [&[(Exercise, RangeInclusive<usize>)]; 7] = [
    &[(Reading, 1..=4)],
    &[(Intervals, 1..=2), (Ear, 1..=1)],
    &[(Reading, 5..=6)],
    &[(Keys, 1..=1)],
    &[(Intervals, 3..=7), (Ear, 2..=7)],
    &[(Reading, 7..=8), (Keys, 2..=7)],
    &[(Chords, 1..=7), (Ear, 8..=10)],
];

struct Item {
    stage: usize,
    step: Step,
    title: &'static str,
    passed: bool,
}

/// The Path with what the learner has passed on it.
pub struct Path {
    items: Vec<Item>,
}

fn name(exercise: Exercise) -> &'static str {
    match exercise {
        Reading => "Đọc nốt",
        Intervals => "Quãng",
        Keys => "Gam và giọng",
        Chords => "Hợp âm",
        Ear => "Luyện tai",
    }
}

fn rows(exercise: Exercise, stored: Option<&str>) -> Vec<LevelRow> {
    match exercise {
        Reading => reading::Reading::load(stored, 0.0).rows(),
        Intervals => intervals::Intervals::load(stored, 0.0).rows(),
        Keys => keys::Keys::load(stored, 0.0).rows(),
        Chords => chords::Chords::load(stored, 0.0).rows(),
        Ear => ear::Ear::load(stored, 0.0).rows(),
    }
}

impl Path {
    /// `stored` gives what `to_stored` of an exercise returned earlier, if anything.
    pub fn load<'a>(stored: impl Fn(Exercise) -> Option<&'a str>) -> Path {
        let levels = [Reading, Intervals, Keys, Chords, Ear].map(|e| (e, rows(e, stored(e))));
        let mut items = Vec::new();
        for (stage, parts) in STAGES.iter().enumerate() {
            for (exercise, range) in parts.iter() {
                let (_, rows) = levels.iter().find(|l| l.0 == *exercise).expect("every exercise is loaded");
                items.extend(range.clone().map(|n| {
                    let row = &rows[n - 1];
                    let step = Step { exercise: *exercise, level: n - 1 };
                    Item { stage, step, title: row.title, passed: row.passed }
                }));
            }
        }
        Path { items }
    }

    /// The first step not passed yet; `None` when all are.
    pub fn next(&self) -> Option<Next> {
        let Item { step, title: about, .. } = *self.items.iter().find(|i| !i.passed)?;
        Some(Next { step, text: format!("{} · {}", name(step.exercise), title(step.level, about)) })
    }

    /// Where to go on once `step` is passed: the level after it, unless that is early.
    pub fn after(&self, step: Step) -> Option<Next> {
        let following = Step { level: step.level + 1, ..step };
        let item = self.items.iter().find(|i| i.step == following && self.held_back_by(i).is_none());
        let item = item.or_else(|| self.items.iter().find(|i| !i.passed))?;
        if item.step.exercise == step.exercise {
            Some(Next { step: item.step, text: title(item.step.level, item.title) })
        } else {
            self.next()
        }
    }

    /// What to learn before `step`, if it is early.
    pub fn advice(&self, step: Step) -> Option<String> {
        let first = self.held_back_by(self.items.iter().find(|i| i.step == step)?)?.step;
        Some(format!("Nên học trước: {} cấp {}", name(first.exercise), first.level + 1))
    }

    /// The first thing not passed in an earlier stage, or before `item` in the same exercise.
    fn held_back_by(&self, item: &Item) -> Option<&Item> {
        if item.passed {
            return None;
        }
        let before = self.items.iter().take_while(|i| i.step != item.step);
        before.filter(|i| !i.passed).find(|i| i.stage < item.stage || i.step.exercise == item.step.exercise)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXERCISES: [(Exercise, usize); 5] = [(Reading, 8), (Intervals, 7), (Keys, 7), (Chords, 7), (Ear, 10)];

    /// Progress as the exercises store it, with a star for each of these levels, counted from 1.
    fn stars(exercise: Exercise, passed: &[usize]) -> String {
        let count = EXERCISES.iter().find(|e| e.0 == exercise).unwrap().1;
        let levels: Vec<_> = (1..=count)
            .map(|n| format!(r#"{{"points":0,"stars":{},"answers":0,"ms":0.0}}"#, passed.contains(&n) as u32))
            .collect();
        format!(r#"{{"level":0,"levels":[{}],"seen":{:?}}}"#, levels.join(","), vec![true; count])
    }

    fn path(passed: &[(Exercise, &[usize])]) -> Path {
        let stored: Vec<_> = passed.iter().map(|&(e, levels)| (e, stars(e, levels))).collect();
        Path::load(|e| stored.iter().find(|s| s.0 == e).map(|s| s.1.as_str()))
    }

    /// `n` counts from 1, as on screen.
    fn step(exercise: Exercise, n: usize) -> Step {
        Step { exercise, level: n - 1 }
    }

    fn next(path: &Path) -> Option<Step> {
        path.next().map(|n| n.step)
    }

    const ALL: [(Exercise, &[usize]); 5] = [
        (Reading, &[1, 2, 3, 4, 5, 6, 7, 8]),
        (Intervals, &[1, 2, 3, 4, 5, 6, 7]),
        (Keys, &[1, 2, 3, 4, 5, 6, 7]),
        (Chords, &[1, 2, 3, 4, 5, 6, 7]),
        (Ear, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10]),
    ];

    #[test]
    fn every_level_is_on_the_path_exactly_once() {
        let none = |_| None;
        for (exercise, _) in EXERCISES {
            let mut on_path: Vec<_> =
                Path::load(none).items.iter().filter(|i| i.step.exercise == exercise).map(|i| i.step.level).collect();
            on_path.sort();
            assert_eq!(on_path, (0..rows(exercise, None).len()).collect::<Vec<_>>(), "{exercise:?}");
        }
    }

    #[test]
    fn a_beginner_is_led_through_the_stages_in_order() {
        let mut passed: Vec<(Exercise, Vec<usize>)> = EXERCISES.map(|e| (e.0, Vec::new())).into();
        let mut order = Vec::new();
        loop {
            let now: Vec<_> = passed.iter().map(|(e, l)| (*e, l.as_slice())).collect();
            let Some(Next { step, .. }) = path(&now).next() else { break };
            assert_eq!(path(&now).advice(step), None, "{step:?}");
            order.push((step.exercise, step.level + 1));
            passed.iter_mut().find(|p| p.0 == step.exercise).unwrap().1.push(step.level + 1);
        }
        let table = [
            (Reading, 1..=4),
            (Intervals, 1..=2),
            (Ear, 1..=1),
            (Reading, 5..=6),
            (Keys, 1..=1),
            (Intervals, 3..=7),
            (Ear, 2..=7),
            (Reading, 7..=8),
            (Keys, 2..=7),
            (Chords, 1..=7),
            (Ear, 8..=10),
        ];
        let expected: Vec<_> = table.into_iter().flat_map(|(e, levels)| levels.map(move |n| (e, n))).collect();
        assert_eq!(order, expected);
    }

    #[test]
    fn the_button_names_the_exercise_and_the_level() {
        assert_eq!(path(&[]).next().unwrap().text, "Đọc nốt · Cấp 1 · Khoá Sol");
        assert_eq!(path(&[(Reading, &[1, 2, 3, 4])]).next().unwrap().text, "Quãng · Cấp 1 · Đếm tới 5");
    }

    #[test]
    fn what_was_passed_out_of_turn_counts_and_the_first_gap_comes_next() {
        let p = path(&[(Reading, &[1, 2, 4]), (Chords, &[1])]);
        assert_eq!(next(&p), Some(step(Reading, 3)));
        let p = path(&[(Reading, &[1, 2, 3, 4]), (Intervals, &[1, 2])]);
        assert_eq!(next(&p), Some(step(Ear, 1)));
        assert_eq!(next(&path(&ALL)), None);
    }

    #[test]
    fn an_early_level_names_the_first_thing_to_learn() {
        let p = path(&[(Reading, &[1, 2, 3, 4])]);
        let advice = |e, n| p.advice(step(e, n));
        // The same exercise, then another one.
        assert_eq!(advice(Intervals, 2).as_deref(), Some("Nên học trước: Quãng cấp 1"));
        assert_eq!(advice(Reading, 5).as_deref(), Some("Nên học trước: Quãng cấp 1"));
        assert_eq!(path(&[]).advice(step(Chords, 1)).as_deref(), Some("Nên học trước: Đọc nốt cấp 1"));
        // All of stage 2 but Ear training.
        let p = path(&[(Reading, &[1, 2, 3, 4]), (Intervals, &[1, 2])]);
        assert_eq!(p.advice(step(Keys, 1)).as_deref(), Some("Nên học trước: Luyện tai cấp 1"));
    }

    #[test]
    fn exercises_of_one_stage_do_not_hold_each_other_back() {
        let p = path(&[(Reading, &[1, 2, 3, 4])]);
        assert_eq!(p.advice(step(Ear, 1)), None);
        assert_eq!(p.advice(step(Intervals, 1)), None);
    }

    #[test]
    fn what_is_passed_is_never_early() {
        let p = path(&[(Chords, &[7]), (Ear, &[10])]);
        assert_eq!((p.advice(step(Chords, 7)), p.advice(step(Ear, 10))), (None, None));
        assert!(p.advice(step(Chords, 6)).is_some());
    }

    #[test]
    fn after_a_pass_comes_the_same_exercise_unless_that_is_early() {
        let after = |passed: &[(Exercise, &[usize])], e, n| path(passed).after(step(e, n));
        let same = after(&[(Reading, &[1])], Reading, 1).unwrap();
        assert_eq!((same.step, same.text.as_str()), (step(Reading, 2), "Cấp 2 · Khoá Fa"));
        let other = after(&[(Reading, &[1, 2, 3, 4])], Reading, 4).unwrap();
        assert_eq!((other.step, other.text.as_str()), (step(Intervals, 1), "Quãng · Cấp 1 · Đếm tới 5"));
        // Passed out of turn, with a gap before it in the same exercise.
        let gap = after(&[(Reading, &[1, 3])], Reading, 3).unwrap();
        assert_eq!((gap.step, gap.text.as_str()), (step(Reading, 2), "Cấp 2 · Khoá Fa"));
        // Replayed: the level after it is passed, so not early.
        assert_eq!(after(&ALL, Reading, 1).unwrap().step, step(Reading, 2));
        assert_eq!(after(&ALL, Ear, 10), None);
    }

    #[test]
    fn points_alone_do_not_pass_and_old_progress_and_junk_load() {
        let zero = r#"{"points":0,"stars":0,"answers":0,"ms":0.0}"#;
        // From before the pages: without `seen`.
        let old = format!(
            r#"{{"level":1,"levels":[{{"points":0,"stars":2,"answers":0,"ms":0.0}},{},{}]}}"#,
            r#"{"points":7,"stars":0,"answers":9,"ms":21000.5}"#,
            [zero; 6].join(","),
        );
        let p = Path::load(|e| (e == Reading).then_some(old.as_str()));
        assert_eq!(next(&p), Some(step(Reading, 2)));
        assert_eq!(next(&Path::load(|_| Some("junk"))), Some(step(Reading, 1)));
    }
}
