//! The neck of the guitar (cần đàn), the diagrams of its chords and how they are strummed.

use super::{Drawing, Shape, line, stroke};
use crate::clock::TICKS_PER_QUARTER;
use crate::guitar::{ChordShape, FRETS, Fret, STRINGS};
use crate::lesson::Pitch;
use crate::view::key_name;

/// The first string, and from one string to the next.
const TOP: f64 = 14.0;
const STRING_GAP: f64 = 20.0;
/// The open strings stand between their names and the nut.
const OPEN_X: f64 = 26.0;
const NUT_X: f64 = 50.0;

fn string_y(string: u8) -> f64 {
    TOP + (string - 1) as f64 * STRING_GAP
}

/// The lower strings are thicker.
fn string_width(string: u8) -> f64 {
    0.8 + 0.3 * string as f64
}

/// Words with their middle at `y`.
fn middle(x: f64, y: f64, size: f64, text: String) -> Shape {
    Shape::Text { x, y: y + size * 0.36, size, text }
}

/// The neck as the player sees it when looking down at it: the first string on top, the nut on the left. It shows the
/// open strings and the frets `from..=to`. `marks` are lit places with what is written on them; `capo` is the fret one
/// is put at: the places are then those behind it, counted from it, while the numbers underneath stay those of the head.
pub(crate) fn neck(from: u8, to: u8, marks: &[(Fret, String)], capo: Option<u8>) -> Drawing {
    neck_with(from, to, marks, capo, key_name)
}

/// `neck` with the strings called as `name` says.
pub(crate) fn neck_with(
    from: u8,
    to: u8,
    marks: &[(Fret, String)],
    capo: Option<u8>,
    name: impl Fn(Pitch) -> String,
) -> Drawing {
    debug_assert!(1 <= from && from <= to && to <= FRETS);
    let count = (to - from + 1) as f64;
    let width = (240.0 / count).clamp(24.0, 44.0);
    let end = NUT_X + count * width;
    let bottom = string_y(STRINGS);
    let mut shapes = Vec::new();
    for string in 1..=STRINGS {
        let y = string_y(string);
        let name = name(Fret { string, fret: 0 }.written());
        shapes.push(middle(12.0, y, 8.5, format!("{string} {name}")));
        shapes.push(Shape::StaffLine { x1: NUT_X, x2: end, y, width: string_width(string) });
    }
    // To the outer edges of the outer strings, so that the corners are square.
    let (top_edge, bottom_edge) = (TOP - string_width(1) / 2.0, bottom + string_width(STRINGS) / 2.0);
    for i in 0..=to - from + 1 {
        let x = NUT_X + i as f64 * width;
        shapes.push(line(x, top_edge, x, bottom_edge, if i == 0 && from == 1 { 4.0 } else { 0.8 }));
    }
    let left = |fret: u8| NUT_X + (fret - from) as f64 * width;
    if let Some(fret) = capo {
        let x = left(fret) + width / 2.0;
        shapes.push(stroke(&format!("M0,0V{}", bottom - TOP + 8.0), x, TOP - 4.0, 8.0));
    }
    for string in 1..=STRINGS {
        let capo = capo.unwrap_or(0);
        for fret in std::iter::once(0).chain(from.max(capo + 1)..=to) {
            let at = Fret { string, fret: fret.saturating_sub(capo) };
            let (x, w) = if fret == 0 { (OPEN_X, NUT_X - OPEN_X - 3.0) } else { (left(fret), width) };
            let y = string_y(string);
            let mark = marks.iter().find(|m| m.0 == at);
            shapes.push(Shape::Fret { x, y: y - STRING_GAP / 2.0, w, h: STRING_GAP, on: mark.is_some(), at });
            if let Some((_, text)) = mark {
                shapes.push(middle(x + w / 2.0, y, if text.chars().count() > 1 { 7.5 } else { 10.0 }, text.clone()));
            }
        }
    }
    for fret in from..=to {
        shapes.push(Shape::Text { x: left(fret) + width / 2.0, y: bottom + 23.0, size: 9.0, text: fret.to_string() });
    }
    Drawing { shapes, width: end + 6.0, height: bottom + 28.0 }
}

