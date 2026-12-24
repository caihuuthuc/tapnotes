//! `Hợp âm`: the notes of a chord and how far they are apart.

use serde::{Deserialize, Serialize};

use super::intervals::named_piano;
use super::{Aid, Choice, Picture, Tone, names, sign_for, signs, staff_of, text};
use crate::chords::{Chord, INVERSION_NAMES, Kind, spread};
use crate::intervals::Note;
use crate::keys::{Sound, note_name, pitch};
use crate::notation::{bottom_line, step_offset};
use crate::view::{STAFF_Y, chord, empty_staff_at};

const KINDS: [Kind; 5] = [Kind::Major, Kind::Minor, Kind::Diminished, Kind::Augmented, Kind::Seventh];

/// The choices of the tab.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Chords {
    /// Of the root, counted from Đô = 0.
    name: usize,
    sign: i8,
    /// In `KINDS`.
    kind: usize,
    /// How many of the lowest notes are an octave higher; none in a dominant seventh.
    inversion: usize,
    bass: bool,
}

impl Chords {
    pub const ROOT: &str = "Tím là nốt gốc.";
    pub const AIDS: &[Aid] = &[
        ("Nửa cung", "giữa hai nốt kề nhau, từ dưới lên, ở thể gốc:"),
        ("Trưởng (C)", "4 + 3"),
        ("Thứ (Cm)", "3 + 4"),
        ("Giảm (C°)", "3 + 3"),
        ("Tăng (C+)", "4 + 4"),
        ("Bảy (C7)", "4 + 3 + 3"),
        ("Thể gốc", "các nốt cách đều nhau trên khuông, nốt gốc thấp nhất."),
        ("Đảo 1", "khoảng rộng ở trên, nốt gốc cao nhất."),
        ("Đảo 2", "khoảng rộng ở dưới, nốt gốc ở giữa."),
        ("Bậc I đến VII", "trên gam Đô trưởng: C Dm Em F G Am B°"),
    ];

    /// The choices that show `chord`.
    pub(super) fn of(chord: Chord, bass: bool) -> Chords {
        let kind = KINDS.iter().position(|&k| k == chord.kind).expect("all kinds are there");
        Chords { name: chord.root.0.rem_euclid(7) as usize, sign: chord.root.1, kind, inversion: chord.inversion, bass }
    }

    /// The same, or the first choices when one of them is not possible, as in a damaged file.
    pub fn checked(self) -> Chords {
        let known = self.name < 7 && self.sign.abs() <= 1 && self.kind < KINDS.len() && self.inversion < 3;
        if known && self.possible() && (self.inversion == 0 || self.inverts()) { self } else { Chords::default() }
    }

    /// Whether it has Inversions here.
    fn inverts(self) -> bool {
        KINDS[self.kind] != Kind::Seventh
    }

    /// The chord with its lowest note where the staff has room for the others above it, if every
    /// note can be written with one sign at most.
    fn find(self) -> Option<Chord> {
        // The notes of a triad are two names apart.
        let up = 2 * self.inversion as i32;
        let bottom = bottom_line(staff_of(self.bass)) - 2;
        let lowest = bottom + (self.name as i32 + up - bottom).rem_euclid(7);
        let chord = Chord::new((lowest - up, self.sign), KINDS[self.kind])?;
        Some(Chord { inversion: self.inversion, ..chord })
    }

    fn possible(self) -> bool {
        self.find().is_some()
    }

    fn chord(self) -> Chord {
        self.find().expect("only what is offered is chosen")
    }

    pub fn names(self) -> Vec<Choice> {
        names(self.name)
    }

    pub fn choose_name(&mut self, name: usize) {
        self.name = name;
        self.sign = sign_for(self.sign, |sign| Chords { sign, ..*self }.possible());
    }

    pub fn signs(self) -> Vec<Choice> {
        signs(self.sign, |sign| Chords { sign, ..self }.possible())
    }

    pub fn choose_sign(&mut self, i: usize) {
        self.sign = super::SIGNS[i].0;
    }

    pub fn kinds(self) -> Vec<Choice> {
        let choice = |(kind, k): (usize, &Kind)| Choice {
            text: k.name().into(),
            chosen: kind == self.kind,
            offered: Chords { kind, ..self }.possible(),
        };
        KINDS.iter().enumerate().map(choice).collect()
    }

    pub fn choose_kind(&mut self, i: usize) {
        self.kind = i;
        if !self.inverts() {
            self.inversion = 0;
        }
    }

    pub fn inversions(self) -> Vec<Choice> {
        let choice = |(i, text): (usize, &&str)| Choice {
            text: text.to_string(),
            chosen: i == self.inversion,
            offered: i == 0 || self.inverts(),
        };
        INVERSION_NAMES.iter().enumerate().map(choice).collect()
    }

