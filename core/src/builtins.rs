//! The twelve read-only lessons that ship with the app. Left hand C3, right hand C4.

use crate::lesson::{Duration, Element, Item, Lesson, Pitch, Step};

fn note(octave: i8) -> Element {
    Element::Note(Pitch { step: Step::C, octave, alter: 0 })
}

/// A run of items: `(duration, octave)`, octave 0 meaning a rest.
fn seq(parts: &[(Duration, i8)]) -> Vec<Item> {
    parts
        .iter()
        .map(|&(dur, oct)| Item::Single { dur, elem: if oct == 0 { Element::Rest } else { note(oct) } })
        .collect()
}

fn times(items: Vec<Item>, n: usize) -> Vec<Item> {
    items.iter().cycle().take(items.len() * n).cloned().collect()
}

fn triplet(octave: i8) -> Item {
    Item::Triplet([note(octave); 3])
}

fn lesson(name: &str, beats: u8, tempo: u16, left: Vec<Item>, right: Vec<Item>) -> Lesson {
    let bar = beats as u32 * 12;
    let bars = (left.iter().map(Item::ticks).sum::<u32>() / bar) as u8;
    Lesson { name: name.into(), beats, bars, tempo, left, right }
}

pub fn all() -> Vec<Lesson> {
    use Duration::*;
    let l = 3;
    let r = 4;
    vec![
        lesson("Nốt đen, hai tay cùng lúc", 4, 80, seq(&[(Quarter, l); 8]), seq(&[(Quarter, r); 8])),
        lesson("Nốt tròn và nốt trắng", 4, 80, seq(&[(Whole, l); 2]), seq(&[(Half, r); 4])),
        lesson("Trái nốt trắng, phải nốt đen", 4, 80, seq(&[(Half, l); 4]), seq(&[(Quarter, r); 8])),
        lesson(
            "Dấu lặng đen",
            4,
            80,
            seq(&[(Whole, l); 2]),
            times(seq(&[(Quarter, r), (Quarter, 0)]), 4),
        ),
        lesson(
            "Hai tay luân phiên",
            4,
            80,
            times(seq(&[(Quarter, l), (Quarter, 0)]), 4),
            times(seq(&[(Quarter, 0), (Quarter, r)]), 4),
        ),
        lesson("Trái nốt đen, phải móc đơn", 4, 80, seq(&[(Quarter, l); 8]), seq(&[(Eighth, r); 16])),
        lesson(
            "Nhịp 3/4: trái phách 1, phải phách 2 và 3",
            3,
            80,
            times(seq(&[(Quarter, l), (Half, 0)]), 2),
            times(seq(&[(Quarter, 0), (Quarter, r), (Quarter, r)]), 2),
        ),
        lesson(
            "Đen chấm và móc đơn",
            4,
            70,
            seq(&[(Half, l); 4]),
            times(seq(&[(DottedQuarter, r), (Eighth, r)]), 4),
        ),
        lesson("Móc kép", 4, 60, seq(&[(Quarter, l); 8]), seq(&[(Sixteenth, r); 32])),
        lesson(
            "Đảo phách",
            4,
            70,
            seq(&[(Quarter, l); 8]),
            times(seq(&[(Eighth, r), (Quarter, r), (Quarter, r), (Quarter, r), (Eighth, r)]), 2),
        ),
        lesson("Chùm ba", 4, 60, seq(&[(Quarter, l); 8]), vec![triplet(r); 8]),
        lesson(
            "3 chọi 2: trái 2 móc đơn, phải chùm ba",
            4,
            60,
            seq(&[(Eighth, l); 16]),
            vec![triplet(r); 8],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lesson::{Hand, Step, validate};
    use crate::timeline;

    #[test]
    fn builtins_are_valid_and_twelve() {
        let all = all();
        assert_eq!(all.len(), 12);
        for l in &all {
            assert_eq!(validate(l), Ok(()), "{}", l.name);
        }
        assert_eq!(all[0].name, "Nốt đen, hai tay cùng lúc");
        assert_eq!(all[11].name, "3 chọi 2: trái 2 móc đơn, phải chùm ba");
    }

    #[test]
    fn builtin_pitches_are_c3_c4() {
        for l in all() {
            for (h, want) in [(Hand::Left, 3), (Hand::Right, 4)] {
                for (_, p, _) in timeline::onsets(l.hand(h)) {
                    if let Some(p) = p {
                        assert_eq!((p.step, p.octave, p.alter), (Step::C, want, 0), "{}", l.name);
                    }
                }
            }
        }
    }
}