/// How `shape` is held: the strings upright, the lowest on the left, the nut on top. A string with × is not struck, one
/// with a ring is open; a number is the finger. Beside a shape higher up stands the number of its first fret.
pub(crate) fn diagram(shape: &ChordShape) -> Drawing {
    diagram_under(shape, shape.name.replace('b', "♭"))
}

/// `diagram` with something else over it than the name.
pub(crate) fn diagram_under(shape: &ChordShape, title: String) -> Drawing {
    const GAP: f64 = 15.0;
    const ROW: f64 = 20.0;
    const ROWS: u8 = 4;
    const NUT: f64 = 38.0;
    const LINE: f64 = 0.8;
    let x = |string: u8| 20.0 + (STRINGS - string) as f64 * GAP;
    let highest = shape.notes.iter().map(|n| n.0.fret).max().unwrap_or(0);
    let lowest = shape.notes.iter().map(|n| n.0.fret).filter(|&f| f > 0).min().unwrap_or(1);
    let first = if highest <= ROWS { 1 } else { lowest };
    let y = |fret: u8| NUT + ((fret - first) as f64 + 0.5) * ROW;
    let bottom = NUT + ROWS as f64 * ROW;
    let mut shapes = vec![Shape::Text { x: (x(6) + x(1)) / 2.0, y: 14.0, size: 14.0, text: title }];
    shapes.extend((1..=STRINGS).map(|s| line(x(s), NUT, x(s), bottom, LINE)));
    shapes.extend((0..=ROWS).map(|i| {
        let y = NUT + i as f64 * ROW;
        line(x(6) - LINE / 2.0, y, x(1) + LINE / 2.0, y, if i == 0 && first == 1 { 3.0 } else { LINE })
    }));
    if first > 1 {
        shapes.push(middle(x(1) + 14.0, y(first), 10.0, first.to_string()));
    }
    if let Some((fret, low, high)) = shape.barre() {
        shapes.push(line(x(low), y(fret), x(high), y(fret), 6.0));
    }
    for string in 1..=STRINGS {
        let Some(&(at, finger)) = shape.notes.iter().find(|n| n.0.string == string) else {
            shapes.push(middle(x(string), 28.0, 11.0, "×".into()));
            continue;
        };
        let (top, h) = if at.fret == 0 { (21.0, 14.0) } else { (y(at.fret) - ROW / 2.0, ROW) };
        shapes.push(Shape::Fret { x: x(string) - GAP / 2.0, y: top, w: GAP, h, on: true, at });
        if finger > 0 {
            shapes.push(middle(x(string), y(at.fret), 10.0, finger.to_string()));
        }
    }
    Drawing { shapes, width: x(1) + 22.0, height: bottom + 5.0 }
}

