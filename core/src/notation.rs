//! What both apps draw: the notes of a hand one by one, and which of them share a beam.

use std::collections::HashMap;

use crate::clock::TICKS_PER_QUARTER;
use crate::lesson::{Duration, Element, Hand, Item, Meter, Pitch, Step};

/// Diatonic position of the bottom line: E4 for the treble staff, G2 for the bass staff.
pub fn bottom_line(hand: Hand) -> i32 {
    let (step, octave) = match hand {
        Hand::Right => (Step::E, 4),
        Hand::Left => (Step::G, 2),
    };
    Pitch { step, octave, alter: 0 }.diatonic()
}

/// Steps above the bottom line.
pub fn step_offset(hand: Hand, diatonic: i32) -> i32 {
    diatonic - bottom_line(hand)
}

/// Offsets of the ledger lines a note at `offset` needs.
pub fn ledger_lines(offset: i32) -> Vec<i32> {
    if offset <= -2 {
        (offset..=-2).rev().filter(|o| o % 2 == 0).collect()
    } else if offset >= 10 {
        (10..=offset).filter(|o| o % 2 == 0).collect()
    } else {
        Vec::new()
    }
}

/// One note or rest as drawn: a triplet gives three.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct El {
    pub tick: u32,
    pub ticks: u32,
    /// Of the note it holds on, for a tie; `None` for a rest.
    pub pitch: Option<Pitch>,
    /// Joined to the element before it: not struck again.
    pub tied: bool,
    /// `None` inside a triplet, where each element is a triplet eighth.
    pub dur: Option<Duration>,
}

impl El {
    /// The written value: eighth for a triplet element.
    pub fn written(&self) -> Duration {
        self.dur.unwrap_or(Duration::Eighth)
    }
}

pub fn elements(items: &[Item]) -> Vec<El> {
    let mut out = Vec::new();
    let mut tick = 0;
    let mut held = None;
    let mut el = |tick, ticks, e: &Element, dur| {
        // A tie after a rest holds nothing, so it is a rest.
        let tied = *e == Element::Tie && held.is_some();
        held = match e {
            Element::Note(p) => Some(*p),
            Element::Rest => None,
            Element::Tie => held,
        };
        El { tick, ticks, pitch: held, tied, dur }
    };
    for item in items {
        match item {
            Item::Single { dur, elem } => {
                out.push(el(tick, dur.ticks(), elem, Some(*dur)))
            }
            Item::Triplet(elems) => {
                for (i, e) in elems.iter().enumerate() {
                    let ticks = TICKS_PER_QUARTER / 3;
                    out.push(el(tick + i as u32 * ticks, ticks, e, None));
                }
            }
        }
        tick += item.ticks();
    }
    out
}

/// Element indices joined by a beam: notes shorter than a quarter, next to each other in the
/// same beat, two or more; and every triplet.
pub fn beam_groups(items: &[Item], meter: Meter) -> Vec<Vec<usize>> {
    let beat = meter.beat_ticks();
    let els = elements(items);
    let mut groups = Vec::new();
    let mut run: Vec<usize> = Vec::new();
    let flush = |run: &mut Vec<usize>, groups: &mut Vec<Vec<usize>>| {
        if run.len() >= 2 {
            groups.push(std::mem::take(run));
        }
        run.clear();
    };
    for (i, el) in els.iter().enumerate() {
        let beamable = el.dur.is_some() && el.pitch.is_some() && el.ticks < TICKS_PER_QUARTER;
        let same_beat = run
            .last()
            .is_some_and(|&j| els[j].tick / beat == el.tick / beat);
        if !(beamable && same_beat) {
            flush(&mut run, &mut groups);
        }
        if beamable {
            run.push(i);
        }
    }
    flush(&mut run, &mut groups);
    // Triplets: every group of three elements.
    let mut tick_groups: Vec<Vec<usize>> = Vec::new();
    for (i, el) in els.iter().enumerate() {
        if el.dur.is_none() {
            match tick_groups.last_mut() {
                Some(g) if g.len() < 3 && els[g[0]].tick / TICKS_PER_QUARTER == el.tick / TICKS_PER_QUARTER => {
                    g.push(i)
                }
                _ => tick_groups.push(vec![i]),
            }
        }
    }
    groups.extend(tick_groups);
    groups.sort();
    groups
}

/// Stems point up for notes below the middle line.
pub fn stem_up(offset: i32) -> bool {
    offset < 4
}

/// The accidental to draw before each element: shown when it differs from what the bar
/// has had so far on that line or space (natural at the start of every bar).
pub fn shown_accidentals(items: &[Item], bar_ticks: u32) -> Vec<Option<i8>> {
    let mut state: HashMap<i32, i8> = HashMap::new();
    let mut bar = 0;
    elements(items)
        .iter()
        .map(|el| {
            if el.tick / bar_ticks != bar {
                bar = el.tick / bar_ticks;
                state.clear();
            }
            // A tied note is the same one: its accidental is not written again.
            let p = el.pitch.filter(|_| !el.tied)?;
            let current = state.insert(p.diatonic(), p.alter).unwrap_or(0);
            (current != p.alter).then_some(p.alter)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(dur: Duration, step: Step, octave: i8, alter: i8) -> Item {
        Item::Single { dur, elem: Element::Note(Pitch { step, octave, alter }) }
    }

    fn rest(dur: Duration) -> Item {
        Item::Single { dur, elem: Element::Rest }
    }

    #[test]
    fn beams_by_beat() {
        use Duration::*;
        let items = vec![
            note(Eighth, Step::C, 4, 0),
            note(Eighth, Step::C, 4, 0),
            note(Quarter, Step::C, 4, 0),
            note(Eighth, Step::C, 4, 0),
            rest(Eighth),
            note(Quarter, Step::C, 4, 0),
            Item::Triplet([Element::Rest; 3]),
        ];
        assert_eq!(beam_groups(&items, Meter(4)), vec![vec![0, 1], vec![6, 7, 8]]);
    }

    #[test]
    fn stems_point_up_below_the_middle_line() {
        assert!(stem_up(3) && !stem_up(4));
    }

    #[test]
    fn accidentals_within_bar() {
        use Duration::*;
        let items = vec![
            note(Quarter, Step::F, 4, 1),
            note(Quarter, Step::F, 4, 0),
            note(Quarter, Step::F, 4, 1),
            rest(Quarter),
            note(Whole, Step::F, 4, 1),
        ];
        assert_eq!(shown_accidentals(&items, 48), vec![Some(1), Some(0), Some(1), None, Some(1)]);
    }
}
