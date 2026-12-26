//! The Path: the one order in which a beginner is advised to learn, across the exercises.

use std::ops::RangeInclusive;

use Exercise::*;

use crate::guitar::strumming::PATTERNS;
use crate::guitar::{chord_shapes, places};
use crate::level::title;
use crate::progress::Progress;
use crate::{builtins, chords, ear, intervals, keys, reading};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exercise {
    Rhythm,
    Reading,
    Intervals,
    Keys,
    Chords,
    Ear,
    /// On the Path of the guitar, as the two after it.
    Places,
    ChordShapes,
    Strumming,
}

impl Exercise {
    /// Whether its steps are tapped, each under its own name, else they are levels.
    fn is_tapped(self) -> bool {
        matches!(self, Rhythm | Strumming)
    }
}

/// A level of an exercise, a built-in lesson of rhythm practice or a strumming pattern. `index` counts from 0, for a
/// lesson in `builtins::all` and for a pattern in `PATTERNS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub exercise: Exercise,
    pub index: usize,
}

/// A step to go on with, and what the button that opens it says.
#[derive(Clone, Debug, PartialEq)]
pub struct Next {
    pub step: Step,
    pub text: String,
}

/// Stage by stage, and within a stage in this order. Levels count from 1 here, as on screen, and so
/// do the lessons: 1 to 4 are those for one hand, 5 to 16 those of one rhythm each, 17 to 32 the long ones.
const STAGES: [&[(Exercise, RangeInclusive<usize>)]; 7] = [
    &[(Rhythm, 1..=4), (Reading, 1..=4)],
    &[(Rhythm, 5..=7), (Intervals, 1..=2), (Ear, 1..=1)],
    &[(Rhythm, 8..=10), (Rhythm, 17..=18), (Reading, 5..=6)],
    &[(Rhythm, 11..=12), (Rhythm, 19..=20), (Keys, 1..=1)],
    &[(Rhythm, 13..=14), (Rhythm, 21..=24), (Intervals, 3..=7), (Ear, 2..=7)],
    &[(Rhythm, 15..=16), (Rhythm, 25..=28), (Reading, 7..=8), (Keys, 2..=7)],
    &[(Rhythm, 29..=32), (Chords, 1..=7), (Ear, 8..=10)],
];

/// The same for the guitar.
const GUITAR_STAGES: [&[(Exercise, RangeInclusive<usize>)]; 6] = [
    &[(Places, 1..=2), (ChordShapes, 1..=1), (Strumming, 1..=2)],
    &[(Places, 3..=3), (ChordShapes, 2..=2), (Strumming, 3..=4)],
    &[(Places, 4..=6), (ChordShapes, 3..=3), (Strumming, 5..=6)],
    &[(Places, 7..=7), (ChordShapes, 4..=4), (Strumming, 7..=9)],
    &[(Places, 8..=8), (ChordShapes, 5..=5), (Strumming, 10..=11)],
    &[(Places, 9..=10), (ChordShapes, 6..=7), (Strumming, 12..=12)],
];

struct Item {
    stage: usize,
    step: Step,
    title: String,
    passed: bool,
}

impl Item {
    /// What it is called within its exercise.
    fn name(&self) -> String {
        if self.step.exercise.is_tapped() { self.title.clone() } else { title(self.step.index, &self.title) }
    }
}

/// The Path with what the learner has passed on it.
pub struct Path {
    items: Vec<Item>,
}

fn name(exercise: Exercise) -> &'static str {
    match exercise {
        Rhythm => "Luyện nhịp",
        Reading => "Đọc nốt",
        Intervals => "Quãng",
        Keys => "Gam và giọng",
        Chords => "Hợp âm",
        Ear => "Luyện tai",
        Places => "Nốt trên cần đàn",
        ChordShapes => "Thế bấm",
        Strumming => "Quạt dây",
    }
}

