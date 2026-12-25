//! Drawing primitives: one hand's rhythm, one row per bar without staff or pitch; and notes on a staff
//! and a piano for the exercises.

use std::collections::BTreeSet;
use std::ops::Range;

use crate::lesson::{Hand, Lesson, Meter, Pitch};
use crate::notation::{beam_groups, elements, ledger_lines};
use crate::practice::{Grade, grade, offset_text};

pub const WIDTH: f64 = 300.0;
pub const ROW: f64 = 60.0;
/// Note heads sit this far below the top of their row.
const HEAD_Y: f64 = 45.0;
pub(crate) const STEM: f64 = 35.0;
pub(crate) const STEM_WIDTH: f64 = 1.4;
/// From the middle of a head to its stem.
pub(crate) const STEM_DX: f64 = 5.6;
/// The next bar starts to glide in this long before its first beat, so that it is halfway on the beat.
const LEAD_SECS: f64 = 0.25;
/// From the middle of one bar to the next.
const ROW_GAP: f64 = 66.0;
/// The view: the bar before, the current one, and the two after it, all the same size.
pub const VIEW_TOP: f64 = -106.0;
pub const VIEW: f64 = 268.0;
/// A row of the results: a bar with its marks underneath.
pub const MARKED_TOP: f64 = -8.0;
pub const MARKED_ROW: f64 = 84.0;
/// Baselines of the marks. Notes that stand close together take turns.
const MARK_YS: [f64; 2] = [62.0, 73.0];
const MARK_SIZE: f64 = 10.0;
/// Room for the widest mark, "−125".
const MARK_WIDTH: f64 = 26.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glyph {
    pub start: u32,
    pub ticks: u32,
    pub rest: bool,
    /// Joined to the glyph before it.
    pub tied: bool,
    pub bar: u32,
    pub x: f64,
}

/// Where a note stands that starts `tick` into the `ticks` a row shows.
fn across(tick: u32, ticks: u32) -> f64 {
    14.0 + tick as f64 / ticks as f64 * (WIDTH - 28.0)
}

pub fn layout(lesson: &Lesson, hand: Hand) -> Vec<Glyph> {
    let bar_ticks = lesson.bar_ticks();
    elements(lesson.hand(hand))
        .into_iter()
        .map(|el| Glyph {
            start: el.tick,
            ticks: el.ticks,
            rest: el.pitch.is_none(),
            tied: el.tied,
            bar: el.tick / bar_ticks,
            x: across(el.tick % bar_ticks, bar_ticks),
        })
        .collect()
}

/// Notes joined by a beam, as `beam_groups` of the hand finds them.
#[derive(Clone, Debug, PartialEq)]
pub struct Beam {
    pub bar: u32,
    /// The pitched notes of the group; with two or more they lose their flags.
    pub notes: Vec<usize>,
    /// `(x1, x2, below)`: from stem to stem, `below` under the stem tips.
    pub lines: Vec<(f64, f64, f64)>,
    /// Where the "3" of a triplet stands.
    pub triplet: Option<f64>,
}

pub fn beams(lesson: &Lesson, hand: Hand, glyphs: &[Glyph]) -> Vec<Beam> {
    let items = lesson.hand(hand);
    let els = elements(items);
    beam_groups(items, lesson.meter())
        .into_iter()
        .map(|g| {
            let notes: Vec<usize> = g.iter().copied().filter(|&i| !glyphs[i].rest).collect();
            let stem = |i: usize| glyphs[i].x + STEM_DX;
            let mut lines = Vec::new();
            if notes.len() >= 2 {
                lines.push((stem(notes[0]), stem(notes[notes.len() - 1]), 0.0));
                // Second beam between sixteenths, a stub for a sixteenth next to a longer note.
                let short = |i: usize| glyphs[i].ticks <= 3;
                for (k, &i) in notes.iter().enumerate().filter(|&(_, &i)| short(i)) {
                    let next = notes.get(k + 1).copied().filter(|&j| short(j));
                    let prev = k.checked_sub(1).map(|k| notes[k]).filter(|&j| short(j));
                    match (prev, next) {
                        (_, Some(j)) => lines.push((stem(i), stem(j), 8.0)),
                        (None, None) => {
                            let dir = if k == 0 { 1.0 } else { -1.0 };
                            lines.push((stem(i), stem(i) + dir * 10.0, 8.0));
                        }
                        _ => {}
                    }
                }
            }
            let (first, last) = (g[0], g[g.len() - 1]);
            Beam {
                bar: glyphs[first].bar,
                notes,
                lines,
                triplet: els[first].dur.is_none().then(|| (glyphs[first].x + glyphs[last].x) / 2.0),
            }
        })
        .collect()
}

/// The bar to show in the middle. `tick` is what is being heard, `None` when nothing is.
pub fn current_bar(tick: Option<f64>, bpm: f64, meter: Meter, bars: u32) -> u32 {
    let Some(tick) = tick else { return 0 };
    let lead = LEAD_SECS * bpm / 60.0 * meter.beat_ticks() as f64;
    (((tick + lead) / meter.bar_ticks() as f64) as u32).min(bars.saturating_sub(1))
}

/// How a bar is shown. `y` is its middle, from the middle of the current one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub y: f64,
    pub opacity: f64,
}

/// `place` is 0 for the current bar, 1 for the next one and -1 for the one before.
pub fn look(place: i64) -> Look {
    let opacity = match place {
        -1 => 0.55,
        0 => 1.0,
        1 => 0.75,
        2 => 0.39,
        _ => 0.0,
    };
    Look { y: place.clamp(-2, 3) as f64 * ROW_GAP, opacity }
}

/// The drawing of `staff`.
pub const STAFF_WIDTH: f64 = 130.0;
pub const STAFF_HEIGHT: f64 = 100.0;
/// The bottom line.
pub(crate) const STAFF_Y: f64 = 70.0;

// Clefs, heads and flags are the outlines of desktop/src/draw/glyph.rs, one unit being a tenth of a staff space.
const HEAD: &str = "M-6.3,1.8C-6.3,-4.5 6.3,-8.5 6.3,-1.8C6.3,4.5 -6.3,8.5 -6.3,1.8Z";
const HALF_HOLE: &str = "M-5,3.1C-3.7,5.6 6.3,-0.6 5,-3.1C3.7,-5.6 -6.3,0.6 -5,3.1Z";
const WHOLE: &str = "M-8.5,0a8.5,5.2 0 1,0 17,0a8.5,5.2 0 1,0 -17,0Z\
    M-4,-1C-5,-6.2 3,-4.1 4,1C5,6.2 -3,4.1 -4,-1Z";
