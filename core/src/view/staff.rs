//! Whole notes on a staff with its clef.

use std::collections::BTreeSet;

use super::{Drawing, Shape, WHOLE, dot, fill, line};
use crate::lesson::Hand;
use crate::notation::ledger_lines;
use crate::theory::key_signs;

/// The drawing of `staff`.
pub const STAFF_WIDTH: f64 = 130.0;
pub const STAFF_HEIGHT: f64 = 100.0;
/// The bottom line.
pub(crate) const STAFF_Y: f64 = 70.0;

/// As `WHOLE`, but a little lower than a staff space, so that the notes of a chord do not overlap.
const CHORD_WHOLE: &str = "M-8.5,0a8.5,4.9 0 1,0 17,0a8.5,4.9 0 1,0 -17,0Z\
    M-4,-1C-5,-6.2 3,-4.1 4,1C5,6.2 -3,4.1 -4,-1Z";

const TREBLE: &str = "M-3,5C-13,-1 -4,-14 6,-8C17,-1 10,12 -1,11C-12,10 -18,-2 -10,-14C-5,-22 11,-32 6,-44\
    C-1,-39 -2,-30 0,-20L7,15C10,31 -10,28 -8,18C-7,12 1,14 0,19C-0.5,22 -3,23 -5,22C-1,27 7.5,25 5.5,15\
    L-1.5,-20C-4,-32 -5,-44 5,-51C16,-37 6,-23 -3,-15C-17,-3 -10,9 -1,9.5C10,10 12,-4 2,-4.5C-3,-5 -7,0 -2.5,4.2Z";
const BASS: &str = "M-12,23C6,14 6,-9 -3,-9C-7,-9 -10,-6 -10.5,-3C-5,-7 0,1 -6,4\
    C-15,7 -15,-10.5 -3,-10.5C14,-10.5 13,14 -11.5,24Z";
const SHARP: &str = "M-2.1,-7H-1.2V8.3H-2.1ZM1.2,-8.3H2.1V7H1.2ZM-3.6,-2.5L3.6,-4.8V-2.4L-3.6,-0.1Z\
    M-3.6,2.4L3.6,0.1V2.5L-3.6,4.8Z";
const FLAT: &str = "M-2.9,-13.2H-1.9V-1.5C0,-3.8 3.5,-3.2 2.9,-0.3C2.4,2 -0.6,3.8 -2.9,5Z\
    M-1.9,-0.3V2.9C0,1.8 1.2,0.6 1.2,-0.9C1.2,-2.3 -0.9,-2.1 -1.9,-0.3Z";
const NATURAL: &str = "M-2.7,-9H-1.8V4.4H-2.7ZM1.8,-4.4H2.7V9H1.8ZM-2.7,-2.4L2.7,-4.4V-2L-2.7,0Z\
    M-2.7,2L2.7,0V2.4L-2.7,4.4Z";

pub(crate) fn offset_y(offset: i32) -> f64 {
    step_y(STAFF_Y, offset)
}

/// Where a note stands `offset` steps above the bottom line, which is at `bottom`.
pub(crate) fn step_y(bottom: f64, offset: i32) -> f64 {
    bottom - offset as f64 * 5.0
}

pub(crate) fn sign_glyph(sign: i8) -> String {
    match sign {
        1.. => SHARP,
        0 => NATURAL,
        _ => FLAT,
    }
    .to_string()
}

/// The five lines and the clef.
pub(crate) fn empty_staff(hand: Hand, width: f64) -> Vec<Shape> {
    empty_staff_at(hand, width, STAFF_Y)
}

