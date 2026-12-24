//! `Gam`: the notes of a scale, their degrees and the steps between them.

use serde::{Deserialize, Serialize};

use super::{Aid, Choice, Piano, Picture, Tone, names, sign_for, signs, staff_of, text};
use crate::intervals::Note;
use crate::keys::{KIND_NAMES, Kind, SCALE_DEGREES, SIGNATURES, Scale, Sound, note_name, pitch};
use crate::notation::{ledger_lines, step_offset};
use crate::view::{STAFF_Y, empty_staff_at, signature, step_text, whole_note};

/// The choices of the tab.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Scales {
    /// Of the tonic, counted from Đô = 0.
    name: usize,
    sign: i8,
    /// In `KIND_NAMES`.
    kind: usize,
    bass: bool,
}

/// The seventh of the eight notes.
const SEVENTH: usize = 6;

/// "Si♮": the natural too, since it takes a flat back.
pub(super) fn raised_name((d, alter): Note) -> String {
    format!("{}{}", note_name((d, 0)), if alter == 0 { "♮" } else { "♯" })
}

impl Scales {
    pub const STEPS: &str = "Số dưới phím: khoảng cách tính bằng cung.";
    pub const AIDS: &[Aid] = &[
        ("Nửa cung", "hai phím sát nhau, tính cả phím đen. Một cung là hai nửa cung."),
        ("Phím trắng", "chỉ Mi–Fa và Si–Đô cách nhau nửa cung, còn lại một cung."),
        ("Trưởng", "1 1 ½ 1 1 1 ½"),
        ("Thứ tự nhiên", "1 ½ 1 1 ½ 1 1"),
        ("Thứ hoà thanh", "1 ½ 1 1 ½ 1½ ½"),
        ("Bậc VII", "thứ hoà thanh là thứ tự nhiên có bậc VII nâng nửa cung, ghi bằng ♯ hoặc ♮ trước nốt."),
    ];

    /// The same, or the first choices when one of them is not possible, as in a damaged file.
    pub fn checked(self) -> Scales {
        if self.kind < KIND_NAMES.len() && self.find().is_some() { self } else { Scales::default() }
    }

    /// `None` when the key has more than four signs.
    fn find(self) -> Option<Scale> {
        let kind = KIND_NAMES[self.kind].0;
        let scales = SIGNATURES.into_iter().map(|signature| Scale { signature, kind });
        scales.into_iter().find(|s| s.key().tonic() == (self.name, self.sign))
    }

    fn scale(self) -> Scale {
        self.find().expect("only what is offered is chosen")
    }

    pub fn names(self) -> Vec<Choice> {
        names(self.name)
    }

    pub fn choose_name(&mut self, name: usize) {
        self.name = name;
        self.sign = sign_for(self.sign, |sign| Scales { sign, ..*self }.find().is_some());
    }

    pub fn signs(self) -> Vec<Choice> {
        signs(self.sign, |sign| Scales { sign, ..self }.find().is_some())
    }

    pub fn choose_sign(&mut self, i: usize) {
        self.sign = super::SIGNS[i].0;
    }

    pub fn kinds(self) -> Vec<Choice> {
        let choice = |(kind, k): (usize, &(Kind, &str))| Choice {
            text: k.1.into(),
            chosen: kind == self.kind,
            offered: Scales { kind, ..self }.find().is_some(),
        };
        KIND_NAMES.iter().enumerate().map(choice).collect()
    }

    pub fn choose_kind(&mut self, i: usize) {
        self.kind = i;
    }

    pub fn bass(self) -> bool {
        self.bass
    }

    pub fn choose_staff(&mut self, bass: bool) {
        self.bass = bass;
    }

    /// "La thứ hoà thanh (Am)".
    pub fn title(self) -> String {
        self.scale().full_name()
    }

    /// "Bậc VII nâng nửa cung: Sol thành Sol♯.", for a harmonic minor scale.
    pub fn raised(self) -> Option<String> {
        let ((d, alter), sign) = self.scale().notes(staff_of(self.bass))[SEVENTH];
        sign.map(|_| format!("Bậc VII nâng nửa cung: {} thành {}.", note_name((d, alter - 1)), raised_name((d, alter))))
    }