/// The title of each level, or the name of each lesson, and whether it is passed.
fn steps(exercise: Exercise, stored: Option<&str>) -> Vec<(String, bool)> {
    let rows = match exercise {
        Rhythm => {
            let progress = Progress::load(stored);
            return builtins::all().into_iter().map(|l| (l.name.clone(), progress.passed(&l))).collect();
        }
        Reading => reading::Reading::load(stored, 0.0).rows(),
        Intervals => intervals::Intervals::load(stored, 0.0).rows(),
        Keys => keys::Keys::load(stored, 0.0).rows(),
        Chords => chords::Chords::load(stored, 0.0).rows(),
        Ear => ear::Ear::load(stored, 0.0).rows(),
        Places => places::Places::load(stored, 0.0).rows(),
        ChordShapes => chord_shapes::ChordShapes::load(stored, 0.0).rows(),
        Strumming => {
            let progress = Progress::load(stored);
            return PATTERNS.iter().map(|p| (p.name.into(), progress.passed(&p.lesson()))).collect();
        }
    };
    rows.into_iter().map(|row| (row.title.to_string(), row.passed)).collect()
}

impl Path {
    /// `stored` gives what `to_stored` of an exercise returned earlier, if anything.
    pub fn load<'a>(stored: impl Fn(Exercise) -> Option<&'a str>) -> Path {
        Path::of(&STAGES, &[Rhythm, Reading, Intervals, Keys, Chords, Ear].map(|e| (e, steps(e, stored(e)))))
    }

    /// The one of the guitar, which knows nothing of the piano.
    pub fn guitar<'a>(stored: impl Fn(Exercise) -> Option<&'a str>) -> Path {
        Path::of(&GUITAR_STAGES, &[Places, ChordShapes, Strumming].map(|e| (e, steps(e, stored(e)))))
    }

    fn of(stages: &[&[(Exercise, RangeInclusive<usize>)]], exercises: &[(Exercise, Vec<(String, bool)>)]) -> Path {
        let mut items = Vec::new();
        for (stage, parts) in stages.iter().enumerate() {
            for (exercise, range) in parts.iter() {
                let (_, steps) = exercises.iter().find(|l| l.0 == *exercise).expect("every exercise is loaded");
                items.extend(range.clone().map(|n| {
                    let (title, passed) = steps[n - 1].clone();
                    Item { stage, step: Step { exercise: *exercise, index: n - 1 }, title, passed }
                }));
            }
        }
        Path { items }
    }

    /// The first step not passed yet; `None` when all are.
    pub fn next(&self) -> Option<Next> {
        let item = self.items.iter().find(|i| !i.passed)?;
        Some(Next { step: item.step, text: format!("{} · {}", name(item.step.exercise), item.name()) })
    }

    /// Where to go on once `step` is passed: after a level the one after it, unless that is early,
    /// and after the run of a lesson or a pattern the first step not passed yet. That may be the same lesson,
    /// when it was played with one hand of two.
    pub fn after(&self, step: Step) -> Option<Next> {
        if step.exercise.is_tapped() {
            let next = self.items.iter().find(|i| !i.passed)?;
            if next.step.exercise != step.exercise {
                return self.next();
            }
            let what = if next.step == step { "Hai tay" } else { "Bài sau" };
            return Some(Next { step: next.step, text: format!("{what} · {}", next.title) });
        }
        let following = Step { index: step.index + 1, ..step };
        let item = self.items.iter().find(|i| i.step == following && self.held_back_by(i).is_none());
        let item = item.or_else(|| self.items.iter().find(|i| !i.passed))?;
        if item.step.exercise == step.exercise {
            Some(Next { step: item.step, text: item.name() })
        } else {
            self.next()
        }
    }

    /// What to learn before `step`, if it is early.
    pub fn advice(&self, step: Step) -> Option<String> {
        let first = self.held_back_by(self.items.iter().find(|i| i.step == step)?)?;
        let what = match (first.step.exercise, step.exercise) {
            (Rhythm, Rhythm) | (Strumming, Strumming) => first.title.clone(),
            (Rhythm, _) => format!("bài {}", first.title),
            (Strumming, _) => format!("kiểu quạt {}", first.title),
            (exercise, _) => format!("{} cấp {}", name(exercise), first.step.index + 1),
        };
        Some(format!("Nên học trước: {what}"))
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

    const EXERCISES: [(Exercise, usize); 6] =
        [(Rhythm, 32), (Reading, 8), (Intervals, 7), (Keys, 7), (Chords, 7), (Ear, 10)];

    /// Progress as the exercises store it, with a star for each of these levels and a pass at 40 BPM
    /// with both hands for each of these lessons, counted from 1.
    fn stars(exercise: Exercise, passed: &[usize]) -> String {
        if exercise == Rhythm {
            let all = builtins::all();
            let best: Vec<_> = passed.iter().map(|n| format!("{:?}:[0,0,40]", all[n - 1].name)).collect();
            return format!("{{{}}}", best.join(","));
        }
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

    /// The Path of a learner who has passed every lesson.
    fn levels(passed: &[(Exercise, &[usize])]) -> Path {
        path(&[&[(Rhythm, LESSONS.as_slice())], passed].concat())
    }

    /// `n` counts from 1, as on screen. The lessons count on through their groups.
    fn step(exercise: Exercise, n: usize) -> Step {
        Step { exercise, index: n - 1 }
    }

    fn next(path: &Path) -> Option<Step> {
        path.next().map(|n| n.step)
    }

    const LESSONS: [usize; 32] = {
        let mut all = [0; 32];
        let mut i = 0;
        while i < 32 {
            all[i] = i + 1;
            i += 1;
        }
        all
    };

    const ALL: [(Exercise, &[usize]); 6] = [
        (Rhythm, &LESSONS),
        (Reading, &[1, 2, 3, 4, 5, 6, 7, 8]),
        (Intervals, &[1, 2, 3, 4, 5, 6, 7]),
        (Keys, &[1, 2, 3, 4, 5, 6, 7]),
        (Chords, &[1, 2, 3, 4, 5, 6, 7]),
        (Ear, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10]),
    ];

    #[test]
    fn every_level_and_lesson_is_on_the_path_exactly_once() {
        let none = |_| None;
        for (exercise, _) in EXERCISES {
            let mut on_path: Vec<_> =
                Path::load(none).items.iter().filter(|i| i.step.exercise == exercise).map(|i| i.step.index).collect();
            on_path.sort();
            assert_eq!(on_path, (0..steps(exercise, None).len()).collect::<Vec<_>>(), "{exercise:?}");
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
            order.push((step.exercise, step.index + 1));
            passed.iter_mut().find(|p| p.0 == step.exercise).unwrap().1.push(step.index + 1);
        }
        let table = [
            (Rhythm, 1..=4),
            (Reading, 1..=4),
            (Rhythm, 5..=7),
            (Intervals, 1..=2),
            (Ear, 1..=1),
            (Rhythm, 8..=10),
            (Rhythm, 17..=18),
            (Reading, 5..=6),
            (Rhythm, 11..=12),
            (Rhythm, 19..=20),
            (Keys, 1..=1),
            (Rhythm, 13..=14),
            (Rhythm, 21..=24),
            (Intervals, 3..=7),
            (Ear, 2..=7),
            (Rhythm, 15..=16),
            (Rhythm, 25..=28),
            (Reading, 7..=8),
            (Keys, 2..=7),
            (Rhythm, 29..=32),
            (Chords, 1..=7),
            (Ear, 8..=10),
        ];
        let expected: Vec<_> = table.into_iter().flat_map(|(e, levels)| levels.map(move |n| (e, n))).collect();
        assert_eq!(order, expected);
    }

    #[test]
    fn the_button_names_the_exercise_and_the_level_or_lesson() {
        assert_eq!(path(&[]).next().unwrap().text, "Luyện nhịp · Nốt đen, tay phải");
        assert_eq!(levels(&[]).next().unwrap().text, "Đọc nốt · Cấp 1 · Khoá Sol");
        assert_eq!(levels(&[(Reading, &[1, 2, 3, 4])]).next().unwrap().text, "Quãng · Cấp 1 · Đếm tới 5");
    }

    #[test]
    fn what_was_passed_out_of_turn_counts_and_the_first_gap_comes_next() {
        let p = levels(&[(Reading, &[1, 2, 4]), (Chords, &[1])]);
        assert_eq!(next(&p), Some(step(Reading, 3)));
        let p = levels(&[(Reading, &[1, 2, 3, 4]), (Intervals, &[1, 2])]);
        assert_eq!(next(&p), Some(step(Ear, 1)));
        let p = path(&[(Rhythm, &[1, 3, 32])]);
        assert_eq!(next(&p), Some(step(Rhythm, 2)));
        assert_eq!(next(&path(&ALL)), None);
    }

    #[test]
    fn an_early_level_names_the_first_thing_to_learn() {
        let p = levels(&[(Reading, &[1, 2, 3, 4])]);
        let advice = |e, n| p.advice(step(e, n));
        // The same exercise, then another one.
        assert_eq!(advice(Intervals, 2).as_deref(), Some("Nên học trước: Quãng cấp 1"));
        assert_eq!(advice(Reading, 5).as_deref(), Some("Nên học trước: Quãng cấp 1"));
        assert_eq!(levels(&[]).advice(step(Chords, 1)).as_deref(), Some("Nên học trước: Đọc nốt cấp 1"));
        // All of stage 2 but Ear training.
        let p = levels(&[(Reading, &[1, 2, 3, 4]), (Intervals, &[1, 2])]);
        assert_eq!(p.advice(step(Keys, 1)).as_deref(), Some("Nên học trước: Luyện tai cấp 1"));
    }

    #[test]
    fn the_advice_leads_to_a_lesson_and_from_one() {
        let p = path(&[(Rhythm, &[1, 2, 3, 4, 5, 6]), (Reading, &[1, 2, 3, 4])]);
        let advice = |e, n| p.advice(step(e, n));
        assert_eq!(advice(Reading, 5).as_deref(), Some("Nên học trước: bài Trái nốt trắng, phải nốt đen"));
        // Among the lessons it needs no word for what it is.
        assert_eq!(advice(Rhythm, 8).as_deref(), Some("Nên học trước: Trái nốt trắng, phải nốt đen"));
        assert_eq!(path(&[(Rhythm, &[1, 2, 3, 4])]).advice(step(Rhythm, 5)).as_deref(), Some("Nên học trước: Đọc nốt cấp 1"));
    }

    #[test]
    fn the_lessons_follow_the_path_not_their_list() {
        // The first long one comes before the seventh of one rhythm.
        let stage3: Vec<_> = (1..=10).collect();
        let p = path(&[(Rhythm, &stage3), (Reading, &[1, 2, 3, 4, 5, 6]), (Intervals, &[1, 2]), (Ear, &[1])]);
        assert_eq!(next(&p), Some(step(Rhythm, 17)));
        assert_eq!(p.advice(step(Rhythm, 11)).as_deref(), Some("Nên học trước: Đen và trắng, 4 ô"));
        assert_eq!(p.advice(step(Rhythm, 17)), None);
    }

    #[test]
    fn exercises_of_one_stage_do_not_hold_each_other_back() {
        let p = path(&[]);
        assert_eq!(p.advice(step(Rhythm, 1)), None);
        assert_eq!(p.advice(step(Reading, 1)), None);
        let p = levels(&[(Reading, &[1, 2, 3, 4])]);
        assert_eq!(p.advice(step(Ear, 1)), None);
        assert_eq!(p.advice(step(Intervals, 1)), None);
    }

    #[test]
    fn what_is_passed_is_never_early() {
        let p = path(&[(Rhythm, &[32])]);
        assert_eq!(p.advice(step(Rhythm, 32)), None);
        assert!(p.advice(step(Rhythm, 31)).is_some());
        let p = levels(&[(Chords, &[7]), (Ear, &[10])]);
        assert_eq!((p.advice(step(Chords, 7)), p.advice(step(Ear, 10))), (None, None));
        assert!(p.advice(step(Chords, 6)).is_some());
    }

    #[test]
    fn after_a_pass_comes_the_same_exercise_unless_that_is_early() {
        let after = |passed: &[(Exercise, &[usize])], e, n| levels(passed).after(step(e, n));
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
    fn after_a_level_may_come_a_lesson() {
        let p = path(&[(Rhythm, &[1, 2, 3, 4]), (Reading, &[1, 2, 3, 4])]);
        let next = p.after(step(Reading, 4)).unwrap();
        assert_eq!((next.step, next.text.as_str()), (step(Rhythm, 5), "Luyện nhịp · Nốt đen, hai tay cùng lúc"));
    }

    #[test]
    fn after_a_run_comes_the_next_step_of_the_path() {
        let after = |passed: &[usize], n| path(&[(Rhythm, passed)]).after(step(Rhythm, n)).unwrap();
        let lesson = after(&[1], 1);
        assert_eq!((lesson.step, lesson.text.as_str()), (step(Rhythm, 2), "Bài sau · Nốt trắng và nốt tròn, tay phải"));
        // Replayed: on to what is not passed yet.
        assert_eq!(after(&[1, 2, 3], 1).step, step(Rhythm, 4));
        let level = after(&[1, 2, 3, 4], 4);
        assert_eq!((level.step, level.text.as_str()), (step(Reading, 1), "Đọc nốt · Cấp 1 · Khoá Sol"));
        // Passed with one hand only, so still not passed on the Path.
        let p = path(&[(Rhythm, &[1, 2, 3, 4]), (Reading, &[1, 2, 3, 4])]);
        let both = p.after(step(Rhythm, 5)).unwrap();
        assert_eq!((both.step, both.text.as_str()), (step(Rhythm, 5), "Hai tay · Nốt đen, hai tay cùng lúc"));
        assert_eq!(path(&ALL).after(step(Rhythm, 1)), None);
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
        let lessons = stars(Rhythm, &LESSONS);
        let p = Path::load(|e| match e {
            Reading => Some(old.as_str()),
            Rhythm => Some(lessons.as_str()),
            _ => None,
        });
        assert_eq!(next(&p), Some(step(Reading, 2)));
        assert_eq!(next(&Path::load(|_| Some("junk"))), Some(step(Rhythm, 1)));
    }

    #[test]
    fn the_guitar_has_a_path_of_its_own_with_every_step_on_it_once() {
        let mut passed: Vec<(Exercise, usize)> = Vec::new();
        let path = |passed: &[(Exercise, usize)]| {
            let levels = |e, count: usize| {
                let level = |i| format!(r#"{{"points":0,"stars":{},"answers":0,"ms":0.0}}"#, passed.contains(&(e, i)) as u32);
                format!(r#"{{"level":0,"levels":[{}],"seen":[]}}"#, (0..count).map(level).collect::<Vec<_>>().join(","))
            };
            let mut strums = Progress::default();
            for (_, i) in passed.iter().filter(|p| p.0 == Strumming) {
                strums.pass(PATTERNS[*i].name, Some(crate::lesson::Hand::Right), 60);
            }
            let (places, shapes, strums) = (levels(Places, 10), levels(ChordShapes, 7), strums.to_stored());
            Path::guitar(|e| match e {
                Places => Some(places.as_str()),
                ChordShapes => Some(&shapes),
                Strumming => Some(&strums),
                _ => panic!("{e:?} is not on it"),
            })
        };
        assert_eq!(path(&[]).next().unwrap().text, "Nốt trên cần đàn · Cấp 1 · Dây 1");
        while let Some(Next { step, .. }) = path(&passed).next() {
            assert_eq!(path(&passed).advice(step), None);
            assert!(!passed.contains(&(step.exercise, step.index)));
            passed.push((step.exercise, step.index));
        }
        assert_eq!(passed.len(), 10 + 7 + PATTERNS.len());
        for exercise in [Places, ChordShapes, Strumming] {
            let order: Vec<usize> = passed.iter().filter(|p| p.0 == exercise).map(|p| p.1).collect();
            assert!(order.is_sorted(), "{exercise:?}");
        }

        let first = [(Places, 0), (Places, 1), (ChordShapes, 0)];
        let on = path(&first);
        assert_eq!(on.advice(Step { exercise: Places, index: 2 }).unwrap(), "Nên học trước: kiểu quạt Mỗi phách một quạt");
        let on = path(&[&first[..], &[(Strumming, 0)]].concat());
        let after = on.after(Step { exercise: Strumming, index: 0 }).unwrap();
        assert_eq!(after.text, "Bài sau · Hai phách một quạt");
    }
}
