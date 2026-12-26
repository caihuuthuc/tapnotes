//! A piece on its staves for Sight-reading: the treble staff above the bass staff, broken into
//! systems (lines of music) of whole bars, as in printed music.

use std::collections::BTreeMap;
use std::ops::Range;

use crate::lesson::{Hand, Lesson};
use crate::notation::{elements, ledger_lines, shown_accidentals, stem_up, step_offset};
use crate::songs;
use crate::view::{
    Beam, Drawing, Glyph, STEM, STEM_DX, STEM_WIDTH, Shape, beams, dot, dotted, empty_staff_at, fill, flag, head,
    key_name, layout, line, rest_shape, sign_glyph, step_y, stroke,
};

/// How many dp a unit of the drawing takes; the lines of a staff are ten units apart.
const BOTH_HANDS: f64 = 1.0;
const ONE_HAND: f64 = 1.5;
/// The edges of the staff lines.
const EDGE: f64 = 4.0;
/// Where the first bar of a line begins, after the clefs, and after the time signature of the first line.
const CLEF_END: f64 = 46.0;
const METER_END: f64 = 66.0;
/// From a barline to the first note.
const LEAD: f64 = 10.0;
/// Between what belongs to one note and what belongs to the next.
const APART: f64 = 4.0;
/// Room for the double line at the end.
const BAR_END: f64 = 9.0;
/// How far the notes of a short piece may be spread to fill its only line.
const LOOSE: f64 = 1.6;
const NAME_SIZE: f64 = 12.0;
/// Of one letter of a name.
const NAME_WIDTH: f64 = 7.8;
/// Above, between and below the staves with all that is written on them.
const MARGIN: f64 = 4.0;
const BETWEEN: f64 = 12.0;
/// The middle line and the top line, from the bottom line.
const MIDDLE: f64 = -20.0;
const TOP: f64 = -40.0;

/// Where a bar is in the drawing of its system.
#[derive(Clone, Debug, PartialEq)]
pub struct BarArea {
    pub bar: u32,
    pub x: f64,
    pub width: f64,
}

/// One line of music. All systems of a piece are drawn at the same scale.
#[derive(Clone, Debug, PartialEq)]
pub struct StaffSystem {
    pub drawing: Drawing,
    pub bars: Vec<BarArea>,
}

/// A stem: where it points, and its tip from the bottom line.
#[derive(Clone, Copy)]
struct Stem {
    up: bool,
    tip: f64,
}

/// What one hand plays. Heights are counted from the bottom line of its staff.
struct Part {
    hand: Hand,
    glyphs: Vec<Glyph>,
    /// Steps above the bottom line; the middle line for a rest.
    offsets: Vec<i32>,
    signs: Vec<Option<i8>>,
    names: Vec<Option<String>>,
    /// Of the note itself or of its beam.
    stems: Vec<Stem>,
    beamed: Vec<bool>,
}

/// A bar before it is spread over its line.
struct BarSpacing {
    /// From the barline to the first column.
    lead: f64,
    /// The ticks in the bar where something starts, each with the least room up to the next one.
    columns: Vec<(u32, f64)>,
}

impl BarSpacing {
    fn gaps(&self) -> f64 {
        self.columns.iter().map(|c| c.1).sum()
    }

    fn width(&self) -> f64 {
        self.lead + self.gaps()
    }
}

/// Room a note of `ticks` gets: more for a longer one, but not in proportion, as in print.
fn natural(ticks: u32) -> f64 {
    10.0 + 22.0 * (ticks as f64 / 12.0).powf(0.6)
}

impl Part {
    fn new(lesson: &Lesson, hand: Hand, names: bool) -> Part {
        let items = lesson.hand(hand);
        let glyphs = layout(lesson, hand);
        let els = elements(items);
        let offsets: Vec<i32> =
            els.iter().map(|el| el.pitch.map_or(4, |p| step_offset(hand, p.diatonic()))).collect();
        let name = |i: usize| els[i].pitch.filter(|_| names && !els[i].tied).map(key_name);
        let mut part = Part {
            hand,
            signs: shown_accidentals(items, lesson.bar_ticks()),
            names: (0..els.len()).map(name).collect(),
            stems: offsets.iter().map(|&o| stem(&[o], stem_up(o))).collect(),
            beamed: vec![false; els.len()],
            glyphs,
            offsets,
        };
        for beam in part.beams(lesson) {
            let offsets: Vec<i32> = beam.notes.iter().map(|&i| part.offsets[i]).collect();
            if offsets.len() < 2 {
                continue;
            }
            let mut joined = stem(&offsets, offsets.iter().sum::<i32>() < 4 * offsets.len() as i32);
            if beam.triplet.is_some() && offsets.len() < 3 {
                joined = clear_of_rest(joined);
            }
            for i in beam.notes {
                part.stems[i] = joined;
                part.beamed[i] = true;
            }
        }
        part
    }

    fn beams(&self, lesson: &Lesson) -> Vec<Beam> {
        beams(lesson, self.hand, &self.glyphs)
    }

    /// The stem that tells where the number of a triplet stands.
    fn triplet_stem(&self, beam: &Beam) -> Stem {
        match beam.notes[..] {
            [] => Stem { up: true, tip: TOP },
            // The stem of a single note keeps its length; only the number moves.
            [i] => clear_of_rest(self.stems[i]),
            [i, ..] => self.stems[i],
        }
    }

