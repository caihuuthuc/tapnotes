//! `Nốt`: a few notes to remember on both staves, and every other counted from the nearest of them.

use serde::{Deserialize, Serialize};

use super::{Aid, Lang, PIANO_SYMBOLS, Piano, Picture, Spot, Tone, clef_name, symbol, text};
use crate::lesson::{Hand, Pitch};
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
const SYMBOL_Y: f64 = NAME_Y + 14.0;
const HEIGHT: f64 = 126.0;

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

/// The staff a note is on; Đô giữa counts as one of the treble staff.
fn hand(note: i32) -> Hand {
    if note >= MIDDLE_C { Hand::Right } else { Hand::Left }
}

/// "Khe 2".
fn place(offset: i32, lang: Lang) -> String {
    match offset {
        ..=-2 => lang.pick("Dòng kẻ phụ dưới", "Ledger line below").into(),
        -1 => lang.pick("Dưới dòng 1", "Below line 1").into(),
        9 => lang.pick("Trên dòng 5", "Above line 5").into(),
        10.. => lang.pick("Dòng kẻ phụ trên", "Ledger line above").into(),
        o if o % 2 == 0 => format!("{} {}", lang.pick("Dòng", "Line"), o / 2 + 1),
        o => format!("{} {}", lang.pick("Khe", "Space"), (o + 1) / 2),
    }
}

/// "Trên Sol một bậc", from the nearest landmark; of two as near, the lower one.
fn distance(note: i32, lang: Lang) -> String {
    let from = landmarks(hand(note)).into_iter().min_by_key(|l| (note - l).abs()).expect("there are three");
    let landmark = if from == MIDDLE_C { lang.pick("Đô giữa", "middle C").into() } else { lang.note((from, 0)) };
    let count = (note - from).unsigned_abs() as usize;
    match (lang, note - from) {
        (Lang::Vi, 0) => format!("Nốt mốc {landmark}"),
        (Lang::En, 0) => format!("Landmark {landmark}"),
        (Lang::Vi, up) => {
            let steps = ["", "một", "hai", "ba", "bốn", "năm"][count];
            format!("{} {landmark} {steps} bậc", if up > 0 { "Trên" } else { "Dưới" })
        }
        (Lang::En, up) => {
            let steps = ["", "One step", "Two steps", "Three steps", "Four steps", "Five steps"][count];
            format!("{steps} {} {landmark}", if up > 0 { "above" } else { "below" })
        }
    }
}

/// What there is to say about a note.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    /// "La".
    pub name: String,
    /// "A4".
    pub symbol: String,
    /// "Trên Sol một bậc".
    pub distance: String,
    /// "Khe 2, khoá Sol".
    pub place: String,
}

