//! `Guitar`: where a note lies on the neck, or how a chord is held.

use serde::{Deserialize, Serialize};

use super::chords::{KINDS, kind_name, name};
use super::{Aid, Choice, Lang, Picture, Tone, names, sign_for, signs, symbol};
use crate::chords::Chord;
use crate::guitar::chord_shapes::strummed;
use crate::guitar::{ChordShape, FRETS, Fret, STRINGS, sounding};
use crate::keys::Sound;
use crate::lesson::{Hand, Pitch};
use crate::notation::{ledger_lines, step_offset};
use crate::theory::{Note, pitch};
use crate::view::{Drawing, STAFF_Y, Shape, diagram_under, empty_staff_at, neck_with, whole_note};

/// The octaves of the notes on the neck, as in their symbols.
const OCTAVES: [i32; 4] = [3, 4, 5, 6];

/// How many diagrams there is room for beside each other, and the room of one.
const BESIDE: usize = 4;
const EACH: f64 = 117.0;

/// The choices of the tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Guitar {
    /// Counted from Đô = 0.
    name: usize,
    sign: i8,
    /// 0 for the note alone, else one more than in `KINDS`.
    kind: usize,
    /// Of the note alone.
    octave: i32,
}

impl Default for Guitar {
    fn default() -> Guitar {
        Guitar { name: 0, sign: 0, kind: 0, octave: 4 }
    }
}

/// The places of a note on the neck, from the highest string.
fn places(note: Note) -> Vec<Fret> {
    (1..=STRINGS).filter_map(|string| Fret::on(string, pitch(note))).collect()
}

/// "Dây 2, ngăn 1".
fn place(at: Fret, lang: Lang) -> String {
    match (lang, at) {
        (Lang::Vi, at) => at.place(),
        (Lang::En, Fret { string, fret: 0 }) => format!("String {string}, open"),
        (Lang::En, Fret { string, fret }) => format!("String {string}, fret {fret}"),
    }
}

/// What tells a shape from another of its chord.
fn caption(shape: &ChordShape, lang: Lang) -> String {
    let frets = || shape.notes.iter().map(|n| n.0.fret);
    let first = frets().filter(|&f| f > 0).min().unwrap_or(0);
    // Over two or three strings a finger only leans.
    if shape.barre().is_some_and(|(_, low, high)| low - high >= 4) {
        format!("{} {first}", lang.pick("Chặn ngăn", "Barre, fret"))
    } else if frets().any(|f| f == 0) {
        lang.pick("Có dây buông", "Open strings").into()
    } else {
        format!("{} {first}", lang.pick("Ngăn", "Fret"))
    }
}

/// `x` further right.
fn moved(shape: Shape, by: f64) -> Shape {
    match shape {
        Shape::Line { x1, y1, x2, y2, width } => Shape::Line { x1: x1 + by, y1, x2: x2 + by, y2, width },
        Shape::Text { x, y, size, text } => Shape::Text { x: x + by, y, size, text },
        Shape::Fret { x, y, w, h, on, at } => Shape::Fret { x: x + by, y, w, h, on, at },
        _ => unreachable!("a chord diagram has nothing else"),
    }
}

impl Guitar {
    pub const AIDS: &[Aid] = &[
        ("Dây buông", "từ dây 6 đến dây 1: Mi La Rê Sol Si Mi."),
        ("Một ngăn", "là nửa cung. Ngăn 12 cùng tên với dây buông, cao hơn một quãng tám."),
        ("Lên dây", "ngăn 5 của một dây nghe như dây buông mảnh hơn kế nó, riêng dây 3 là ngăn 4."),
        ("Hình thế bấm", "dây 6 bên trái. Số là ngón tay, vòng trống là dây buông, × là dây không gảy."),
        ("Dời thế bấm", "thế không có dây buông dời lên một ngăn thì cả hợp âm lên nửa cung."),
    ];

