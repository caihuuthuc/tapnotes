//! The Cheatsheet (bảng tra): the learner chooses something and sees it on the staff, on a piano and
//! in words. Each tab has its choices in a struct of its own, which also says what they show.

use crate::intervals::Note;
use crate::keys::pitch;
use crate::lesson::{Hand, NAMES_VI, Pitch};
use crate::view::Shape;

mod chords;
mod intervals;
mod keys;
mod notes;
mod scales;

pub use chords::Chords;
pub use intervals::Intervals;
pub use keys::{Degree, KeyCard, Keys};
pub use notes::{Found, Notes};
pub use scales::Scales;

/// What a part of a picture stands for, and so its colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Ink,
    /// Lesser words.
    Muted,
    /// One of the notes to remember.
    Landmark,
    /// What was asked for, or stands out in it.
    Chosen,
    /// Behind something `Landmark`.
    LandmarkBack,
    /// Behind something `Chosen`.
    ChosenBack,
}

/// Shapes of one tone. A piano key that is on has the tone as its tint.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub tone: Tone,
    pub shapes: Vec<Shape>,
}

/// Where a note can be pointed at, and which one, as `Pitch::diatonic`.
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    pub note: i32,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// A drawing in several colours, from back to front.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub parts: Vec<Part>,
    pub spots: Vec<Spot>,
    pub width: f64,
    pub height: f64,
}

impl Picture {
    fn new(width: f64, height: f64) -> Picture {
        Picture { parts: Vec::new(), spots: Vec::new(), width, height }
    }

    fn add(&mut self, tone: Tone, shapes: impl IntoIterator<Item = Shape>) {
        self.parts.push(Part { tone, shapes: shapes.into_iter().collect() });
    }
}

fn text(x: f64, y: f64, size: f64, text: impl Into<String>) -> Shape {
    Shape::Text { x, y, size, text: text.into() }
}

/// One of the things to choose from.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub text: String,
    pub chosen: bool,
    /// Not with the other choices of the tab when `false`.
    pub offered: bool,
}

/// The signs in the order of their buttons.
const SIGNS: [(i8, &str); 3] = [(-1, "♭"), (0, "♮"), (1, "♯")];

/// The seven names. All are offered: there is a sign for each.
fn names(chosen: usize) -> Vec<Choice> {
    let name = |(i, text): (usize, &&str)| Choice { text: text.to_string(), chosen: i == chosen, offered: true };
    NAMES_VI.iter().enumerate().map(name).collect()
}

fn signs(chosen: i8, offered: impl Fn(i8) -> bool) -> Vec<Choice> {
    SIGNS.map(|(sign, text)| Choice { text: text.into(), chosen: sign == chosen, offered: offered(sign) }).into()
}

/// The sign for a name that was just chosen: the one there is if it can stay, else as plain as can be.
fn sign_for(now: i8, offered: impl Fn(i8) -> bool) -> i8 {
    [now, 0, -1, 1].into_iter().find(|&sign| offered(sign)).unwrap_or(now)
}

/// The staff a tab shows.
fn staff_of(bass: bool) -> Hand {
    if bass { Hand::Left } else { Hand::Right }
}

fn clef_name(hand: Hand) -> &'static str {
    match hand {
        Hand::Right => "khoá Sol",
        Hand::Left => "khoá Fa",
    }
}

/// A line to remember: what it is about, and what it says.
pub type Aid = (&'static str, &'static str);

const PIANO_WIDTH: f64 = 388.0;
/// Room under the keys for a line of words.
const PIANO_WORDS: f64 = 18.0;

/// A piano as wide as the page.
struct Piano {
    /// The first white key, as `Pitch::diatonic`, and how many there are.
    first: i32,
    whites: i32,
    /// Of the white keys.
    height: f64,
}

impl Piano {
    /// Two octaves from the Đô at or below `lowest`.
    fn from(lowest: Note) -> Piano {
        Piano { first: (pitch(lowest).midi().div_euclid(12) - 1) * 7, whites: 14, height: 100.0 }
    }

    fn step(&self) -> f64 {
        PIANO_WIDTH / self.whites as f64
    }

    /// The keys from left to right: how high each sounds, the middle of it, and whether it is black.
    fn keys(&self) -> Vec<(i32, f64, bool)> {
        let mut out = Vec::new();
        for i in 0..self.whites {
            let d = self.first + i;
            let midi = Pitch::from_diatonic(d, 0).midi();
            out.push((midi, (i as f64 + 0.5) * self.step(), false));
            // None between Mi and Fa, and Si and Đô.
            if !matches!(d.rem_euclid(7), 2 | 6) && i + 1 < self.whites {
                out.push((midi + 1, (i + 1) as f64 * self.step(), true));
            }
        }
        out
    }

    fn middle(&self, midi: i32) -> f64 {
        self.keys().into_iter().find(|k| k.0 == midi).expect("a key of this piano").1
    }

