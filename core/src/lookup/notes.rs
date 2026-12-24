//! `Nốt`: a few notes to remember on both staves, and every other counted from the nearest of them.

use serde::{Deserialize, Serialize};

use super::{Aid, Piano, Picture, Spot, Tone, clef_name, text};
use crate::lesson::{Hand, NAMES_VI, Pitch};
use crate::notation::{ledger_lines, step_offset};
use crate::view::{STAFF_Y, Shape, empty_staff_at, whole_note};

/// Đô giữa, the one note both staves have.
const MIDDLE_C: i32 = 28;
/// How many notes each staff shows: up to one ledger line on either side.
const COUNT: i32 = 13;

const WIDTH: f64 = 430.0;
const FIRST_X: f64 = 72.0;
const GAP: f64 = 28.5;
const NAME_Y: f64 = 106.0;
const HEIGHT: f64 = 112.0;

/// The lowest note shown.
fn lowest(hand: Hand) -> i32 {
    match hand {
        Hand::Right => MIDDLE_C,
        Hand::Left => MIDDLE_C - COUNT + 1,
    }
}

/// The notes to remember: Đô giữa on both; Sol on line 2 and Đô in space 3; Fa on line 4 and Đô in space 2.
fn landmarks(hand: Hand) -> [i32; 3] {
    match hand {
        Hand::Right => [MIDDLE_C, 32, 35],
        Hand::Left => [21, 24, MIDDLE_C],
    }
}

fn is_landmark(note: i32) -> bool {
    [Hand::Right, Hand::Left].iter().any(|&hand| landmarks(hand).contains(&note))
}

fn name(note: i32) -> &'static str {
    NAMES_VI[note.rem_euclid(7) as usize]
}

/// The staff a note is on; Đô giữa counts as one of the treble staff.
fn hand(note: i32) -> Hand {
    if note >= MIDDLE_C { Hand::Right } else { Hand::Left }
}

/// "Khe 2".
fn place(offset: i32) -> String {
    match offset {
        ..=-2 => "Dòng kẻ phụ dưới".into(),
        -1 => "Dưới dòng 1".into(),
        9 => "Trên dòng 5".into(),
        10.. => "Dòng kẻ phụ trên".into(),
        o if o % 2 == 0 => format!("Dòng {}", o / 2 + 1),
        o => format!("Khe {}", (o + 1) / 2),
    }
}

/// "Trên Sol một bậc", from the nearest landmark; of two as near, the lower one.
fn distance(note: i32) -> String {
    let from = landmarks(hand(note)).into_iter().min_by_key(|l| (note - l).abs()).expect("there are three");
    let landmark = if from == MIDDLE_C { "Đô giữa" } else { name(from) };
    let steps = ["", "một", "hai", "ba", "bốn", "năm"][(note - from).unsigned_abs() as usize];
    match note - from {
        0 => format!("Nốt mốc {landmark}"),
        1.. => format!("Trên {landmark} {steps} bậc"),
        _ => format!("Dưới {landmark} {steps} bậc"),
    }
}

/// What there is to say about a note.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    /// "La".
    pub name: &'static str,
    /// "Trên Sol một bậc".
    pub distance: String,
    /// "Khe 2, khoá Sol".
    pub place: String,
}

/// The choices of the tab.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Notes {
    /// As `Pitch::diatonic`; one that is not shown is as good as none.
    pub note: Option<i32>,
    /// `Hiện hết tên`: whether every note has its name.
    pub names: bool,
}

impl Notes {
    pub const HINT: &str = "Nốt cam là nốt mốc. Rê hoặc bấm nốt khác để tra.";
    pub const SIGNS: &str = "♯ là phím sát bên phải, ♭ là phím sát bên trái, tính cả phím đen.";
    pub const AIDS: &[Aid] = &[
        ("Khoá Sol", "cuộn quanh dòng 2, dòng của nốt mốc Sol."),
        ("Khoá Fa", "hai chấm kẹp dòng 4, dòng của nốt mốc Fa."),
        ("Đô giữa", "dòng kẻ phụ nằm giữa hai khuông, là cùng một phím."),
        ("Đếm", "mỗi dòng hay khe kế tiếp là tên nốt kế tiếp: Đô Rê Mi Fa Sol La Si."),
    ];

    fn chosen(self) -> Option<i32> {
        self.note.filter(|n| (lowest(Hand::Left)..lowest(Hand::Right) + COUNT).contains(n))
    }