/// The keys of both staves.
fn shown_piano() -> Piano {
    Piano { first: lowest(Hand::Left), whites: 2 * COUNT - 1, height: 74.0 }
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
    const HINT: &str = "Nốt cam là nốt mốc. Rê hoặc bấm nốt khác để tra.";
    const SIGNS: &str = "♯ là phím sát bên phải, ♭ là phím sát bên trái, tính cả phím đen.";
    pub const AIDS: &[Aid] = &[
        ("Khoá Sol", "cuộn quanh dòng 2, dòng của nốt mốc Sol."),
        ("Khoá Fa", "hai chấm kẹp dòng 4, dòng của nốt mốc Fa."),
        ("Đô giữa", "dòng kẻ phụ nằm giữa hai khuông, là cùng một phím."),
        ("Đếm", "mỗi dòng hay khe kế tiếp là tên nốt kế tiếp: Đô Rê Mi Fa Sol La Si."),
    ];

    pub const AIDS_EN: &[Aid] = &[
        ("Treble clef", "curls around line 2, the line of the landmark G."),
        ("Bass clef", "its two dots hold line 4, the line of the landmark F."),
        ("Middle C", "the ledger line between the staves, one and the same key."),
        ("Counting", "each next line or space is the next name: C D E F G A B C."),
    ];

    pub fn hint(lang: Lang) -> &'static str {
        lang.pick(Self::HINT, "Orange notes are landmarks. Point at or click any other.")
    }

    /// Which keys the signs mean.
    pub fn about_signs(lang: Lang) -> &'static str {
        lang.pick(Self::SIGNS, "♯ is the next key to the right, ♭ the next to the left, black keys too.")
    }

    fn chosen(self) -> Option<i32> {
        self.note.filter(|n| (lowest(Hand::Left)..lowest(Hand::Right) + COUNT).contains(n))
    }

    /// The notes of a staff in a row, the landmarks with name and symbol, the chosen one too.
    pub fn staff(self, hand: Hand, lang: Lang) -> Picture {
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
                out.add(Tone::LandmarkBack, [Shape::Rect { x: x - 13.0, y: NAME_Y - 14.0, w: 26.0, h: 32.0 }]);
            }
            if landmark || chosen || self.names {
                out.add(or(Tone::Muted), [text(x, NAME_Y, 14.0, lang.note((note, 0)))]);
                out.add(Tone::Muted, [text(x, SYMBOL_Y, 12.0, symbol((note, 0)))]);
            }
        }
        out
    }

    /// Every key the notes need, those of the landmarks and of the chosen note marked and named.
    pub fn piano(self, lang: Lang) -> Picture {
        let piano = shown_piano();
        let first = piano.first;
        let midi = |note| Pitch::from_diatonic(note, 0).midi();
        let mut marks: Vec<_> = self.chosen().map(|n| (n, Tone::Chosen, true)).into_iter().collect();
        for note in [Hand::Left, Hand::Right].into_iter().flat_map(landmarks) {
            if marks.iter().all(|m| m.0 != note) {
                marks.push((note, Tone::Landmark, false));
            }
        }
        let mut out = piano.draw(&marks.iter().map(|&(n, tone, dot)| (midi(n), tone, dot)).collect::<Vec<_>>());
        out.height += PIANO_SYMBOLS;
        for (note, tone, _) in marks {
            out.add(tone, [text(piano.middle(midi(note)), piano.height + 13.0, 11.0, lang.note((note, 0)))]);
            out.add(Tone::Muted, [text(piano.middle(midi(note)), piano.height + 26.0, 11.0, symbol((note, 0)))]);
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

    pub fn whole_piano(self) -> Picture {
        shown_piano().whole(&self.chosen().map(|n| Pitch::from_diatonic(n, 0).midi()).into_iter().collect::<Vec<_>>())
    }

    /// About the chosen note.
    pub fn found(self, lang: Lang) -> Option<Found> {
        let note = self.chosen()?;
        let place = if note == MIDDLE_C {
            lang.pick("Dòng kẻ phụ giữa hai khuông", "Ledger line between the staves").into()
        } else {
            format!("{}, {}", place(step_offset(hand(note), note), lang), clef_name(hand(note), lang))
        };
        Some(Found { name: lang.note((note, 0)), symbol: symbol((note, 0)), distance: distance(note, lang), place })
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{check, check_english, names_of, symbols_of, words};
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
        let notes = spots(&Notes::default().piano(Lang::Vi));
        assert_eq!(notes.len(), NOTES.len());
        for (note, (name, _, distance, place)) in notes.into_iter().zip(NOTES) {
            let found = at(note).found(Lang::Vi).unwrap();
            assert_eq!((found.name.as_str(), found.distance.as_str(), found.place.as_str()), (name, distance, place));
        }
    }

    #[test]
    fn a_note_and_its_key_mark_each_other() {
        for (note, (name, key, ..)) in spots(&Notes::default().piano(Lang::Vi)).into_iter().zip(NOTES) {
            let piano = at(note).piano(Lang::Vi);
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
            let shown: Vec<_> = HANDS.into_iter().filter(|&h| at(note).staff(h, Lang::Vi).parts.iter().any(|p| p.tone == Tone::ChosenBack)).collect();
            let staves = if key == 0 { HANDS.to_vec() } else if key > 0 { vec![Hand::Right] } else { vec![Hand::Left] };
            assert_eq!(shown, staves, "{name}");
        }
    }

    #[test]
    fn only_landmarks_are_named_until_all_names_are_asked_for() {
        let named = |notes: Notes, hand| names_of(&notes.staff(hand, Lang::Vi)).join(" ");
        let notes = Notes::default();
        assert_eq!((named(notes, Hand::Right), named(notes, Hand::Left)), ("Đô Sol Đô".into(), "Đô Fa Đô".into()));
        assert_eq!(named(at(33), Hand::Right), "Đô Sol La Đô");
        let all = Notes { names: true, ..notes };
        assert_eq!(named(all, Hand::Right), "Đô Rê Mi Fa Sol La Si Đô Rê Mi Fa Sol La");
        assert_eq!(named(all, Hand::Left), "Mi Fa Sol La Si Đô Rê Mi Fa Sol La Si Đô");
        assert_eq!(symbols_of(&all.staff(Hand::Right, Lang::Vi)).join(" "), "C4 D4 E4 F4 G4 A4 B4 C5 D5 E5 F5 G5 A5");
        assert_eq!(symbols_of(&all.staff(Hand::Left, Lang::Vi)).join(" "), "E2 F2 G2 A2 B2 C3 D3 E3 F3 G3 A3 B3 C4");
        assert_eq!(at(33).found(Lang::Vi).unwrap().symbol, "A4");
        let marked: Vec<_> = words(&all.staff(Hand::Left, Lang::Vi)).iter().step_by(2).map(|w| w.1 == Tone::Landmark).collect();
        assert_eq!((0..13).filter(|&i| marked[i]).collect::<Vec<_>>(), [5, 8, 12]);
    }

    #[test]
    fn everything_stays_inside_and_names_stand_apart() {
        for note in std::iter::once(None).chain((15..=41).map(Some)) {
            for names in [false, true] {
                let notes = Notes { note, names };
                for hand in HANDS {
                    check(&notes.staff(hand, Lang::Vi), &format!("{notes:?} {hand:?}"));
                }
                check(&notes.piano(Lang::Vi), &format!("{notes:?}"));
            }
        }
        for note in 16..=40 {
            let all = Notes { note: Some(note), names: true };
            let found = all.found(Lang::En).unwrap();
            check_english([found.name.as_str(), &found.distance, &found.place]);
            for picture in [all.staff(Hand::Right, Lang::En), all.staff(Hand::Left, Lang::En), all.piano(Lang::En)] {
                check(&picture, &format!("{all:?}"));
                check_english(words(&picture).iter().map(|w| w.0));
            }
        }
        let found = at(33).found(Lang::En).unwrap();
        assert_eq!((found.name.as_str(), found.distance.as_str(), found.place.as_str()), ("A", "One step above G", "Space 2, treble clef"));
        assert_eq!(at(28).found(Lang::En).unwrap().distance, "Landmark middle C");
        // One that is not shown is as good as none.
        assert_eq!((at(15).found(Lang::Vi), at(41).piano(Lang::Vi)), (None, Notes::default().piano(Lang::Vi)));
    }
}