/// `empty_staff` with its bottom line at `bottom`.
pub(crate) fn empty_staff_at(hand: Hand, width: f64, bottom: f64) -> Vec<Shape> {
    let y = |offset| step_y(bottom, offset);
    let staff_line = |o| Shape::StaffLine { x1: 4.0, x2: width - 4.0, y: y(o), width: 0.8 };
    let mut out: Vec<Shape> = (0..=8).step_by(2).map(staff_line).collect();
    // The treble clef curls round the G line, the dots of the bass clef sit round the F line.
    match hand {
        Hand::Right => out.push(fill(TREBLE.to_string(), 24.0, y(2))),
        Hand::Left => {
            out.push(fill(BASS.to_string(), 24.0, y(6)));
            out.extend([-5.0, 5.0].map(|dy| dot(37.0, y(6) + dy, 1.9)));
        }
    }
    out
}

/// A sign as `staff` takes it, where 0 is none, as `whole_note` does, where `Some(0)` is a natural.
fn plain(sign: i8) -> Option<i8> {
    (sign != 0).then_some(sign)
}

pub(crate) fn whole_note(x: f64, offset: i32, ledgers: &[i32], sign: Option<i8>) -> Vec<Shape> {
    let y = offset_y(offset);
    let mut out = Vec::new();
    if let Some(sign) = sign {
        out.push(fill(sign_glyph(sign), x - 15.0, y));
    }
    out.extend(ledgers.iter().map(|&o| line(x - 13.0, offset_y(o), x + 13.0, offset_y(o), 0.8)));
    out.push(fill(WHOLE.to_string(), x, y));
    out
}

/// `key` is up to seven sharps, or flats when negative. Notes stand clear of four.
pub(crate) fn signature(hand: Hand, key: i8) -> impl Iterator<Item = Shape> {
    // On the treble staff the sharps go no lower than A4, the flats no lower than F4: steps above E4.
    let lowest = if key > 0 { 3 } else { 1 };
    // The bass staff has every name two steps lower.
    let down = if hand == Hand::Left { 2 } else { 0 };
    key_signs(key).enumerate().map(move |(i, (name, sign))| {
        let place = lowest + (name as i32 - 2 - lowest).rem_euclid(7);
        fill(sign_glyph(sign), 46.0 + i as f64 * 7.0, offset_y(place - down))
    })
}

/// One whole note, `offset` steps above the bottom line, on the staff of `hand` with its clef.
/// `key` is as in `signature`; `sign` is what stands before the note.
pub fn staff(hand: Hand, offset: i32, ledgers: &[i32], key: i8, sign: i8) -> Vec<Shape> {
    let mut out = empty_staff(hand, STAFF_WIDTH);
    out.extend(signature(hand, key));
    out.extend(whole_note(82.0, offset, ledgers, plain(sign)));
    out
}

/// The first note of `row`, clear of the widest signature, and from one note to the next.
const ROW_X: f64 = 84.0;
const NOTE_GAP: f64 = 30.0;

/// Whole notes one after the other under a key signature, or the signature alone. Each note is
/// `(offset, sign)`; the sign `Some(0)` is a natural. `labels` go under the notes, if there are any.
pub fn row(hand: Hand, key: i8, notes: &[(i32, Option<i8>)], labels: &[&str]) -> Drawing {
    let last = ROW_X + notes.len().saturating_sub(1) as f64 * NOTE_GAP;
    let width = STAFF_WIDTH.max(last + 20.0);
    let mut shapes = empty_staff(hand, width);
    shapes.extend(signature(hand, key));
    let x = |i: usize| ROW_X + i as f64 * NOTE_GAP;
    for (i, &(offset, sign)) in notes.iter().enumerate() {
        shapes.extend(whole_note(x(i), offset, &ledger_lines(offset), sign));
    }
    let label = |(i, text): (usize, &&str)| Shape::Text { x: x(i), y: 102.0, size: 11.0, text: text.to_string() };
    shapes.extend(labels.iter().enumerate().map(label));
    // A scale may start on a low B: its label needs more room than the staff has.
    let height = if labels.is_empty() { STAFF_HEIGHT } else { STAFF_HEIGHT + 4.0 };
    Drawing { shapes, width, height }
}

