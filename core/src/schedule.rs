//! What to play and when: a score of clicks and notes.

use crate::lesson::{Hand, Lesson, Meter, Pitch};
use crate::timeline::onsets;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EventKind {
    Click { accent: bool },
    Note { pitch: Pitch, ticks: u32 },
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

fn clicks(meter: Meter, bars: u32) -> Vec<Event> {
    // Every beat of 6/8, 9/8 and 12/8 is accented, else only the first of the bar.
    let accents = if meter.is_compound() { meter.beat_ticks() } else { meter.bar_ticks() };
    (0..meter.bar_ticks() * bars)
        .step_by(meter.count_ticks() as usize)
        .map(|tick| Event { tick, kind: EventKind::Click { accent: tick % accents == 0 } })
        .collect()
}

impl Score {
    /// The notes of both hands, played once, with a click on every whole count when `metronome`.
    pub fn from_lesson(lesson: &Lesson, metronome: bool) -> Score {
        Score::of_hands(lesson, metronome, &[Hand::Left, Hand::Right])
    }

    /// As `from_lesson`, with the notes of `hands` alone.
    pub fn of_hands(lesson: &Lesson, metronome: bool, hands: &[Hand]) -> Score {
        let mut events = Vec::new();
        if metronome {
            events = clicks(lesson.meter, lesson.bars as u32);
        }
        for &hand in hands {
            for (tick, pitch, ticks) in onsets(lesson.hand(hand)) {
                if let Some(p) = pitch {
                    events.push(Event { tick, kind: EventKind::Note { pitch: p, ticks } });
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
        let s = Score::from_lesson(&builtins::all()[4], false);
        let first: Vec<_> = s.events.iter().filter(|e| e.tick == 0).collect();
        assert_eq!(first.len(), 2);
        assert!(first.iter().all(|e| matches!(e.kind, EventKind::Note { .. })));
    }

    #[test]
    fn rests_make_no_events() {
        let mut l = builtins::all()[4].clone();
        l.left = vec![Item::Single { dur: Duration::Whole, elem: Element::Rest }; 2];
        let s = Score::from_lesson(&l, false);
        assert_eq!(s.events.len(), l.right.len());
    }

    #[test]
    fn lesson_metronome_accents_bar_start() {
        let l = builtins::all()[4].clone(); // 4/4, 2 bars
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
