//! Paints the grand staff: right hand on the treble staff, left hand on the bass staff.

use eframe::egui::epaint::QuadraticBezierShape;
use eframe::egui::{Align2, Color32, FontFamily, FontId, Painter, Pos2, Rect, Stroke, pos2};
use tapnotes_core::lesson::{Duration, Hand, Lesson};
use tapnotes_core::timeline::count_row;

use crate::app::MUSIC_FONT;
use crate::staff::{
    El, LINE_GAP, Layout, beam_groups, elements, ledger_lines, shown_accidentals, stem_up, step_offset,
};

mod glyph;
use glyph::Glyph;

const G: f32 = LINE_GAP;
const STEM_WIDTH: f32 = 0.14 * G;
pub const INK: Color32 = Color32::from_rgb(25, 29, 38);
pub const ACCENT: Color32 = Color32::from_rgb(109, 74, 255);
pub const TINT: Color32 = Color32::from_rgb(240, 235, 255);
pub const PLAYING: Color32 = Color32::from_rgb(5, 150, 105);
const GHOST: Color32 = Color32::from_rgba_premultiplied(56, 38, 130, 130);
const LIGHT: Color32 = Color32::from_gray(120);
/// Room left of the first bar for the clef and time signature.
pub const LEFT_MARGIN: f32 = 90.0;
const MIN_BAR_WIDTH: f32 = 360.0;
pub const MIN_WIDTH: f32 = MIN_BAR_WIDTH + LEFT_MARGIN + 10.0;

/// A note shown under the mouse before it is placed.
#[derive(Clone, Copy, Debug)]
pub struct Ghost {
    pub hand: Hand,
    pub tick: u32,
    pub offset: i32,
    pub rest: bool,
    /// The duration picked in the toolbar; each note of a triplet is an eighth.
    pub dur: Duration,
    /// Three beamed eighths with a "3", as a triplet is written.
    pub triplet: bool,
}

/// What to draw on top of the lesson.
#[derive(Default)]
pub struct Marks {
    pub selected: Option<(Hand, usize)>,
    pub playing: Vec<(Hand, usize)>,
    pub ghost: Option<Ghost>,
    /// The bar each hand (left, right) is writing, shaded behind the staff.
    pub active_bars: Option<[u8; 2]>,
}

fn music(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(MUSIC_FONT.into()))
}

/// Bars fill the width; at least one per row, no more than the lesson has.
pub fn layout_for(rect: Rect, bars: u8) -> Layout {
    let usable = (rect.width() - LEFT_MARGIN - 10.0).max(MIN_BAR_WIDTH);
    let bars_per_row = ((usable / MIN_BAR_WIDTH).floor() as u8).clamp(1, bars.max(1));
    Layout {
        bars_per_row,
        bar_width: usable / bars_per_row as f32,
        left_margin: rect.left() + LEFT_MARGIN,
        top: rect.top() + 10.0,
    }
}

pub fn rows(lay: &Layout, bars: u8) -> u8 {
    bars.div_ceil(lay.bars_per_row).max(1)
}

/// Centre of every notehead and rest, for hit testing: `(hand, element index, position)`.
pub fn heads(lesson: &Lesson, lay: &Layout) -> Vec<(Hand, usize, Pos2)> {
    let bar = lesson.bar_ticks();
    let mut out = Vec::new();
    for hand in [Hand::Right, Hand::Left] {
        for (i, el) in elements(lesson.hand(hand)).iter().enumerate() {
            let (row, x) = lay.x_of(el.tick, bar);
            let offset = el.pitch.map_or(4, |p| step_offset(hand, p.diatonic()));
            out.push((hand, i, pos2(x, lay.y_of(row, hand, offset))));
        }
    }
    out
}