/// From one pair to the next.
const PAIR_GAP: f64 = 74.0;

/// Pairs of whole notes, each note `(offset, sign)` as in `staff`, with a label under each pair.
pub fn pairs(hand: Hand, pairs: &[([(i32, i8); 2], &str)]) -> Drawing {
    let width = STAFF_WIDTH + (pairs.len() - 1) as f64 * PAIR_GAP;
    let mut shapes = empty_staff(hand, width);
    for (i, (notes, label)) in pairs.iter().enumerate() {
        let x = 64.0 + i as f64 * PAIR_GAP;
        for (x, (offset, sign)) in [x, x + 34.0].into_iter().zip(*notes) {
            shapes.extend(whole_note(x, offset, &ledger_lines(offset), plain(sign)));
        }
        if !label.is_empty() {
            shapes.push(Shape::Text { x: x + 17.0, y: 97.0, size: 11.0, text: label.to_string() });
        }
    }
    Drawing { shapes, width, height: STAFF_HEIGHT }
}

/// The first chord of `chords`, whose signs stay clear of the widest signature, and from one to the next.
const CHORD_X: f64 = 97.0;
const CHORD_GAP: f64 = 54.0;
/// From a chord to the signs beside it, clear of its ledger lines, and to those that find no room there.
const CHORD_SIGN_X: [f64; 2] = [18.0, 26.5];
/// How many steps apart two signs, one above the other, no longer touch: a flat is tall.
fn sign_steps(above: i8, below: i8) -> i32 {
    if below < 0 && above >= 0 { 5 } else { 4 }
}

/// Steps above the bottom line, and the sign before the note as `row` takes it.
pub type StaffNote = (i32, Option<i8>);

/// Which notes of a chord stand to the right of the others, for each the steps above the bottom line, from low
/// to high: the upper one of two neighbours, whose heads would cover each other.
pub(crate) fn aside(offsets: &[i32]) -> Vec<bool> {
    let mut out: Vec<bool> = Vec::new();
    for (i, &offset) in offsets.iter().enumerate() {
        out.push(i > 0 && offset - offsets[i - 1] == 1 && !out[i - 1]);
    }
    out
}

/// The notes of a chord, from low to high, over each other at `x`: their ledger lines, and then each
/// note with its sign, from high to low.
pub(crate) fn chord(x: f64, notes: &[StaffNote]) -> (Vec<Shape>, Vec<Vec<Shape>>) {
    let ledgers: BTreeSet<i32> = notes.iter().flat_map(|&(offset, _)| ledger_lines(offset)).collect();
    let ledgers = ledgers.iter().map(|&o| line(x - 13.0, offset_y(o), x + 13.0, offset_y(o), 0.8)).collect();
    // The lowest sign of each column so far, from the top down.
    let mut lowest: [Option<(i32, i8)>; 2] = [None; 2];
    let aside = aside(&notes.iter().map(|n| n.0).collect::<Vec<_>>());
    let mut note = |(&(offset, sign), aside): (&StaffNote, bool)| {
        let mut out = Vec::new();
        if let Some(sign) = sign {
            let free = |l: &Option<(i32, i8)>| l.is_none_or(|(o, above)| o - offset >= sign_steps(above, sign));
            let column = lowest.iter().position(free).unwrap_or(1);
            lowest[column] = Some((offset, sign));
            out.push(fill(sign_glyph(sign), x - CHORD_SIGN_X[column], offset_y(offset)));
        }
        out.push(fill(CHORD_WHOLE.to_string(), if aside { x + 16.0 } else { x }, offset_y(offset)));
        out
    };
    (ledgers, notes.iter().zip(aside).rev().map(&mut note).collect())
}

