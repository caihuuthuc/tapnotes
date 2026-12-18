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
    pub looped: bool,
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
    /// One bar of clicks, repeated for ever. Beat 1 is accented.
    pub fn metronome(beats_per_bar: u32) -> Score {
        Score {
            events: clicks(beats_per_bar, 1),
            length_ticks: beats_per_bar * TICKS_PER_QUARTER,
            looped: true,
        }
    }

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
        Score { events, length_ticks: lesson.bar_ticks() * lesson.bars as u32, looped: false }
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
    let len = score.length_ticks.max(1) as f64;
    if hi < 0.0 {
        return Vec::new();
    }
    let cycles = if score.looped {
        (lo / len).floor() as u64..=(hi / len).floor() as u64
    } else {
        0..=0
    };
    let mut out = Vec::new();
    for cycle in cycles {
        let base = cycle as f64 * len;
        for e in &score.events {
            let tick = base + e.tick as f64;
            if tick < lo - 1.0 || tick > hi + 1.0 {
                continue;
            }
            let frame = (t.secs_at(tick) * sr).round();
            if frame >= 0.0 && (first_frame..end_frame).contains(&(frame as u64)) {
                out.push((frame as u64, e.kind));
            }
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

    #[test]
    fn clicks_on_each_beat() {
        let s = Score::metronome(4);
        let t = Transport::new(120.0, 0.0); // a beat every 0.5 s = 24000 frames at 48 kHz
        assert_eq!(
            events_in_block(&s, &t, 48_000, 0, 48_001),
            vec![(0, click(true)), (24_000, click(false)), (48_000, click(false))]
        );
        assert_eq!(events_in_block(&s, &t, 48_000, 23_990, 20), vec![(24_000, click(false))]);
        assert!(events_in_block(&s, &t, 48_000, 23_990, 10).is_empty()); // end is exclusive
        // the bar loops: beat 4 is the next accent
        assert_eq!(events_in_block(&s, &t, 48_000, 96_000, 1), vec![(96_000, click(true))]);
    }

    #[test]
    fn no_clicks_before_start() {
        let s = Score::metronome(4);
        let t = Transport::new(120.0, 1.0);
        assert!(events_in_block(&s, &t, 48_000, 0, 48_000).is_empty());
        assert_eq!(events_in_block(&s, &t, 48_000, 48_000, 1), vec![(48_000, click(true))]);
    }

    #[test]
    fn follows_tempo_change() {
        let s = Score::metronome(4);
        let mut t = Transport::new(60.0, 0.0);
        t.set_bpm(120.0, 1.0); // beat 1 at 1.0 s, beat 2 at 1.5 s
        assert_eq!(
            events_in_block(&s, &t, 48_000, 48_000, 24_001),
            vec![(48_000, click(false)), (72_000, click(false))]
        );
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
    fn non_looped_score_ends() {
        let s = Score::from_lesson(&builtins::all()[0], false);
        let t = Transport::new(120.0, 0.0);
        let after = (t.secs_at(s.length_ticks as f64) * 48_000.0) as u64 + 10;
        assert!(events_in_block(&s, &t, 48_000, after, 48_000).is_empty());
    }
}