    pub fn choose_inversion(&mut self, i: usize) {
        self.inversion = i;
    }

    pub fn bass(self) -> bool {
        self.bass
    }

    pub fn choose_staff(&mut self, bass: bool) {
        self.bass = bass;
    }

    /// "La thứ (Am)", "Đảo 1, Đô thấp nhất" and "4 + 5 nửa cung".
    pub fn words(self) -> [String; 3] {
        let notes = self.chord().notes();
        let gaps: Vec<_> = notes.windows(2).map(|n| (pitch(n[1]).midi() - pitch(n[0]).midi()).to_string()).collect();
        [
            self.chord().full_name(),
            format!("{}, {} thấp nhất", INVERSION_NAMES[self.inversion], note_name(notes[0])),
            format!("{} nửa cung", gaps.join(" + ")),
        ]
    }

    fn tone(self, note: Note) -> Tone {
        if note.0.rem_euclid(7) as usize == self.name { Tone::Chosen } else { Tone::Ink }
    }

    /// The notes over each other, with their names beside the staff.
    pub fn staff(self) -> Picture {
        /// From one name to the next: more than from one note to the next.
        const NAMES: f64 = 15.0;
        let hand = staff_of(self.bass);
        let notes = self.chord().notes();
        let offsets: Vec<_> = notes.iter().map(|n| step_offset(hand, n.0)).collect();
        let mut out = Picture::new(196.0, 100.0);
        out.add(Tone::Ink, empty_staff_at(hand, 156.0, STAFF_Y));
        let written: Vec<_> = notes.iter().zip(&offsets).map(|(n, &o)| (o, (n.1 != 0).then_some(n.1))).collect();
        let (ledgers, heads) = chord(97.0, &written);
        out.add(Tone::Ink, ledgers);
        let last = notes.len() - 1;
        let middle = STAFF_Y - (offsets[0] + offsets[last]) as f64 * 2.5;
        for (i, shapes) in heads.into_iter().enumerate() {
            let note = notes[last - i];
            out.add(self.tone(note), shapes);
            let y = middle + (i as f64 - last as f64 / 2.0) * NAMES;
            out.add(self.tone(note), [text(176.0, y + 4.5, 13.0, note_name(note))]);
        }
        out
    }

    /// The notes one by one, then together.
    pub fn sound(self) -> Sound {
        spread([self.chord()])
    }

