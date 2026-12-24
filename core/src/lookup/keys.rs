//! `Giọng`: the two keys of a key signature, and their chords I, IV and V.

use serde::{Deserialize, Serialize};

use super::scales::raised_name;
use super::{Aid, Choice, Chords, Picture, Tone, staff_of};
use crate::chords::{Chord, DEGREES, on_degree};
use crate::keys::{Key, Kind, SIGNATURES, Scale};
use crate::lesson::Hand;
use crate::view::{STAFF_Y, empty_staff_at, signature};

/// The signs in the order a key signature adds them.
const SHARPS: [&str; 4] = ["Fa♯", "Đô♯", "Sol♯", "Rê♯"];
const FLATS: [&str; 4] = ["Si♭", "Mi♭", "La♭", "Rê♭"];

/// The choices of the tab.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Keys {
    /// Sharps, or flats when negative.
    signature: i8,
    bass: bool,
}

/// A chord of a key.
#[derive(Clone, Debug, PartialEq)]
pub struct Degree {
    /// "IV".
    pub degree: &'static str,
    /// "Mi♭ trưởng" and "E♭".
    pub name: String,
    pub symbol: String,
}

/// What there is to say about one of the two keys.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyCard {
    /// "Si♭ trưởng" and "B♭".
    pub name: String,
    pub symbol: String,
    pub chords: [Degree; 3],
    /// "Bậc VII nâng: Fa♯".
    pub fact: String,
}

fn name(key: Key) -> String {
    format!("{} {}", key.tonic_name(), if key.minor { "thứ" } else { "trưởng" })
}

impl Keys {
    pub const HINT: &str = "Bấm một hợp âm để mở nó ở tab Hợp âm.";
    pub const AIDS: &[Aid] = &[
        ("Có ♯", "từ dấu cuối lên nửa cung là giọng trưởng. Cuối là Sol♯: La trưởng."),
        ("Từ hai ♭", "dấu áp chót là giọng trưởng. Si♭ Mi♭ La♭: Mi♭ trưởng."),
        ("Học thuộc", "không dấu là Đô trưởng, một ♭ là Fa trưởng."),
        ("Giọng thứ", "từ giọng trưởng xuống một cung rưỡi: Đô trưởng xuống La thứ. Đó cũng là bậc VI của giọng trưởng."),
        ("Thứ tự ♯", "Fa Đô Sol Rê"),
        ("Thứ tự ♭", "Si Mi La Rê"),
        ("I, IV, V", "giọng trưởng: cả ba là hợp âm trưởng. Giọng thứ: I và IV thứ, V trưởng vì nốt giữa là bậc VII nâng."),
    ];

    /// The same, or the first choices when one of them is not possible, as in a damaged file.
    pub fn checked(self) -> Keys {
        if SIGNATURES.contains(&self.signature) { self } else { Keys::default() }
    }

    /// From four flats to four sharps.
    pub fn signatures(self) -> Vec<Choice> {
        let text = |signature: i8| match signature {
            0 => "0".into(),
            n => format!("{}{}", n.abs(), if n > 0 { "♯" } else { "♭" }),
        };
        (-4..=4).map(|s| Choice { text: text(s), chosen: s == self.signature, offered: true }).collect()
    }

    pub fn choose_signature(&mut self, i: usize) {
        self.signature = i as i8 - 4;
    }

    pub fn bass(self) -> bool {
        self.bass
    }

    pub fn choose_staff(&mut self, bass: bool) {
        self.bass = bass;
    }

    /// "Hai dấu giáng", and "Si♭, Mi♭".
    pub fn words(self) -> [String; 2] {
        let count = ["Không có dấu hoá", "Một", "Hai", "Ba", "Bốn"][self.signature.unsigned_abs() as usize];
        let (kind, signs) = match self.signature {
            0 => return [count.into(), String::new()],
            1.. => ("thăng", SHARPS),
            _ => ("giáng", FLATS),
        };
        [format!("{count} dấu {kind}"), signs[..self.signature.unsigned_abs() as usize].join(", ")]
    }

    /// The signature alone.
    pub fn staff(self) -> Picture {
        let hand = staff_of(self.bass);
        let mut out = Picture::new(196.0, 100.0);
        out.add(Tone::Ink, empty_staff_at(hand, out.width, STAFF_Y));
        out.add(Tone::Ink, signature(hand, self.signature));
        out
    }

    fn key(self, minor: bool) -> Key {
        Key { signature: self.signature, minor }
    }

    fn chords(self, minor: bool) -> [Chord; 3] {
        let key = self.key(minor);
        // In any octave: what they are called does not change.
        DEGREES.map(|(_, up)| on_degree(key, 28 + key.tonic().0 as i32, up))
    }

    /// The major key and its relative minor.
    pub fn cards(self) -> [KeyCard; 2] {
        [false, true].map(|minor| {
            let key = self.key(minor);
            let mut degrees = DEGREES.iter().map(|d| d.0);
            let chords = self.chords(minor).map(|c| Degree {
                degree: degrees.next().expect("as many as chords"),
                name: c.name(),
                symbol: c.symbol(),
            });
            let fact = if minor {
                let scale = Scale { signature: self.signature, kind: Kind::HarmonicMinor };
                format!("Bậc VII nâng: {}", raised_name(scale.notes(Hand::Right)[6].0))
            } else {
                format!("Song song: {}", name(self.key(true)))
            };
            KeyCard { name: name(key), symbol: key.symbol(), chords, fact }
        })
    }