    /// The notes of a staff in a row, the landmarks named, the chosen one too.
    pub fn staff(self, hand: Hand) -> Picture {
        let mut out = Picture::new(WIDTH, HEIGHT);
        let notes: Vec<_> = (0..COUNT).map(|i| (lowest(hand) + i, FIRST_X + i as f64 * GAP)).collect();
        for &(note, x) in &notes {
            out.spots.push(Spot { note, x: x - GAP / 2.0, y: 0.0, w: GAP, h: HEIGHT });
            if self.chosen() == Some(note) {
                out.add(Tone::ChosenBack, [Shape::Rect { x: x - 13.0, y: 3.0, w: 26.0, h: HEIGHT - 4.0 }]);
            }
        }
        out.add(Tone::Ink, empty_staff_at(hand, WIDTH, STAFF_Y));
        for (note, x) in notes {
            let (landmark, chosen) = (is_landmark(note), self.chosen() == Some(note));
            let or = |other| if landmark { Tone::Landmark } else if chosen { Tone::Chosen } else { other };
            let offset = step_offset(hand, note);
            out.add(or(Tone::Ink), whole_note(x, offset, &ledger_lines(offset), None));
            if landmark {
                out.add(Tone::LandmarkBack, [Shape::Rect { x: x - 13.0, y: NAME_Y - 14.0, w: 26.0, h: 18.0 }]);
            }
            if landmark || chosen || self.names {
                out.add(or(Tone::Muted), [text(x, NAME_Y, 14.0, name(note))]);
            }
        }
        out
    }

    /// Every key the notes need, those of the landmarks and of the chosen note marked and named.
    pub fn piano(self) -> Picture {
        let first = lowest(Hand::Left);
        let piano = Piano { first, whites: 2 * COUNT - 1, height: 74.0 };
        let midi = |note| Pitch::from_diatonic(note, 0).midi();
        let mut marks: Vec<_> = self.chosen().map(|n| (n, Tone::Chosen, true)).into_iter().collect();
        for note in [Hand::Left, Hand::Right].into_iter().flat_map(landmarks) {
            if marks.iter().all(|m| m.0 != note) {
                marks.push((note, Tone::Landmark, false));
            }
        }
        let mut out = piano.draw(&marks.iter().map(|&(n, tone, dot)| (midi(n), tone, dot)).collect::<Vec<_>>());
        for (note, tone, _) in marks {
            out.add(tone, [text(piano.middle(midi(note)), piano.height + 13.0, 11.0, name(note))]);
        }
        let spot = |note| Spot {
            note,
            x: piano.middle(midi(note)) - piano.step() / 2.0,
            y: 0.0,
            w: piano.step(),
            h: piano.height,
        };
        out.spots = (first..first + piano.whites).map(spot).collect();
        out
    }