    /// How far note or rest `i` reaches to the left and to the right of the middle of its head.
    fn reach(&self, i: usize) -> (f64, f64) {
        let g = self.glyphs[i];
        let dots: f64 = if dotted(g.ticks) { 15.0 } else { 0.0 };
        if g.rest {
            return (8.0, dots.max(8.0));
        }
        let head = self.head_reach(i);
        let sign = self.signs[i].map_or(0.0, |_| head + 9.2);
        let flags = match flag(g.ticks, self.stems[i].up) {
            Some(_) if !self.beamed[i] => if self.stems[i].up { 16.0 } else { 6.0 },
            _ => 0.0,
        };
        let name = self.names[i].as_ref().map_or(0.0, |n| n.chars().count() as f64 * NAME_WIDTH / 2.0);
        (head.max(sign).max(name), head.max(dots).max(flags).max(name))
    }

    /// From the middle of a head to its edge, or to that of its ledger lines.
    fn head_reach(&self, i: usize) -> f64 {
        let head = if self.glyphs[i].ticks >= 48 { 8.5 } else { 6.3 };
        if ledger_lines(self.offsets[i]).is_empty() { head } else { head + 4.2 }
    }

    /// The highest and the lowest that is drawn in `bars`, but for the names.
    fn extent(&self, lesson: &Lesson, bars: &Range<u32>) -> (f64, f64) {
        // Of the staff with its clef.
        let (mut top, mut bottom): (f64, f64) = if self.hand == Hand::Right { (-62.0, 18.0) } else { (-42.0, 3.0) };
        let mut include = |y1: f64, y2: f64| {
            top = top.min(y1);
            bottom = bottom.max(y2);
        };
        let here = |g: &Glyph| bars.contains(&g.bar);
        for (i, _) in self.glyphs.iter().enumerate().filter(|(_, g)| here(g) && !g.rest) {
            let y = step_y(0.0, self.offsets[i]);
            // A flat reaches highest, a tie lowest.
            include(y - 14.0, y + 14.0);
            let tip = self.stems[i].tip;
            if self.glyphs[i].ticks < 48 {
                include(tip - 3.0, tip + 3.0);
            }
        }
        for beam in self.beams(lesson).iter().filter(|b| b.triplet.is_some() && bars.contains(&b.bar)) {
            let y = three_y(self.triplet_stem(beam));
            include(y - 14.0, y + 4.0);
        }
        (top, bottom)
    }

    /// Draws `bars` on a staff whose bottom line is at `bottom`, `end` being where the staff ends.
    fn draw(&self, lesson: &Lesson, bars: &Range<u32>, bottom: f64, end: f64, out: &mut Vec<Shape>) {
        let here = |bar: u32| bars.contains(&bar);
        for (i, g) in self.glyphs.iter().enumerate().filter(|(_, g)| here(g.bar)) {
            if g.rest {
                out.extend(rest_shape(*g, g.x, bottom + MIDDLE, lesson.bar_ticks()));
            } else {
                self.draw_note(i, bottom, out);
            }
        }
        for beam in self.beams(lesson).iter().filter(|b| here(b.bar)) {
            let stem = self.triplet_stem(beam);
            // `beams` has the stems up, on the right of the heads.
            let (dx, dir) = if stem.up { (0.0, 1.0) } else { (-2.0 * STEM_DX, -1.0) };
            for &(x1, x2, below) in &beam.lines {
                let (y, edge) = (bottom + stem.tip + dir * below, (STEM_WIDTH / 2.0).copysign(x2 - x1));
                out.push(line(x1 + dx - edge, y, x2 + dx + edge, y, 5.0));
            }
            if let Some(x) = beam.triplet {
                out.push(Shape::Text { x, y: bottom + three_y(stem), size: 14.0, text: "3".into() });
            }
        }
        for (i, pair) in self.glyphs.windows(2).enumerate().filter(|(_, pair)| pair[1].tied) {
            let (a, b) = (pair[0], pair[1]);
            let (x1, x2) = match (here(a.bar), here(b.bar)) {
                (true, true) => (a.x + 3.0, b.x - 3.0),
                // Each line has its half.
                (true, false) => (a.x + 3.0, end),
                (false, true) => (b.x - 18.0, b.x - 3.0),
                (false, false) => continue,
            };
            // On the side of the heads away from the stem.
            let dir = if self.stems[i].up { 1.0 } else { -1.0 };
            let (dx, y) = (x2 - x1, bottom + step_y(0.0, self.offsets[i]) + dir * 6.5);
            out.push(stroke(&format!("M0,0Q{},{} {dx},0", dx / 2.0, dir * 7.0), x1, y, 1.4));
        }
    }