    pub fn piano(self) -> Picture {
        named_piano(&self.chord().notes(), |note| self.tone(note))
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{check, choose, marked_keys, words};
    use super::*;

    fn all() -> Vec<Chords> {
        let mut out = Vec::new();
        for (name, sign) in (0..7).flat_map(|n| [-1, 0, 1].map(|s| (n, s))) {
            for (kind, inversion) in (0..5).flat_map(|k| [0, 1, 2].map(|i| (k, i))) {
                for bass in [false, true] {
                    let x = Chords { name, sign, kind, inversion, bass };
                    if x.possible() && (x.inverts() || inversion == 0) {
                        out.push(x);
                    }
                }
            }
        }
        out
    }

    fn look_up(name: &str, sign: &str, kind: &str, inversion: &str) -> Chords {
        let mut x = Chords::default();
        x.choose_name(choose(&x.names(), name));
        x.choose_sign(choose(&x.signs(), sign));
        x.choose_kind(choose(&x.kinds(), kind));
        x.choose_inversion(choose(&x.inversions(), inversion));
        x
    }

    fn told(picture: &Picture) -> Vec<String> {
        words(picture).iter().map(|w| w.0.to_string()).collect()
    }

    #[test]
    fn known_chords() {
        for (name, sign, kind, inversion, title, place, gaps, notes) in [
            ("Đô", "♮", "Trưởng", "Thể gốc", "Đô trưởng (C)", "Thể gốc, Đô thấp nhất", "4 + 3", "Đô Mi Sol"),
            ("La", "♮", "Thứ", "Đảo 1", "La thứ (Am)", "Đảo 1, Đô thấp nhất", "4 + 5", "Đô Mi La"),
            ("Mi", "♭", "Trưởng", "Đảo 2", "Mi♭ trưởng (E♭)", "Đảo 2, Si♭ thấp nhất", "5 + 4", "Si♭ Mi♭ Sol"),
            ("Si", "♮", "Giảm", "Thể gốc", "Si giảm (B°)", "Thể gốc, Si thấp nhất", "3 + 3", "Si Rê Fa"),
            ("Đô", "♮", "Tăng", "Đảo 1", "Đô tăng (C+)", "Đảo 1, Mi thấp nhất", "4 + 4", "Mi Sol♯ Đô"),
            ("Sol", "♮", "Bảy", "Thể gốc", "Sol bảy (G7)", "Thể gốc, Sol thấp nhất", "4 + 3 + 3", "Sol Si Rê Fa"),
        ] {
            let x = look_up(name, sign, kind, inversion);
            assert_eq!(x.words(), [title.into(), place.into(), format!("{gaps} nửa cung")]);
            assert_eq!(told(&x.piano()).join(" "), notes);
            // Beside the staff the highest is written first.
            let mut beside = told(&x.staff());
            beside.reverse();
            assert_eq!(beside.join(" "), notes);
        }
    }

    #[test]
    fn what_needs_a_double_sign_is_faded() {
        let faded = |choices: Vec<Choice>| choices.into_iter().filter(|c| !c.offered).map(|c| c.text).collect::<Vec<_>>().join(" ");
        // Si Rê♯ and Fa with two sharps.
        assert_eq!(faded(look_up("Si", "♮", "Trưởng", "Thể gốc").kinds()), "Tăng");
        assert_eq!(faded(look_up("Rê", "♭", "Trưởng", "Thể gốc").kinds()), "Giảm");
        assert_eq!(faded(look_up("Sol", "♮", "Bảy", "Thể gốc").inversions()), "Đảo 1 Đảo 2");
        for x in all() {
            assert!(x.chord().notes().iter().all(|n| n.1.abs() <= 1));
            for name in 0..7 {
                let mut y = x;
                y.choose_name(name);
                assert_eq!((y.checked(), y.name, y.kind), (y, name, x.kind), "{x:?}");
            }
        }
        // An inversion is given up for a dominant seventh.
        let mut x = look_up("Đô", "♮", "Trưởng", "Đảo 2");
        x.choose_kind(4);
        assert_eq!((x.inversion, x.checked()), (0, x));
        assert_eq!(Chords { kind: 4, inversion: 1, ..Default::default() }.checked(), Chords::default());
        assert_eq!(Chords { name: 6, kind: 3, ..Default::default() }.checked(), Chords::default());
    }

    #[test]
    fn staff_and_piano_show_the_same_notes_and_the_root_stands_out() {
        for x in all() {
            let notes = x.chord().notes();
            let midi: Vec<_> = notes.iter().map(|&n| pitch(n).midi()).collect();
            assert_eq!(marked_keys(&x.piano(), notes[0]), midi.iter().map(|m| m - midi[0]).collect::<Vec<_>>(), "{x:?}");
            let last = midi.len() as u32;
            let heard: Vec<_> = x.sound().notes.iter().map(|&(at, p)| (at, p.midi())).collect();
            let (one_by_one, together) = heard.split_at(midi.len());
            assert_eq!(one_by_one, (0..).zip(midi.iter().copied()).collect::<Vec<_>>());
            assert_eq!(together, midi.iter().map(|&m| (last, m)).collect::<Vec<_>>());
            for picture in [x.staff(), x.piano()] {
                check(&picture, &format!("{x:?}"));
                let root = note_name(x.chord().root);
                for (name, tone) in words(&picture) {
                    assert_eq!(tone == Tone::Chosen, name == root, "{x:?} {name}");
                }
            }
        }
    }

    #[test]
    fn the_memory_aids_are_true() {
        let aid = |about: &str| Chords::AIDS.iter().find(|a| a.0 == about).unwrap().1;
        for (kind, named) in KINDS.iter().enumerate() {
            let x = Chords { kind, ..Default::default() };
            let about = format!("{} ({})", named.name(), x.chord().symbol());
            assert_eq!(x.words()[2], format!("{} nửa cung", aid(&about)));
        }
        // The chords of white keys alone.
        let white = |name| {
            let of = |kind| Chords { name, kind, ..Default::default() }.find();
            (0..4).filter_map(of).find(|c| c.notes().iter().all(|n| n.1 == 0)).unwrap().symbol()
        };
        let told = aid("Bậc I đến VII").strip_prefix("trên gam Đô trưởng: ").unwrap();
        assert_eq!((0..7).map(white).collect::<Vec<_>>().join(" "), told);
        // Where the wide gap is, and the root.
        for (about, inversion) in INVERSION_NAMES.into_iter().zip(0..) {
            let notes = Chords { inversion, ..Default::default() }.chord().notes();
            let gaps: Vec<_> = notes.windows(2).map(|n| n[1].0 - n[0].0).collect();
            let (gap, root) = [([2, 2], 0), ([2, 3], 2), ([3, 2], 1)][inversion];
            assert_eq!((gaps.as_slice(), notes[root].0 % 7), (gap.as_slice(), 0), "{about}");
        }
    }
}
