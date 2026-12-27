//! The guitar: where its notes lie on the neck and how its chords are held. Standard tuning, frets 0 to 12.
//! A `Pitch` here is as written; what sounds is an octave lower, worked out in `sounding` alone.

pub mod chord_shapes;
pub mod places;
pub mod strumming;

use std::collections::BTreeSet;

use crate::chords::Chord;
use crate::lesson::Pitch;
use crate::theory::{Note, pitch};

pub const STRINGS: u8 = 6;
pub const FRETS: u8 = 12;

/// The open strings as written, from the first, which is the highest: Mi, Si, Sol, Rê, La, Mi.
const OPEN: [Note; STRINGS as usize] = [(37, 0), (34, 0), (32, 0), (29, 0), (26, 0), (23, 0)];

/// A place on the neck.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fret {
    /// 1 for the highest string, 6 for the lowest.
    pub string: u8,
    /// 0 for the open string.
    pub fret: u8,
}

impl Fret {
    /// Where `written` lies on `string`, if it does.
    pub fn on(string: u8, written: Pitch) -> Option<Fret> {
        let fret = u8::try_from(written.midi() - Fret { string, fret: 0 }.written().midi()).ok()?;
        (fret <= FRETS).then_some(Fret { string, fret })
    }

    /// "Dây 2, ngăn 1", "Dây 2 buông".
    pub fn place(self) -> String {
        let Fret { string, fret } = self;
        if fret == 0 { format!("Dây {string} buông") } else { format!("Dây {string}, ngăn {fret}") }
    }

    /// The note it plays, with a sharp where it needs a sign.
    pub fn written(self) -> Pitch {
        self.raised(0)
    }

    /// The same with a capo put at the fret `capo`, from which the frets are then counted.
    pub fn raised(self, capo: u8) -> Pitch {
        let (d, alter) = OPEN[self.string as usize - 1];
        Pitch::from_midi(Pitch::from_diatonic(d, alter).midi() + (self.fret + capo) as i32)
    }
}

/// What is heard when the guitar plays the note written so.
pub fn sounding(written: Pitch) -> Pitch {
    Pitch { octave: written.octave - 1, ..written }
}

/// A way to hold a chord (thế bấm).
#[derive(Clone, Debug, PartialEq)]
pub struct ChordShape {
    /// "Em". After a space stands what tells it from another shape of the chord.
    pub name: String,
    /// Each string that is struck, from the lowest, with the finger that presses it, 0 for none.
    pub notes: Vec<(Fret, u8)>,
}

/// The name, and for each string from the sixth to the first its fret, `x` for one that is not struck, and its finger.
const SHAPES: [(&str, &str, &str); 22] = [
    ("Em", "022000", "023000"),
    ("E", "022100", "023100"),
    ("Am", "x02210", "002310"),
    ("A", "x02220", "001230"),
    ("Dm", "xx0231", "000231"),
    ("D", "xx0232", "000132"),
    ("C", "x32010", "032010"),
    ("G", "320003", "210003"),
    ("E7", "020100", "020100"),
    ("A7", "x02020", "002030"),
    ("D7", "xx0212", "000213"),
    ("G7", "320001", "320001"),
    ("B7", "x21202", "021304"),
    ("C7", "x32310", "032410"),
    ("F (4 dây)", "xx3211", "003211"),
    ("F", "133211", "134211"),
    ("Fm", "133111", "134111"),
    ("G (chặn)", "355433", "134211"),
    ("Bb", "x13331", "012341"),
    ("Bm", "x24432", "013421"),
    ("C (chặn)", "x35553", "012341"),
    ("A (chặn)", "577655", "134211"),
];

/// Shapes without open strings, as in `SHAPES`, at the lowest fret they can be held at. Moved along the neck each gives
/// every chord of its kind. The lowest note is the root.
const MOVABLE: [(&str, &str); 15] = [
    ("133211", "134211"),
    ("x13331", "012341"),
    ("xx1343", "001243"),
    ("133111", "134111"),
    ("x13321", "013421"),
    ("xx1342", "001342"),
    ("131211", "131211"),
    ("x13131", "013141"),
    ("xx1323", "001324"),
    ("1231xx", "123100"),
    ("x1232x", "012430"),
    ("xx1242", "001243"),
    ("4321xx", "432100"),
    ("x3211x", "032110"),
    ("xx3221", "004231"),
];

impl ChordShape {
    fn read(name: String, frets: &str, fingers: &str) -> ChordShape {
        let digit = |c: char| c.to_digit(10).map(|d| d as u8);
        let strings = (1..=STRINGS).rev().zip(frets.chars().zip(fingers.chars()));
        let note = |(string, (fret, finger))| Some((Fret { string, fret: digit(fret)? }, digit(finger)?));
        ChordShape { name, notes: strings.filter_map(note).collect() }
    }

