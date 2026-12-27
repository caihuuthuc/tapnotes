//! The piano with notes marked on its keys.

use super::{Drawing, Shape};
use crate::lesson::{Pitch, SEMITONES, Step};

/// Room beside the keyboard for a name under an outer key.
const KEYS_X: f64 = 12.0;
const PIANO_KEY_WIDTH: f64 = 14.0;
const NAME_SIZE: f64 = 10.0;
/// Room for the widest name, "Sol♯".
const NAME_WIDTH: f64 = 25.0;
/// The lines names stand on: the usual ones, small ones, and small ones of black keys.
const NAMES_Y: f64 = 73.0;
const SMALL_NAMES_Y: f64 = 71.0;
const BLACK_NAMES_Y: f64 = 80.0;
/// From a line of names down to "Đô giữa".
const UNDER_NAMES: f64 = 12.0;

fn black(key: i32) -> bool {
    !SEMITONES.contains(&(key % 12))
}

/// The middle of a key, counted from the first one; a black one stands over the gap between its neighbours.
fn key_middle(key: i32) -> f64 {
    let whites = key / 12 * 7 + SEMITONES.iter().filter(|&&w| w < key % 12).count() as i32;
    KEYS_X + PIANO_KEY_WIDTH * (whites as f64 + if black(key) { 0.0 } else { 0.5 })
}

/// Two octaves of piano keys from the C at or below the first of `notes`, which all are marked,
/// and where the key of each of them has its middle.
fn piano(notes: &[Pitch]) -> (Vec<Shape>, Vec<f64>) {
    piano_from((notes[0].octave as i32 + 1) * 12, 2, notes)
}

/// `piano` with `octaves` from the C with the MIDI number `first`.
fn piano_from(first: i32, octaves: i32, notes: &[Pitch]) -> (Vec<Shape>, Vec<f64>) {
    let marked: Vec<i32> = notes.iter().map(|p| p.midi() - first).collect();
    let mut shapes = Vec::new();
    for is_black in [false, true] {
        let (w, h) = if is_black { (9.0, 37.0) } else { (PIANO_KEY_WIDTH, 60.0) };
        for key in (0..12 * octaves).filter(|&k| black(k) == is_black) {
            let (on, middle) = (marked.contains(&key), key_middle(key));
            shapes.push(Shape::PianoKey { x: middle - w / 2.0, y: 1.0, w, h, black: is_black, on, midi: first + key });
            if on {
                shapes.push(Shape::Mark { cx: middle, cy: h - 6.0, r: 2.8 });
            }
        }
    }
    (shapes, marked.into_iter().map(key_middle).collect())
}

fn piano_drawing(shapes: Vec<Shape>) -> Drawing {
    Drawing { shapes, width: 2.0 * KEYS_X + 14.0 * PIANO_KEY_WIDTH, height: 77.0 }
}

/// The piano with the notes marked and named underneath, from low to high. The highest is less than
/// two octaves above the C at or below the lowest.
pub fn keyboard(notes: &[Pitch]) -> Drawing {
    let (mut shapes, at) = piano(notes);
    shapes.extend(names_apart(&at, notes));
    piano_drawing(shapes)
}

/// The names of the keys of `notes`, whose middles are `at`. Those of keys close together move apart, as far to the
/// left as to the right.
fn names_apart(at: &[f64], notes: &[Pitch]) -> Vec<Shape> {
    let mut named: Vec<(f64, Pitch)> = at.iter().copied().zip(notes.iter().copied()).collect();
    named.dedup_by_key(|n| n.1.midi());
    let mut pushed = 0.0;
    for i in 1..named.len() {
        let push = (named[i - 1].0 + NAME_WIDTH - named[i].0).max(0.0);
        named[i].0 += push;
        pushed += push;
    }
    let back = pushed / named.len() as f64;
    let name = |(x, p)| Shape::Text { x: x - back, y: NAMES_Y, size: NAME_SIZE, text: key_name(p) };
    named.into_iter().map(name).collect()
}

/// "Fa♯", without the octave.
pub(crate) fn key_name(p: Pitch) -> String {
    p.name_vi().trim_end_matches(|c: char| c.is_ascii_digit()).to_string()
}