pub fn draw(p: &Painter, lesson: &Lesson, lay: &Layout, marks: &Marks) {
    let line = Stroke::new(1.0, INK);
    let bar_ticks = lesson.bar_ticks();
    for (hand, bar) in marks.active_bars.into_iter().flat_map(|[l, r]| [(Hand::Left, l), (Hand::Right, r)]) {
        if bar >= lesson.bars {
            continue;
        }
        let (row, col) = (bar / lay.bars_per_row, bar % lay.bars_per_row);
        let x = lay.barline_x(col);
        let (top, bottom) = (lay.y_of(row, hand, 8) - G, lay.y_of(row, hand, 0) + G);
        p.rect_filled(Rect::from_min_max(pos2(x, top), pos2(x + lay.bar_width, bottom)), 4.0, TINT);
    }
    for row in 0..rows(lay, lesson.bars) {
        let first_bar = row * lay.bars_per_row;
        let in_row = lay.bars_per_row.min(lesson.bars - first_bar);
        let x_start = lay.left_margin - LEFT_MARGIN + 12.0;
        let x_end = lay.barline_x(in_row);
        for col in 0..in_row {
            let bar = first_bar + col;
            let active = marks.active_bars.is_some_and(|bars| bars.contains(&bar));
            let x = lay.barline_x(col);
            let y = lay.system_top(row) + G;
            p.text(pos2(x, y), Align2::LEFT_CENTER, format!("Ô {}", bar + 1),
                FontId::proportional(13.0), if active { ACCENT } else { LIGHT });
            if active {
                p.line_segment([pos2(x, y + G), pos2(x + lay.bar_width, y + G)], Stroke::new(2.0, ACCENT));
            }
        }
        for hand in [Hand::Right, Hand::Left] {
            for o in (0..=8).step_by(2) {
                let y = lay.y_of(row, hand, o);
                p.line_segment([pos2(x_start, y), pos2(x_end, y)], Stroke::new(1.0, LIGHT));
            }
        }
        let top = lay.y_of(row, Hand::Right, 8);
        let bottom = lay.y_of(row, Hand::Left, 0);
        p.line_segment([pos2(x_start, top), pos2(x_start, bottom)], Stroke::new(3.0, INK));
        // Clefs: the treble clef curls round the G line, the bass clef's dots sit round the F line.
        let clef_x = x_start + 2.2 * G;
        Glyph::Treble.draw(p, pos2(clef_x, lay.y_of(row, Hand::Right, 2)), INK, false);
        Glyph::Bass.draw(p, pos2(clef_x, lay.y_of(row, Hand::Left, 6)), INK, false);
        if row == 0 {
            let x = x_start + 52.0;
            let digits = FontId::proportional(2.6 * G);
            for hand in [Hand::Right, Hand::Left] {
                for (o, n) in [(6, lesson.beats), (2, lesson.meter().unit())] {
                    p.text(pos2(x, lay.y_of(0, hand, o)), Align2::CENTER_CENTER, n.to_string(), digits.clone(), INK);
                }
            }
        }
        for col in 1..=in_row {
            let x = lay.barline_x(col);
            p.line_segment([pos2(x, top), pos2(x, bottom)], line);
            if first_bar + col == lesson.bars {
                p.line_segment([pos2(x - 4.0, top), pos2(x - 4.0, bottom)], line);
                p.line_segment([pos2(x + 1.0, top), pos2(x + 1.0, bottom)], Stroke::new(3.0, INK));
            }
        }
    }

    for hand in [Hand::Right, Hand::Left] {
        draw_hand(p, lesson, lay, hand, marks);
    }

    for (tick, label) in count_row(lesson) {
        let (row, x) = lay.x_of(tick, bar_ticks);
        let text = |dx: f32, color| {
            let at = pos2(x + dx, lay.count_y(row));
            p.text(at, Align2::CENTER_CENTER, &label, FontId::proportional(1.4 * G), color);
        };
        // In 6/8 the counts on a beat stand out. Written twice: there is no bold font.
        if lesson.meter().is_compound() && (tick % bar_ticks).is_multiple_of(lesson.meter().beat_ticks()) {
            text(0.0, INK);
            text(0.7, INK);
        } else {
            text(0.0, LIGHT);
        }
    }

    if let Some(g) = marks.ghost {
        let (row, x) = lay.x_of(g.tick, bar_ticks);
        if g.rest {
            draw_rest(p, lay, row, g.hand, x, g.dur, GHOST);
        } else {
            let y = lay.y_of(row, g.hand, g.offset);
            for o in ledger_lines(g.offset) {
                let ly = lay.y_of(row, g.hand, o);
                p.line_segment([pos2(x - 1.2 * G, ly), pos2(x + 1.2 * G, ly)], Stroke::new(1.0, GHOST));
            }
            let up = stem_up(g.offset);
            let tip = if up { y - 3.5 * G } else { y + 3.5 * G };
            if g.triplet {
                let xs = [0, 4, 8].map(|t| lay.x_of(g.tick + t, bar_ticks).1);
                for x in xs {
                    for o in ledger_lines(g.offset) {
                        let ly = lay.y_of(row, g.hand, o);
                        p.line_segment([pos2(x - 1.2 * G, ly), pos2(x + 1.2 * G, ly)], Stroke::new(1.0, GHOST));
                    }
                    draw_note(p, x, y, g.offset, Duration::Eighth, GHOST, (up, tip), false);
                }
                let (a, b) = (xs[0] + stem_offset(up), xs[2] + stem_offset(up));
                p.line_segment([pos2(a, tip), pos2(b, tip)], Stroke::new(0.5 * G, GHOST));
                let label_y = tip + if up { -1.2 * G } else { 1.2 * G };
                p.text(pos2((a + b) / 2.0, label_y), Align2::CENTER_CENTER, "3", FontId::proportional(1.5 * G), GHOST);
            } else {
                draw_note(p, x, y, g.offset, g.dur, GHOST, (up, tip), true);
            }
        }
    }
}

