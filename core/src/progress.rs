//! The fastest tempo each lesson was passed at, kept apart for left, right and both hands.

use std::collections::BTreeMap;

use crate::lesson::{Hand, Lesson};
use crate::timeline::plays;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Progress {
    /// By lesson name: left, right, both. 0 is not passed yet.
    best: BTreeMap<String, [u32; 3]>,
}

fn slot(only: Option<Hand>) -> usize {
    only.map_or(2, |hand| hand as usize)
}

impl Progress {
    /// `stored` is what `to_stored` returned earlier; anything else is no progress.
    pub fn load(stored: Option<&str>) -> Progress {
        let best = stored.and_then(|s| serde_json::from_str(s).ok()).unwrap_or_default();
        Progress { best }
    }

    pub fn to_stored(&self) -> String {
        serde_json::to_string(&self.best).expect("names and numbers always serialize")
    }

    /// `only` is the hand practised, `None` for both.
    pub fn pass(&mut self, name: &str, only: Option<Hand>, bpm: u32) {
        let best = &mut self.best.entry(name.to_string()).or_default()[slot(only)];
        *best = bpm.max(*best);
    }

    /// Another lesson may get the name later.
    pub fn remove(&mut self, name: &str) {
        self.best.remove(name);
    }

    pub fn rename(&mut self, from: &str, to: &str) {
        if let Some(best) = self.best.remove(from) {
            self.best.insert(to.to_string(), best);
        }
    }

    /// Whether any lesson was passed, with any choice of hands.
    pub fn any(&self) -> bool {
        self.best.values().flatten().any(|&bpm| bpm > 0)
    }

    /// Whether the lesson counts as passed: at any tempo, with both hands or with the only one that plays.
    pub fn passed(&self, lesson: &Lesson) -> bool {
        let Some(best) = self.best.get(&lesson.name) else { return false };
        let alone = |hand, other| best[slot(Some(hand))] > 0 && plays(lesson, hand) && !plays(lesson, other);
        best[slot(None)] > 0 || alone(Hand::Left, Hand::Right) || alone(Hand::Right, Hand::Left)
    }

    /// What stands above the lesson list: how many of `lessons`, called `what`, are passed.
    pub fn passed_label(&self, lessons: &[Lesson], what: &str) -> String {
        let passed = lessons.iter().filter(|l| self.passed(l)).count();
        format!("Đã qua {passed}/{} {what}", lessons.len())
    }

    /// What the lesson list says: the best tempo, ticked once it reaches the lesson's own.
    pub fn badge(&self, lesson: &Lesson, only: Option<Hand>) -> Option<String> {
        let bpm = self.best.get(&lesson.name)?[slot(only)];
        let tick = if bpm >= lesson.tempo as u32 { "✓ " } else { "" };
        (bpm > 0).then(|| format!("{tick}{bpm} BPM"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builtins;

    #[test]
    fn keeps_the_fastest_pass_of_each_choice_of_hands() {
        let lesson = &builtins::all()[4]; // 80 BPM
        let mut p = Progress::default();
        p.pass(&lesson.name, None, 70);
        p.pass(&lesson.name, None, 60);
        p.pass(&lesson.name, Some(Hand::Left), 80);
        let p = Progress::load(Some(&p.to_stored()));
        assert_eq!(p.badge(lesson, None).as_deref(), Some("70 BPM"));
        assert_eq!(p.badge(lesson, Some(Hand::Left)).as_deref(), Some("✓ 80 BPM"));
        assert_eq!(p.badge(lesson, Some(Hand::Right)), None);
    }

    #[test]
    fn a_lesson_counts_as_passed_at_any_tempo_with_every_hand_that_plays() {
        let all = builtins::all();
        let (right, left, both) = (&all[0], &all[3], &all[4]);
        let after = |lesson: &Lesson, only, bpm| {
            let mut p = Progress::default();
            p.pass(&lesson.name, only, bpm);
            p.passed(lesson)
        };
        assert!(!Progress::default().passed(both));
        assert!(after(both, None, 20));
        assert!(!after(both, Some(Hand::Left), 200) && !after(both, Some(Hand::Right), 200));
        assert!(after(right, None, 20) && after(right, Some(Hand::Right), 20));
        assert!(!after(right, Some(Hand::Left), 200));
        assert!(after(left, Some(Hand::Left), 20) && !after(left, Some(Hand::Right), 200));
    }

    #[test]
    fn the_count_leaves_out_what_does_not_pass_a_lesson() {
        let all = builtins::all();
        let mut p = Progress::default();
        assert_eq!(p.passed_label(&all, "bài"), "Đã qua 0/32 bài");
        p.pass(&all[0].name, Some(Hand::Right), 40);
        p.pass(&all[4].name, None, 40);
        p.pass(&all[5].name, Some(Hand::Left), 40);
        p.pass("Của tôi", None, 40);
        assert_eq!(p.passed_label(&all, "bài"), "Đã qua 2/32 bài");
    }

    #[test]
    fn a_renamed_lesson_takes_its_progress_along() {
        let mut p = Progress::default();
        assert!(!p.any());
        p.pass("A", Some(Hand::Left), 80);
        let mut lesson = builtins::all()[4].clone();
        p.rename("A", "A (2)");
        p.rename("B", "B (2)");
        lesson.name = "A".into();
        assert_eq!(p.badge(&lesson, Some(Hand::Left)), None);
        lesson.name = "A (2)".into();
        assert_eq!(p.badge(&lesson, Some(Hand::Left)).as_deref(), Some("✓ 80 BPM"));
        assert!(p.any());
    }

    #[test]
    fn a_removed_lesson_leaves_nothing_and_junk_is_no_progress() {
        let mut p = Progress::default();
        p.pass("A", None, 80);
        p.remove("A");
        assert_eq!(p, Progress::default());
        assert_eq!(Progress::load(Some("junk")), Progress::default());
    }
}