/// As `WHOLE`, but a little lower than a staff space, so that the notes of a chord do not overlap.
const CHORD_WHOLE: &str = "M-8.5,0a8.5,4.9 0 1,0 17,0a8.5,4.9 0 1,0 -17,0Z\
    M-4,-1C-5,-6.2 3,-4.1 4,1C5,6.2 -3,4.1 -4,-1Z";
const FLAG: &str = "M-0.7,0L0.7,0C1.5,8 14,10 7,23L6,22.6C10,12 3.5,11 -0.7,7Z";
const DOUBLE_FLAG: &str = "M-0.7,0L0.7,0C1.5,6 12,7 9,17C11,21 9,25 7,28L6,27.6C11,18 3.5,17 -0.7,14L-0.7,8\
    C1,11 5,12 8,15.5C8,10 3,9 -0.7,6Z";

const TREBLE: &str = "M-3,5C-13,-1 -4,-14 6,-8C17,-1 10,12 -1,11C-12,10 -18,-2 -10,-14C-5,-22 11,-32 6,-44\
    C-1,-39 -2,-30 0,-20L7,15C10,31 -10,28 -8,18C-7,12 1,14 0,19C-0.5,22 -3,23 -5,22C-1,27 7.5,25 5.5,15\
    L-1.5,-20C-4,-32 -5,-44 5,-51C16,-37 6,-23 -3,-15C-17,-3 -10,9 -1,9.5C10,10 12,-4 2,-4.5C-3,-5 -7,0 -2.5,4.2Z";
const BASS: &str = "M-12,23C6,14 6,-9 -3,-9C-7,-9 -10,-6 -10.5,-3C-5,-7 0,1 -6,4\
    C-15,7 -15,-10.5 -3,-10.5C14,-10.5 13,14 -11.5,24Z";
const SHARP: &str = "M-2.1,-7H-1.2V8.3H-2.1ZM1.2,-8.3H2.1V7H1.2ZM-3.6,-2.5L3.6,-4.8V-2.4L-3.6,-0.1Z\
    M-3.6,2.4L3.6,0.1V2.5L-3.6,4.8Z";
const FLAT: &str = "M-2.9,-13.2H-1.9V-1.5C0,-3.8 3.5,-3.2 2.9,-0.3C2.4,2 -0.6,3.8 -2.9,5Z\
    M-1.9,-0.3V2.9C0,1.8 1.2,0.6 1.2,-0.9C1.2,-2.3 -0.9,-2.1 -1.9,-0.3Z";
const NATURAL: &str = "M-2.7,-9H-1.8V4.4H-2.7ZM1.8,-4.4H2.7V9H1.8ZM-2.7,-2.4L2.7,-4.4V-2L-2.7,0Z\
    M-2.7,2L2.7,0V2.4L-2.7,4.4Z";
/// Where a key signature puts its signs, in steps above the bottom line of the treble staff.
const KEY_SHARPS: [i32; 7] = [8, 5, 9, 6, 3, 7, 4];
const KEY_FLATS: [i32; 7] = [4, 7, 3, 6, 2, 5, 1];

/// The flags of a stem that points down.
const FLAG_DOWN: &str = "M-0.7,0L0.7,0C1.5,-8 14,-10 7,-23L6,-22.6C10,-12 3.5,-11 -0.7,-7Z";
const DOUBLE_FLAG_DOWN: &str = "M-0.7,0L0.7,0C1.5,-6 12,-7 9,-17C11,-21 9,-25 7,-28L6,-27.6\
    C11,-18 3.5,-17 -0.7,-14L-0.7,-8C1,-11 5,-12 8,-15.5C8,-10 3,-9 -0.7,-6Z";

pub(crate) fn dotted(ticks: u32) -> bool {
    matches!(ticks, 36 | 18 | 9)
}

/// One thing to draw, in the coordinates of a bar's row, in the ink of its note.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// An SVG path filled non-zero, moved to `(x, y)`.
    Fill { d: String, x: f64, y: f64 },
    /// An SVG path stroked with round caps and joins, moved to `(x, y)`.
    Stroke { d: String, x: f64, y: f64, width: f64 },
    Line { x1: f64, y1: f64, x2: f64, y2: f64, width: f64 },
    /// A line of the staff: grey, so that the clef and the note stand out in front of it.
    StaffLine { x1: f64, x2: f64, y: f64, width: f64 },
    Rect { x: f64, y: f64, w: f64, h: f64 },
    Dot { cx: f64, cy: f64, r: f64 },
    /// A key of the piano, ink outlined; `on` tints it.
    PianoKey { x: f64, y: f64, w: f64, h: f64, black: bool, on: bool },
    /// A blue dot on a key.
    Mark { cx: f64, cy: f64, r: f64 },
    /// `size` units high, centred on `x`, its baseline at `y`.
    Text { x: f64, y: f64, size: f64, text: String },
}

/// Shapes with the space they are drawn in.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawing {
    pub shapes: Vec<Shape>,
    pub width: f64,
    pub height: f64,
}

/// A note or rest of a bar.
#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    /// The ticks it sounds in: `start..end`.
    pub start: u32,
    pub end: u32,
    pub rest: bool,
    /// On the first beat of its bar.
    pub downbeat: bool,
    /// How it was played; `None` for a rest, and outside the results.
    pub grade: Option<Grade>,
    pub shapes: Vec<Shape>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bar {
    pub notes: Vec<Note>,
    /// Beams, triplet numbers and ties, but for those drawn with a note by `marked_bars`.
    pub beams: Vec<Shape>,
}

pub(crate) fn dot(cx: f64, cy: f64, r: f64) -> Shape {
    Shape::Dot { cx, cy, r }
}

pub(crate) fn line(x1: f64, y1: f64, x2: f64, y2: f64, width: f64) -> Shape {
    Shape::Line { x1, y1, x2, y2, width }
}