    pub const AIDS_EN: &[Aid] = &[
        ("Open strings", "from string 6 to string 1: E A D G B E."),
        ("One fret", "is a half step. Fret 12 has the name of the open string, an octave higher."),
        ("Tuning", "fret 5 of a string sounds like the next thinner one open; on string 3 it is fret 4."),
        ("Chord diagram", "string 6 is on the left. Numbers are fingers, rings are open strings, × is not struck."),
        ("Moving a shape", "without open strings, one fret up makes the whole chord a half step higher."),
    ];

    /// The same, or the first choices when one of them is not possible, as in a damaged file.
    pub fn checked(self) -> Guitar {
        let known = self.name < 7 && self.sign.abs() <= 1 && self.kind <= KINDS.len() && OCTAVES.contains(&self.octave);
        if known && self.possible() { self } else { Guitar::default() }
    }

    fn note(self) -> Note {
        (self.octave * 7 + self.name as i32, self.sign)
    }

    /// `None` for the note alone.
    fn chord(self) -> Option<Chord> {
        Chord::new(self.note(), KINDS[self.kind.checked_sub(1)?])
    }

    fn possible(self) -> bool {
        if self.kind == 0 { !places(self.note()).is_empty() } else { self.chord().is_some() }
    }

    /// The nearest octave the neck has the note in.
    fn in_reach(self) -> Guitar {
        let there = |octave: &i32| !places(Guitar { octave: *octave, ..self }.note()).is_empty();
        let nearest = OCTAVES.into_iter().filter(there).min_by_key(|o| (o - self.octave).abs());
        Guitar { octave: nearest.expect("every note is on the neck"), ..self }
    }

    pub fn names(self, lang: Lang) -> Vec<Choice> {
        names(self.name, lang)
    }

    pub fn choose_name(&mut self, name: usize) {
        self.name = name;
        self.sign = sign_for(self.sign, |sign| Guitar { sign, ..*self }.in_reach().possible());
        *self = self.in_reach();
    }

    pub fn signs(self) -> Vec<Choice> {
        signs(self.sign, |sign| Guitar { sign, ..self }.in_reach().possible())
    }

    pub fn choose_sign(&mut self, i: usize) {
        self.sign = super::SIGNS[i].0;
        *self = self.in_reach();
    }

    /// The note alone, and the kinds of chords on it.
    pub fn kinds(self, lang: Lang) -> Vec<Choice> {
        let text = |kind: usize| match kind.checked_sub(1) {
            None => lang.pick("Một nốt", "One note"),
            Some(i) => kind_name(KINDS[i], lang),
        };
        let choice = |kind| Choice {
            text: text(kind).into(),
            chosen: kind == self.kind,
            offered: Guitar { kind, ..self }.possible(),
        };
        (0..=KINDS.len()).map(choice).collect()
    }

    pub fn choose_kind(&mut self, i: usize) {
        self.kind = i;
    }

    /// "C4", "C5"; empty for a chord.
    pub fn octaves(self) -> Vec<Choice> {
        if self.kind > 0 {
            return Vec::new();
        }
        let choice = |octave| {
            let x = Guitar { octave, ..self };
            Choice { text: symbol(x.note()), chosen: octave == self.octave, offered: x.possible() }
        };
        OCTAVES.map(choice).into()
    }

    pub fn choose_octave(&mut self, i: usize) {
        self.octave = OCTAVES[i];
    }

    /// "Fa♯ (F♯4)" or "La thứ (Am)".
    pub fn title(self, lang: Lang) -> String {
        match self.chord() {
            Some(chord) => format!("{} ({})", name(chord, lang), chord.symbol()),
            None => format!("{} ({})", lang.note(self.note()), symbol(self.note())),
        }
    }

    /// Every place of the note, or the notes of the chord.
    pub fn words(self, lang: Lang) -> Vec<String> {
        match self.chord() {
            Some(chord) => vec![chord.notes().into_iter().map(|n| lang.note(n)).collect::<Vec<_>>().join(", ")],
            None => places(self.note()).into_iter().map(|at| place(at, lang)).collect(),
        }
    }