    fn draw_note(&self, i: usize, bottom: f64, out: &mut Vec<Shape>) {
        let (g, offset, stem) = (self.glyphs[i], self.offsets[i], self.stems[i]);
        let (x, y) = (g.x, step_y(bottom, offset));
        let reach = self.head_reach(i);
        out.extend(ledger_lines(offset).into_iter().map(|o| {
            let y = step_y(bottom, o);
            line(x - reach, y, x + reach, y, 0.8)
        }));
        if let Some(sign) = self.signs[i] {
            out.push(fill(sign_glyph(sign), x - reach - 5.6, y));
        }
        out.push(fill(head(g.ticks), x, y));
        if dotted(g.ticks) {
            // Never on a line.
            out.push(dot(x + 13.0, if offset % 2 == 0 { y - 5.0 } else { y }, 1.8));
        }
        if g.ticks < 48 {
            let dir = if stem.up { 1.0 } else { -1.0 };
            let (sx, tip) = (x + dir * STEM_DX, bottom + stem.tip);
            out.push(line(sx, y - dir * 1.6, sx, tip, STEM_WIDTH));
            if let Some(d) = flag(g.ticks, stem.up).filter(|_| !self.beamed[i]) {
                out.push(fill(d.to_string(), sx, tip));
            }
        }
    }
}

/// The stem of notes at `offsets` that share it: long enough for each, and at least to the middle line.
fn stem(offsets: &[i32], up: bool) -> Stem {
    let ys = offsets.iter().map(|&o| step_y(0.0, o));
    let tip = if up {
        ys.fold(MIDDLE + STEM, f64::min) - STEM
    } else {
        ys.fold(MIDDLE - STEM, f64::max) + STEM
    };
    Stem { up, tip }
}

/// `stem` made long enough for what stands at its tip to clear a rest beside it.
fn clear_of_rest(stem: Stem) -> Stem {
    let tip = if stem.up { stem.tip.min(MIDDLE - 18.0) } else { stem.tip.max(MIDDLE + 19.0) };
    Stem { tip, ..stem }
}

/// The baseline of the number of a triplet, beyond the tip of its stems.
fn three_y(stem: Stem) -> f64 {
    if stem.up { stem.tip - 5.0 } else { stem.tip + 16.0 }
}

/// Which ticks of bar `bar` something starts at, and the room it needs.
fn bar_spacing(parts: &[Part], bar: u32, bar_ticks: u32) -> BarSpacing {
    let mut reaches: BTreeMap<u32, (f64, f64)> = BTreeMap::new();
    for part in parts {
        for (i, g) in part.glyphs.iter().enumerate().filter(|(_, g)| g.bar == bar) {
            let (left, right) = part.reach(i);
            let column = reaches.entry(g.start % bar_ticks).or_default();
            *column = (column.0.max(left), column.1.max(right));
        }
    }
    let ticks: Vec<u32> = reaches.keys().copied().collect();
    let columns = ticks.iter().enumerate().map(|(i, &tick)| {
        let next = ticks.get(i + 1).copied();
        let room = reaches[&tick].1 + next.map_or(BAR_END, |n| APART + reaches[&n].0);
        (tick, room.max(natural(next.unwrap_or(bar_ticks) - tick)))
    });
    BarSpacing { lead: LEAD + reaches[&0].0, columns: columns.collect() }
}

/// Where bar `first_bar` begins as the first of its line.
fn first_bar_x(first_bar: u32) -> f64 {
    if first_bar == 0 { METER_END } else { CLEF_END }
}

/// The systems of `lesson` for a screen `width` dp wide, with the hand `only` or both, and the
/// names of the notes under them if `names`. Each drawing is to be as wide as the screen.
pub fn sheet(lesson: &Lesson, only: Option<Hand>, names: bool, width: f64) -> Vec<StaffSystem> {
    let hands = only.map_or(vec![Hand::Right, Hand::Left], |hand| vec![hand]);
    systems(lesson, hands.iter().map(|&hand| Part::new(lesson, hand, names)).collect(), width)
}

fn systems(lesson: &Lesson, mut parts: Vec<Part>, width: f64) -> Vec<StaffSystem> {
    let bars = lesson.bars as u32;
    let spacings: Vec<BarSpacing> = (0..bars).map(|bar| bar_spacing(&parts, bar, lesson.bar_ticks())).collect();
    // A bar too wide for the screen makes the whole piece smaller, so that every bar stays whole.
    let widest = (0..bars).map(|bar| first_bar_x(bar) + spacings[bar as usize].width() + EDGE).fold(0.0, f64::max);
    let width = widest.max(width / if parts.len() == 1 { ONE_HAND } else { BOTH_HANDS });

    let mut systems = Vec::new();
    let mut stretch = LOOSE;
    let mut from = 0;
    while from < bars {
        let start = first_bar_x(from);
        let room = width - EDGE - start;
        let mut to = from + 1;
        let mut used = spacings[from as usize].width();
        while to < bars && used + spacings[to as usize].width() <= room {
            used += spacings[to as usize].width();
            to += 1;
        }
        let line = &spacings[from as usize..to as usize];
        let full = 1.0 + (room - used) / line.iter().map(BarSpacing::gaps).sum::<f64>();
        // The last line may be short; its notes then stand no wider than those before it.
        stretch = if to < bars { full } else { full.min(stretch) };
        systems.push(system(lesson, &mut parts, from..to, line, stretch, width));
        from = to;
    }
    systems
}

/// A short piece on one line, no wider than it has to be, without the names of its notes.
pub(crate) fn one_line(lesson: &Lesson, only: Option<Hand>) -> Drawing {
    cut(sheet(lesson, only, false, f64::MAX))
}