/// `keyboard` for white keys next to each other: the names are small, each right under its key.
pub fn neighbours_keyboard(notes: &[Pitch]) -> Drawing {
    let (mut shapes, at) = piano(notes);
    shapes.extend(small_names(&at, notes));
    piano_drawing(shapes)
}

/// Those of black keys stand in a line of their own: only keys of one colour are far enough apart.
fn small_names(at: &[f64], notes: &[Pitch]) -> Vec<Shape> {
    let y = |p: Pitch| if black(p.midi().rem_euclid(12)) { BLACK_NAMES_Y } else { SMALL_NAMES_Y };
    let name = |(&x, &p): (&f64, &Pitch)| Shape::Text { x, y: y(p), size: 7.5, text: key_name(p) };
    at.iter().zip(notes).map(name).collect()
}

/// What stands under the keys of a `lecture_keyboard`.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Under {
    Names,
    /// As in `steps_keyboard`.
    Steps,
    /// Not even the name of middle C, for who does not know it yet.
    Nothing,
}

/// Three octaves from the C below middle C, or from the one below that for a lower note, with the name of middle C under
/// it, unless `under` is `Nothing`. The keys of `notes`, from low to high, are tinted, with the finger that plays them if it is given.
pub(crate) fn lecture_keyboard(notes: &[(Pitch, Option<u8>)], under: Under) -> Drawing {
    const OCTAVES: i32 = 3;
    let pitches: Vec<Pitch> = notes.iter().map(|n| n.0).collect();
    let is_black = |p: Pitch| black(p.midi() % 12);
    let first = if pitches.first().is_some_and(|p| p.midi() < 48) { 36 } else { 48 };
    let (mut shapes, at) = piano_from(first, OCTAVES, &pitches);
    shapes.retain(|s| !matches!(s, Shape::Mark { .. }));
    for (&x, &(p, finger)) in at.iter().zip(notes) {
        let low = if is_black(p) { 34.0 } else { 57.0 };
        shapes.extend(finger.map(|finger| Shape::Text { x, y: low, size: 10.0, text: finger.to_string() }));
    }
    // Small names stand right under their keys, where larger ones would crowd or stand under another key.
    let neighbours = pitches.windows(2).any(|p| p[1].midi() - p[0].midi() <= 2);
    let wide = names_apart(&at, &pitches);
    let far = |(s, &key): (&Shape, &f64)| matches!(s, Shape::Text { x, .. } if (x - key).abs() > PIANO_KEY_WIDTH / 2.0);
    let small = neighbours && !pitches.iter().any(|&p| is_black(p)) || wide.iter().zip(&at).any(far);
    let written = match under {
        Under::Names if small => small_names(&at, &pitches),
        Under::Names => wide,
        Under::Steps => steps(&at, &pitches),
        Under::Nothing => Vec::new(),
    };
    let mut height = 62.0;
    if under != Under::Nothing {
        let middle_c = key_middle(60 - first);
        // Right under its key, or below what is written there.
        let near = |s: &Shape| match s {
            Shape::Text { x, y, .. } if (x - middle_c).abs() < 28.0 => Some(*y),
            _ => None,
        };
        let taken = written.iter().filter_map(near).reduce(f64::max);
        let y = taken.map_or(NAMES_Y, |y| y.max(NAMES_Y) + UNDER_NAMES);
        shapes.push(Shape::Text { x: middle_c, y, size: 8.5, text: "Đô giữa".into() });
        height = written.iter().filter_map(|s| if let Shape::Text { y, .. } = s { Some(*y) } else { None }).fold(y, f64::max) + 5.0;
    }
    shapes.extend(written);
    Drawing { shapes, width: 2.0 * KEYS_X + 7.0 * OCTAVES as f64 * PIANO_KEY_WIDTH, height }
}

