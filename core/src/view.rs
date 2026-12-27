//! Drawing primitives, and one hand's rhythm: one row per bar without staff or pitch. Notes on a staff,
//! a piano and the neck of a guitar are in `staff`, `keyboard` and `neck`.

mod keyboard;
mod neck;
mod staff;

pub use keyboard::{keyboard, neighbours_keyboard, steps_keyboard};
pub(crate) use keyboard::{Under, key_name, lecture_keyboard, step_text, whole_keyboard};
pub(crate) use neck::{diagram, diagram_under, neck, neck_with, strokes};
pub use staff::{STAFF_HEIGHT, STAFF_WIDTH, StaffNote, chords, pairs, row, staff};
pub(crate) use staff::{STAFF_Y, aside, chord, empty_staff, empty_staff_at, offset_y, sign_glyph, signature, step_y, whole_note};

use std::ops::Range;

use crate::guitar::Fret;
use crate::lesson::{Hand, Lesson, Meter, Pitch};
use crate::notation::{beam_groups, elements};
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
    beam_groups(items, lesson.meter)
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

// Heads and flags, and the clefs of `staff`, are the outlines of desktop/src/draw/glyph.rs, one unit being a tenth of a staff space.
const HEAD: &str = "M-6.3,1.8C-6.3,-4.5 6.3,-8.5 6.3,-1.8C6.3,4.5 -6.3,8.5 -6.3,1.8Z";
const HALF_HOLE: &str = "M-5,3.1C-3.7,5.6 6.3,-0.6 5,-3.1C3.7,-5.6 -6.3,0.6 -5,3.1Z";
const WHOLE: &str = "M-8.5,0a8.5,5.2 0 1,0 17,0a8.5,5.2 0 1,0 -17,0Z\
    M-4,-1C-5,-6.2 3,-4.1 4,1C5,6.2 -3,4.1 -4,-1Z";
const FLAG: &str = "M-0.7,0L0.7,0C1.5,8 14,10 7,23L6,22.6C10,12 3.5,11 -0.7,7Z";
const DOUBLE_FLAG: &str = "M-0.7,0L0.7,0C1.5,6 12,7 9,17C11,21 9,25 7,28L6,27.6C11,18 3.5,17 -0.7,14L-0.7,8\
    C1,11 5,12 8,15.5C8,10 3,9 -0.7,6Z";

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
    /// A key of the piano, ink outlined; `on` tints it. `midi` is the note it plays.
    PianoKey { x: f64, y: f64, w: f64, h: f64, black: bool, on: bool, midi: i32 },
    /// A place on the neck of a guitar: nothing to see unless it is `on`, which is a disc with room for a word, or a
    /// ring for an open string.
    Fret { x: f64, y: f64, w: f64, h: f64, on: bool, at: Fret },
    /// A blue dot on a key.
    Mark { cx: f64, cy: f64, r: f64 },
    /// `size` units high, centred on `x`, its baseline at `y`.
    Text { x: f64, y: f64, size: f64, text: String },
}

/// Where an instrument is pressed to sound: a key of a piano, a Fret of a guitar. An app gets it from a shape and only hands it back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Spot(pub(crate) SpotKind);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum SpotKind {
    /// The MIDI number of the note a piano key plays.
    Piano(i32),
    Fret(Fret),
}

impl Spot {
    /// The key of a piano that plays `pitch`.
    pub fn piano(pitch: Pitch) -> Spot {
        Spot(SpotKind::Piano(pitch.midi()))
    }

    /// "Đô4", "Dây 2, ngăn 1: Đô", "Dây 2 buông: Si".
    pub fn name(self) -> String {
        match self.0 {
            SpotKind::Piano(_) => self.note(),
            SpotKind::Fret(at) => format!("{}: {}", at.place(), self.note()),
        }
    }

    /// The note alone: "Đô4" for a key of a piano, "Đô" for a place on the neck.
    pub fn note(self) -> String {
        match self.0 {
            SpotKind::Piano(midi) => Pitch::from_midi(midi).name_vi(),
            SpotKind::Fret(at) => key_name(at.written()),
        }
    }
}

impl Shape {
    /// The spot it is, if it can be pressed.
    pub fn spot(&self) -> Option<Spot> {
        match *self {
            Shape::PianoKey { midi, .. } => Some(Spot(SpotKind::Piano(midi))),
            Shape::Fret { at, .. } => Some(Spot(SpotKind::Fret(at))),
            _ => None,
        }
    }

    /// Its spot if it is marked.
    pub(crate) fn marked(&self) -> Option<Spot> {
        if let Shape::PianoKey { on: true, .. } | Shape::Fret { on: true, .. } = self { self.spot() } else { None }
    }

    /// The same `dy` further down.
    pub(crate) fn lowered(mut self, dy: f64) -> Shape {
        match &mut self {
            Shape::Fill { y, .. } | Shape::Stroke { y, .. } | Shape::StaffLine { y, .. } | Shape::Rect { y, .. }
            | Shape::PianoKey { y, .. } | Shape::Fret { y, .. } | Shape::Text { y, .. } => *y += dy,
            Shape::Dot { cy, .. } | Shape::Mark { cy, .. } => *cy += dy,
            Shape::Line { y1, y2, .. } => {
                *y1 += dy;
                *y2 += dy;
            }
        }
        self
    }
}

/// Shapes with the space they are drawn in.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawing {
    pub shapes: Vec<Shape>,
    pub width: f64,
    pub height: f64,
}

impl Drawing {
    /// Whether it shows a piano.
    pub fn is_keyboard(&self) -> bool {
        self.shapes.iter().any(|s| matches!(s, Shape::PianoKey { .. }))
    }

    /// Whether it shows an instrument that can be pressed.
    pub fn is_instrument(&self) -> bool {
        self.shapes.iter().any(|s| s.spot().is_some())
    }

    /// Whether it shows how a chord is held on a guitar: the only one of a neck that is upright.
    pub fn is_diagram(&self) -> bool {
        self.shapes.iter().any(|s| matches!(s, Shape::Fret { .. })) && self.width < self.height
    }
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