fn stem_offset(up: bool) -> f32 {
    if up { 0.56 * G } else { -0.56 * G }
}

fn dotted(d: Duration) -> bool {
    matches!(d, Duration::DottedHalf | Duration::DottedQuarter | Duration::DottedEighth)
}

fn draw_hand(p: &Painter, lesson: &Lesson, lay: &Layout, hand: Hand, marks: &Marks) {
    let items = lesson.hand(hand);
    let els = elements(items);
    let accidentals = shown_accidentals(items, lesson.bar_ticks());
    let groups = beam_groups(items, lesson.meter());
    let bar_ticks = lesson.bar_ticks();
    let pos = |el: &El| -> (u8, f32, i32) {
        let (row, x) = lay.x_of(el.tick, bar_ticks);
        (row, x, el.pitch.map_or(4, |p| step_offset(hand, p.diatonic())))
    };
    let color = |i: usize| {
        if marks.playing.contains(&(hand, i)) {
            PLAYING
        } else if marks.selected == Some((hand, i)) {
            ACCENT
        } else {
            INK
        }
    };

    // Beamed notes: index -> (stem up, stem tip y).
    let mut beamed = std::collections::HashMap::new();
    for g in &groups {
        let notes: Vec<usize> = g.iter().copied().filter(|&i| els[i].pitch.is_some()).collect();
        let triplet = els[g[0]].dur.is_none();
        let ys: Vec<f32> = notes.iter().map(|&i| {
            let (row, _, o) = pos(&els[i]);
            lay.y_of(row, hand, o)
        }).collect();
        let (row, _, _) = pos(&els[g[0]]);
        let up = if notes.is_empty() {
            hand == Hand::Right
        } else {
            notes.iter().map(|&i| pos(&els[i]).2).sum::<i32>() < 4 * notes.len() as i32
        };
        let beam_y = if notes.is_empty() {
            lay.y_of(row, hand, if up { 12 } else { -4 })
        } else if up {
            ys.iter().copied().fold(f32::MAX, f32::min) - 3.5 * G
        } else {
            ys.iter().copied().fold(f32::MIN, f32::max) + 3.5 * G
        };
        if notes.len() >= 2 {
            let stem_x = |i: usize| pos(&els[i]).1 + stem_offset(up);
            // From the middle of the stems to their outer edges.
            let beam = |a: f32, b: f32, y: f32| {
                let edge = (STEM_WIDTH / 2.0).copysign(b - a);
                p.line_segment([pos2(a - edge, y), pos2(b + edge, y)], Stroke::new(0.5 * G, INK));
            };
            beam(stem_x(notes[0]), stem_x(*notes.last().unwrap()), beam_y);
            // Second beam between sixteenths, a stub for a sixteenth next to a longer note.
            let y2 = beam_y + if up { 0.8 * G } else { -0.8 * G };
            for (k, &i) in notes.iter().enumerate() {
                if els[i].ticks > 3 {
                    continue;
                }
                let next = notes.get(k + 1).filter(|&&j| els[j].ticks <= 3);
                let prev = k.checked_sub(1).map(|k| notes[k]).filter(|&j| els[j].ticks <= 3);
                match (prev, next) {
                    (_, Some(&j)) => {
                        beam(stem_x(i), stem_x(j), y2);
                    }
                    (None, None) => {
                        let dir = if k == 0 { 1.0 } else { -1.0 };
                        let x = stem_x(i);
                        beam(x, x + dir * G, y2);
                    }
                    _ => {}
                }
            }
            for &i in &notes {
                beamed.insert(i, (up, beam_y));
            }
        }
        if triplet {
            let (a, b) = (pos(&els[g[0]]).1, pos(&els[*g.last().unwrap()]).1);
            let y = beam_y + if up { -1.2 * G } else { 1.2 * G };
            p.text(pos2((a + b) / 2.0, y), Align2::CENTER_CENTER, "3", FontId::proportional(1.5 * G), INK);
        }
    }

    for (i, el) in els.iter().enumerate() {
        let (row, x, offset) = pos(el);
        let c = color(i);
        let d = el.written();
        let Some(_) = el.pitch else {
            // A rest for the whole bar is a whole rest in every meter.
            draw_rest(p, lay, row, hand, x, if el.ticks == bar_ticks { Duration::Whole } else { d }, c);
            continue;
        };
        let y = lay.y_of(row, hand, offset);
        for o in ledger_lines(offset) {
            let ly = lay.y_of(row, hand, o);
            p.line_segment([pos2(x - 1.2 * G, ly), pos2(x + 1.2 * G, ly)], Stroke::new(1.0, INK));
        }
        let stem = beamed.get(&i).copied().unwrap_or_else(|| {
            let up = stem_up(offset);
            (up, if up { y - 3.5 * G } else { y + 3.5 * G })
        });
        draw_note(p, x, y, offset, d, c, stem, !beamed.contains_key(&i));
        if let Some(alter) = accidentals[i] {
            let glyph = match alter {
                1 => "♯",
                -1 => "♭",
                _ => "♮",
            };
            p.text(pos2(x - 1.6 * G, y), Align2::CENTER_CENTER, glyph, music(2.4 * G), c);
        }
        if el.tied {
            // On the side of the heads away from the stem.
            let dir = if stem.0 { 1.0 } else { -1.0 };
            let (from_row, from_x, _) = pos(&els[i - 1]);
            let arc = |row: u8, x1: f32, x2: f32| {
                let y = lay.y_of(row, hand, offset) + dir * 0.8 * G;
                let points = [pos2(x1, y), pos2((x1 + x2) / 2.0, y + dir * 1.4 * G), pos2(x2, y)];
                let stroke = Stroke::new(1.5, c);
                p.add(QuadraticBezierShape::from_points_stroke(points, false, Color32::TRANSPARENT, stroke));
            };
            if from_row == row {
                arc(row, from_x + 0.4 * G, x - 0.4 * G);
            } else {
                arc(from_row, from_x + 0.4 * G, lay.barline_x(lay.bars_per_row));
                arc(row, lay.barline_x(0), x - 0.4 * G);
            }
        }
    }
}