fn block(x: f64, y: f64) -> Shape {
    Shape::Rect { x, y, w: 12.0, h: 5.0 }
}

pub(crate) fn fill(d: String, x: f64, y: f64) -> Shape {
    Shape::Fill { d, x, y }
}

pub(crate) fn stroke(d: &str, x: f64, y: f64, width: f64) -> Shape {
    Shape::Stroke { d: d.to_string(), x, y, width }
}

/// A rest as long as its bar is a whole rest in every meter.
pub(crate) fn rest_shape(g: Glyph, x: f64, cy: f64, bar_ticks: u32) -> Vec<Shape> {
    let ticks = if g.ticks == bar_ticks { 48 } else { g.ticks };
    let mut out = Vec::new();
    match ticks {
        // A whole rest hangs, a half rest sits.
        48.. => out.push(block(x - 6.0, cy - 10.0)),
        24..48 => out.push(block(x - 6.0, cy - 5.0)),
        12..24 => out.push(stroke(
            "M-2.5,-14L3.5,-6Q-1,-2 4,5Q-5,2 -1,13",
            x, cy, 2.6,
        )),
        _ => {
            // One hook for an eighth, two for a sixteenth.
            out.push(dot(x - 3.0, cy - 5.0, 2.6));
            out.push(stroke("M-3,-3Q1,-1 5,-7L-1,13", x, cy, 1.6));
            if ticks == 3 {
                out.push(dot(x - 5.0, cy + 3.0, 2.6));
                out.push(stroke("M-5,5Q-1,7 2.6,1", x, cy, 1.6));
            }
        }
    }
    if dotted(ticks) {
        out.push(dot(x + 13.0, cy - 5.0, 1.8));
    }
    out
}

/// The outline of a note head.
pub(crate) fn head(ticks: u32) -> String {
    match ticks {
        48.. => WHOLE.to_string(),
        24..48 => format!("{HEAD}{HALF_HOLE}"),
        _ => HEAD.to_string(),
    }
}

/// The outline of the flags of a note outside a beam, from the tip of its stem.
pub(crate) fn flag(ticks: u32, up: bool) -> Option<&'static str> {
    match ticks {
        3 => Some(if up { DOUBLE_FLAG } else { DOUBLE_FLAG_DOWN }),
        // A triplet note is written as an eighth.
        4 | 6 | 9 => Some(if up { FLAG } else { FLAG_DOWN }),
        _ => None,
    }
}

fn note_shape(g: Glyph, x: f64, cy: f64, flagged: bool) -> Vec<Shape> {
    let mut out = vec![fill(head(g.ticks), x, cy)];
    if dotted(g.ticks) {
        out.push(dot(x + 13.0, cy, 1.8));
    }
    if g.ticks < 48 {
        let (sx, tip) = (x + STEM_DX, cy - STEM);
        out.push(line(sx, cy - 1.6, sx, tip, STEM_WIDTH));
        if let Some(d) = flag(g.ticks, true).filter(|_| flagged) {
            out.push(fill(d.to_string(), sx, tip));
        }
    }
    out
}

/// The drawing of `beat_note`.
pub const BEAT_WIDTH: f64 = 24.0;
pub const BEAT_HEIGHT: f64 = 42.0;

/// The note BPM counts.
pub fn beat_note(meter: Meter) -> Vec<Shape> {
    let g = Glyph { start: 0, ticks: meter.beat_ticks(), rest: false, tied: false, bar: 0, x: 8.0 };
    note_shape(g, g.x, STEM + 1.0, false)
}

pub(crate) fn offset_y(offset: i32) -> f64 {
    step_y(STAFF_Y, offset)
}

/// Where a note stands `offset` steps above the bottom line, which is at `bottom`.
pub(crate) fn step_y(bottom: f64, offset: i32) -> f64 {
    bottom - offset as f64 * 5.0
}

pub(crate) fn sign_glyph(sign: i8) -> String {
    match sign {
        1.. => SHARP,
        0 => NATURAL,
        _ => FLAT,
    }
    .to_string()
}

/// The five lines and the clef.
pub(crate) fn empty_staff(hand: Hand, width: f64) -> Vec<Shape> {
    empty_staff_at(hand, width, STAFF_Y)
}

/// `empty_staff` with its bottom line at `bottom`.
pub(crate) fn empty_staff_at(hand: Hand, width: f64, bottom: f64) -> Vec<Shape> {
    let y = |offset| step_y(bottom, offset);
    let staff_line = |o| Shape::StaffLine { x1: 4.0, x2: width - 4.0, y: y(o), width: 0.8 };
    let mut out: Vec<Shape> = (0..=8).step_by(2).map(staff_line).collect();
    // The treble clef curls round the G line, the dots of the bass clef sit round the F line.
    match hand {
        Hand::Right => out.push(fill(TREBLE.to_string(), 24.0, y(2))),
        Hand::Left => {
            out.push(fill(BASS.to_string(), 24.0, y(6)));
            out.extend([-5.0, 5.0].map(|dy| dot(37.0, y(6) + dy, 1.9)));
        }
    }
    out
}

/// A sign as `staff` takes it, where 0 is none, as `whole_note` does, where `Some(0)` is a natural.
fn plain(sign: i8) -> Option<i8> {
    (sign != 0).then_some(sign)
}

pub(crate) fn whole_note(x: f64, offset: i32, ledgers: &[i32], sign: Option<i8>) -> Vec<Shape> {
    let y = offset_y(offset);
    let mut out = Vec::new();
    if let Some(sign) = sign {
        out.push(fill(sign_glyph(sign), x - 15.0, y));
    }
    out.extend(ledgers.iter().map(|&o| line(x - 13.0, offset_y(o), x + 13.0, offset_y(o), 0.8)));
    out.push(fill(WHOLE.to_string(), x, y));
    out
}

/// `key` is up to seven sharps, or flats when negative. Notes stand clear of four.
pub(crate) fn signature(hand: Hand, key: i8) -> impl Iterator<Item = Shape> {
    let places = if key > 0 { KEY_SHARPS } else { KEY_FLATS };
    // The bass staff has every name two steps lower.
    let down = if hand == Hand::Left { 2 } else { 0 };
    let signs = places.into_iter().take(key.unsigned_abs() as usize).enumerate();
    signs.map(move |(i, place)| fill(sign_glyph(key), 46.0 + i as f64 * 7.0, offset_y(place - down)))
}

