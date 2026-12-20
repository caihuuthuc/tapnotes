//! What both apps draw: the notes of a hand one by one, and which of them share a beam.

use crate::clock::TICKS_PER_QUARTER;
use crate::lesson::{Duration, Element, Item, Pitch};

/// One note or rest as drawn: a triplet gives three.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct El {
    pub tick: u32,
    pub ticks: u32,
    pub pitch: Option<Pitch>,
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
    let pitch = |e: &Element| match e {
        Element::Note(p) => Some(*p),
        Element::Rest => None,
    };
    for item in items {
        match item {
            Item::Single { dur, elem } => {
                out.push(El { tick, ticks: dur.ticks(), pitch: pitch(elem), dur: Some(*dur) })
            }
            Item::Triplet(elems) => {
                for (i, e) in elems.iter().enumerate() {
                    let ticks = TICKS_PER_QUARTER / 3;
                    out.push(El { tick: tick + i as u32 * ticks, ticks, pitch: pitch(e), dur: None });
                }
            }
        }
        tick += item.ticks();
    }
    out
}

/// Element indices joined by a beam: notes shorter than a quarter, next to each other in the
/// same beat, two or more; and every triplet.
pub fn beam_groups(items: &[Item]) -> Vec<Vec<usize>> {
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
            .is_some_and(|&j| els[j].tick / TICKS_PER_QUARTER == el.tick / TICKS_PER_QUARTER);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lesson::Step;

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
        assert_eq!(beam_groups(&items), vec![vec![0, 1], vec![6, 7, 8]]);
    }
}