/// Strokes of the right hand, each with the tick it falls on and whether it goes down, over the Counts of `bars` bars
/// of `beats`. A chord stands over the tick it starts at.
pub(crate) fn strokes(beats: u32, bars: u32, strokes: &[(u32, bool)], chords: &[(u32, String)]) -> Drawing {
    const EIGHTH: u32 = TICKS_PER_QUARTER / 2;
    const GAP: f64 = 21.0;
    const COUNTS_Y: f64 = 70.0;
    let bar = beats * TICKS_PER_QUARTER;
    let x = |tick: u32| 16.0 + (tick / EIGHTH) as f64 * GAP + (tick / bar) as f64 * 8.0;
    let mut shapes = Vec::new();
    for tick in (0..bars * bar).step_by(EIGHTH as usize) {
        let on_beat = tick % TICKS_PER_QUARTER == 0;
        let text = if on_beat { (tick % bar / TICKS_PER_QUARTER + 1).to_string() } else { "và".into() };
        shapes.push(Shape::Text { x: x(tick), y: COUNTS_Y, size: if on_beat { 12.0 } else { 9.0 }, text });
    }
    for bar_line in (1..=bars).map(|i| i * bar) {
        let x = x(bar_line) - GAP / 2.0 - 4.0;
        shapes.push(line(x, 22.0, x, 54.0, 1.0));
    }
    for &(tick, down) in strokes {
        let (tip, dy) = if down { (54.0, -6.0) } else { (22.0, 6.0) };
        shapes.push(line(x(tick), 22.0, x(tick), 54.0, 1.8));
        shapes.push(stroke(&format!("M-5,{dy}L0,0L5,{dy}"), x(tick), tip, 1.8));
    }
    let chord = |(tick, name): &(u32, String)| Shape::Text { x: x(*tick), y: 14.0, size: 13.0, text: name.clone() };
    shapes.extend(chords.iter().map(chord));
    Drawing { shapes, width: x(bars * bar) - GAP / 2.0 + 4.0, height: COUNTS_Y + 5.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frets(d: &Drawing) -> Vec<(Fret, bool, f64, f64)> {
        d.shapes.iter().filter_map(|s| match *s {
            Shape::Fret { x, y, w, h, on, at } => Some((at, on, x + w / 2.0, y + h / 2.0)),
            _ => None,
        }).collect()
    }

    #[test]
    fn a_neck_has_every_place_once_with_higher_notes_further_right_and_up() {
        for (from, to) in [(1, 4), (1, 12), (5, 8)] {
            let marked = Fret { string: 2, fret: to };
            let d = neck(from, to, &[(marked, "4".into())], None);
            let places = frets(&d);
            assert_eq!(places.len(), 6 * (to - from + 2) as usize);
            assert_eq!(places.iter().filter(|p| p.1).map(|p| p.0).collect::<Vec<_>>(), [marked]);
            for (a, b) in places.iter().flat_map(|a| places.iter().map(move |b| (a, b))) {
                if a.0.string == b.0.string && a.0.fret < b.0.fret {
                    assert!(a.2 < b.2 && a.3 == b.3);
                }
                if a.0.fret == b.0.fret && a.0.string < b.0.string {
                    assert!(a.2 == b.2 && a.3 < b.3);
                }
            }
            assert!(d.shapes.iter().any(|s| matches!(s, Shape::Text { x, y, text, .. }
                if text == "4" && places.iter().any(|p| p.0 == marked && p.2 == *x && (p.3 - y).abs() < 5.0))));
        }
    }

    #[test]
    fn the_nut_and_the_frets_end_at_the_outer_edges_of_the_strings() {
        let d = neck(1, 4, &[], None);
        let edges = d.shapes.iter().filter_map(|s| match *s {
            Shape::StaffLine { y, width, .. } => Some((y - width / 2.0, y + width / 2.0)),
            _ => None,
        });
        let (top, bottom) = edges.fold((f64::MAX, f64::MIN), |a, e| (a.0.min(e.0), a.1.max(e.1)));
        let across: Vec<_> = d.shapes.iter().filter_map(|s| match *s {
            Shape::Line { y1, y2, .. } => Some((y1, y2)),
            _ => None,
        }).collect();
        assert_eq!(across, [(top, bottom); 5]);
    }

    #[test]
    fn a_diagram_shows_what_is_pressed_open_and_not_struck() {
        let texts = |d: &Drawing| d.shapes.iter().filter_map(|s| match s {
            Shape::Text { text, .. } => Some(text.clone()),
            _ => None,
        }).collect::<Vec<_>>();
        let c = diagram(&ChordShape::named("C"));
        assert_eq!(frets(&c).len(), 5);
        assert_eq!(texts(&c), ["C", "1", "2", "3", "×"]);
        // Higher up the first row has its number.
        assert_eq!(texts(&diagram(&ChordShape::named("A (chặn)")))[..2], ["A (chặn)", "5"]);
        assert_eq!(texts(&diagram(&ChordShape::named("Bb")))[0], "B♭");
    }

    #[test]
    fn a_stroke_stands_over_its_count() {
        let d = strokes(4, 2, &[(0, true), (18, false), (48, true)], &[(0, "Em".into()), (48, "Am".into())]);
        let at = |wanted: &str| d.shapes.iter().filter_map(|s| match s {
            Shape::Text { x, text, .. } if text == wanted => Some(*x),
            _ => None,
        }).collect::<Vec<_>>();
        let tips: Vec<(f64, f64)> = d.shapes.iter().filter_map(|s| match s {
            Shape::Stroke { x, y, .. } => Some((*x, *y)),
            _ => None,
        }).collect();
        assert_eq!(tips, [(at("1")[0], 54.0), (at("và")[1], 22.0), (at("1")[1], 54.0)]);
        assert_eq!((at("Em")[0], at("Am")[0]), (at("1")[0], at("1")[1]));
    }
}