/// What `hand` plays, on one line, with a finger for every note struck underneath.
pub(crate) fn fingered_line(lesson: &Lesson, hand: Hand, fingers: impl IntoIterator<Item = u8>) -> Drawing {
    let mut part = Part::new(lesson, hand, true);
    for (name, finger) in part.names.iter_mut().flatten().zip(fingers) {
        *name = finger.to_string();
    }
    let struck = part.names.iter().position(Option::is_some).expect("a note is struck");
    let finger = part.names[struck].clone();
    let mut drawing = cut(systems(lesson, vec![part], f64::MAX));
    // The names come after everything else that is written there.
    let y = drawing.shapes.iter().rev().find_map(|s| match s {
        Shape::Text { y, text, .. } if Some(text) == finger.as_ref() => Some(*y),
        _ => None,
    });
    drawing.shapes.push(Shape::Text { x: 24.0, y: y.expect("the finger is drawn"), size: 11.0, text: "Ngón".into() });
    drawing
}

fn cut(mut systems: Vec<StaffSystem>) -> Drawing {
    let StaffSystem { mut drawing, bars } = systems.swap_remove(0);
    drawing.width = bars.last().map_or(drawing.width, |b| b.x + b.width + EDGE);
    drawing
}

/// The first bar of the first Song.
pub fn picture() -> Drawing {
    let mut song = songs::all().swap_remove(0);
    song.bars = 1;
    let bar = song.bar_ticks();
    for hand in [Hand::Left, Hand::Right] {
        let mut ticks = 0;
        song.hand_mut(hand).retain(|item| {
            ticks += item.ticks();
            ticks <= bar
        });
    }
    // No wider than it has to be.
    sheet(&song, None, false, 0.0).swap_remove(0).drawing
}