    /// What the picture means.
    pub fn about(self, lang: Lang) -> &'static str {
        if self.kind == 0 {
            lang.pick("Guitar nghe thấp hơn nốt viết một quãng tám.", "A guitar sounds an octave lower than written.")
        } else {
            lang.pick("Tím là nốt gốc. Số là ngón tay, × là dây không gảy.", "Purple is the root. Numbers are fingers, × is not struck.")
        }
    }

    /// The note as it is written; `None` for a chord.
    pub fn staff(self) -> Option<Picture> {
        if self.kind > 0 {
            return None;
        }
        // For the ledger lines of the lowest and of the highest note.
        const TOP: f64 = STAFF_Y + 14.0;
        let mut out = Picture::new(156.0, TOP + 42.0);
        out.add(Tone::Ink, empty_staff_at(Hand::Right, 156.0, TOP));
        let (d, sign) = self.note();
        let offset = step_offset(Hand::Right, d);
        let note = whole_note(97.0, offset, &ledger_lines(offset), (sign != 0).then_some(sign));
        out.add(Tone::Chosen, note.into_iter().map(|s| s.lowered(TOP - STAFF_Y)));
        Some(out)
    }

    /// The neck with every place of the note, or the diagrams of the ways to hold the chord.
    pub fn neck(self, lang: Lang) -> Picture {
        let Some(chord) = self.chord() else {
            let marks: Vec<_> = places(self.note()).into_iter().map(|at| (at, lang.note(self.note()))).collect();
            let string = |p: Pitch| lang.note((p.diatonic(), p.alter));
            return self.colored(neck_with(1, FRETS, &marks, None, string));
        };
        let mut out = Picture::new(BESIDE as f64 * EACH, 0.0);
        for (i, shape) in ChordShape::of(chord).iter().enumerate() {
            let one = self.colored(diagram_under(shape, caption(shape, lang)));
            out.height = one.height;
            for part in one.parts {
                out.add(part.tone, part.shapes.into_iter().map(|s| moved(s, i as f64 * EACH)));
            }
        }
        out
    }

    /// In the order it is drawn, with the places of the chosen name standing out.
    fn colored(self, drawing: Drawing) -> Picture {
        let mut out = Picture::new(drawing.width, drawing.height);
        let named = pitch(self.note()).midi().rem_euclid(12);
        for shape in drawing.shapes {
            let tone = match &shape {
                Shape::Fret { at, .. } if at.written().midi().rem_euclid(12) == named => Tone::Chosen,
                _ => Tone::Ink,
            };
            out.add(tone, [shape]);
        }
        out
    }

    /// The note, or the chord strummed as it is held nearest to the head; to be plucked.
    pub fn sound(self) -> Sound {
        match self.chord() {
            Some(chord) => strummed(&ChordShape::of(chord)[..1]),
            None => Sound { notes: vec![(0, sounding(pitch(self.note())))], secs: 1.2 },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{check, check_english, check_inside, choose, words};
    use super::*;

    fn look_up(name: &str, sign: &str, kind: &str) -> Guitar {
        let mut x = Guitar::default();
        x.choose_name(choose(&x.names(Lang::Vi), name));
        x.choose_sign(choose(&x.signs(), sign));
        x.choose_kind(choose(&x.kinds(Lang::Vi), kind));
        x
    }

    /// The places that are on, and whether they stand out.
    fn lit(picture: &Picture) -> Vec<(Fret, bool)> {
        let shapes = picture.parts.iter().flat_map(|p| p.shapes.iter().map(|s| (s, p.tone)));
        shapes.filter_map(|(s, tone)| match s {
            Shape::Fret { on: true, at, .. } => Some((*at, tone == Tone::Chosen)),
            _ => None,
        }).collect()
    }

    /// Everything that can be chosen.
    fn all() -> Vec<Guitar> {
        let mut out = Vec::new();
        for name in 0..7 {
            for sign in [-1, 0, 1] {
                for kind in 0..=KINDS.len() {
                    for octave in OCTAVES {
                        let x = Guitar { name, sign, kind, octave };
                        out.extend(Some(x).filter(|x| x.possible()));
                    }
                }
            }
        }
        out
    }

    #[test]
    fn a_note_is_shown_at_every_place_that_plays_it() {
        let mut x = look_up("Mi", "♮", "Một nốt");
        x.choose_octave(choose(&x.octaves(), "E5"));
        let mut seen = lit(&x.neck(Lang::Vi));
        seen.sort();
        assert_eq!(seen, [(1, 0), (2, 5), (3, 9)].map(|(string, fret)| (Fret { string, fret }, true)));
        assert_eq!((x.title(Lang::Vi).as_str(), x.words(Lang::En)[0].as_str()), ("Mi (E5)", "String 1, open"));
        assert_eq!(x.words(Lang::Vi), ["Dây 1 buông", "Dây 2, ngăn 5", "Dây 3, ngăn 9"]);
        // An octave below what is written.
        assert_eq!(x.sound().notes, [(0, pitch((30, 0)))]);
        for x in all().into_iter().filter(|x| x.kind == 0) {
            let midi = pitch(x.note()).midi();
            let there = lit(&x.neck(Lang::Vi));
            assert!(!there.is_empty() && there.iter().all(|(at, chosen)| *chosen && at.written().midi() == midi), "{x:?}");
        }
    }

    #[test]
    fn a_chord_is_shown_with_the_ways_to_hold_it() {
        let x = look_up("La", "♮", "Thứ");
        let picture = x.neck(Lang::Vi);
        assert_eq!(x.words(Lang::Vi), ["La, Đô, Mi"]);
        let titles: Vec<_> = words(&picture).into_iter().map(|w| w.0).filter(|t| t.chars().count() > 2).collect();
        assert_eq!(titles, ["Có dây buông", "Chặn ngăn 5", "Ngăn 7"]);
        // The root stands out, in the open shape on string 5 and at fret 2 of string 3.
        assert_eq!(lit(&picture).iter().filter(|l| l.1).count(), 2 + 3 + 2);
        assert_eq!(x.sound().notes.len(), 5);
        assert!(x.octaves().is_empty() && x.staff().is_none());
    }

    #[test]
    fn a_choice_stays_possible_whatever_is_chosen_next() {
        for x in all() {
            for name in 0..7 {
                let mut next = x;
                next.choose_name(name);
                assert_eq!(next.checked(), next, "{x:?} {name}");
            }
            for (i, _) in x.signs().iter().enumerate().filter(|s| s.1.offered) {
                let mut next = x;
                next.choose_sign(i);
                assert_eq!(next.checked(), next, "{x:?} {i}");
            }
            assert_eq!(x.checked(), x);
        }
        assert_eq!(Guitar { octave: 9, ..Default::default() }.checked(), Guitar::default());
    }

    #[test]
    fn everything_fits_and_is_said_in_both_languages() {
        for x in all() {
            let what = format!("{x:?}");
            for lang in [Lang::Vi, Lang::En] {
                check_inside(&x.neck(lang), &what);
            }
            if let Some(staff) = x.staff() {
                check(&staff, &what);
            }
            let (title, about, neck) = (x.title(Lang::En), x.about(Lang::En).replace('×', ""), x.neck(Lang::En));
            check_english([title.as_str(), about.as_str()]);
            check_english(x.words(Lang::En).iter().map(String::as_str));
            check_english(words(&neck).into_iter().map(|w| w.0).filter(|w| *w != "×"));
        }
        check_english(Guitar::AIDS_EN.iter().flat_map(|a| [a.0, a.1]).filter(|t| !t.contains('×')));
    }
}