    /// The ways to hold `chord` within the frets of the neck, whatever its Inversion: those nearest to the head first.
    pub fn of(chord: Chord) -> Vec<ChordShape> {
        let sounds = |notes: &mut dyn Iterator<Item = Pitch>| notes.map(|p| p.midi().rem_euclid(12)).collect::<BTreeSet<_>>();
        let root = pitch(chord.root).midi().rem_euclid(12);
        let wanted = sounds(&mut chord.pitches().into_iter());
        let known = SHAPES.iter().map(|&(_, frets, fingers)| ChordShape::read(chord.symbol(), frets, fingers));
        let moved = MOVABLE.iter().filter_map(|&(frets, fingers)| {
            let shape = ChordShape::read(chord.symbol(), frets, fingers);
            let up = (root - shape.notes[0].0.written().midi()).rem_euclid(12) as u8;
            shape.moved(up)
        });
        let mut out: Vec<ChordShape> = Vec::new();
        for shape in known.chain(moved) {
            let is_right = shape.notes[0].0.written().midi().rem_euclid(12) == root
                && sounds(&mut shape.notes.iter().map(|n| n.0.written())) == wanted;
            if is_right && out.iter().all(|s| s.strings() != shape.strings()) {
                out.push(shape);
            }
        }
        out.sort_by_key(|s| s.notes.iter().map(|n| n.0.fret).max());
        out
    }

    /// `up` frets higher, less than twelve. One fret lower is the same as eleven higher: what the first finger pressed is
    /// then open, and the others take over from it.
    fn moved(mut self, up: u8) -> Option<ChordShape> {
        for (at, finger) in &mut self.notes {
            if up == 11 {
                at.fret -= 1;
                *finger -= 1;
            } else {
                at.fret += up;
            }
        }
        self.notes.iter().all(|n| n.0.fret <= FRETS).then_some(self)
    }

    pub fn named(name: &str) -> ChordShape {
        let &(name, frets, fingers) = SHAPES.iter().find(|s| s.0 == name).unwrap_or_else(|| panic!("no shape of {name}"));
        ChordShape::read(name.into(), frets, fingers)
    }

    /// The chord as it is written over music, whichever its shape: `B♭`.
    pub fn symbol(&self) -> String {
        self.name.split(' ').next().unwrap_or_default().replace('b', "♭")
    }

    /// What a stroke sounds, in this order. On its way up the hand only brushes the higher strings.
    pub fn struck(&self, down: bool) -> Vec<Fret> {
        const BRUSHED: usize = 4;
        let strings = self.notes.iter().map(|n| n.0);
        if down { strings.collect() } else { strings.rev().take(BRUSHED).collect() }
    }

    /// "× 3 2 0 1 0": the fret of each string from the lowest.
    pub fn strings(&self) -> String {
        let fret = |string| self.notes.iter().find(|n| n.0.string == string).map_or("×".into(), |n| n.0.fret.to_string());
        (1..=STRINGS).rev().map(fret).collect::<Vec<_>>().join(" ")
    }

    /// The fret one finger presses several strings at, and the lowest and the highest of these.
    pub fn barre(&self) -> Option<(u8, u8, u8)> {
        self.notes.iter().filter(|n| n.1 > 0).find_map(|&(at, finger)| {
            let last = self.notes.iter().rfind(|n| n.1 == finger)?.0;
            (last.string != at.string).then_some((at.fret, at.string, last.string))
        })
    }
}