/// The note BPM counts, small enough for a line of text.
pub fn beat_note(p: &Painter, center: Pos2, d: Duration) {
    let (x, y) = (center.x - 3.0, center.y + 9.0);
    // On a space, so that the dot stands level with the head.
    draw_note(p, x, y, 1, d, INK, (true, y - 21.0), false);
}

/// Head, dot, stem and (when `flag`) the flag of one note; `stem` is its direction and tip.
pub fn tool_note(p: &Painter, center: Pos2, d: Duration, c: Color32) {
    let y = center.y + if d == Duration::Whole { 0.0 } else { 12.0 };
    let x = center.x - if matches!(d, Duration::Eighth | Duration::Sixteenth) { 4.0 } else { 0.0 };
    draw_note(p, x, y, 0, d, c, (true, y - 29.0), true);
}

#[allow(clippy::too_many_arguments)]
fn draw_note(p: &Painter, x: f32, y: f32, offset: i32, d: Duration, c: Color32, stem: (bool, f32), flag: bool) {
    let head = match d {
        Duration::Whole => Glyph::Whole,
        Duration::Half | Duration::DottedHalf => Glyph::Half,
        _ => Glyph::Black,
    };
    head.draw(p, pos2(x, y), c, false);
    if dotted(d) {
        let dy = if offset % 2 == 0 { -G / 2.0 } else { 0.0 };
        p.circle_filled(pos2(x + 1.3 * G, y + dy), 0.18 * G, c);
    }
    if d == Duration::Whole {
        return;
    }
    let (up, tip) = stem;
    let sx = x + stem_offset(up);
    let dir = if up { 1.0 } else { -1.0 };
    p.line_segment([pos2(sx, y - dir * 0.16 * G), pos2(sx, tip)], Stroke::new(STEM_WIDTH, c));
    if flag {
        let glyph = match d {
            Duration::Eighth | Duration::DottedEighth => Glyph::Flag,
            Duration::Sixteenth => Glyph::DoubleFlag,
            _ => return,
        };
        glyph.draw(p, pos2(sx, tip), c, !up);
    }
}

fn draw_rest(p: &Painter, lay: &Layout, row: u8, hand: Hand, x: f32, d: Duration, c: Color32) {
    let block = |from: i32, to: i32| {
        let r = Rect::from_x_y_ranges(x - 0.6 * G..=x + 0.6 * G, lay.y_of(row, hand, from)..=lay.y_of(row, hand, to));
        p.rect_filled(r, 0.0, c);
    };
    match d {
        // A whole rest hangs from the fourth line, a half rest sits on the middle line.
        Duration::Whole => block(6, 5),
        Duration::Half | Duration::DottedHalf => block(5, 4),
        _ => {
            let glyph = match d {
                Duration::Quarter | Duration::DottedQuarter => "𝄽",
                Duration::Eighth | Duration::DottedEighth => "𝄾",
                _ => "𝄿",
            };
            p.text(pos2(x, lay.y_of(row, hand, 4)), Align2::CENTER_CENTER, glyph, music(4.0 * G), c);
        }
    }
    if dotted(d) {
        p.circle_filled(pos2(x + 1.3 * G, lay.y_of(row, hand, 5)), 0.18 * G, c);
    }
}