/// Chords of whole notes one after the other under a key signature. The notes of each go from low to
/// high; a label goes under each chord.
pub fn chords(hand: Hand, key: i8, chords: &[(Vec<StaffNote>, &str)]) -> Drawing {
    let width = STAFF_WIDTH + chords.len().saturating_sub(1) as f64 * CHORD_GAP;
    let mut shapes = empty_staff(hand, width);
    shapes.extend(signature(hand, key));
    for (i, (notes, label)) in chords.iter().enumerate() {
        let x = CHORD_X + i as f64 * CHORD_GAP;
        let (ledgers, notes) = chord(x, notes);
        shapes.extend(ledgers);
        shapes.extend(notes.into_iter().flatten());
        if !label.is_empty() {
            shapes.push(Shape::Text { x, y: 98.0, size: 11.0, text: label.to_string() });
        }
    }
    Drawing { shapes, width, height: STAFF_HEIGHT }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_are_clear_of_the_notes_on_every_page() {
        use crate::{chords::Chords, ear::Ear, intervals::Intervals, keys::Keys, level};
        fn check<Q: level::Question>(name: &str, page: impl Fn(&level::Exercise<Q>) -> Drawing) {
            let mut x = level::Exercise::<Q>::load(None, 0.0);
            for level in 0..Q::LEVELS.len() {
                x.start(level, 0.0);
                let shapes = page(&x).shapes;
                for label in &shapes {
                    let Shape::Text { x: at, y: baseline, size, text } = label else { continue };
                    let half = text.chars().count() as f64 * size * 0.3;
                    for s in &shapes {
                        let Shape::Fill { d, x, y } = s else { continue };
                        // From the middle of the glyph to its side, its top and its bottom.
                        let (side, up, down) = match d.as_str() {
                            WHOLE | CHORD_WHOLE => (8.5, 5.2, 5.2),
                            SHARP => (3.6, 8.3, 8.3),
                            FLAT => (2.9, 13.2, 5.0),
                            NATURAL => (2.7, 9.0, 9.0),
                            _ => continue,
                        };
                        let beside = (x - at).abs() >= half + side;
                        assert!(
                            beside || y + down <= baseline - size || y - up >= *baseline,
                            "{name}, level {}: a note or sign runs into {text:?}", level + 1,
                        );
                    }
                }
            }
        }
        check("Intervals", |x: &Intervals| x.guide().staff);
        check("Keys", |x: &Keys| x.guide().staff);
        check("Chords", |x: &Chords| x.guide().staff);
        check("Ear", |x: &Ear| x.guide().staff);
    }

    /// Left, top, right and bottom of a head, a sign or a ledger line.
    fn bounds(s: &Shape) -> Option<(f64, f64, f64, f64)> {
        let around = |x: f64, y: f64, [l, t, r, b]: [f64; 4]| (x - l, y - t, x + r, y + b);
        match s {
            Shape::Fill { d, x, y } => match d.as_str() {
                CHORD_WHOLE => Some(around(*x, *y, [8.5, 4.9, 8.5, 4.9])),
                SHARP => Some(around(*x, *y, [3.6, 8.3, 3.6, 8.3])),
                FLAT => Some(around(*x, *y, [2.9, 13.2, 3.1, 5.0])),
                NATURAL => Some(around(*x, *y, [2.7, 9.0, 2.7, 9.0])),
                _ => None,
            },
            Shape::Line { x1, y1, x2, .. } => Some((*x1, *y1, *x2, *y1)),
            _ => None,
        }
    }

    #[test]
    fn the_heads_and_signs_of_a_chord_never_overlap() {
        let signs = [None, Some(-1), Some(0), Some(1)];
        // Root position, both inversions, a seventh.
        for shape in [vec![0, 2, 4], vec![0, 2, 5], vec![0, 3, 5], vec![0, 2, 4, 6]] {
            for lowest in -4..=6 {
                for pick in 0..4usize.pow(shape.len() as u32) {
                    let notes: Vec<_> =
                        shape.iter().enumerate().map(|(i, up)| (lowest + up, signs[pick / 4usize.pow(i as u32) % 4])).collect();
                    let count = |sign| notes.iter().filter(|n| n.1 == Some(sign)).count();
                    let (flats, naturals, sharps) = (count(-1), count(0), count(1));
                    // Under a signature at most one note has a sign, and only there is it a natural.
                    let few = flats + naturals + sharps <= 1;
                    // Flats and sharps meet only in Si♭ Rê Fa♯ and its inversions.
                    if !few && naturals > 0 || flats > 0 && sharps > 0 && flats + sharps > 2 {
                        continue;
                    }
                    for key in if few { vec![-4, 0, 4] } else { vec![0] } {
                        let d = chords(Hand::Right, key, &[(notes.clone(), ""), (notes.clone(), "")]);
                        let is_ledger = |s: &Shape| matches!(s, Shape::Line { .. });
                        for (i, a) in d.shapes.iter().enumerate() {
                            for b in &d.shapes[i + 1..] {
                                let (Some(p), Some(q)) = (bounds(a), bounds(b)) else { continue };
                                // A ledger line goes through its own heads and between them.
                                let head = |s: &Shape| matches!(s, Shape::Fill { d, .. } if d == CHORD_WHOLE);
                                // The signs of the signature are as in `row`; the last one is at 67.
                                let of_key = |s: &Shape| matches!(s, Shape::Fill { x, .. } if *x <= 67.0);
                                if is_ledger(a) && (head(b) || is_ledger(b)) || of_key(a) && of_key(b) {
                                    continue;
                                }
                                let apart = p.2 <= q.0 || q.2 <= p.0 || p.3 <= q.1 || q.3 <= p.1;
                                assert!(apart, "{notes:?} under {key}: {a:?} {b:?}");
                            }
                        }
                        assert!(d.shapes.iter().filter_map(bounds).all(|b| b.0 > 41.0 && b.2 < d.width - 4.0));
                        // Each ledger line once.
                        let lines = d.shapes.iter().filter(|s| is_ledger(s)).count();
                        let needed = |o: i32| if o <= -4 { 2 } else if o <= -2 || o >= 10 { 1 + (o >= 12) as usize } else { 0 };
                        assert_eq!(lines, 2 * (needed(lowest) + needed(lowest + shape[shape.len() - 1])), "{notes:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn eight_notes_keep_their_signs_apart_and_a_natural_is_drawn() {
        // C minor with its B raised: E♭4 is under the signature, B4 needs a natural.
        let notes: Vec<_> = (-2..=5).map(|offset| (offset, (offset == 4).then_some(0))).collect();
        let d = row(Hand::Right, -3, &notes, &["I", "II", "III", "IV", "V", "VI", "VII", "I"]);
        let xs = |glyph: &str| -> Vec<f64> {
            d.shapes.iter().filter_map(|s| match s {
                Shape::Fill { d, x, .. } if d == glyph => Some(*x),
                _ => None,
            }).collect()
        };
        let heads = xs(WHOLE);
        assert_eq!((heads.len(), xs(FLAT).len(), xs(SHARP).len()), (8, 3, 0));
        // Neither the signature nor the natural touches a head: those are 17 wide, signs 7.2.
        assert!(heads[0] - 8.5 > xs(FLAT)[2] + 3.6);
        let natural = xs(NATURAL)[0];
        assert!(heads[5] + 8.5 < natural - 3.6 && natural + 3.6 < heads[6] - 8.5);
        assert!(heads[7] + 13.0 < d.width);
        // On a screen 375 wide, with 8 at each side, a staff space stays over 10.
        assert!(359.0 / d.width * 10.0 > 10.0, "{}", d.width);
        // The staff is as wide under any signature, and a signature may stand alone.
        assert_eq!(row(Hand::Left, 4, &notes, &[]).width, d.width);
        assert_eq!(row(Hand::Left, 4, &[], &[]).shapes.len(), empty_staff(Hand::Left, STAFF_WIDTH).len() + 4);
    }
}