/// The 88 keys of a whole piano. Those of every Đô are tinted and have their symbols underneath, and middle C its name.
pub(crate) fn whole_keyboard() -> Drawing {
    const LOWEST: i32 = 21;
    const HIGHEST: i32 = 108;
    /// The C below the lowest key, and the white keys between them.
    const FIRST: i32 = 12;
    const LEFT_OUT: f64 = 5.0;
    /// Smaller than those of `piano`, so that all of them are in sight.
    const SCALE: f64 = 8.0 / PIANO_KEY_WIDTH;
    let notes: Vec<Pitch> = (1..=8).map(|octave| Pitch { step: Step::C, octave, alter: 0 }).collect();
    let (keys, at) = piano_from(FIRST, 9, &notes);
    let place = |x: f64| KEYS_X + (x - KEYS_X - LEFT_OUT * PIANO_KEY_WIDTH) * SCALE;
    let mut shapes: Vec<Shape> = keys.into_iter().filter_map(|s| match s {
        Shape::PianoKey { x, y, w, h, black, on, midi } if (LOWEST..=HIGHEST).contains(&midi) => {
            Some(Shape::PianoKey { x: place(x), y, w: w * SCALE, h: h * SCALE, black, on, midi })
        }
        _ => None,
    }).collect();
    for (x, p) in at.into_iter().zip(&notes) {
        shapes.push(Shape::Text { x: place(x), y: 48.0, size: 11.0, text: format!("C{}", p.octave) });
        if p.octave == 4 {
            shapes.push(Shape::Text { x: place(x), y: 61.0, size: 11.0, text: "Đô giữa".into() });
        }
    }
    Drawing { shapes, width: 2.0 * KEYS_X + 52.0 * PIANO_KEY_WIDTH * SCALE, height: 66.0 }
}

/// How far two neighbours of a scale are apart, in whole steps.
pub(crate) fn step_text(low: Pitch, high: Pitch) -> &'static str {
    match high.midi() - low.midi() {
        1 => "½",
        2 => "1",
        _ => "1½",
    }
}

/// The piano with the notes of a scale marked, rising by at most an octave, and between them the
/// size of each step.
pub fn steps_keyboard(notes: &[Pitch]) -> Drawing {
    let (mut shapes, at) = piano(notes);
    shapes.extend(steps(&at, notes));
    piano_drawing(shapes)
}

