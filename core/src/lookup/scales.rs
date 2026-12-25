//! `Gam`: the notes of a scale, their degrees and the steps between them.

use serde::{Deserialize, Serialize};

use super::intervals::whole_piano;
use super::{Aid, Choice, Lang, Piano, Picture, Tone, names, sign_for, signs, symbol, text};
use crate::keys::{KIND_NAMES, Kind, SCALE_DEGREES, SIGNATURES, Scale, Sound};
use crate::lesson::Hand;
use crate::notation::{ledger_lines, step_offset};
use crate::theory::{Note, pitch};
use crate::view::{STAFF_Y, empty_staff_at, signature, step_text, whole_note};

/// `KIND_NAMES` in English.
const KINDS_EN: [&str; 3] = ["Major", "Natural minor", "Harmonic minor"];

/// The choices of the tab.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Scales {
    /// Of the tonic, counted from Đô = 0.
    name: usize,
    sign: i8,
    /// In `KIND_NAMES`.
    kind: usize,
    #[serde(rename = "bass", with = "super::as_bass")]
    hand: Hand,
}

/// The seventh of the eight notes.
const SEVENTH: usize = 6;

/// "Si♮": the natural too, since it takes a flat back.
pub(super) fn raised_name((d, alter): Note, lang: Lang) -> String {
    format!("{}{}", lang.note((d, 0)), if alter == 0 { "♮" } else { "♯" })
}

impl Scales {
    pub const AIDS: &[Aid] = &[
        ("Nửa cung", "hai phím sát nhau, tính cả phím đen. Một cung là hai nửa cung."),
        ("Phím trắng", "chỉ Mi–Fa và Si–Đô cách nhau nửa cung, còn lại một cung."),
        ("Trưởng", "1 1 ½ 1 1 1 ½"),
        ("Thứ tự nhiên", "1 ½ 1 1 ½ 1 1"),
        ("Thứ hoà thanh", "1 ½ 1 1 ½ 1½ ½"),
        ("Bậc VII", "thứ hoà thanh là thứ tự nhiên có bậc VII nâng nửa cung, ghi bằng ♯ hoặc ♮ trước nốt."),
    ];

    pub const AIDS_EN: &[Aid] = &[
        ("Half step", "two keys next to each other, black keys too. A whole step is two half steps."),
        ("White keys", "only E–F and B–C are a half step apart, the others a whole step."),
        ("Major", "1 1 ½ 1 1 1 ½"),
        ("Natural minor", "1 ½ 1 1 ½ 1 1"),
        ("Harmonic minor", "1 ½ 1 1 ½ 1½ ½"),
        ("Degree VII", "harmonic minor is natural minor with VII raised a half step, written with ♯ or ♮ before the note."),
    ];