    /// The keys with those of `marks` on; `dot` puts a dot on them too.
    fn draw(&self, marks: &[(i32, Tone, bool)]) -> Picture {
        let mut out = Picture::new(PIANO_WIDTH, self.height + PIANO_WORDS);
        let keys = self.keys();
        for is_black in [false, true] {
            let (w, h) = if is_black { (self.step() * 0.6, self.height * 0.62) } else { (self.step(), self.height) };
            for &(midi, x, _) in keys.iter().filter(|k| k.2 == is_black) {
                let mark = marks.iter().find(|m| m.0 == midi);
                let tone = mark.map_or(Tone::Ink, |m| m.1);
                let key = Shape::PianoKey { x: x - w / 2.0, y: 0.0, w, h, black: is_black, on: mark.is_some() };
                out.add(tone, [key]);
                if mark.is_some_and(|m| m.2) {
                    out.add(tone, [Shape::Mark { cx: x, cy: h - 9.0, r: 3.6 }]);
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// About how much room a shape takes: left, top, right, bottom.
    pub(super) fn room(shape: &Shape) -> [f64; 4] {
        match shape {
            // The clefs are the largest; everything else is a head or a sign.
            Shape::Fill { d, x, y } if d.starts_with("M-3,5C") => [x - 15.0, y - 51.0, x + 15.0, y + 28.0],
            Shape::Fill { x, y, .. } => [x - 8.5, y - 5.2, x + 8.5, y + 5.2],
            Shape::Line { x1, y1, x2, y2, .. } => [x1.min(*x2), y1.min(*y2), x1.max(*x2), y1.max(*y2)],
            Shape::StaffLine { x1, x2, y, .. } => [*x1, *y, *x2, *y],
            Shape::Rect { x, y, w, h } | Shape::PianoKey { x, y, w, h, .. } => [*x, *y, x + w, y + h],
            Shape::Dot { cx, cy, r } | Shape::Mark { cx, cy, r } => [cx - r, cy - r, cx + r, cy + r],
            Shape::Text { x, y, size, text } => {
                let half = text.chars().count() as f64 * size * 0.28;
                [x - half, y - size * 0.75, x + half, y + size * 0.2]
            }
            Shape::Stroke { .. } => panic!("not used in the Cheatsheet"),
        }
    }

    pub(super) fn words(picture: &Picture) -> Vec<(&str, Tone)> {
        let shapes = picture.parts.iter().flat_map(|p| p.shapes.iter().map(|s| (s, p.tone)));
        shapes.filter_map(|(s, tone)| if let Shape::Text { text, .. } = s { Some((text.as_str(), tone)) } else { None }).collect()
    }

    /// Everything stays inside, and words stand on no other words, head, sign or line.
    pub(super) fn check(picture: &Picture, what: &str) {
        let shapes: Vec<_> = picture.parts.iter().flat_map(|p| &p.shapes).collect();
        for shape in &shapes {
            let [l, t, r, b] = room(shape);
            let inside = l >= -0.01 && t >= -0.01 && r <= picture.width + 0.01 && b <= picture.height + 0.01;
            assert!(inside, "{what}: {shape:?} in {} × {}", picture.width, picture.height);
        }
        let words: Vec<_> = shapes.iter().filter(|s| matches!(s, Shape::Text { .. })).collect();
        for (i, a) in words.iter().enumerate() {
            for b in &words[i + 1..] {
                let ([al, at, ar, ab], [bl, bt, br, bb]) = (room(a), room(b));
                assert!(ar <= bl || br <= al || ab <= bt || bb <= at, "{what}: {a:?} on {b:?}");
            }
            for b in shapes.iter().filter(|s| matches!(s, Shape::Fill { .. } | Shape::Line { .. } | Shape::StaffLine { .. })) {
                let ([al, at, ar, ab], [bl, bt, br, bb]) = (room(a), room(b));
                assert!(ar <= bl || br <= al || ab <= bt || bb <= at, "{what}: {a:?} on {b:?}");
            }
        }
    }

    /// Which of the choices says `text`; it must be offered.
    pub(super) fn choose(choices: &[Choice], text: &str) -> usize {
        choices.iter().position(|c| c.text == text && c.offered).unwrap_or_else(|| panic!("{text} in {choices:?}"))
    }

    /// The keys with a dot, in semitones from `lowest`, found by where they are drawn.
    pub(super) fn marked_keys(picture: &Picture, lowest: Note) -> Vec<i32> {
        let shapes = || picture.parts.iter().flat_map(|p| &p.shapes);
        let mut keys: Vec<_> = shapes().filter_map(|s| match *s {
            Shape::PianoKey { x, w, black, .. } => Some((x + w / 2.0, black)),
            _ => None,
        }).collect();
        keys.sort_by(|a, b| a.0.total_cmp(&b.0));
        // From left to right every key is a semitone more, and the first one is a Đô.
        assert_eq!(keys.iter().take(5).map(|k| k.1).collect::<Vec<_>>(), [false, true, false, true, false]);
        let mut dots: Vec<_> = shapes().filter_map(|s| match *s {
            Shape::Mark { cx, .. } => Some(keys.iter().position(|k| (k.0 - cx).abs() < 0.01).unwrap() as i32),
            _ => None,
        }).collect();
        dots.sort();
        let first = pitch(lowest).midi().rem_euclid(12);
        dots.iter().map(|d| d - first).collect()
    }

    #[test]
    fn the_piano_has_its_black_keys_between_the_right_white_ones() {
        // From Đô: 0 2 4 5 7 9 11 are white.
        let keys = Piano { first: 28, whites: 14, height: 90.0 }.keys();
        assert_eq!(keys.iter().map(|k| k.0).collect::<Vec<_>>(), (60..84).collect::<Vec<_>>());
        let white: Vec<_> = keys.iter().filter(|k| !k.2).map(|k| k.0 - 60).collect();
        assert_eq!(white, [0, 2, 4, 5, 7, 9, 11, 12, 14, 16, 17, 19, 21, 23]);
        assert!(keys.windows(2).all(|k| k[0].1 < k[1].1));
    }
}