    /// About the chosen note.
    pub fn found(self) -> Option<Found> {
        let note = self.chosen()?;
        let place = if note == MIDDLE_C {
            "Dòng kẻ phụ giữa hai khuông".into()
        } else {
            format!("{}, {}", place(step_offset(hand(note), note)), clef_name(hand(note)))
        };
        Some(Found { name: name(note), distance: distance(note), place })
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{check, words};
    use super::*;

    const HANDS: [Hand; 2] = [Hand::Right, Hand::Left];
    const PIANO: f64 = super::super::PIANO_WIDTH;

    /// Every note from low to high with the key it is on, counted from middle C, and what is said about it.
    #[rustfmt::skip]
    const NOTES: [(&str, i32, &str, &str); 25] = [
        ("Mi", -20, "Dưới Đô năm bậc", "Dòng kẻ phụ dưới, khoá Fa"),
        ("Fa", -19, "Dưới Đô bốn bậc", "Dưới dòng 1, khoá Fa"),
        ("Sol", -17, "Dưới Đô ba bậc", "Dòng 1, khoá Fa"),
        ("La", -15, "Dưới Đô hai bậc", "Khe 1, khoá Fa"),
        ("Si", -13, "Dưới Đô một bậc", "Dòng 2, khoá Fa"),
        ("Đô", -12, "Nốt mốc Đô", "Khe 2, khoá Fa"),
        ("Rê", -10, "Trên Đô một bậc", "Dòng 3, khoá Fa"),
        ("Mi", -8, "Dưới Fa một bậc", "Khe 3, khoá Fa"),
        ("Fa", -7, "Nốt mốc Fa", "Dòng 4, khoá Fa"),
        ("Sol", -5, "Trên Fa một bậc", "Khe 4, khoá Fa"),
        ("La", -3, "Trên Fa hai bậc", "Dòng 5, khoá Fa"),
        ("Si", -1, "Dưới Đô giữa một bậc", "Trên dòng 5, khoá Fa"),
        ("Đô", 0, "Nốt mốc Đô giữa", "Dòng kẻ phụ giữa hai khuông"),
        ("Rê", 2, "Trên Đô giữa một bậc", "Dưới dòng 1, khoá Sol"),
        ("Mi", 4, "Trên Đô giữa hai bậc", "Dòng 1, khoá Sol"),
        ("Fa", 5, "Dưới Sol một bậc", "Khe 1, khoá Sol"),
        ("Sol", 7, "Nốt mốc Sol", "Dòng 2, khoá Sol"),
        ("La", 9, "Trên Sol một bậc", "Khe 2, khoá Sol"),
        ("Si", 11, "Dưới Đô một bậc", "Dòng 3, khoá Sol"),
        ("Đô", 12, "Nốt mốc Đô", "Khe 3, khoá Sol"),
        ("Rê", 14, "Trên Đô một bậc", "Dòng 4, khoá Sol"),
        ("Mi", 16, "Trên Đô hai bậc", "Khe 4, khoá Sol"),
        ("Fa", 17, "Trên Đô ba bậc", "Dòng 5, khoá Sol"),
        ("Sol", 19, "Trên Đô bốn bậc", "Trên dòng 5, khoá Sol"),
        ("La", 21, "Trên Đô năm bậc", "Dòng kẻ phụ trên, khoá Sol"),
    ];

    fn at(note: i32) -> Notes {
        Notes { note: Some(note), names: false }
    }

    fn spots(picture: &Picture) -> Vec<i32> {
        picture.spots.iter().map(|s| s.note).collect()
    }

    #[test]
    fn every_note_is_named_placed_and_counted_from_a_landmark() {
        let notes = spots(&Notes::default().piano());
        assert_eq!(notes.len(), NOTES.len());
        for (note, (name, _, distance, place)) in notes.into_iter().zip(NOTES) {
            let found = at(note).found().unwrap();
            assert_eq!((found.name, found.distance.as_str(), found.place.as_str()), (name, distance, place));
        }
    }

    #[test]
    fn a_note_and_its_key_mark_each_other() {
        for (note, (name, key, ..)) in spots(&Notes::default().piano()).into_iter().zip(NOTES) {
            let piano = at(note).piano();
            let marks: Vec<_> = piano.parts.iter().flat_map(|p| &p.shapes)
                .filter_map(|s| if let Shape::Mark { cx, .. } = s { Some(*cx) } else { None }).collect();
            let [mark] = marks[..] else { panic!("{name}: {marks:?}") };
            // The key that is marked leads back to the note.
            let spot = piano.spots.iter().find(|s| (s.x..s.x + s.w).contains(&mark)).unwrap();
            assert_eq!(spot.note, note);
            let whites_from_middle_c = (mark / (PIANO / 25.0)).floor() as i32 - 12;
            let semitones = [0, 2, 4, 5, 7, 9, 11][whites_from_middle_c.rem_euclid(7) as usize];
            assert_eq!(whites_from_middle_c.div_euclid(7) * 12 + semitones, key, "{name}");
            // On its staff, and Đô giữa on both.
            let shown: Vec<_> = HANDS.into_iter().filter(|&h| at(note).staff(h).parts.iter().any(|p| p.tone == Tone::ChosenBack)).collect();
            let staves = if key == 0 { HANDS.to_vec() } else if key > 0 { vec![Hand::Right] } else { vec![Hand::Left] };
            assert_eq!(shown, staves, "{name}");
        }
    }

    #[test]
    fn only_landmarks_are_named_until_all_names_are_asked_for() {
        let named = |notes: Notes, hand| words(&notes.staff(hand)).iter().map(|w| w.0).collect::<Vec<_>>().join(" ");
        let notes = Notes::default();
        assert_eq!((named(notes, Hand::Right), named(notes, Hand::Left)), ("Đô Sol Đô".into(), "Đô Fa Đô".into()));
        assert_eq!(named(at(33), Hand::Right), "Đô Sol La Đô");
        let all = Notes { names: true, ..notes };
        assert_eq!(named(all, Hand::Right), "Đô Rê Mi Fa Sol La Si Đô Rê Mi Fa Sol La");
        assert_eq!(named(all, Hand::Left), "Mi Fa Sol La Si Đô Rê Mi Fa Sol La Si Đô");
        let marked: Vec<_> = words(&all.staff(Hand::Left)).iter().map(|w| w.1 == Tone::Landmark).collect();
        assert_eq!((0..13).filter(|&i| marked[i]).collect::<Vec<_>>(), [5, 8, 12]);
    }

    #[test]
    fn everything_stays_inside_and_names_stand_apart() {
        for note in std::iter::once(None).chain((15..=41).map(Some)) {
            for names in [false, true] {
                let notes = Notes { note, names };
                for hand in HANDS {
                    check(&notes.staff(hand), &format!("{notes:?} {hand:?}"));
                }
                check(&notes.piano(), &format!("{notes:?}"));
            }
        }
        // One that is not shown is as good as none.
        assert_eq!((at(15).found(), at(41).piano()), (None, Notes::default().piano()));
    }
}