    /// The choices of `Hợp âm` that show chord `i` of a card, on the same staff.
    pub fn open(self, minor: bool, i: usize) -> Chords {
        Chords::of(self.chords(minor)[i], self.bass)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{check, choose};
    use super::*;
    use crate::lesson::NAMES_VI;

    /// From four flats to four sharps: the major key with I, IV and V, then the minor one with its raised VII.
    #[rustfmt::skip]
    const KEYS: [(&str, &str, &str, &str, &str); 9] = [
        ("La♭ trưởng", "A♭ D♭ E♭", "Fa thứ", "Fm B♭m C", "Mi♮"),
        ("Mi♭ trưởng", "E♭ A♭ B♭", "Đô thứ", "Cm Fm G", "Si♮"),
        ("Si♭ trưởng", "B♭ E♭ F", "Sol thứ", "Gm Cm D", "Fa♯"),
        ("Fa trưởng", "F B♭ C", "Rê thứ", "Dm Gm A", "Đô♯"),
        ("Đô trưởng", "C F G", "La thứ", "Am Dm E", "Sol♯"),
        ("Sol trưởng", "G C D", "Mi thứ", "Em Am B", "Rê♯"),
        ("Rê trưởng", "D G A", "Si thứ", "Bm Em F♯", "La♯"),
        ("La trưởng", "A D E", "Fa♯ thứ", "F♯m Bm C♯", "Mi♯"),
        ("Mi trưởng", "E A B", "Đô♯ thứ", "C♯m F♯m G♯", "Si♯"),
    ];

    fn at(i: usize) -> Keys {
        let mut x = Keys::default();
        x.choose_signature(i);
        x
    }

    #[test]
    fn the_eighteen_keys_and_their_chords() {
        for (i, (major, major_chords, minor, minor_chords, raised)) in KEYS.into_iter().enumerate() {
            let cards = at(i).cards();
            let symbols = cards.each_ref().map(|c| c.chords.each_ref().map(|c| c.symbol.as_str()).join(" "));
            assert_eq!((cards[0].name.as_str(), symbols[0].as_str()), (major, major_chords));
            assert_eq!((cards[1].name.as_str(), symbols[1].as_str()), (minor, minor_chords));
            assert_eq!([&cards[0].fact, &cards[1].fact], [&format!("Song song: {minor}"), &format!("Bậc VII nâng: {raised}")]);
            for card in cards {
                // The key and its chord I have the same name.
                assert_eq!((&card.name, &card.symbol), (&card.chords[0].name, &card.chords[0].symbol));
                assert_eq!(card.chords.map(|c| c.degree), ["I", "IV", "V"]);
            }
        }
    }

    #[test]
    fn a_signature_is_chosen_and_told() {
        let choices = Keys::default().signatures();
        assert_eq!(choices.iter().map(|c| c.text.as_str()).collect::<Vec<_>>().join(" "), "4♭ 3♭ 2♭ 1♭ 0 1♯ 2♯ 3♯ 4♯");
        for (text, words) in [
            ("2♭", ["Hai dấu giáng", "Si♭, Mi♭"]),
            ("0", ["Không có dấu hoá", ""]),
            ("1♯", ["Một dấu thăng", "Fa♯"]),
            ("4♯", ["Bốn dấu thăng", "Fa♯, Đô♯, Sol♯, Rê♯"]),
        ] {
            let x = at(choose(&choices, text));
            assert_eq!(x.words(), words);
            assert!(x.signatures().iter().all(|c| c.chosen == (c.text == text)));
        }
        for i in 0..9 {
            for bass in [false, true] {
                let mut x = at(i);
                x.choose_staff(bass);
                check(&x.staff(), &format!("{x:?}"));
            }
        }
        assert_eq!(Keys { signature: 5, bass: true }.checked(), Keys::default());
    }

    #[test]
    fn a_chord_of_a_key_opens() {
        for i in 0..9 {
            for (minor, card) in [false, true].into_iter().zip(at(i).cards()) {
                for (j, chord) in card.chords.iter().enumerate() {
                    let opened = at(i).open(minor, j);
                    assert_eq!(opened.words()[0], format!("{} ({})", chord.name, chord.symbol));
                    assert_eq!(opened.checked(), opened);
                }
            }
        }
    }

    #[test]
    fn the_memory_aids_are_true() {
        let aid = |about: &str| Keys::AIDS.iter().find(|a| a.0 == about).unwrap().1;
        let plain = |signs: [&str; 4]| signs.map(|s| &s[..s.len() - "♯".len()]).join(" ");
        assert_eq!((aid("Thứ tự ♯"), aid("Thứ tự ♭")), (plain(SHARPS).as_str(), plain(FLATS).as_str()));
        for signature in SIGNATURES {
            let tonic = |minor| Key { signature, minor }.tonic();
            let (name, sign) = tonic(false);
            let n = signature.unsigned_abs() as usize;
            if signature > 0 {
                // A half step above the last sharp is the next name.
                let last = SHARPS[n - 1].trim_end_matches('♯');
                assert_eq!((NAMES_VI.iter().position(|x| *x == last).unwrap() + 1) % 7, name);
            } else if n >= 2 {
                assert_eq!((FLATS[n - 2], sign), (format!("{}♭", NAMES_VI[name]).as_str(), -1));
            }
            // The sixth degree of the major key.
            assert_eq!((name + 5) % 7, tonic(true).0);
        }
    }
}