fn steps(at: &[f64], notes: &[Pitch]) -> Vec<Shape> {
    let step = |(x, p): (&[f64], &[Pitch])| {
        Shape::Text { x: (x[0] + x[1]) / 2.0, y: NAMES_Y, size: NAME_SIZE, text: step_text(p[0], p[1]).to_string() }
    };
    at.windows(2).zip(notes.windows(2)).map(step).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_keyboard_marks_the_two_keys_and_their_names_stay_apart() {
        use crate::lesson::Step::*;
        let at = |step, octave, alter| Pitch { step, octave, alter };
        let marks = |low, high| {
            let d = keyboard(&[low, high]);
            let blacks = d.shapes.iter().filter(|s| matches!(s, Shape::PianoKey { black: true, .. })).count();
            assert_eq!((d.shapes.iter().filter(|s| matches!(s, Shape::PianoKey { .. })).count(), blacks), (24, 10));
            let mut on: Vec<(i32, bool)> = d.shapes.iter().filter_map(|s| match *s {
                // Which half of which white key its middle is at.
                Shape::PianoKey { x, w, black, on: true, .. } => Some((((x + w / 2.0 - 12.0) / 7.0).round() as i32, black)),
                _ => None,
            }).collect();
            on.sort();
            let names: Vec<(f64, String)> = d.shapes.iter().filter_map(|s| match s {
                Shape::Text { x, text, .. } => Some((*x, text.clone())),
                _ => None,
            }).collect();
            assert!(names.iter().all(|n| n.0 >= 8.0 && n.0 <= d.width - 12.0), "{names:?}");
            assert!(names.windows(2).all(|n| n[1].0 - n[0].0 >= 25.0), "{names:?}");
            (on, names.into_iter().map(|n| n.1).collect::<Vec<_>>())
        };
        assert_eq!(marks(at(C, 4, 0), at(E, 4, 0)), (vec![(1, false), (5, false)], vec!["Đô".into(), "Mi".into()]));
        assert_eq!(marks(at(C, 4, 0), at(D, 4, -1)), (vec![(1, false), (2, true)], vec!["Đô".into(), "Rê♭".into()]));
        assert_eq!(marks(at(F, 3, 1), at(F, 4, 1)), (vec![(8, true), (22, true)], vec!["Fa♯".into(), "Fa♯".into()]));
        assert_eq!(marks(at(B, 4, 0), at(B, 5, 0)), (vec![(13, false), (27, false)], vec!["Si".into(), "Si".into()]));
        assert_eq!(marks(at(G, 4, 0), at(G, 4, 0)), (vec![(9, false)], vec!["Sol".into()]));
    }

    #[test]
    fn the_names_under_a_chord_stay_apart_and_beside_their_keys() {
        for low in 0..12 {
            for steps in [[3, 6, 9], [4, 7, 10], [4, 8, 8]] {
                let midi = [60 + low, 60 + low + steps[0], 60 + low + steps[1], 60 + low + steps[2]];
                let at = |midi: i32| {
                    let all = (28..45).flat_map(|d| [0, 1].map(|sign| Pitch::from_diatonic(d, sign)));
                    all.into_iter().find(|p| p.midi() == midi).unwrap()
                };
                let d = keyboard(&midi.map(at));
                let names: Vec<f64> = d.shapes.iter().filter_map(|s| match s {
                    Shape::Text { x, .. } => Some(*x),
                    _ => None,
                }).collect();
                let mut keys: Vec<f64> = d.shapes.iter().filter_map(|s| match s {
                    Shape::Mark { cx, .. } => Some(*cx),
                    _ => None,
                }).collect();
                keys.sort_by(f64::total_cmp);
                assert_eq!((names.len(), keys.len()), if steps[1] == steps[2] { (3, 3) } else { (4, 4) });
                assert!(names.windows(2).all(|n| n[1] - n[0] >= 24.99), "{low} {names:?}");
                assert!(names.iter().zip(&keys).all(|(n, k)| (n - k).abs() <= 12.0), "{low} {names:?} {keys:?}");
                assert!(names[0] >= 8.0 && names[names.len() - 1] <= d.width - 12.0, "{low} {names:?}");
            }
        }
    }

    #[test]
    fn a_whole_piano_has_88_keys_and_a_symbol_under_every_c() {
        let d = whole_keyboard();
        let mut keys: Vec<(f64, i32, bool)> = d.shapes.iter().filter_map(|s| match *s {
            Shape::PianoKey { x, w, midi, on, .. } => Some((x + w / 2.0, midi, on)),
            _ => None,
        }).collect();
        keys.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert_eq!(keys.iter().map(|k| k.1).collect::<Vec<_>>(), (21..=108).collect::<Vec<_>>());
        assert!(keys[0].0 > KEYS_X && keys[87].0 < d.width - KEYS_X);
        let symbols: Vec<(f64, &str)> = d.shapes.iter().filter_map(|s| match s {
            Shape::Text { x, text, .. } if text != "Đô giữa" => Some((*x, text.as_str())),
            _ => None,
        }).collect();
        let on: Vec<_> = keys.iter().filter(|k| k.2).collect();
        assert_eq!(on.iter().map(|k| k.1).collect::<Vec<_>>(), [24, 36, 48, 60, 72, 84, 96, 108]);
        assert_eq!(symbols.iter().map(|s| s.1).collect::<Vec<_>>(), ["C1", "C2", "C3", "C4", "C5", "C6", "C7", "C8"]);
        assert!(symbols.iter().zip(on).all(|(s, k)| s.0 == k.0));
    }

    #[test]
    fn the_keyboard_of_a_scale_tells_whole_from_half_steps() {
        use crate::lesson::Step::*;
        let at = |step, octave, alter| Pitch { step, octave, alter };
        let a_minor = [at(A, 4, 0), at(B, 4, 0), at(C, 5, 0), at(D, 5, 0), at(E, 5, 0), at(F, 5, 0), at(G, 5, 1), at(A, 5, 0)];
        let d = steps_keyboard(&a_minor);
        let on = d.shapes.iter().filter(|s| matches!(s, Shape::PianoKey { on: true, .. })).count();
        let steps: Vec<_> = d.shapes.iter().filter_map(|s| match s {
            Shape::Text { x, text, .. } => Some((*x, text.as_str())),
            _ => None,
        }).collect();
        assert_eq!(on, 8);
        assert_eq!(steps.iter().map(|s| s.1).collect::<Vec<_>>(), ["1", "½", "1", "1", "½", "1½", "½"]);
        assert!(steps.windows(2).all(|s| s[1].0 - s[0].0 >= 10.0), "{steps:?}");
    }
}
