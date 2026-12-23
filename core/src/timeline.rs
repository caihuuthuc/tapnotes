//! Where each note falls in time, rest filling, and the count labels under the staff.

use std::collections::BTreeMap;

use crate::clock::TICKS_PER_QUARTER;
use crate::lesson::{Duration, Element, Hand, Item, Lesson, Pitch};
use crate::notation::elements;

const TRIPLET_NOTE: u32 = TICKS_PER_QUARTER / 3;

/// (start tick, pitch or `None` for a rest, length in ticks) of every note struck and every rest.
/// A tied note only makes the one before it longer.
pub fn onsets(items: &[Item]) -> Vec<(u32, Option<Pitch>, u32)> {
    let mut out: Vec<(u32, Option<Pitch>, u32)> = Vec::new();
    for el in elements(items) {
        match out.last_mut() {
            Some(struck) if el.tied => struck.2 += el.ticks,
            _ => out.push((el.tick, el.pitch, el.ticks)),
        }
    }
    out
}

fn hand_ticks(lesson: &Lesson, hand: Hand) -> u32 {
    lesson.hand(hand).iter().map(Item::ticks).sum()
}

/// Ticks still free in the bar being written; `None` once the whole lesson is full.
pub fn remaining_in_bar(lesson: &Lesson, hand: Hand) -> Option<u32> {
    let bar = lesson.bar_ticks();
    let used = hand_ticks(lesson, hand);
    (used < bar * lesson.bars as u32).then(|| bar - used % bar)
}

/// Fills the empty end of both hands with rests, largest undotted rest first.
pub fn fill_rests(lesson: &mut Lesson) {
    const SIZES: [Duration; 5] =
        [Duration::Whole, Duration::Half, Duration::Quarter, Duration::Eighth, Duration::Sixteenth];
    for hand in [Hand::Left, Hand::Right] {
        while let Some(gap) = remaining_in_bar(lesson, hand) {
            let Some(dur) = SIZES.into_iter().find(|d| d.ticks() <= gap) else { break };
            lesson.hand_mut(hand).push(Item::Single { dur, elem: Element::Rest });
        }
    }
}

/// Count label of a note starting at `tick_in_bar`: `1`, `e`, `&`, `a`, or `la`/`li` in a triplet.
pub fn count_label(tick_in_bar: u32, in_triplet: bool) -> String {
    let beat = tick_in_bar / TICKS_PER_QUARTER + 1;
    let label = match (tick_in_bar % TICKS_PER_QUARTER, in_triplet) {
        (0, _) => return beat.to_string(),
        (4, true) => "la",
        (8, true) => "li",
        (3, false) => "e",
        (6, false) => "&",
        (9, false) => "a",
        _ => "",
    };
    label.to_string()
}

/// One label for every tick where either hand starts a note or rest.
pub fn count_row(lesson: &Lesson) -> Vec<(u32, String)> {
    let bar = lesson.bar_ticks();
    let mut row = BTreeMap::new();
    for hand in [Hand::Left, Hand::Right] {
        let mut tick = 0;
        for item in lesson.hand(hand) {
            let triplet = matches!(item, Item::Triplet(_));
            let starts: Vec<u32> = if triplet {
                (0..3).map(|i| tick + i * TRIPLET_NOTE).collect()
            } else {
                vec![tick]
            };
            for t in starts {
                row.entry(t).or_insert_with(|| count_label(t % bar, triplet));
            }
            tick += item.ticks();
        }
    }
    row.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lesson::tests::{n, q};
    use crate::lesson::{Duration, Item, Lesson, Step, validate};

    fn lesson(beats: u8, bars: u8, right: Vec<Item>) -> Lesson {
        Lesson { name: "T".into(), beats, bars, tempo: 80, left: vec![], right }
    }

    #[test]
    fn fill_rests_completes_bars() {
        let mut l = lesson(4, 2, vec![q(n(Step::C, 4))]);
        fill_rests(&mut l);
        assert_eq!(validate(&l), Ok(()));
        // quarter + half rest + quarter rest, then a whole rest
        assert_eq!(onsets(&l.right).len(), 4);
        assert_eq!(onsets(&l.left).len(), 2);
    }

    #[test]
    fn a_tie_makes_the_note_before_it_longer() {
        let c = n(Step::C, 4);
        let items = [q(c), q(Element::Tie), Item::Triplet([Element::Tie, c, Element::Rest])];
        let starts: Vec<_> = onsets(&items).into_iter().map(|(t, p, len)| (t, p.is_some(), len)).collect();
        assert_eq!(starts, [(0, true, 28), (28, true, 4), (32, false, 4)]);
    }

    #[test]
    fn remaining_ticks() {
        let half = Item::Single { dur: Duration::Half, elem: n(Step::C, 4) };
        let mut l = lesson(3, 2, vec![half]);
        assert_eq!(remaining_in_bar(&l, Hand::Right), Some(12));
        assert_eq!(remaining_in_bar(&l, Hand::Left), Some(36));
        l.right.push(q(n(Step::C, 4)));
        l.right.push(Item::Single { dur: Duration::DottedHalf, elem: n(Step::C, 4) });
        assert_eq!(remaining_in_bar(&l, Hand::Right), None);
    }

    #[test]
    fn count_labels() {
        assert_eq!(count_label(0, false), "1");
        assert_eq!(count_label(18, false), "&");
        assert_eq!(count_label(15, false), "e");
        assert_eq!(count_label(21, false), "a");
        assert_eq!(count_label(28, true), "la");
        assert_eq!(count_label(32, true), "li");
    }

    #[test]
    fn count_row_merges_hands() {
        let mut l = lesson(2, 1, vec![q(n(Step::C, 4)), q(n(Step::C, 4))]);
        l.left = vec![
            Item::Single { dur: Duration::Eighth, elem: n(Step::C, 3) },
            Item::Single { dur: Duration::DottedQuarter, elem: n(Step::C, 3) },
        ];
        let row: Vec<_> = count_row(&l).into_iter().map(|(t, s)| (t, s)).collect();
        assert_eq!(row, vec![(0, "1".to_string()), (6, "&".to_string()), (12, "2".to_string())]);
    }
}