/// One whole note, `offset` steps above the bottom line, on the staff of `hand` with its clef.
/// `key` is as in `signature`; `sign` is what stands before the note.
pub fn staff(hand: Hand, offset: i32, ledgers: &[i32], key: i8, sign: i8) -> Vec<Shape> {
    let mut out = empty_staff(hand, STAFF_WIDTH);
    out.extend(signature(hand, key));
    out.extend(whole_note(82.0, offset, ledgers, plain(sign)));
    out
}

/// The first note of `row`, clear of the widest signature, and from one note to the next.
const ROW_X: f64 = 84.0;
const NOTE_GAP: f64 = 30.0;

/// Whole notes one after the other under a key signature, or the signature alone. Each note is
/// `(offset, sign)`; the sign `Some(0)` is a natural. `labels` go under the notes, if there are any.
pub fn row(hand: Hand, key: i8, notes: &[(i32, Option<i8>)], labels: &[&str]) -> Drawing {
    let last = ROW_X + notes.len().saturating_sub(1) as f64 * NOTE_GAP;
    let width = STAFF_WIDTH.max(last + 20.0);
    let mut shapes = empty_staff(hand, width);
    shapes.extend(signature(hand, key));
    let x = |i: usize| ROW_X + i as f64 * NOTE_GAP;
    for (i, &(offset, sign)) in notes.iter().enumerate() {
        shapes.extend(whole_note(x(i), offset, &ledger_lines(offset), sign));
    }
    let label = |(i, text): (usize, &&str)| Shape::Text { x: x(i), y: 102.0, size: 11.0, text: text.to_string() };
    shapes.extend(labels.iter().enumerate().map(label));
    // A scale may start on a low B: its label needs more room than the staff has.
    let height = if labels.is_empty() { STAFF_HEIGHT } else { STAFF_HEIGHT + 4.0 };
    Drawing { shapes, width, height }
}

/// From one pair to the next.
const PAIR_GAP: f64 = 74.0;

/// Pairs of whole notes, each note `(offset, sign)` as in `staff`, with a label under each pair.
pub fn pairs(hand: Hand, pairs: &[([(i32, i8); 2], &str)]) -> Drawing {
    let width = STAFF_WIDTH + (pairs.len() - 1) as f64 * PAIR_GAP;
    let mut shapes = empty_staff(hand, width);
    for (i, (notes, label)) in pairs.iter().enumerate() {
        let x = 64.0 + i as f64 * PAIR_GAP;
        for (x, (offset, sign)) in [x, x + 34.0].into_iter().zip(*notes) {
            shapes.extend(whole_note(x, offset, &ledger_lines(offset), plain(sign)));
        }
        if !label.is_empty() {
            shapes.push(Shape::Text { x: x + 17.0, y: 97.0, size: 11.0, text: label.to_string() });
        }
    }
    Drawing { shapes, width, height: STAFF_HEIGHT }
}

/// The first chord of `chords`, whose signs stay clear of the widest signature, and from one to the next.
const CHORD_X: f64 = 97.0;
const CHORD_GAP: f64 = 54.0;
/// From a chord to the signs beside it, clear of its ledger lines, and to those that find no room there.
const CHORD_SIGN_X: [f64; 2] = [18.0, 26.5];
/// How many steps apart two signs, one above the other, no longer touch: a flat is tall.
fn sign_steps(above: i8, below: i8) -> i32 {
    if below < 0 && above >= 0 { 5 } else { 4 }
}

/// Steps above the bottom line, and the sign before the note as `row` takes it.
pub type StaffNote = (i32, Option<i8>);

/// Which notes of a chord stand to the right of the others, for each the steps above the bottom line, from low
/// to high: the upper one of two neighbours, whose heads would cover each other.
pub(crate) fn aside(offsets: &[i32]) -> Vec<bool> {
    let mut out: Vec<bool> = Vec::new();
    for (i, &offset) in offsets.iter().enumerate() {
        out.push(i > 0 && offset - offsets[i - 1] == 1 && !out[i - 1]);
    }
    out
}

/// The notes of a chord, from low to high, over each other at `x`: their ledger lines, and then each
/// note with its sign, from high to low.
pub(crate) fn chord(x: f64, notes: &[StaffNote]) -> (Vec<Shape>, Vec<Vec<Shape>>) {
    let ledgers: BTreeSet<i32> = notes.iter().flat_map(|&(offset, _)| ledger_lines(offset)).collect();
    let ledgers = ledgers.iter().map(|&o| line(x - 13.0, offset_y(o), x + 13.0, offset_y(o), 0.8)).collect();
    // The lowest sign of each column so far, from the top down.
    let mut lowest: [Option<(i32, i8)>; 2] = [None; 2];
    let aside = aside(&notes.iter().map(|n| n.0).collect::<Vec<_>>());
    let mut note = |(&(offset, sign), aside): (&StaffNote, bool)| {
        let mut out = Vec::new();
        if let Some(sign) = sign {
            let free = |l: &Option<(i32, i8)>| l.is_none_or(|(o, above)| o - offset >= sign_steps(above, sign));
            let column = lowest.iter().position(free).unwrap_or(1);
            lowest[column] = Some((offset, sign));
            out.push(fill(sign_glyph(sign), x - CHORD_SIGN_X[column], offset_y(offset)));
        }
        out.push(fill(CHORD_WHOLE.to_string(), if aside { x + 16.0 } else { x }, offset_y(offset)));
        out
    };
    (ledgers, notes.iter().zip(aside).rev().map(&mut note).collect())
}

/// Chords of whole notes one after the other under a key signature. The notes of each go from low to
/// high; a label goes under each chord.
pub fn chords(hand: Hand, key: i8, chords: &[(Vec<StaffNote>, &str)]) -> Drawing {
    let width = STAFF_WIDTH + chords.len().saturating_sub(1) as f64 * CHORD_GAP;
    let mut shapes = empty_staff(hand, width);
    shapes.extend(signature(hand, key));
    for (i, (notes, label)) in chords.iter().enumerate() {
        let x = CHORD_X + i as f64 * CHORD_GAP;
        let (ledgers, notes) = chord(x, notes);
        shapes.extend(ledgers);
        shapes.extend(notes.into_iter().flatten());
        if !label.is_empty() {
            shapes.push(Shape::Text { x, y: 98.0, size: 11.0, text: label.to_string() });
        }
    }
    Drawing { shapes, width, height: STAFF_HEIGHT }
}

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