/// Whether the left hand can hold these places at once, each with its finger, 0 for an open string.
#[cfg(test)]
pub(crate) fn can_be_held(notes: &[(Fret, u8)]) -> bool {
    let strings: std::collections::BTreeSet<u8> = notes.iter().map(|n| n.0.string).collect();
    let mut pressed: Vec<(u8, u8)> = notes.iter().filter(|n| n.0.fret > 0).map(|n| (n.1, n.0.fret)).collect();
    pressed.sort();
    strings.len() == notes.len()
        && notes.iter().all(|n| (n.0.fret == 0) == (n.1 == 0) && n.1 <= 4)
        // A finger further from the thumb presses no lower fret, and one finger presses one fret.
        && pressed.windows(2).all(|p| if p[0].0 == p[1].0 { p[0].1 == p[1].1 } else { p[0].1 <= p[1].1 })
        && pressed.last().zip(pressed.first()).is_none_or(|(high, low)| high.1 - low.1 <= 3)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::parse_pitch;

    fn at(string: u8, fret: u8) -> Fret {
        Fret { string, fret }
    }

    fn spelled(text: &str) -> Pitch {
        parse_pitch(text).unwrap()
    }

    #[test]
    fn the_open_strings_are_tuned_as_every_guitar() {
        let written: Vec<Pitch> = (1..=6).map(|s| at(s, 0).written()).collect();
        assert_eq!(written, ["E5", "B4", "G4", "D4", "A3", "E3"].map(spelled));
        // MIDI numbers of the strings of a guitar.
        assert_eq!(written.iter().map(|&p| sounding(p).midi()).collect::<Vec<_>>(), [64, 59, 55, 50, 45, 40]);
        assert!((sounding(spelled("A3")).freq() - 110.0).abs() < 1e-9);
    }

    #[test]
    fn a_note_lies_at_the_same_places_as_on_a_real_neck() {
        let places = |p| (1..=6).filter_map(|s| Fret::on(s, spelled(p))).collect::<Vec<_>>();
        assert_eq!(places("E5"), [at(1, 0), at(2, 5), at(3, 9)]);
        assert_eq!(places("C4"), [at(5, 3), at(6, 8)]);
        assert_eq!(places("Bb4"), [at(3, 3), at(4, 8)]);
        assert_eq!(places("D3"), []);
        assert_eq!(at(1, 12).written(), spelled("E6"));
        assert_eq!(at(6, 2).written(), spelled("F#3"));
    }

    #[test]
    fn every_shape_has_the_notes_of_its_chord_with_the_root_lowest() {
        for (name, ..) in SHAPES {
            let shape = ChordShape::named(name);
            let symbol = name.split(' ').next().unwrap();
            let (root, kind) = symbol.split_at(if symbol[1..].starts_with(['b', '#']) { 2 } else { 1 });
            let root = spelled(&format!("{root}4")).midi();
            let steps: &[i32] = match kind {
                // Played without its fifth, as everyone does.
                "7" if name == "C7" => &[0, 4, 10],
                "" => &[0, 4, 7],
                "m" => &[0, 3, 7],
                "7" => &[0, 4, 7, 10],
                _ => panic!("{name}"),
            };
            let wanted: BTreeSet<i32> = steps.iter().map(|s| (root + s) % 12).collect();
            let notes: Vec<i32> = shape.notes.iter().map(|n| n.0.written().midi() % 12).collect();
            assert_eq!(notes.iter().copied().collect::<BTreeSet<_>>(), wanted, "{name}");
            assert_eq!(notes[0], root % 12, "{name}");
        }
    }

    #[test]
    fn every_chord_can_be_held_in_two_places_or_more() {
        use crate::chords::Kind;
        for kind in [Kind::Major, Kind::Minor, Kind::Diminished, Kind::Augmented, Kind::Seventh] {
            for chord in (28..35).flat_map(|d| [-1, 0, 1].map(|sign| Chord::new((d, sign), kind))).flatten() {
                let shapes = ChordShape::of(chord);
                assert!((2..=4).contains(&shapes.len()), "{}: {}", chord.symbol(), shapes.len());
                for s in shapes {
                    assert!(can_be_held(&s.notes) && s.notes.iter().all(|n| n.0.fret <= FRETS), "{} {}", chord.symbol(), s.strings());
                }
            }
        }
    }

    #[test]
    fn the_shapes_of_a_chord_begin_with_the_one_nearest_to_the_head() {
        let held = |root, kind| ChordShape::of(Chord::new(root, kind).unwrap()).iter().map(ChordShape::strings).collect::<Vec<_>>();
        use crate::chords::Kind::*;
        assert_eq!(held((28, 0), Major), ["× 3 2 0 1 0", "× 3 5 5 5 3", "8 10 10 9 8 8"]);
        // A double name, and one fret lower than the shape is written.
        assert_eq!(held((29, -1), Minor), held((28, 1), Minor));
        assert_eq!(held((33, 0), Diminished)[0], "× 0 1 2 1 ×");
        assert_eq!(held((30, 0), Augmented)[0], "× × 2 1 1 0");
    }

    #[test]
    fn a_hand_can_hold_every_shape() {
        for (name, ..) in SHAPES {
            assert!(can_be_held(&ChordShape::named(name).notes), "{name}");
        }
        assert!(!can_be_held(&[(at(6, 1), 1), (at(1, 6), 4)]), "too wide");
        assert!(!can_be_held(&[(at(6, 1), 2), (at(1, 2), 1)]), "crossed");
        assert!(!can_be_held(&[(at(6, 1), 1), (at(1, 2), 1)]), "one finger at two frets");
    }

    #[test]
    fn a_barre_goes_from_its_lowest_string_to_its_highest() {
        assert_eq!(ChordShape::named("F").barre(), Some((1, 6, 1)));
        assert_eq!(ChordShape::named("Bm").barre(), Some((2, 5, 1)));
        assert_eq!(ChordShape::named("F (4 dây)").barre(), Some((1, 2, 1)));
        assert_eq!(ChordShape::named("C").barre(), None);
    }

    #[test]
    fn music_names_the_chord_not_its_shape() {
        assert_eq!(["F (4 dây)", "Bb", "Bm"].map(|n| ChordShape::named(n).symbol()), ["F", "B♭", "Bm"]);
    }
}
