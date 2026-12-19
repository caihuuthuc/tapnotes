//! What to play and when: a score of clicks and notes, and which of them start in a block of frames.

use crate::clock::{TICKS_PER_QUARTER, Transport};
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

/// `(frame, event)` for every event starting in `[first_frame, first_frame + frame_count)`.
/// Only events at tick >= 0 count.
pub fn events_in_block(
    score: &Score,
    t: &Transport,
    sample_rate: u32,
    first_frame: u64,
    frame_count: u32,
) -> Vec<(u64, EventKind)> {
    let sr = sample_rate as f64;
    let end_frame = first_frame + frame_count as u64;
    let lo = t.tick_at(first_frame as f64 / sr).floor().max(0.0);
    let hi = t.tick_at(end_frame as f64 / sr).ceil();
    if hi < 0.0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for e in &score.events {
        let tick = e.tick as f64;
        if tick < lo - 1.0 || tick > hi + 1.0 {
            continue;
        }
        let frame = (t.secs_at(tick) * sr).round();
        if frame >= 0.0 && (first_frame..end_frame).contains(&(frame as u64)) {
            out.push((frame as u64, e.kind));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builtins;
    use crate::clock::Transport;
    use crate::lesson::{Duration, Element, Item};

    fn click(accent: bool) -> EventKind {
        EventKind::Click { accent }
    }

    fn one_bar() -> Score {
        Score { events: clicks(4, 1), length_ticks: 48 }
    }

    #[test]
    fn clicks_on_each_beat() {
        let s = one_bar();
        let t = Transport::new(120.0, 0.0); // a beat every 0.5 s = 24000 frames at 48 kHz
        assert_eq!(
            events_in_block(&s, &t, 48_000, 0, 48_001),
            vec![(0, click(true)), (24_000, click(false)), (48_000, click(false))]
        );
        assert_eq!(events_in_block(&s, &t, 48_000, 23_990, 20), vec![(24_000, click(false))]);
        assert!(events_in_block(&s, &t, 48_000, 23_990, 10).is_empty()); // end is exclusive
    }

    #[test]
    fn no_clicks_before_start() {
        let s = one_bar();
        let t = Transport::new(120.0, 1.0);
        assert!(events_in_block(&s, &t, 48_000, 0, 48_000).is_empty());
        assert_eq!(events_in_block(&s, &t, 48_000, 48_000, 1), vec![(48_000, click(true))]);
    }

    #[test]
    fn lesson_score_plays_both_hands_at_once() {
        let s = Score::from_lesson(&builtins::all()[0], false);
        let t = Transport::new(120.0, 0.0);
        let ev = events_in_block(&s, &t, 48_000, 0, 1);
        assert_eq!(ev.len(), 2);
        assert!(ev.iter().all(|(f, k)| *f == 0 && matches!(k, EventKind::Note { .. })));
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

    #[test]
    fn nothing_after_the_end() {
        let s = Score::from_lesson(&builtins::all()[0], false);
        let t = Transport::new(120.0, 0.0);
        let after = (t.secs_at(s.length_ticks as f64) * 48_000.0) as u64 + 10;
        assert!(events_in_block(&s, &t, 48_000, after, 48_000).is_empty());
    }
}