/// Semitones above C of the white keys.
const WHITE: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];

fn black(key: i32) -> bool {
    !WHITE.contains(&(key % 12))
}

/// The middle of a key, counted from the first one; a black one stands over the gap between its neighbours.
fn key_middle(key: i32) -> f64 {
    let whites = key / 12 * 7 + WHITE.iter().filter(|&&w| w < key % 12).count() as i32;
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
            shapes.push(Shape::PianoKey { x: middle - w / 2.0, y: 1.0, w, h, black: is_black, on });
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

/// Three octaves from the C below middle C, which always stands in the same place with its name under
/// it, unless `under` is `Nothing`. The keys of `notes`, from low to high, are marked with the finger that plays them, or a dot.
pub(crate) fn lecture_keyboard(notes: &[(Pitch, Option<u8>)], under: Under) -> Drawing {
    const FIRST: i32 = 48;
    const OCTAVES: i32 = 3;
    let pitches: Vec<Pitch> = notes.iter().map(|n| n.0).collect();
    let is_black = |p: Pitch| black(p.midi() % 12);
    let (mut shapes, at) = piano_from(FIRST, OCTAVES, &pitches);
    shapes.retain(|s| !matches!(s, Shape::Mark { .. }));
    for (&x, &(p, finger)) in at.iter().zip(notes) {
        let low = if is_black(p) { 34.0 } else { 57.0 };
        shapes.push(match finger {
            Some(finger) => Shape::Text { x, y: low, size: 10.0, text: finger.to_string() },
            None => Shape::Mark { cx: x, cy: low - 3.0, r: 2.8 },
        });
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
        let middle_c = key_middle(60 - FIRST);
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

/// A tie under the heads from `x1` to `x2`. The ends across a barline stay low: the bars are
/// drawn one under the other, so each gets its half.
fn tie(x1: f64, x2: f64, from_head: bool, to_head: bool) -> Shape {
    let y = |head| if head { 0.0 } else { 4.0 };
    let dx = x2 - x1;
    let d = format!("M0,{}Q{},7 {dx},{}", y(from_head), dx / 2.0, y(to_head));
    stroke(&d, x1, HEAD_Y + 6.5, 1.4)
}

/// Beams, triplet numbers and ties, each with its bar and the notes of that bar it joins.
fn joins(glyphs: &[Glyph], beams: &[Beam]) -> Vec<(u32, Vec<usize>, Shape)> {
    let mut out = Vec::new();
    for beam in beams {
        let tip = HEAD_Y - STEM;
        for &(x1, x2, below) in &beam.lines {
            // From the middle of the stems to their outer edges.
            let edge = (STEM_WIDTH / 2.0).copysign(x2 - x1);
            out.push((beam.bar, beam.notes.clone(), line(x1 - edge, tip + below, x2 + edge, tip + below, 5.0)));
        }
        if let Some(x) = beam.triplet {
            let three = Shape::Text { x, y: tip - 5.0, size: 14.0, text: "3".to_string() };
            out.push((beam.bar, beam.notes.clone(), three));
        }
    }
    for (i, pair) in glyphs.windows(2).enumerate().filter(|(_, pair)| pair[1].tied) {
        let (from, to) = (pair[0], pair[1]);
        let (x1, x2) = (from.x + 3.0, to.x - 3.0);
        if from.bar == to.bar {
            out.push((to.bar, vec![i, i + 1], tie(x1, x2, true, true)));
        } else {
            out.push((from.bar, vec![i], tie(x1, WIDTH - 2.0, true, false)));
            out.push((to.bar, vec![i + 1], tie(0.0, x2, false, true)));
        }
    }
    out
}

/// Everything to draw for one hand, bar by bar.
pub fn bars(lesson: &Lesson, hand: Hand) -> Vec<Bar> {
    let glyphs = layout(lesson, hand);
    let beams = beams(lesson, hand, &glyphs);
    let mut out = vec![Bar::default(); lesson.bars as usize];
    for (i, g) in glyphs.iter().enumerate() {
        out[g.bar as usize].notes.push(ungraded(&glyphs, &beams, i, lesson.bar_ticks()));
    }
    for (bar, _, shape) in joins(&glyphs, &beams) {
        out[bar as usize].beams.push(shape);
    }
    out
}

fn ungraded(glyphs: &[Glyph], beams: &[Beam], i: usize, bar_ticks: u32) -> Note {
    let g = glyphs[i];
    let shapes = if g.rest {
        rest_shape(g, g.x, HEAD_Y - 15.0, bar_ticks)
    } else {
        let beamed = beams.iter().any(|b| b.notes.len() >= 2 && b.notes.contains(&i));
        note_shape(g, g.x, HEAD_Y, !beamed)
    };
    let downbeat = g.start.is_multiple_of(bar_ticks);
    Note { start: g.start, end: g.start + g.ticks, rest: g.rest, downbeat, grade: None, shapes }
}

/// Where `excerpt` puts what starts at `tick`.
pub fn excerpt_x(ticks: &Range<u32>, tick: u32) -> f64 {
    across(tick - ticks.start, ticks.end - ticks.start)
}

/// The notes of one hand that start in `ticks`, spread over the width of one bar, with a line
/// between bars. `ticks` cuts no beam and no tie.
pub fn excerpt(lesson: &Lesson, hand: Hand, ticks: Range<u32>) -> Bar {
    let mut glyphs = layout(lesson, hand);
    let shown: Vec<usize> = (0..glyphs.len()).filter(|&i| ticks.contains(&glyphs[i].start)).collect();
    for &i in &shown {
        glyphs[i].x = excerpt_x(&ticks, glyphs[i].start);
    }
    let beams = beams(lesson, hand, &glyphs);
    let notes = shown.iter().map(|&i| ungraded(&glyphs, &beams, i, lesson.bar_ticks())).collect();
    let joined = joins(&glyphs, &beams).into_iter().filter(|(_, notes, _)| notes.iter().all(|i| shown.contains(i)));
    let barlines = ticks.clone().skip(1).filter(|t| t % lesson.bar_ticks() == 0).map(|t| {
        let x = excerpt_x(&ticks, t) - 15.0;
        line(x, HEAD_Y - STEM, x, HEAD_Y + 5.0, 1.0)
    });
    Bar { notes, beams: joined.map(|(_, _, shape)| shape).chain(barlines).collect() }
}

/// The bars of a hand that was played: each note graded, with its offset under it unless it was
/// on time. `offsets_ms` holds one entry per note struck; a tied note has the grade of its own.
/// What joins notes of one grade is drawn with the first of them, so in its colour.
pub fn marked_bars(lesson: &Lesson, hand: Hand, offsets_ms: &[Option<f64>]) -> Vec<Bar> {
    let mut out = bars(lesson, hand);
    let glyphs = layout(lesson, hand);
    let mut offsets = offsets_ms.iter();
    let mut struck = None;
    let mut last = f64::INFINITY;
    let mut upper = true;
    let notes = out.iter_mut().flat_map(|b| &mut b.notes);
    for (note, Glyph { x, tied, .. }) in notes.zip(glyphs.iter().copied()).filter(|(n, _)| !n.rest) {
        if tied {
            note.grade = struck;
            continue;
        }
        let Some(&offset) = offsets.next() else { break };
        let grade = grade(offset);
        struck = Some(grade);
        note.grade = Some(grade);
        if grade == Grade::Good {
            continue;
        }
        // `x` falls back at each new bar.
        upper = !upper || x < last || x - last >= MARK_WIDTH;
        last = x;
        let y = MARK_YS[if upper { 0 } else { 1 }];
        note.shapes.push(Shape::Text { x, y, size: MARK_SIZE, text: offset_text(offset) });
    }
    let grades: Vec<_> = out.iter().flat_map(|b| &b.notes).map(|n| n.grade).collect();
    out.iter_mut().for_each(|b| b.beams.clear());
    for (bar, joined, shape) in joins(&glyphs, &beams(lesson, hand, &glyphs)) {
        let shared = joined.first().filter(|&&i| grades[i].is_some() && joined.iter().all(|&j| grades[j] == grades[i]));
        match shared.and_then(|&i| out.iter_mut().flat_map(|b| &mut b.notes).nth(i)) {
            Some(note) => note.shapes.insert(0, shape),
            None => out[bar as usize].beams.push(shape),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::timeline::onsets;
    use crate::builtins;

    #[test]
    fn bars_split_notes_and_beams_by_bar() {
        let lesson = &builtins::all()[4];
        let out = bars(lesson, Hand::Right);
        assert_eq!(out.len(), lesson.bars as usize);
        let first = &out[0].notes[0];
        assert!(first.downbeat && !first.rest && !first.shapes.is_empty());
        let count: usize = out.iter().map(|b| b.notes.len()).sum();
        assert_eq!(count, elements(&lesson.right).len());
    }

    #[test]
    fn a_rest_for_the_whole_bar_is_a_whole_rest_in_every_meter() {
        let rest = |ticks, bar| rest_shape(Glyph { start: 0, ticks, rest: true, tied: false, bar: 0, x: 0.0 }, 0.0, 0.0, bar);
        for meter in Meter::ALL {
            assert_eq!(rest(meter.bar_ticks(), meter.bar_ticks()), rest(48, 48), "{meter}");
        }
        assert_ne!(rest(24, 48), rest(48, 48));
    }

    #[test]
    fn marks_skip_rests_and_notes_on_time() {
        let lesson = &builtins::all()[7]; // quarter, quarter rest, ...
        let out = marked_bars(lesson, Hand::Right, &[Some(5.0), Some(-62.0), None, Some(50.0)]);
        let notes: Vec<&Note> = out.iter().flat_map(|b| &b.notes).collect();
        let grades: Vec<_> = notes.iter().map(|n| n.grade).collect();
        use Grade::*;
        assert_eq!(grades, [Some(Good), None, Some(Early), None, Some(Missed), None, Some(Late), None]);
        let mark = |i: usize| match notes[i].shapes.last() {
            Some(Shape::Text { text, .. }) => Some(text.as_str()),
            _ => None,
        };
        assert_eq!([mark(0), mark(2), mark(4), mark(6)], [None, Some("−62"), Some("bỏ"), Some("+50")]);
    }

    #[test]
    fn a_beam_has_the_color_of_its_notes_when_they_share_one() {
        use crate::text::parse;
        let lesson = parse("1 & 2 & 3 4", "T", 4, 80).unwrap();
        let beams = |shapes: &[Shape]| {
            shapes.iter().filter(|s| matches!(s, Shape::Line { y1, y2, .. } if y1 == y2)).count()
        };
        let out = marked_bars(&lesson, Hand::Right, &[Some(0.0), Some(0.0), Some(0.0), Some(90.0), None, None]);
        let on_notes: Vec<_> = out[0].notes.iter().map(|n| beams(&n.shapes)).collect();
        // The first pair is on time; the second has one note on time and one late.
        assert_eq!((on_notes, beams(&out[0].beams)), (vec![1, 0, 0, 0, 0, 0], 1));
    }

    #[test]
    fn a_tied_note_has_an_arc_and_the_grade_of_the_note_it_holds() {
        use crate::text::parse;
        let lesson = parse("1 2/t 3 4 | 1/t 2 3 4", "T", 4, 80).unwrap();
        let arcs = |b: &Bar| {
            let shapes = b.notes.iter().flat_map(|n| &n.shapes);
            shapes.filter(|s| matches!(s, Shape::Stroke { .. })).count()
        };
        let out = marked_bars(&lesson, Hand::Right, &[None, Some(0.0), Some(90.0), Some(0.0), None, None]);
        // One inside the first bar, and one shared by both.
        assert_eq!([arcs(&out[0]), arcs(&out[1])], [2, 1]);
        use Grade::*;
        let grades: Vec<_> = out.iter().flat_map(|b| &b.notes).filter_map(|n| n.grade).collect();
        assert_eq!(grades, [Missed, Missed, Good, Late, Late, Good, Missed, Missed]);
    }

    #[test]
    fn marks_never_overlap() {
        for lesson in builtins::all() {
            let offsets = vec![Some(-125.0); layout(&lesson, Hand::Right).len()];
            for bar in marked_bars(&lesson, Hand::Right, &offsets) {
                for row in MARK_YS {
                    let xs: Vec<f64> = bar.notes.iter().flat_map(|n| &n.shapes).filter_map(|s| match s {
                        Shape::Text { x, y, .. } if *y == row => Some(*x),
                        _ => None,
                    }).collect();
                    assert!(xs.windows(2).all(|w| w[1] - w[0] >= MARK_WIDTH), "{}", lesson.name);
                }
            }
        }
    }

    #[test]
    fn layout_places_notes_by_time_within_each_bar() {
        let lesson = &builtins::all()[4];
        let g = layout(lesson, Hand::Right);
        assert_eq!(g.len(), onsets(&lesson.right).len());
        let second_bar = g.iter().find(|n| n.bar == 1).unwrap();
        assert_eq!(second_bar.x, g[0].x);
        assert!(g.windows(2).all(|w| w[0].bar < w[1].bar || w[0].x < w[1].x));
    }

    #[test]
    fn short_notes_of_a_beat_share_a_beam() {
        use crate::lesson::{Duration::*, Element, Item, Pitch, Step};
        let note = |dur| Item::Single { dur, elem: Element::Note(Pitch { step: Step::C, octave: 4, alter: 0 }) };
        let mut lesson = builtins::all()[4].clone();
        // Beat 1: eighth, two sixteenths. Beat 2: a triplet with one rest. Then a lone eighth.
        let c = Element::Note(Pitch { step: Step::C, octave: 4, alter: 0 });
        lesson.right = vec![
            note(Eighth), note(Sixteenth), note(Sixteenth),
            Item::Triplet([c, Element::Rest, c]),
            note(Eighth), Item::Single { dur: Eighth, elem: Element::Rest },
        ];
        let glyphs = layout(&lesson, Hand::Right);
        let g = beams(&lesson, Hand::Right, &glyphs);
        assert_eq!(g.len(), 2);
        assert_eq!((g[0].notes.clone(), g[0].triplet), (vec![0, 1, 2], None));
        let x = |i: usize| glyphs[i].x + STEM_DX;
        // One long beam, and a second one between the two sixteenths.
        assert_eq!(g[0].lines, vec![(x(0), x(2), 0.0), (x(1), x(2), 8.0)]);
        assert_eq!((g[1].notes.clone(), g[1].lines.clone()), (vec![3, 5], vec![(x(3), x(5), 0.0)]));
        assert_eq!(g[1].triplet, Some((glyphs[3].x + glyphs[5].x) / 2.0));
    }

    #[test]
    fn labels_are_clear_of_the_notes_on_every_page() {
        use crate::{chords::Chords, ear::Ear, intervals::Intervals, keys::Keys, level};
        fn check<Q: level::Question>(name: &str, page: impl Fn(&level::Exercise<Q>) -> Drawing) {
            let mut x = level::Exercise::<Q>::load(None, 0.0);
            for level in 0..Q::LEVELS.len() {
                x.start(level, 0.0);
                let shapes = page(&x).shapes;
                for label in &shapes {
                    let Shape::Text { x: at, y: baseline, size, text } = label else { continue };
                    let half = text.chars().count() as f64 * size * 0.3;
                    for s in &shapes {
                        let Shape::Fill { d, x, y } = s else { continue };
                        // From the middle of the glyph to its side, its top and its bottom.
                        let (side, up, down) = match d.as_str() {
                            WHOLE | CHORD_WHOLE => (8.5, 5.2, 5.2),
                            SHARP => (3.6, 8.3, 8.3),
                            FLAT => (2.9, 13.2, 5.0),
                            NATURAL => (2.7, 9.0, 9.0),
                            _ => continue,
                        };
                        let beside = (x - at).abs() >= half + side;
                        assert!(
                            beside || y + down <= baseline - size || y - up >= *baseline,
                            "{name}, level {}: a note or sign runs into {text:?}", level + 1,
                        );
                    }
                }
            }
        }
        check("Intervals", |x: &Intervals| x.guide().staff);
        check("Keys", |x: &Keys| x.guide().staff);
        check("Chords", |x: &Chords| x.guide().staff);
        check("Ear", |x: &Ear| x.guide().staff);
    }

    #[test]
    fn a_beam_ends_at_the_outer_edges_of_its_stems() {
        let lines = |shapes: &[Shape], beam: bool| -> Vec<(f64, f64)> {
            shapes.iter().filter_map(|s| match *s {
                Shape::Line { x1, x2, width, .. } if beam == (width == 5.0) => Some((x1, x2)),
                _ => None,
            }).collect()
        };
        let bar = builtins::all().iter().flat_map(|l| bars(l, Hand::Right))
            .find(|b| !lines(&b.beams, true).is_empty()).expect("a bar with a beam");
        let stems: Vec<f64> = bar.notes.iter().flat_map(|n| lines(&n.shapes, false)).map(|l| l.0).collect();
        let near = |x: f64| stems.iter().any(|s| (s - x).abs() < 1e-9);
        for (x1, x2) in lines(&bar.beams, true) {
            assert!(near(x1 + STEM_WIDTH / 2.0) && near(x2 - STEM_WIDTH / 2.0), "{x1} {x2}");
        }
    }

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

    /// Left, top, right and bottom of a head, a sign or a ledger line.
    fn bounds(s: &Shape) -> Option<(f64, f64, f64, f64)> {
        let around = |x: f64, y: f64, [l, t, r, b]: [f64; 4]| (x - l, y - t, x + r, y + b);
        match s {
            Shape::Fill { d, x, y } => match d.as_str() {
                CHORD_WHOLE => Some(around(*x, *y, [8.5, 4.9, 8.5, 4.9])),
                SHARP => Some(around(*x, *y, [3.6, 8.3, 3.6, 8.3])),
                FLAT => Some(around(*x, *y, [2.9, 13.2, 3.1, 5.0])),
                NATURAL => Some(around(*x, *y, [2.7, 9.0, 2.7, 9.0])),
                _ => None,
            },
            Shape::Line { x1, y1, x2, .. } => Some((*x1, *y1, *x2, *y1)),
            _ => None,
        }
    }

    #[test]
    fn the_heads_and_signs_of_a_chord_never_overlap() {
        let signs = [None, Some(-1), Some(0), Some(1)];
        // Root position, both inversions, a seventh.
        for shape in [vec![0, 2, 4], vec![0, 2, 5], vec![0, 3, 5], vec![0, 2, 4, 6]] {
            for lowest in -4..=6 {
                for pick in 0..4usize.pow(shape.len() as u32) {
                    let notes: Vec<_> =
                        shape.iter().enumerate().map(|(i, up)| (lowest + up, signs[pick / 4usize.pow(i as u32) % 4])).collect();
                    let count = |sign| notes.iter().filter(|n| n.1 == Some(sign)).count();
                    let (flats, naturals, sharps) = (count(-1), count(0), count(1));
                    // Under a signature at most one note has a sign, and only there is it a natural.
                    let few = flats + naturals + sharps <= 1;
                    // Flats and sharps meet only in Si♭ Rê Fa♯ and its inversions.
                    if !few && naturals > 0 || flats > 0 && sharps > 0 && flats + sharps > 2 {
                        continue;
                    }
                    for key in if few { vec![-4, 0, 4] } else { vec![0] } {
                        let d = chords(Hand::Right, key, &[(notes.clone(), ""), (notes.clone(), "")]);
                        let is_ledger = |s: &Shape| matches!(s, Shape::Line { .. });
                        for (i, a) in d.shapes.iter().enumerate() {
                            for b in &d.shapes[i + 1..] {
                                let (Some(p), Some(q)) = (bounds(a), bounds(b)) else { continue };
                                // A ledger line goes through its own heads and between them.
                                let head = |s: &Shape| matches!(s, Shape::Fill { d, .. } if d == CHORD_WHOLE);
                                // The signs of the signature are as in `row`; the last one is at 67.
                                let of_key = |s: &Shape| matches!(s, Shape::Fill { x, .. } if *x <= 67.0);
                                if is_ledger(a) && (head(b) || is_ledger(b)) || of_key(a) && of_key(b) {
                                    continue;
                                }
                                let apart = p.2 <= q.0 || q.2 <= p.0 || p.3 <= q.1 || q.3 <= p.1;
                                assert!(apart, "{notes:?} under {key}: {a:?} {b:?}");
                            }
                        }
                        assert!(d.shapes.iter().filter_map(bounds).all(|b| b.0 > 41.0 && b.2 < d.width - 4.0));
                        // Each ledger line once.
                        let lines = d.shapes.iter().filter(|s| is_ledger(s)).count();
                        let needed = |o: i32| if o <= -4 { 2 } else if o <= -2 || o >= 10 { 1 + (o >= 12) as usize } else { 0 };
                        assert_eq!(lines, 2 * (needed(lowest) + needed(lowest + shape[shape.len() - 1])), "{notes:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn eight_notes_keep_their_signs_apart_and_a_natural_is_drawn() {
        // C minor with its B raised: E♭4 is under the signature, B4 needs a natural.
        let notes: Vec<_> = (-2..=5).map(|offset| (offset, (offset == 4).then_some(0))).collect();
        let d = row(Hand::Right, -3, &notes, &["I", "II", "III", "IV", "V", "VI", "VII", "I"]);
        let xs = |glyph: &str| -> Vec<f64> {
            d.shapes.iter().filter_map(|s| match s {
                Shape::Fill { d, x, .. } if d == glyph => Some(*x),
                _ => None,
            }).collect()
        };
        let heads = xs(WHOLE);
        assert_eq!((heads.len(), xs(FLAT).len(), xs(SHARP).len()), (8, 3, 0));
        // Neither the signature nor the natural touches a head: those are 17 wide, signs 7.2.
        assert!(heads[0] - 8.5 > xs(FLAT)[2] + 3.6);
        let natural = xs(NATURAL)[0];
        assert!(heads[5] + 8.5 < natural - 3.6 && natural + 3.6 < heads[6] - 8.5);
        assert!(heads[7] + 13.0 < d.width);
        // On a screen 375 wide, with 8 at each side, a staff space stays over 10.
        assert!(359.0 / d.width * 10.0 > 10.0, "{}", d.width);
        // The staff is as wide under any signature, and a signature may stand alone.
        assert_eq!(row(Hand::Left, 4, &notes, &[]).width, d.width);
        assert_eq!(row(Hand::Left, 4, &[], &[]).shapes.len(), empty_staff(Hand::Left, STAFF_WIDTH).len() + 4);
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

    #[test]
    fn a_lone_sixteenth_beside_a_longer_note_gets_a_stub() {
        use crate::lesson::{Duration::*, Element, Item, Pitch, Step};
        let note = |dur| Item::Single { dur, elem: Element::Note(Pitch { step: Step::C, octave: 4, alter: 0 }) };
        let mut lesson = builtins::all()[4].clone();
        lesson.right = vec![note(DottedEighth), note(Sixteenth)];
        let glyphs = layout(&lesson, Hand::Right);
        let g = beams(&lesson, Hand::Right, &glyphs);
        let x = glyphs[1].x + STEM_DX;
        assert_eq!(g[0].lines[1], (x, x - 10.0, 8.0));
    }

    #[test]
    fn the_next_bar_moves_in_a_quarter_second_early() {
        // 120 BPM: 24 ticks a second, so 0.25 s is 6 ticks. A 4/4 bar is 48 ticks.
        assert_eq!(current_bar(None, 120.0, Meter(4), 4), 0);
        assert_eq!(current_bar(Some(41.9), 120.0, Meter(4), 4), 0);
        assert_eq!(current_bar(Some(42.0), 120.0, Meter(4), 4), 1);
    }

    #[test]
    fn the_last_bar_stays_in_the_middle() {
        assert_eq!(current_bar(Some(1000.0), 120.0, Meter(4), 4), 3);
        assert_eq!(current_bar(Some(47.0), 200.0, Meter(4), 1), 0);
    }

    #[test]
    fn bars_keep_their_size_and_dim_away_from_the_current_one() {
        let opacities: Vec<f64> = (-2..4).map(|p| look(p).opacity).collect();
        assert_eq!(opacities, [0.0, 0.55, 1.0, 0.75, 0.39, 0.0]);
        for p in -2..4 {
            assert_eq!(look(p).y, p as f64 * ROW_GAP, "place {p}");
        }
    }
}
