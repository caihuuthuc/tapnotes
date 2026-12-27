//! The read-only lessons that ship with the app: four for one hand, twelve short ones, one rhythm
//! each, then longer ones that mix them. Each hand stays in one position: C to G,
//! in C3 on the left and C4 on the right.

use crate::lesson::{Duration, Element, Item, Lesson, Meter, Pitch, Step};
use crate::text;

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
    let bar = Meter(beats).bar_ticks();
    let bars = (left.iter().map(Item::ticks).sum::<u32>() / bar) as u8;
    Lesson { name: name.into(), meter: Meter(beats), bars, tempo, left, right }
}

/// A lesson from the counts of each hand, as in `docs/score-text-format.md`, and its tune.
fn counted(name: &str, beats: u8, tempo: u16, left: (&str, &str), right: (&str, &str)) -> Lesson {
    let counts = format!("L: {}\nR: {}", left.0, right.0);
    let mut lesson = text::parse(&counts, name, beats, tempo).expect("a built-in lesson is valid");
    lesson.left = tune(lesson.left, left.1);
    lesson.right = tune(lesson.right, right.1);
    lesson
}

/// Each group of `all`: its name and the index of its first lesson.
pub const GROUPS: [(&str, usize); 3] = [("Một tay", 0), ("Từng kiểu nhịp", 4), ("Bài dài", 16)];

pub fn all() -> Vec<Lesson> {
    let mut all = one_hand();
    all.extend(short());
    all.extend(long());
    all
}

fn one_hand() -> Vec<Lesson> {
    let silent = ("1/r | 1/r | 1/r | 1/r", "");
    vec![
        counted(
            "Nốt đen, tay phải",
            4,
            70,
            silent,
            ("1 2 3 4 | 1 2 3 4 | 1 2 3 4 | 1 2 3 4", "CDEF GFED CDEF GEDC"),
        ),
        counted("Nốt trắng và nốt tròn, tay phải", 4, 70, silent, ("1 3 | 1 | 1 3 | 1", "CE G FD C")),
        counted(
            "Dấu lặng đen, tay trái",
            4,
            70,
            ("1 2/r 3 4/r | 1 2 3 4/r | 1 2/r 3 4/r | 1 2 3 4/r", "CG CEG GE GEC"),
            silent,
        ),
        counted(
            "Móc đơn, tay trái",
            4,
            70,
            ("1 & 2 & 3 4 | 1 2 3 & 4 & | 1 & 2 & 3 & 4 & | 1 & 2 & 3 4", "CDEFGG GFEDCD CDEFGFED EFEDCC"),
            silent,
        ),
    ]
}

fn long() -> Vec<Lesson> {
    let steady = ("1 2 3 4 | 1 2 3 4 | 1 2 3 4 | 1 2 3 4", "CCGG CCGG CCGG CGCC");
    vec![
        counted(
            "Đen và trắng, 4 ô",
            4,
            80,
            ("1 3 | 1 3 | 1 3 | 1", "CG GC CG C"),
            ("1 2 3 | 1 2 3 | 1 2 3 4 | 1", "CDE DEF GFED C"),
        ),
        counted(
            "Nốt đen xen móc đơn, 4 ô",
            4,
            80,
            ("1 3 | 1 3 | 1 3 | 1 3", "CG CG CG GC"),
            ("1 2 & 3 4 | 1 & 2 3 4 | 1 2 & 3 & 4 | 1 2 3", "CDEFG GFEDC CDEFED EDC"),
        ),
        counted(
            "Nhịp 2/4, 8 ô",
            2,
            90,
            ("1 2 | 1 2 | 1 2 | 1 2 | 1 2 | 1 2 | 1 2 | 1", "CG CG CG CG CG CG CG C"),
            ("1 2 | 1 & 2 | 1 2 | 1 | 1 & 2 & | 1 2 | 1 & 2 | 1", "CE GFE DF E CDEF GE FED C"),
        ),
        counted(
            "Nhịp 3/4, 8 ô",
            3,
            90,
            ("1 2 3 | 1 2 3 | 1 2 3 | 1 2 3 | 1 2 3 | 1 2 3 | 1 2 3 | 1 2 3", "CGG CGG CGG CGG CGG CGG CGG CGC"),
            ("1 2 3 | 1 3 | 1 2 3 | 1 | 1 2 & 3 | 1 3 | 1 2 3 | 1", "CDE GE FED E CDEF GE FED C"),
        ),
        counted(
            "Nhịp 6/8, 4 ô",
            6,
            60,
            ("1 4 | 1 4 | 1 4 | 1 4", "CG GC GG CC"),
            ("1 2 3 4 5 6 | 1 4 5 6 | 1 2 3 4 | 1", "CDEGFE DGFE DEFD C"),
        ),
        counted(
            "Nhịp 6/8, đen và móc đơn, 4 ô",
            6,
            60,
            ("1 4 | 1 4 | 1 4 | 1 4", "CC GG GG CC"),
            ("1 3 4 6 | 1 3 4 | 1 2 3 4 6 | 1", "CEGE FED DEFGD C"),
        ),
        counted(
            "Lặng đen và lặng móc đơn, 4 ô",
            4,
            70,
            steady,
            ("1 2/r 3 4 | 1/r 2 3 4/r | 1 & 2/r & 3 4 | 1/r & 2 3", "CDE FG GFEDC DEC"),
        ),
        counted(
            "Đen chấm, hai tay đổi vai, 4 ô",
            4,
            70,
            ("1 3 | 1 3 | 1 2& 3 4 | 1 2& 3", "CG CG CDEF GFC"),
            ("1 2& 3 4 | 1 2& 3 | 1 3 | 1", "CDEF GFE DE C"),
        ),
        counted(
            "Móc đơn chấm và móc kép, 4 ô",
            4,
            60,
            steady,
            ("1 a 2 3 a 4 | 1 a 2 a 3 | 1 a 2 3 a 4 | 1 a 2 a 3", "CDEFGE DEFDE CDEFGE DEFDC"),
        ),
        counted(
            "Móc đơn trộn móc kép, 4 ô",
            4,
            60,
            steady,
            (
                "1 & a 2 3 & a 4 | 1 e & 2 3 4 | 1 & a 2 e & 3 4 | 1 e & a 2 3",
                "CDEFGFED CDEFED CDEFEDEF GFEDEC",
            ),
        ),
        counted(
            "Đảo phách, 4 ô",
            4,
            70,
            steady,
            ("1 & 2& 3& 4 | 1 & 2& 3 | 1 & 2& 3& 4 | 1 & 2& 3", "CEGED EGED CEGED EDEC"),
        ),
        counted(
            "Chùm ba xen móc đơn, 4 ô",
            4,
            60,
            steady,
            (
                "1 la li 2 & 3 la li 4 | 1 & 2 la li 3 | 1 la li 2 & 3 la li 4 | 1 & 2 la li 3",
                "CEGFEDEFG GFEDCD CEGFEDEFG GFEDDC",
            ),
        ),
        counted(
            "Dấu nối qua phách, 4 ô",
            4,
            70,
            steady,
            ("1 & 2/t & 3 4 | 1 2 & 3/t 4 | 1 & 2/t & 3 4 | 1 2 & 3/t", "CDEFG GFED CDEFG EDC"),
        ),
        counted(
            "Dấu nối qua vạch nhịp, 4 ô",
            4,
            70,
            steady,
            ("1 2 3 4 | 1/t 2 3 4 | 1/t 2 3 | 1/t 3", "CDEF GFE DE C"),
        ),
        counted(
            "Đảo phách qua vạch nhịp, 4 ô",
            4,
            60,
            steady,
            ("1 2 3 4 & | 1/t & 2 3 4 & | 1/t & 2 3 4 & | 1/t 2 3", "CDEFG FEDEF GFEDE DC"),
        ),
        counted(
            "Tổng hợp, 8 ô",
            4,
            70,
            (
                "1 3 | 1 3 | 1 2 3 4 | 1 3 | 1 2 3 4 | 1 2 3 4 | 1 3 | 1",
                "CG CG CCGG CG CCGG CCGG CG C",
            ),
            (
                "1 2 & 3 4 | 1 2& 3 | 1 & 2& 3& 4 | 1 2/r 3 | 1 & a 2 3 & a 4 | 1 la li 2 3 | 1 & 2 & 3 4 | 1",
                "CDEFG GFE CEGED FE CDEFGFED CEGFE EFEDCD C",
            ),
        ),
    ]
}

