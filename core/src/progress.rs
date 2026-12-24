//! The fastest tempo each lesson was passed at, kept apart for left, right and both hands.

use std::collections::BTreeMap;

use crate::lesson::{Hand, Lesson};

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
