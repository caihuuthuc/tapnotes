//! The twelve read-only lessons that ship with the app. Each hand stays in one position: C to G,
//! in C3 on the left and C4 on the right.

use crate::lesson::{Duration, Element, Item, Lesson, Pitch, Step};

fn note(octave: i8) -> Element {
    Element::Note(Pitch { step: Step::C, octave, alter: 0 })
}

/// A run of items: `(duration, sounds)`, `false` meaning a rest. Every note starts as C, `tune` gives the pitches.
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

/// Gives the notes of `items`, rests aside, the steps spelled in `tune`, one letter each. Spaces are for reading.
fn tune(mut items: Vec<Item>, tune: &str) -> Vec<Item> {
    let mut steps = tune.chars().filter(|c| !c.is_whitespace()).map(|c| match c {
        'C' => Step::C,
        'D' => Step::D,
        'E' => Step::E,
        'F' => Step::F,
        'G' => Step::G,
        _ => panic!("not a step: {c}"),
    });
    for item in &mut items {
        let elements: &mut [Element] = match item {
            Item::Single { elem, .. } => std::slice::from_mut(elem),
            Item::Triplet(elements) => elements,
        };
        for element in elements {
            if let Element::Note(pitch) = element {
                pitch.step = steps.next().expect("the tune is too short");
            }
        }
    }
    assert!(steps.next().is_none(), "the tune is too long");
    items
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
        lesson(
            "Nốt đen, hai tay cùng lúc",
            4,
            80,
            tune(seq(&[(Quarter, l); 8]), "CCCC CCGC"),
            tune(seq(&[(Quarter, r); 8]), "CDEF GEDC"),
        ),
        lesson(
            "Nốt tròn và nốt trắng",
            4,
            80,
            tune(seq(&[(Whole, l); 2]), "GC"),
            tune(seq(&[(Half, r); 4]), "GD EC"),
        ),
        lesson(
            "Trái nốt trắng, phải nốt đen",
            4,
            80,
            tune(seq(&[(Half, l); 4]), "CGGC"),
            tune(seq(&[(Quarter, r); 8]), "EG DG DG EC"),
        ),
        lesson(
            "Dấu lặng đen",
            4,
            80,
            tune(seq(&[(Whole, l); 2]), "CC"),
            tune(times(seq(&[(Quarter, r), (Quarter, 0)]), 4), "EGEC"),
        ),
        lesson(
            "Hai tay luân phiên",
            4,
            80,
            tune(times(seq(&[(Quarter, l), (Quarter, 0)]), 4), "CG GC"),
            tune(times(seq(&[(Quarter, 0), (Quarter, r)]), 4), "ED DC"),
        ),
        lesson(
            "Trái nốt đen, phải móc đơn",
            4,
            80,
            tune(seq(&[(Quarter, l); 8]), "CCGGCCGC"),
            tune(seq(&[(Eighth, r); 16]), "CDEG DEFD EFGE DFEC"),
        ),
        lesson(
            "Nhịp 3/4: trái phách 1, phải phách 2 và 3",
            3,
            80,
            tune(times(seq(&[(Quarter, l), (Half, 0)]), 2), "CG"),
            tune(times(seq(&[(Quarter, 0), (Quarter, r), (Quarter, r)]), 2), "EG DG"),
        ),
        lesson(
            "Đen chấm và móc đơn",
            4,
            70,
            tune(seq(&[(Half, l); 4]), "CGGC"),
            tune(times(seq(&[(DottedQuarter, r), (Eighth, r)]), 4), "ED DE FD EC"),
        ),
        lesson(
            "Móc kép",
            4,
            60,
            tune(seq(&[(Quarter, l); 8]), "CCGGCCGC"),
            tune(seq(&[(Sixteenth, r); 32]), "CDEF GFED DEFD GFED CDEF GFEG FEDF EDCC"),
        ),
        lesson(
            "Đảo phách",
            4,
            70,
            tune(seq(&[(Quarter, l); 8]), "CCGGCCGC"),
            tune(times(seq(&[(Eighth, r), (Quarter, r), (Quarter, r), (Quarter, r), (Eighth, r)]), 2), "CEGED EGEDC"),
        ),
        lesson(
            "Chùm ba",
            4,
            60,
            tune(seq(&[(Quarter, l); 8]), "CCGGCCGC"),
            tune(vec![triplet(r); 8], "CEG CEG DFG DFG CEG EGE DFD EDC"),
        ),
        lesson(
            "3 chọi 2: trái 2 móc đơn, phải chùm ba",
            4,
            60,
            tune(seq(&[(Eighth, l); 16]), "CGCG DGDG CGCG DGCG"),
            tune(vec![triplet(r); 8], "CEG CEG DFG DFG CEG EGE DFD EDC"),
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

    /// A tune that one hand plays without moving: C to G, in C3 on the left and C4 on the right.
    #[test]
    fn builtin_tunes_stay_under_five_fingers() {
        let steps = [Step::C, Step::D, Step::E, Step::F, Step::G];
        for l in all() {
            for (h, octave) in [(Hand::Left, 3), (Hand::Right, 4)] {
                for (_, p, _) in timeline::onsets(l.hand(h)) {
                    if let Some(p) = p {
                        assert!(steps.contains(&p.step) && p.octave == octave && p.alter == 0, "{}: {p:?}", l.name);
                    }
                }
            }
        }
    }

    #[test]
    fn builtin_right_hands_play_a_tune() {
        for l in all() {
            let mut pitches: Vec<i32> =
                timeline::onsets(&l.right).into_iter().filter_map(|(_, p, _)| p).map(|p| p.diatonic()).collect();
            pitches.dedup();
            assert!(pitches.len() > 2, "{}", l.name);
        }
    }
}