/// Draws one line: `bars`, spaced as in `spacings`, with the room between their notes times `stretch`.
fn system(
    lesson: &Lesson,
    parts: &mut [Part],
    bars: Range<u32>,
    spacings: &[BarSpacing],
    stretch: f64,
    width: f64,
) -> StaffSystem {
    let bar_ticks = lesson.bar_ticks();
    let mut areas = Vec::new();
    let mut x = first_bar_x(bars.start);
    for (bar, spacing) in bars.clone().zip(spacings) {
        let mut at = x + spacing.lead;
        let mut columns = BTreeMap::new();
        for &(tick, room) in &spacing.columns {
            columns.insert(tick, at);
            at += room * stretch;
        }
        for g in parts.iter_mut().flat_map(|p| &mut p.glyphs).filter(|g| g.bar == bar) {
            // A rest for the whole bar stands in its middle.
            let alone = g.rest && g.ticks == bar_ticks;
            g.x = if alone { (x + at) / 2.0 } else { columns[&(g.start % bar_ticks)] };
        }
        areas.push(BarArea { bar, x, width: at - x });
        x = at;
    }
    let end = x;

    let mut shapes = Vec::new();
    let mut y = MARGIN;
    let mut staves = Vec::new();
    for part in parts.iter() {
        let (top, low) = part.extent(lesson, &bars);
        let bottom = y - top;
        staves.push(bottom);
        shapes.extend(empty_staff_at(part.hand, end + EDGE, bottom));
        if bars.start == 0 {
            let digits = [(lesson.meter.0, MIDDLE), (lesson.meter.unit(), 0.0)];
            shapes.extend(digits.map(|(n, y)| Shape::Text { x: 54.0, y: bottom + y, size: 28.0, text: n.to_string() }));
        }
        part.draw(lesson, &bars, bottom, end, &mut shapes);
        y = bottom + low;
        let named = part.names.iter().zip(&part.glyphs).filter(|(_, g)| bars.contains(&g.bar));
        let names: Vec<Shape> = named
            .filter_map(|(name, g)| name.clone().map(|text| Shape::Text { x: g.x, y: y + 11.0, size: NAME_SIZE, text }))
            .collect();
        if !names.is_empty() {
            shapes.extend(names);
            y += 14.0;
        }
        y += BETWEEN;
    }
    let (top, bottom) = (staves[0] + TOP, staves[staves.len() - 1]);
    if staves.len() > 1 {
        shapes.push(line(EDGE, top, EDGE, bottom, 1.0));
    }
    shapes.extend(areas.iter().map(|a| a.x + a.width).filter(|&x| x < end).map(|x| line(x, top, x, bottom, 1.0)));
    if bars.end == lesson.bars as u32 {
        shapes.push(line(end - 5.0, top, end - 5.0, bottom, 1.0));
        shapes.push(line(end - 1.5, top, end - 1.5, bottom, 3.0));
    } else {
        shapes.push(line(end, top, end, bottom, 1.0));
    }
    StaffSystem { drawing: Drawing { shapes, width, height: y - BETWEEN + MARGIN }, bars: areas }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::view::{Shape, head, sign_glyph};
    use crate::{builtins, text};

    /// The width of a phone of 740 dp less the edges of the page.
    const PHONE: f64 = 724.0;
    const NARROW: f64 = 300.0;

    fn piece(beats: u8, score: &str) -> Lesson {
        text::parse(score, "T", beats, 80).unwrap()
    }

    fn right(score: &str) -> Vec<StaffSystem> {
        sheet(&piece(4, score), Some(Hand::Right), false, PHONE)
    }

    fn all_shapes(systems: &[StaffSystem]) -> impl Iterator<Item = &Shape> {
        systems.iter().flat_map(|s| &s.drawing.shapes)
    }

    fn fills(system: &StaffSystem, path: &str) -> Vec<(f64, f64)> {
        let at = |s: &Shape| match s {
            Shape::Fill { d, x, y } if d == path => Some((*x, *y)),
            _ => None,
        };
        system.drawing.shapes.iter().filter_map(at).collect()
    }

    fn texts(systems: &[StaffSystem]) -> Vec<String> {
        let text = |s: &Shape| match s {
            Shape::Text { text, .. } => Some(text.clone()),
            _ => None,
        };
        all_shapes(systems).filter_map(text).filter(|t| t.parse::<u32>().is_err()).collect()
    }

    /// The staff lines from the top down.
    fn lines(system: &StaffSystem) -> Vec<f64> {
        let y = |s: &Shape| match s {
            Shape::StaffLine { y, .. } => Some(*y),
            _ => None,
        };
        let mut lines: Vec<f64> = system.drawing.shapes.iter().filter_map(y).collect();
        lines.sort_by(f64::total_cmp);
        lines
    }

    /// Vertical lines as (x, top, bottom).
    fn uprights(system: &StaffSystem) -> Vec<(f64, f64, f64)> {
        let upright = |s: &Shape| match *s {
            Shape::Line { x1, y1, x2, y2, .. } if x1 == x2 => Some((x1, y1.min(y2), y1.max(y2))),
            _ => None,
        };
        system.drawing.shapes.iter().filter_map(upright).collect()
    }

    /// (left, top, right, bottom) of a shape: of a path the box round its points, which holds its curves.
    fn bounds(shape: &Shape) -> (f64, f64, f64, f64) {
        match shape {
            Shape::Fill { d, x, y } => path_bounds(d, *x, *y, 0.0),
            Shape::Stroke { d, x, y, width } => path_bounds(d, *x, *y, width / 2.0),
            Shape::Line { x1, y1, x2, y2, width: w } => {
                // Square ends: half the width goes across the line only.
                let (dx, dy) = if x1 == x2 { (w / 2.0, 0.0) } else { (0.0, w / 2.0) };
                (x1.min(*x2) - dx, y1.min(*y2) - dy, x1.max(*x2) + dx, y1.max(*y2) + dy)
            }
            Shape::StaffLine { x1, x2, y, .. } => (*x1, *y, *x2, *y),
            Shape::Rect { x, y, w, h } => (*x, *y, x + w, y + h),
            Shape::Dot { cx, cy, r } => (cx - r, cy - r, cx + r, cy + r),
            Shape::Text { x, y, size, text } => {
                let half = 0.33 * size * text.chars().count() as f64;
                // Digits stand on the baseline; a name has accents above it and may hang below it.
                let digits = text.parse::<u32>().is_ok();
                let (up, down) = if digits { (0.75 * size, 0.0) } else { (*size, 0.25 * size) };
                (x - half, y - up, x + half, y + down)
            }
            Shape::PianoKey { .. } | Shape::Fret { .. } | Shape::Mark { .. } => panic!("no instrument on a sheet"),
        }
    }

    fn path_bounds(d: &str, x: f64, y: f64, edge: f64) -> (f64, f64, f64, f64) {
        let mut b = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        for part in d.split_inclusive(|c: char| c.is_ascii_alphabetic()).collect::<Vec<_>>().windows(2) {
            let command = part[0].chars().last().unwrap();
            let numbers: Vec<f64> = part[1]
                .trim_end_matches(|c: char| c.is_ascii_alphabetic())
                .split([',', ' '])
                .filter(|n| !n.is_empty())
                .map(|n| n.parse().unwrap())
                .collect();
            let points: Vec<(f64, f64)> = match command {
                'H' => vec![(numbers[0], 0.0)],
                'V' => vec![(0.0, numbers[0])],
                // Only the oval of a whole note, 8.5 by at most 5.2.
                'a' => vec![(-8.5, -5.2), (8.5, 5.2)],
                _ => numbers.chunks(2).map(|p| (p[0], p[1])).collect(),
            };
            for (px, py) in points {
                b = (b.0.min(px), b.1.min(py), b.2.max(px), b.3.max(py));
            }
        }
        (b.0 + x - edge, b.1 + y - edge, b.2 + x + edge, b.3 + y + edge)
    }

    #[test]
    fn notes_stand_at_their_pitch_under_clefs_and_the_time_signature() {
        let systems = sheet(&piece(3, "R: 1/E4 2/G4 3/C4\nL: 1/G2 2/A3 3/E4"), None, false, PHONE);
        let lines = lines(&systems[0]);
        assert_eq!(lines.len(), 10);
        let (treble, bass) = (lines[4], lines[9]);
        assert!(lines[5] > treble);
        // Bottom line, second line, first ledger line below; bottom line, top line, second ledger line above.
        let ys: BTreeSet<i64> = fills(&systems[0], &head(12)).iter().map(|p| p.1 as i64).collect();
        let expected = [treble, treble - 10.0, treble + 10.0, bass, bass - 40.0, bass - 60.0];
        assert_eq!(ys, expected.iter().map(|y| *y as i64).collect());
        let ledgers = |y: f64| {
            let at = |s: &&Shape| matches!(s, Shape::Line { y1, y2, .. } if *y1 == y && *y2 == y);
            systems[0].drawing.shapes.iter().filter(at).count()
        };
        assert_eq!([treble + 10.0, bass - 50.0, bass - 60.0].map(ledgers), [1, 1, 1]);
        let digits: Vec<_> = all_shapes(&systems).filter(|s| matches!(s, Shape::Text { .. })).collect();
        assert_eq!(digits.len(), 4);
    }

    #[test]
    fn every_line_has_its_clefs_and_only_the_first_the_time_signature() {
        for song in songs::all() {
            let systems = sheet(&song, None, false, PHONE);
            assert!(systems.len() > 1);
            for (i, system) in systems.iter().enumerate() {
                assert_eq!(lines(system).len(), 10);
                let left = |s: &&Shape| matches!(s, Shape::Fill { x, .. } if *x < 40.0);
                assert_eq!(system.drawing.shapes.iter().filter(left).count(), 2, "{}", song.name);
                let digits = system.drawing.shapes.iter().filter(|s| matches!(s, Shape::Text { .. })).count();
                assert_eq!(digits, if i == 0 { 4 } else { 0 });
            }
        }
    }

    #[test]
    fn notes_have_their_duration() {
        // What follows a clef in a bar: heads, stems, flags or beams, and dots.
        let count = |score: &str| {
            let system = &right(score)[0];
            let head_count = [48, 24, 12].map(|t| fills(system, &head(t)).len());
            let stems = uprights(system).iter().filter(|u| u.2 - u.1 < 39.0).count();
            let flags = system.drawing.shapes.iter().filter(|s| matches!(s, Shape::Fill { d, .. } if d.starts_with("M-0.7"))).count();
            let beams = system.drawing.shapes.iter().filter(|s| matches!(s, Shape::Line { width, y1, y2, .. } if *width == 5.0 && y1 == y2)).count();
            let dots = system.drawing.shapes.iter().filter(|s| matches!(s, Shape::Dot { .. })).count();
            (head_count, stems, flags, beams, dots)
        };
        assert_eq!(count("R: 1/G4"), ([1, 0, 0], 0, 0, 0, 0));
        assert_eq!(count("R: 1/G4 3/G4"), ([0, 2, 0], 2, 0, 0, 0));
        assert_eq!(count("R: 1/G4 4/G4"), ([0, 1, 1], 2, 0, 0, 1));
        assert_eq!(count("R: 1/G4 2&/G4 3/G4"), ([0, 1, 2], 3, 1, 0, 1));
        assert_eq!(count("R: 1/G4 &/G4 2/G4 3/G4"), ([0, 1, 3], 4, 0, 1, 0));
        // Four sixteenths: one beam, and three pieces of the second.
        assert_eq!(count("R: 1/G4 e/G4 &/G4 a/G4 2/G4 3/G4"), ([0, 1, 5], 6, 0, 4, 0));
        assert_eq!(count("R: 1/G4 a/G4 2/G4 3/G4"), ([0, 1, 3], 4, 0, 2, 1));
        assert_eq!(count("R: 1/G4 la/G4 li/G4 2/G4 3/G4"), ([0, 1, 4], 5, 0, 1, 0));
    }

    #[test]
    fn a_triplet_has_its_number_also_when_it_rests() {
        for score in ["R: 1/G4 la/G4 li/G4 2/r", "R: 1/B4 la/r li/G5 2/r", "R: 1/r la/r li/G5 2/r", "R: 1/r la/r li/r 2/r"] {
            let systems = right(score);
            let threes = all_shapes(&systems).filter(|s| matches!(s, Shape::Text { text, .. } if text == "3")).count();
            assert_eq!(threes, 1, "{score}");
        }
    }

    /// Every two pitches of a hand, in every triplet and in sixteenths with rests between them.
    #[test]
    fn rests_and_the_number_of_a_triplet_stand_clear() {
        let is_three = |s: &Shape| matches!(s, Shape::Text { text, .. } if text == "3");
        // A tie is thinner than the strokes of a rest, a dot after a note smaller than those of one.
        let is_rest = |s: &Shape| match s {
            Shape::Stroke { width, .. } => *width > 1.5,
            Shape::Dot { r, .. } => *r > 2.0,
            _ => false,
        };
        let patterns = [
            "1/x la/x li/y", "1/x la/y li/r", "1/x la/r li/y", "1/r la/x li/y", "1/x la/r li/r", "1/r la/x li/r",
            "1/r la/r li/x", "1/r la/r li/r", "1/x e/r &/y a/x", "1/x e/y &/r a/y", "1/x e/r &/r a/y", "1/r e/x &/y a/r",
        ];
        for hand in [Hand::Right, Hand::Left] {
            let (low, high) = hand.range();
            let name = |d: i32, sign: &str| format!("{}{sign}{}", ["C", "D", "E", "F", "G", "A", "B"][d as usize % 7], d / 7);
            let label = if hand == Hand::Right { "R" } else { "L" };
            for (a, b) in (low..=high).flat_map(|a| (low..=high).map(move |b| (a, b))) {
                // A flat reaches higher than a sharp.
                let (a, b) = (name(a, "b"), name(b, ""));
                let beats = patterns.map(|p| p.replace('x', &a).replace('y', &b));
                let bars: Vec<String> = beats.iter().map(|beat| format!("{beat} 2/r")).collect();
                let lesson = piece(4, &format!("{label}: {}", bars.join(" | ")));
                for system in sheet(&lesson, Some(hand), true, PHONE) {
                    let drawn: Vec<_> =
                        system.drawing.shapes.iter().filter(|s| !matches!(s, Shape::StaffLine { .. })).map(|s| (s, bounds(s))).collect();
                    for &(s, m) in drawn.iter().filter(|(s, _)| is_three(s) || is_rest(s)) {
                        for &(other, o) in &drawn {
                            if std::ptr::eq(s, other) || is_rest(s) && is_rest(other) {
                                continue;
                            }
                            let apart = m.2 <= o.0 || o.2 <= m.0 || m.3 <= o.1 || o.3 <= m.1;
                            assert!(apart, "{a} {b}: {s:?} on {other:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn stems_point_to_the_middle_of_the_staff() {
        let system = &right("R: 1/C4 2/A4 3/B4 4/C6")[0];
        let middle = lines(system)[2];
        let heads = fills(system, &head(12));
        let stems: Vec<_> = uprights(system).into_iter().filter(|u| u.2 - u.1 != 40.0).collect();
        assert_eq!((heads.len(), stems.len()), (4, 4));
        for ((x, y), (stem, top, bottom)) in heads.into_iter().zip(stems) {
            // Up on the right of the head, down on its left, and at least to the middle line.
            if y > middle {
                assert!(stem > x && top < y - 30.0 && top <= middle);
            } else {
                assert!(stem < x && bottom > y + 30.0 && bottom >= middle);
            }
        }
    }

    #[test]
    fn a_sign_holds_for_the_rest_of_its_bar() {
        let signs = |score: &str| {
            let systems = right(score);
            [1, -1, 0].map(|s| systems.iter().map(|system| fills(system, &sign_glyph(s)).len()).sum::<usize>())
        };
        assert_eq!(signs("R: 1/F#4 2/F#4 3/G4 4/F#4"), [1, 0, 0]);
        assert_eq!(signs("R: 1/F#4 2/F4 3/F4 4/F#4"), [2, 0, 1]);
        // The bar after it starts anew, and a sign counts for its own octave only.
        assert_eq!(signs("R: 1/Bb4 3/B4 | 1/B4 3/Bb4 | 1/Bb4 3/Bb5"), [0, 4, 1]);
        // A tied note needs none.
        assert_eq!(signs("R: 1/F#4 | 1/t"), [1, 0, 0]);
    }

    /// `x` of the heads of each staff, from the left.
    fn heads(system: &StaffSystem) -> [Vec<f64>; 2] {
        let between = (lines(system)[4] + lines(system)[5]) / 2.0;
        let mut out = [Vec::new(), Vec::new()];
        for ticks in [48, 24, 12] {
            for (x, y) in fills(system, &head(ticks)) {
                out[(y > between) as usize].push(x);
            }
        }
        out.iter_mut().for_each(|xs| xs.sort_by(f64::total_cmp));
        out
    }

    #[test]
    fn what_sounds_together_stands_in_line() {
        let at = |score: &str| {
            let systems = sheet(&piece(4, score), None, true, PHONE);
            assert_eq!(systems.len(), 1);
            heads(&systems[0])
        };
        let [right, left] = at("R: 1/C#5 2/D5 3/Eb5 4/F5\nL: 1/C3 2/D#3 3/E3 4/F3");
        assert_eq!(right, left);
        let [right, left] = at("R: 1/C5 e/D5 &/E5 a/F5 2/G5 3/A5\nL: 1/C3 &/C3 2/D3 3/E3 4/F3");
        assert_eq!(left[..4], [right[0], right[2], right[4], right[5]]);
        assert!(left[4] > right[5]);
        // Two against three: the second eighth falls between the second and third of the triplet.
        let [right, left] = at("R: 1/C5 la/D5 li/E5 2/F5 3/F5\nL: 1/C3 &/D3 2/E3 3/F3");
        assert!(right[0] == left[0] && right[1] < left[1] && left[1] < right[2] && right[3] == left[2]);
    }

    /// Bars as full as they can be: signs before every note, the highest and the lowest notes, triplets
    /// against sixteenths.
    fn dense() -> Lesson {
        let bar = |[a, b]: [&str; 2]| {
            (1..=4).map(|n| format!("{n}/{a} e/{b} &/{a} a/{b}")).collect::<Vec<_>>().join(" ")
        };
        let triplets = |[a, b]: [&str; 2]| {
            (1..=4).map(|n| format!("{n}/{a} la/{b} li/{a}")).collect::<Vec<_>>().join(" ")
        };
        let (high, low) = (["G#5", "G5"], ["Eb2", "E2"]);
        let hands = [
            (bar(high), triplets(low)),
            (triplets(["C6", "Cb6"]), bar(["C#2", "C2"])),
            (bar(["A3", "A#3"]), bar(["E4", "Eb4"])),
            ("1/A3 3/t".into(), "1/E4 4/t".into()),
            ("1/t 2/C6 3/t 4/r".into(), "1/t 2/C2 3/r".into()),
        ];
        let join = |i: usize| hands.iter().map(|h| [&h.0, &h.1][i].as_str()).collect::<Vec<_>>().join(" | ");
        piece(4, &format!("R: {}\nL: {}", join(0), join(1)))
    }

    #[test]
    fn every_bar_appears_once_and_nothing_leaves_the_picture() {
        let mut long = builtins::all().pop().unwrap();
        for hand in [Hand::Left, Hand::Right] {
            let items = long.hand(hand).clone();
            *long.hand_mut(hand) = items.iter().cycle().take(items.len() * 4).cloned().collect();
        }
        long.bars *= 4;
        assert_eq!(long.bars, 32);
        let pieces = [builtins::all(), songs::all(), vec![long, dense()]].concat();
        for l in &pieces {
            for only in [None, Some(Hand::Left), Some(Hand::Right)] {
                for (names, width) in [(false, NARROW), (true, NARROW), (false, PHONE), (true, PHONE)] {
                    let systems = sheet(l, only, names, width);
                    let bars: Vec<u32> = systems.iter().flat_map(|s| &s.bars).map(|b| b.bar).collect();
                    assert_eq!(bars, (0..l.bars as u32).collect::<Vec<_>>(), "{}", l.name);
                    for StaffSystem { drawing, bars } in &systems {
                        assert_eq!(drawing.width, systems[0].drawing.width);
                        for shape in &drawing.shapes {
                            let (x1, y1, x2, y2) = bounds(shape);
                            let inside = x1 >= 0.0 && y1 >= 0.0 && x2 <= drawing.width && y2 <= drawing.height;
                            assert!(inside, "{} {only:?} {names} {width}: {shape:?} {}", l.name, drawing.height);
                        }
                        // Side by side.
                        assert!(bars.windows(2).all(|b| b[0].x + b[0].width == b[1].x));
                    }
                }
            }
        }
    }

    /// Heads with their signs, dots and names keep clear of each other.
    #[test]
    fn neighbours_do_not_touch() {
        for only in [None, Some(Hand::Left), Some(Hand::Right)] {
            for system in sheet(&dense(), only, true, NARROW) {
                let shapes = &system.drawing.shapes;
                let is_glyph = |s: &&Shape| match s {
                    Shape::Fill { d, x, .. } => *x > 50.0 && !d.starts_with("M-0.7"),
                    Shape::Text { text, x, .. } => *x > 70.0 && text != "3",
                    _ => false,
                };
                let glyphs: Vec<_> = shapes.iter().filter(is_glyph).map(bounds).collect();
                for (i, a) in glyphs.iter().enumerate() {
                    for b in &glyphs[i + 1..] {
                        let apart = a.2 <= b.0 || b.2 <= a.0 || a.3 <= b.1 || b.3 <= a.1;
                        assert!(apart, "{only:?}: {a:?} {b:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_picture_is_one_bar_on_both_staves() {
        let picture = picture();
        let systems = sheet(&songs::all()[0], None, false, PHONE);
        let heads = |shapes: &[Shape]| {
            shapes.iter().filter(|s| matches!(s, Shape::Fill { d, .. } if *d == head(12) || *d == head(24))).count()
        };
        assert_eq!(heads(&picture.shapes), 6);
        assert!(picture.width < systems[0].drawing.width / 2.0);
    }

    #[test]
    fn a_tie_goes_on_over_the_end_of_a_line() {
        let ties = |s: &StaffSystem| s.drawing.shapes.iter().filter(|s| matches!(s, Shape::Stroke { .. })).count();
        assert_eq!(right("R: 1/G4 3/t").iter().map(ties).collect::<Vec<_>>(), [1]);
        let bars = ["1/t"; 11].join(" | ");
        let systems = right(&format!("R: 1/G4 | {bars}"));
        assert!(systems.len() > 1);
        // A tie from bar to bar, and both halves of each that is cut.
        assert_eq!(systems.iter().map(ties).sum::<usize>(), 11 + systems.len() - 1);
    }

    #[test]
    fn one_hand_alone_is_larger() {
        let song = &songs::all()[0];
        let scale = |only| PHONE / sheet(song, only, false, PHONE)[0].drawing.width;
        assert!(scale(Some(Hand::Right)) > 1.3 * scale(None));
        assert_eq!(scale(Some(Hand::Right)), scale(Some(Hand::Left)));
        let one = &sheet(song, Some(Hand::Left), false, PHONE)[0];
        assert_eq!(lines(one).len(), 5);
        assert!(one.drawing.shapes.iter().any(|s| matches!(s, Shape::Dot { .. })), "the bass clef");
    }

    #[test]
    fn names_stand_under_the_notes_that_are_struck() {
        let l = piece(4, "R: 1/C5 2/F#4 3/r 4/Bb4 | 1/t 2/G4\nL: 1/C3 | 1/A2 3/t");
        assert_eq!(texts(&sheet(&l, None, false, PHONE)), Vec::<String>::new());
        assert_eq!(texts(&sheet(&l, Some(Hand::Right), true, PHONE)), ["Đô", "Fa♯", "Si♭", "Sol"]);
        let system = &sheet(&l, None, true, PHONE)[0];
        let mut named = texts(std::slice::from_ref(system));
        named.sort();
        assert_eq!(named, ["Fa♯", "La", "Si♭", "Sol", "Đô", "Đô"]);
        for shape in &system.drawing.shapes {
            let Shape::Text { x, y, text, .. } = shape else { continue };
            if text.parse::<u32>().is_err() {
                let above = |ticks| fills(system, &head(ticks)).iter().any(|p| p.0 == *x && p.1 < *y);
                assert!([48, 36, 24, 12].into_iter().any(above), "{text}");
            }
        }
    }
}