    /// What the numbers under the keys are.
    pub fn about_steps(lang: Lang) -> &'static str {
        lang.pick("Số dưới phím: khoảng cách tính bằng cung.", "Under the keys: how many whole steps apart.")
    }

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

    pub fn names(self, lang: Lang) -> Vec<Choice> {
        names(self.name, lang)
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

    pub fn kinds(self, lang: Lang) -> Vec<Choice> {
        let choice = |(kind, k): (usize, &(Kind, &str))| Choice {
            text: lang.pick(k.1, KINDS_EN[kind]).into(),
            chosen: kind == self.kind,
            offered: Scales { kind, ..self }.find().is_some(),
        };
        KIND_NAMES.iter().enumerate().map(choice).collect()
    }

    pub fn choose_kind(&mut self, i: usize) {
        self.kind = i;
    }

    pub fn hand(self) -> Hand {
        self.hand
    }

    pub fn choose_staff(&mut self, hand: Hand) {
        self.hand = hand;
    }

    /// "La thứ hoà thanh (Am)".
    pub fn title(self, lang: Lang) -> String {
        match lang {
            Lang::Vi => self.scale().full_name(),
            Lang::En => {
                let tonic = lang.note((self.name as i32, self.sign));
                format!("{tonic} {} ({})", KINDS_EN[self.kind].to_lowercase(), self.scale().key().symbol())
            }
        }
    }

    /// "Bậc VII nâng nửa cung: Sol thành Sol♯.", for a harmonic minor scale.
    pub fn raised(self, lang: Lang) -> Option<String> {
        let ((d, alter), sign) = self.scale().notes(self.hand)[SEVENTH];
        let (plain, raised) = (lang.note((d, alter - 1)), raised_name((d, alter), lang));
        sign.map(|_| match lang {
            Lang::Vi => format!("Bậc VII nâng nửa cung: {plain} thành {raised}."),
            Lang::En => format!("VII is raised a half step: {plain} becomes {raised}."),
        })
    }

    /// Under its key signature, each note with its name, its symbol and its degree.
    pub fn staff(self, lang: Lang) -> Picture {
        let (hand, scale) = (self.hand, self.scale());
        let mut out = Picture::new(378.0, 142.0);
        out.add(Tone::Ink, empty_staff_at(hand, out.width, STAFF_Y));
        out.add(Tone::Ink, signature(hand, scale.signature));
        for (i, (note, sign)) in scale.notes(hand).into_iter().enumerate() {
            let (x, offset) = (92.0 + i as f64 * 38.0, step_offset(hand, note.0));
            let tone = if sign.is_some() { Tone::Chosen } else { Tone::Ink };
            out.add(tone, whole_note(x, offset, &ledger_lines(offset), sign));
            out.add(tone, [text(x, 107.0, 13.0, lang.note(note))]);
            out.add(Tone::Muted, [text(x, 121.0, 12.0, symbol(note)), text(x, 137.0, 12.0, SCALE_DEGREES[i])]);
        }
        out
    }

    /// The notes from low to high.
    pub fn sound(self) -> Sound {
        Sound::scales(&[self.scale().pitches(self.hand)])
    }

    /// The keys of the notes, and between them the size of each step.
    pub fn whole_piano(self) -> Picture {
        whole_piano(&self.scale().notes(self.hand).map(|n| n.0))
    }

    pub fn piano(self) -> Picture {
        let notes = self.scale().notes(self.hand).map(|n| n.0);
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
    use super::super::tests::{check, check_english, choose, marked_keys, symbols_of, words};
    use super::*;
    use crate::theory::key_alter;

    fn all() -> Vec<Scales> {
        let mut out = Vec::new();
        for kind in 0..3 {
            for (name, sign) in (0..7).flat_map(|n| [-1, 0, 1].map(|s| (n, s))) {
                out.extend([Hand::Right, Hand::Left].map(|hand| Scales { name, sign, kind, hand }).into_iter().filter(|s| s.find().is_some()));
            }
        }
        out
    }

    fn look_up(name: &str, sign: &str, kind: &str) -> Scales {
        let mut x = Scales::default();
        // From Đô every kind is offered, and every name from every kind.
        x.choose_kind(choose(&x.kinds(Lang::Vi), kind));
        x.choose_name(choose(&x.names(Lang::Vi), name));
        x.choose_sign(choose(&x.signs(), sign));
        x
    }

    fn told(x: Scales) -> (String, String) {
        let (staff, piano) = (x.staff(Lang::Vi), x.piano());
        let names: Vec<_> = words(&staff).iter().map(|w| w.0).step_by(3).collect();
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
            assert_eq!((x.title(Lang::Vi), told(x)), (title.into(), (notes.into(), steps.into())));
            assert_eq!(Scales::AIDS.iter().find(|a| a.0 == kind).unwrap().1, steps);
        }
    }

    #[test]
    fn nine_keys_of_each_kind_are_offered() {
        for kind in 0..3 {
            let of: Vec<_> = all().into_iter().filter(|s| s.kind == kind && s.hand == Hand::Right).collect();
            assert_eq!(of.len(), 9);
            // Counted in the buttons too: for each name, those that are not faded.
            let offered: usize = (0..7).map(|name| Scales { kind, name, ..Default::default() }.signs().iter().filter(|c| c.offered).count()).sum();
            assert_eq!(offered, 9);
        }
        let offered = |x: Scales| x.signs().iter().map(|c| c.offered).collect::<Vec<_>>();
        assert_eq!(offered(look_up("La", "♮", "Trưởng")), [true, true, false]);
        assert_eq!(offered(look_up("Si", "♭", "Trưởng")), [true, false, false]);
        assert_eq!(look_up("La", "♭", "Trưởng").kinds(Lang::Vi).iter().map(|c| c.offered).collect::<Vec<_>>(), [true, false, false]);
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
        assert_eq!(look_up("La", "♮", "Thứ hoà thanh").raised(Lang::Vi).unwrap(), "Bậc VII nâng nửa cung: Sol thành Sol♯.");
        assert_eq!(look_up("Đô", "♮", "Thứ hoà thanh").raised(Lang::Vi).unwrap(), "Bậc VII nâng nửa cung: Si♭ thành Si♮.");
        for x in all() {
            let marked: Vec<_> = words(&x.staff(Lang::Vi)).iter().enumerate().filter(|w| w.1.1 == Tone::Chosen).map(|w| w.0).collect();
            let harmonic = KIND_NAMES[x.kind].0 == Kind::HarmonicMinor;
            assert_eq!((x.raised(Lang::Vi).is_some(), marked), (harmonic, if harmonic { vec![3 * SEVENTH] } else { vec![] }));
        }
    }

    #[test]
    fn staff_and_piano_show_the_same_notes() {
        for x in all() {
            let notes = x.scale().notes(x.hand).map(|n| n.0);
            let keys = marked_keys(&x.piano(), notes[0]);
            assert_eq!(keys, notes.map(|n| pitch(n).midi() - pitch(notes[0]).midi()), "{x:?}");
            let heard: Vec<_> = x.sound().notes.iter().map(|&(at, p)| (at, p.midi() - pitch(notes[0]).midi())).collect();
            assert_eq!(heard, (0..).zip(keys).collect::<Vec<_>>());
            assert_eq!(symbols_of(&x.staff(Lang::Vi)), notes.map(symbol));
            // Without a sign before it, a note has what the signature gives.
            for ((d, alter), sign) in x.scale().notes(x.hand) {
                assert_eq!(alter, sign.unwrap_or(key_alter(x.scale().signature, d.rem_euclid(7) as usize)));
            }
            check(&x.staff(Lang::En), &format!("{x:?}"));
            check_english(words(&x.staff(Lang::En)).iter().map(|w| w.0));
            check_english([x.title(Lang::En).as_str(), &x.raised(Lang::En).unwrap_or_default()]);
            check(&x.staff(Lang::Vi), &format!("{x:?}"));
            check(&x.piano(), &format!("{x:?}"));
        }
    }

    #[test]
    fn a_scale_in_english() {
        let x = look_up("La", "♮", "Thứ hoà thanh");
        assert_eq!(x.title(Lang::En), "A harmonic minor (Am)");
        assert_eq!(x.raised(Lang::En).unwrap(), "VII is raised a half step: G becomes G♯.");
        assert_eq!(told(x).1, Scales::AIDS_EN.iter().find(|a| a.0 == "Harmonic minor").unwrap().1);
        assert_eq!(look_up("La", "♭", "Trưởng").title(Lang::En), "A♭ major (A♭)");
    }

    #[test]
    fn a_damaged_choice_becomes_the_first_one() {
        for (name, sign, kind) in [(9, 0, 0), (0, -2, 0), (0, 0, 3), (3, 1, 0)] {
            assert_eq!(Scales { name, sign, kind, hand: Hand::Left }.checked(), Scales::default());
        }
    }
}
