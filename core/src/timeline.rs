//! Where each note falls in time, rest filling, and the count labels under the staff.

use std::collections::BTreeMap;

use crate::clock::TICKS_PER_QUARTER;
use crate::lesson::{Duration, Element, Hand, Item, Lesson, Meter, Pitch};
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

/// Whether the lesson has notes for `hand`.
pub fn plays(lesson: &Lesson, hand: Hand) -> bool {
    onsets(lesson.hand(hand)).iter().any(|(_, pitch, _)| pitch.is_some())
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

/// One rest as long as a bar, if there is a note value for it: a silent bar is written as one.
fn bar_rest(meter: Meter) -> Option<Item> {
    use Duration::*;
    let dur = [Whole, DottedHalf, Half].into_iter().find(|d| d.ticks() == meter.bar_ticks())?;
    Some(Item::Single { dur, elem: Element::Rest })
}

/// Rests filling `from..to` of one bar: one for a whole bar, else each starting on a multiple of its own length.
/// In 6/8 these stay inside a beat, and a whole beat is one dotted rest.
pub fn rests(meter: Meter, mut from: u32, to: u32) -> Vec<Item> {
    use Duration::*;
    if (from, to) == (0, meter.bar_ticks())
        && let Some(rest) = bar_rest(meter)
    {
        return vec![rest];
    }
    let (sizes, span): (&[Duration], u32) = if meter.is_compound() {
        (&[DottedQuarter, Quarter, Eighth, Sixteenth], meter.beat_ticks())
    } else {
        (&[Whole, Half, Quarter, Eighth, Sixteenth], meter.bar_ticks())
    };
    let mut out = Vec::new();
    while from < to {
        let at = from % span;
        let room = (to - from).min(span - at);
        // Every tick count here is a multiple of a sixteenth, so one always fits.
        let Some(&dur) = sizes.iter().find(|d| d.ticks() <= room && at.is_multiple_of(d.ticks())) else { break };
        out.push(Item::Single { dur, elem: Element::Rest });
        from += dur.ticks();
    }
    out
}

/// Fills the empty end of both hands with rests: a silent bar and 6/8 as `rests`, else largest rest first (the order
/// x/4 lessons have always been saved with).
pub fn fill_rests(lesson: &mut Lesson) {
    const SIZES: [Duration; 5] =
        [Duration::Whole, Duration::Half, Duration::Quarter, Duration::Eighth, Duration::Sixteenth];
    let (meter, bar) = (lesson.meter, lesson.bar_ticks());
    for hand in [Hand::Left, Hand::Right] {
        while let Some(gap) = remaining_in_bar(lesson, hand) {
            if meter.is_compound() || gap == bar {
                let filler = rests(meter, bar - gap, bar);
                if filler.is_empty() {
                    break;
                }
                lesson.hand_mut(hand).extend(filler);
                continue;
            }
            let Some(dur) = SIZES.into_iter().find(|d| d.ticks() <= gap) else { break };
            lesson.hand_mut(hand).push(Item::Single { dur, elem: Element::Rest });
        }
    }
}

/// Whether the element `index` is a note with another right before it, to be tied to.
pub fn can_tie(items: &[Item], index: usize) -> bool {
    let els = elements(items);
    let sounds = |i: usize| els.get(i).is_some_and(|el| el.pitch.is_some());
    index > 0 && sounds(index) && sounds(index - 1)
}

/// Makes the element `index` of `hand` a rest, in 6/8 none across the middle of a bar.
pub fn silence(lesson: &mut Lesson, hand: Hand, index: usize) {
    let (meter, bar) = (lesson.meter, lesson.bar_ticks());
    let Some(el) = elements(lesson.hand(hand)).get(index).copied() else { return };
    if meter.is_compound() {
        // No triplets in 6/8, so the element is an item.
        let from = el.tick % bar;
        lesson.hand_mut(hand).splice(index..=index, rests(meter, from, from + el.ticks));
    } else if let Some(e) = lesson.element_mut(hand, index) {
        *e = Element::Rest;
    }
}

/// Turns the ties whose note is gone into rests.
pub fn drop_loose_ties(lesson: &mut Lesson) {
    for hand in [Hand::Left, Hand::Right] {
        // From the end: one tie may become two rests.
        for (i, el) in elements(lesson.hand(hand)).iter().enumerate().rev() {
            if el.pitch.is_none() && lesson.element_mut(hand, i) == Some(&mut Element::Tie) {
                silence(lesson, hand, i);
            }
        }
    }
}

/// "Phách 2", and in 6/8 "Phách 2 · Đếm 5", for a tick in a bar.
pub fn beat_name(meter: Meter, tick: u32) -> String {
    let beat = format!("Phách {}", tick / meter.beat_ticks() + 1);
    if !meter.is_compound() {
        return beat;
    }
    let half = if tick.is_multiple_of(meter.count_ticks()) { "" } else { "&" };
    format!("{beat} · Đếm {}{half}", tick / meter.count_ticks() + 1)
}

/// Count label of a note starting at `tick_in_bar`: `1`, `e`, `&`, `a`, or `la`/`li` in a triplet.
/// 6/8 counts eighths and has only `&` between them.
pub fn count_label(meter: Meter, tick_in_bar: u32, in_triplet: bool) -> String {
    let count = meter.count_ticks();
    let label = match (tick_in_bar % count, in_triplet) {
        (0, _) => return (tick_in_bar / count + 1).to_string(),
        (3, _) if meter.is_compound() => "&",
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
                row.entry(t).or_insert_with(|| count_label(lesson.meter, t % bar, triplet));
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
        Lesson { name: "T".into(), meter: Meter(beats), bars, tempo: 80, left: vec![], right }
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
    fn a_silent_bar_is_one_rest() {
        for meter in Meter::ALL {
            let mut l = lesson(meter.0, 2, vec![q(n(Step::C, 4))]);
            fill_rests(&mut l);
            assert_eq!(validate(&l), Ok(()));
            assert_eq!(onsets(&l.left), [(0, None, meter.bar_ticks()), (meter.bar_ticks(), None, meter.bar_ticks())]);
            assert_eq!(onsets(&l.right).last(), Some(&(meter.bar_ticks(), None, meter.bar_ticks())));
        }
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
        assert_eq!(count_label(Meter(4), 0, false), "1");
        assert_eq!(count_label(Meter(4), 18, false), "&");
        assert_eq!(count_label(Meter(4), 15, false), "e");
        assert_eq!(count_label(Meter(4), 21, false), "a");
        assert_eq!(count_label(Meter(4), 28, true), "la");
        assert_eq!(count_label(Meter(4), 32, true), "li");
    }

    #[test]
    fn count_row_merges_hands() {
        let mut l = lesson(2, 1, vec![q(n(Step::C, 4)), q(n(Step::C, 4))]);
        l.left = vec![
            Item::Single { dur: Duration::Eighth, elem: n(Step::C, 3) },
            Item::Single { dur: Duration::DottedQuarter, elem: n(Step::C, 3) },
        ];
        assert_eq!(count_row(&l), vec![(0, "1".to_string()), (6, "&".to_string()), (12, "2".to_string())]);
    }

    #[test]
    fn the_status_line_names_the_beat_and_in_six_eight_the_count() {
        assert_eq!(beat_name(Meter(4), 30), "Phách 3");
        assert_eq!(beat_name(Meter(6), 12), "Phách 1 · Đếm 3");
        assert_eq!(beat_name(Meter(6), 24), "Phách 2 · Đếm 5");
        assert_eq!(beat_name(Meter(6), 27), "Phách 2 · Đếm 5&");
    }
}