    /// Under its key signature, each note with its name and its degree.
    pub fn staff(self) -> Picture {
        let (hand, scale) = (staff_of(self.bass), self.scale());
        let mut out = Picture::new(378.0, 128.0);
        out.add(Tone::Ink, empty_staff_at(hand, out.width, STAFF_Y));
        out.add(Tone::Ink, signature(hand, scale.signature));
        for (i, (note, sign)) in scale.notes(hand).into_iter().enumerate() {
            let (x, offset) = (92.0 + i as f64 * 38.0, step_offset(hand, note.0));
            let tone = if sign.is_some() { Tone::Chosen } else { Tone::Ink };
            out.add(tone, whole_note(x, offset, &ledger_lines(offset), sign));
            out.add(tone, [text(x, 107.0, 13.0, note_name(note))]);
            out.add(Tone::Muted, [text(x, 123.0, 12.0, SCALE_DEGREES[i])]);
        }
        out
    }

    /// The notes from low to high.
    pub fn sound(self) -> Sound {
        Sound::scales(&[self.scale().pitches(staff_of(self.bass))])
    }

    /// The keys of the notes, and between them the size of each step.
    pub fn piano(self) -> Picture {
        let notes = self.scale().notes(staff_of(self.bass)).map(|n| n.0);
        let piano = Piano::from(notes[0]);
        let mut out = piano.draw(&notes.map(|n| (pitch(n).midi(), Tone::Chosen, true)));
        for pair in notes.windows(2) {
            let [low, high] = [pitch(pair[0]), pitch(pair[1])];
            let step = step_text(low, high);
            let x = (piano.middle(low.midi()) + piano.middle(high.midi())) / 2.0;
            let tone = if step == "1½" { Tone::Chosen } else { Tone::Ink };
            out.add(tone, [text(x, piano.height + 14.0, 13.0, step)]);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{check, choose, marked_keys, words};
    use super::*;
    use crate::reading::key_alter;

    fn all() -> Vec<Scales> {
        let mut out = Vec::new();
        for kind in 0..3 {
            for (name, sign) in (0..7).flat_map(|n| [-1, 0, 1].map(|s| (n, s))) {
                out.extend([false, true].map(|bass| Scales { name, sign, kind, bass }).into_iter().filter(|s| s.find().is_some()));
            }
        }
        out
    }

    fn look_up(name: &str, sign: &str, kind: &str) -> Scales {
        let mut x = Scales::default();
        // From Đô every kind is offered, and every name from every kind.
        x.choose_kind(choose(&x.kinds(), kind));
        x.choose_name(choose(&x.names(), name));
        x.choose_sign(choose(&x.signs(), sign));
        x
    }

    fn told(x: Scales) -> (String, String) {
        let (staff, piano) = (x.staff(), x.piano());
        let names: Vec<_> = words(&staff).iter().map(|w| w.0).step_by(2).collect();
        let steps: Vec<_> = words(&piano).iter().map(|w| w.0).collect();
        (names.join(" "), steps.join(" "))
    }

    #[test]
    fn known_scales() {
        for (name, sign, kind, title, notes, steps) in [
            ("Đô", "♮", "Trưởng", "Đô trưởng (C)", "Đô Rê Mi Fa Sol La Si Đô", "1 1 ½ 1 1 1 ½"),
            ("La", "♭", "Trưởng", "La♭ trưởng (A♭)", "La♭ Si♭ Đô Rê♭ Mi♭ Fa Sol La♭", "1 1 ½ 1 1 1 ½"),
            ("Đô", "♯", "Thứ tự nhiên", "Đô♯ thứ tự nhiên (C♯m)", "Đô♯ Rê♯ Mi Fa♯ Sol♯ La Si Đô♯", "1 ½ 1 1 ½ 1 1"),
            ("La", "♮", "Thứ hoà thanh", "La thứ hoà thanh (Am)", "La Si Đô Rê Mi Fa Sol♯ La", "1 ½ 1 1 ½ 1½ ½"),
            ("Sol", "♮", "Thứ hoà thanh", "Sol thứ hoà thanh (Gm)", "Sol La Si♭ Đô Rê Mi♭ Fa♯ Sol", "1 ½ 1 1 ½ 1½ ½"),
        ] {
            let x = look_up(name, sign, kind);
            assert_eq!((x.title(), told(x)), (title.into(), (notes.into(), steps.into())));
            assert_eq!(Scales::AIDS.iter().find(|a| a.0 == kind).unwrap().1, steps);
        }
    }

    #[test]
    fn nine_keys_of_each_kind_are_offered() {
        for kind in 0..3 {
            let of: Vec<_> = all().into_iter().filter(|s| s.kind == kind && !s.bass).collect();
            assert_eq!(of.len(), 9);
            // Counted in the buttons too: for each name, those that are not faded.
            let offered: usize = (0..7).map(|name| Scales { kind, name, ..Default::default() }.signs().iter().filter(|c| c.offered).count()).sum();
            assert_eq!(offered, 9);
        }
        let offered = |x: Scales| x.signs().iter().map(|c| c.offered).collect::<Vec<_>>();
        assert_eq!(offered(look_up("La", "♮", "Trưởng")), [true, true, false]);
        assert_eq!(offered(look_up("Si", "♭", "Trưởng")), [true, false, false]);
        assert_eq!(look_up("La", "♭", "Trưởng").kinds().iter().map(|c| c.offered).collect::<Vec<_>>(), [true, false, false]);
        for x in all() {
            for name in 0..7 {
                let mut y = x;
                y.choose_name(name);
                assert!(y.find().is_some());
            }
        }
    }

    #[test]
    fn the_raised_degree_is_told_and_has_its_sign() {
        assert_eq!(look_up("La", "♮", "Thứ hoà thanh").raised().unwrap(), "Bậc VII nâng nửa cung: Sol thành Sol♯.");
        assert_eq!(look_up("Đô", "♮", "Thứ hoà thanh").raised().unwrap(), "Bậc VII nâng nửa cung: Si♭ thành Si♮.");
        for x in all() {
            let marked: Vec<_> = words(&x.staff()).iter().enumerate().filter(|w| w.1.1 == Tone::Chosen).map(|w| w.0).collect();
            let harmonic = KIND_NAMES[x.kind].0 == Kind::HarmonicMinor;
            assert_eq!((x.raised().is_some(), marked), (harmonic, if harmonic { vec![2 * SEVENTH] } else { vec![] }));
        }
    }

    #[test]
    fn staff_and_piano_show_the_same_notes() {
        for x in all() {
            let notes = x.scale().notes(staff_of(x.bass)).map(|n| n.0);
            let keys = marked_keys(&x.piano(), notes[0]);
            assert_eq!(keys, notes.map(|n| pitch(n).midi() - pitch(notes[0]).midi()), "{x:?}");
            let heard: Vec<_> = x.sound().notes.iter().map(|&(at, p)| (at, p.midi() - pitch(notes[0]).midi())).collect();
            assert_eq!(heard, (0..).zip(keys).collect::<Vec<_>>());
            // Without a sign before it, a note has what the signature gives.
            for ((d, alter), sign) in x.scale().notes(staff_of(x.bass)) {
                assert_eq!(alter, sign.unwrap_or(key_alter(x.scale().signature, d.rem_euclid(7) as usize)));
            }
            check(&x.staff(), &format!("{x:?}"));
            check(&x.piano(), &format!("{x:?}"));
        }
    }

    #[test]
    fn a_damaged_choice_becomes_the_first_one() {
        for (name, sign, kind) in [(9, 0, 0), (0, -2, 0), (0, 0, 3), (3, 1, 0)] {
            assert_eq!(Scales { name, sign, kind, bass: true }.checked(), Scales::default());
        }
    }
}