fn short() -> Vec<Lesson> {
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
            tune(times(seq(&[(Quarter, l), (Quarter, 0), (Quarter, 0)]), 2), "CG"),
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
    use crate::practice::percent;
    use crate::run::Run;
    use crate::timeline;

    #[test]
    fn builtins_are_valid_and_named_apart() {
        let all = all();
        assert_eq!(all.len(), 32);
        let names: std::collections::HashSet<_> = all.iter().map(|l| &l.name).collect();
        assert_eq!(names.len(), all.len());
        for l in &all {
            assert_eq!(validate(l), Ok(()), "{}", l.name);
        }
    }

    #[test]
    fn each_group_starts_at_its_first_lesson() {
        let firsts = GROUPS.map(|(group, first)| (group, all()[first].name.clone()));
        let expected = [
            ("Một tay", "Nốt đen, tay phải"),
            ("Từng kiểu nhịp", "Nốt đen, hai tay cùng lúc"),
            ("Bài dài", "Đen và trắng, 4 ô"),
        ];
        assert_eq!(firsts, expected.map(|(group, name)| (group, name.to_string())));
    }

    #[test]
    fn the_first_lessons_are_for_one_hand_and_pass_with_both_chosen() {
        let sounding = |l: &Lesson, hand| timeline::onsets(l.hand(hand)).iter().any(|n| n.1.is_some());
        let lessons = &all()[..GROUPS[1].1];
        let hands: Vec<_> = lessons.iter().map(|l| (sounding(l, Hand::Left), sounding(l, Hand::Right))).collect();
        assert_eq!(hands, [(false, true), (false, true), (true, false), (true, false)]);
        for l in lessons {
            assert!(l.meter == Meter(4) && l.bars <= 4, "{}", l.name);
            let hand = if sounding(l, Hand::Left) { Hand::Left } else { Hand::Right };
            let mut run = Run::new(l.clone(), None, 60.0, 20.0);
            // Three beats of count-in, then a second for each beat.
            for (tick, pitch, _) in timeline::onsets(l.hand(hand)) {
                if pitch.is_some() {
                    run.tap(hand, 3.0 + tick as f64 / 12.0);
                }
            }
            assert_eq!(percent(&run.finish(0.0)), Some(100), "{}", l.name);
        }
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
    fn builtin_lessons_have_a_tune() {
        for (i, l) in all().into_iter().enumerate() {
            let hand = if [2, 3].contains(&i) { Hand::Left } else { Hand::Right };
            let mut pitches: Vec<i32> =
                timeline::onsets(l.hand(hand)).into_iter().filter_map(|(_, p, _)| p).map(|p| p.diatonic()).collect();
            pitches.dedup();
            assert!(pitches.len() > 2, "{}", l.name);
        }
    }
}
