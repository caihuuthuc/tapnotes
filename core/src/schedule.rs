//! What to play and when: a score of clicks and notes.

use crate::clock::TICKS_PER_QUARTER;
use crate::lesson::{Hand, Lesson};
use crate::timeline::onsets;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EventKind {
    Click { accent: bool },
    Note { freq: f64, ticks: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Event {
    pub tick: u32,
    pub kind: EventKind,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Score {
    /// Sorted by tick, all before `length_ticks`.
    pub events: Vec<Event>,
    pub length_ticks: u32,
}

fn clicks(beats_per_bar: u32, bars: u32) -> Vec<Event> {
    (0..beats_per_bar * bars)
        .map(|b| Event {
            tick: b * TICKS_PER_QUARTER,
            kind: EventKind::Click { accent: b % beats_per_bar == 0 },
        })
        .collect()
}

impl Score {
    /// The notes of both hands, played once, with a click on every beat when `metronome`.
    pub fn from_lesson(lesson: &Lesson, metronome: bool) -> Score {
        let mut events = Vec::new();
        if metronome {
            events = clicks(lesson.beats as u32, lesson.bars as u32);
        }
        for hand in [Hand::Left, Hand::Right] {
            for (tick, pitch, ticks) in onsets(lesson.hand(hand)) {
                if let Some(p) = pitch {
                    events.push(Event { tick, kind: EventKind::Note { freq: p.freq(), ticks } });
                }
            }
        }
        events.sort_by_key(|e| e.tick);
        Score { events, length_ticks: lesson.bar_ticks() * lesson.bars as u32 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builtins;
    use crate::lesson::{Duration, Element, Item};

    #[test]
    fn lesson_score_plays_both_hands_at_once() {
        let s = Score::from_lesson(&builtins::all()[0], false);
        let first: Vec<_> = s.events.iter().filter(|e| e.tick == 0).collect();
        assert_eq!(first.len(), 2);
        assert!(first.iter().all(|e| matches!(e.kind, EventKind::Note { .. })));
    }

    #[test]
    fn rests_make_no_events() {
        let mut l = builtins::all()[0].clone();
        l.left = vec![Item::Single { dur: Duration::Whole, elem: Element::Rest }; 2];
        let s = Score::from_lesson(&l, false);
        assert_eq!(s.events.len(), l.right.len());
    }

    #[test]
    fn lesson_metronome_accents_bar_start() {
        let l = builtins::all()[0].clone(); // 4/4, 2 bars
        let s = Score::from_lesson(&l, true);
        let clicks: Vec<_> = s
            .events
            .iter()
            .filter_map(|e| match e.kind {
                EventKind::Click { accent } => Some((e.tick, accent)),
                _ => None,
            })
            .collect();
        assert_eq!(clicks.len(), 8);
        assert_eq!(clicks[0], (0, true));
        assert_eq!(clicks[1], (12, false));
        assert_eq!(clicks[4], (48, true));
    }

}
