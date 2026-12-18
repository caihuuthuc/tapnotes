//! Paints the grand staff: right hand on the treble staff, left hand on the bass staff.

use eframe::egui::{Align2, Color32, FontFamily, FontId, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};
use tapnotes_core::lesson::{Duration, Hand, Lesson};
use tapnotes_core::timeline::count_row;

use crate::app::MUSIC_FONT;
use crate::staff::{
    El, LINE_GAP, Layout, beam_groups, elements, ledger_lines, shown_accidentals, stem_up, step_offset,
};

const G: f32 = LINE_GAP;
pub const INK: Color32 = Color32::from_gray(30);
pub const ACCENT: Color32 = Color32::from_rgb(124, 77, 255);
const GHOST: Color32 = Color32::from_rgba_premultiplied(60, 40, 130, 90);
const LIGHT: Color32 = Color32::from_gray(120);
/// Room left of the first bar for the clef and time signature.
pub const LEFT_MARGIN: f32 = 90.0;
const MIN_BAR_WIDTH: f32 = 360.0;

/// A note shown under the mouse before it is placed.
#[derive(Clone, Copy, Debug)]
pub struct Ghost {
    pub hand: Hand,
    pub tick: u32,
    pub offset: i32,
    pub rest: bool,
}

/// What to draw on top of the lesson.
#[derive(Default)]
pub struct Marks {
    pub highlight: Vec<(Hand, usize)>,
    pub ghost: Option<Ghost>,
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
    for row in 0..rows(lay, lesson.bars) {
        let first_bar = row * lay.bars_per_row;
        let in_row = lay.bars_per_row.min(lesson.bars - first_bar);
        let x_start = lay.left_margin - LEFT_MARGIN + 12.0;
        let x_end = lay.barline_x(in_row);
        for hand in [Hand::Right, Hand::Left] {
            for o in (0..=8).step_by(2) {
                let y = lay.y_of(row, hand, o);
                p.line_segment([pos2(x_start, y), pos2(x_end, y)], line);
            }
        }
        let top = lay.y_of(row, Hand::Right, 8);
        let bottom = lay.y_of(row, Hand::Left, 0);
        p.line_segment([pos2(x_start, top), pos2(x_start, bottom)], Stroke::new(3.0, INK));
        // Clefs: the treble clef curls round the G line, the bass clef's dots sit round the F line.
        p.text(pos2(x_start + 6.0, lay.y_of(row, Hand::Right, 2)), Align2::LEFT_CENTER, "𝄞", music(6.5 * G), INK);
        p.text(pos2(x_start + 6.0, lay.y_of(row, Hand::Left, 6)), Align2::LEFT_CENTER, "𝄢", music(3.4 * G), INK);
        if row == 0 {
            let x = x_start + 52.0;
            let digits = FontId::proportional(2.6 * G);
            for hand in [Hand::Right, Hand::Left] {
                for (o, n) in [(6, lesson.beats), (2, 4)] {
                    p.text(pos2(x, lay.y_of(0, hand, o)), Align2::CENTER_CENTER, n.to_string(), digits.clone(), INK);
                }
            }
            p.text(pos2(x_start, top - 3.0 * G), Align2::LEFT_BOTTOM, "Tay phải", FontId::proportional(12.0), LIGHT);
            p.text(
                pos2(x_start, lay.y_of(0, Hand::Left, 8) - 2.5 * G),
                Align2::LEFT_BOTTOM,
                "Tay trái",
                FontId::proportional(12.0),
                LIGHT,
            );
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
        p.text(pos2(x, lay.count_y(row)), Align2::CENTER_CENTER, label, FontId::proportional(1.4 * G), LIGHT);
    }

    if let Some(g) = marks.ghost {
        let (row, x) = lay.x_of(g.tick, bar_ticks);
        if g.rest {
            p.text(pos2(x, lay.y_of(row, g.hand, 4)), Align2::CENTER_CENTER, "𝄽", music(4.0 * G), GHOST);
        } else {
            let y = lay.y_of(row, g.hand, g.offset);
            for o in ledger_lines(g.offset) {
                let ly = lay.y_of(row, g.hand, o);
                p.line_segment([pos2(x - 1.2 * G, ly), pos2(x + 1.2 * G, ly)], Stroke::new(1.0, GHOST));
            }
            p.add(Shape::ellipse_filled(pos2(x, y), vec2(0.62 * G, 0.45 * G), GHOST));
        }
    }
}

fn hollow(d: Duration) -> bool {
    d.ticks() >= Duration::Half.ticks() && d != Duration::DottedQuarter
}

fn flags(d: Duration) -> u8 {
    match d {
        Duration::Eighth | Duration::DottedEighth => 1,
        Duration::Sixteenth => 2,
        _ => 0,
    }
}

fn dotted(d: Duration) -> bool {
    matches!(d, Duration::DottedHalf | Duration::DottedQuarter | Duration::DottedEighth)
}

fn draw_hand(p: &Painter, lesson: &Lesson, lay: &Layout, hand: Hand, marks: &Marks) {
    let items = lesson.hand(hand);
    let els = elements(items);
    let accidentals = shown_accidentals(items, lesson.bar_ticks());
    let groups = beam_groups(items);
    let bar_ticks = lesson.bar_ticks();
    let pos = |el: &El| -> (u8, f32, i32) {
        let (row, x) = lay.x_of(el.tick, bar_ticks);
        (row, x, el.pitch.map_or(4, |p| step_offset(hand, p.diatonic())))
    };
    let color = |i: usize| if marks.highlight.contains(&(hand, i)) { ACCENT } else { INK };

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
            let stem_x = |i: usize| pos(&els[i]).1 + if up { 0.58 * G } else { -0.58 * G };
            let (a, b) = (stem_x(notes[0]), stem_x(*notes.last().unwrap()));
            p.line_segment([pos2(a, beam_y), pos2(b, beam_y)], Stroke::new(0.5 * G, INK));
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
                        p.line_segment([pos2(stem_x(i), y2), pos2(stem_x(j), y2)], Stroke::new(0.5 * G, INK));
                    }
                    (None, None) => {
                        let dir = if k == 0 { 1.0 } else { -1.0 };
                        let x = stem_x(i);
                        p.line_segment([pos2(x, y2), pos2(x + dir * G, y2)], Stroke::new(0.5 * G, INK));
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
            draw_rest(p, lay, row, hand, x, d, c);
            continue;
        };
        let y = lay.y_of(row, hand, offset);
        for o in ledger_lines(offset) {
            let ly = lay.y_of(row, hand, o);
            p.line_segment([pos2(x - 1.2 * G, ly), pos2(x + 1.2 * G, ly)], Stroke::new(1.0, INK));
        }
        let radius = vec2(0.62 * G, 0.45 * G);
        if hollow(d) {
            p.add(Shape::ellipse_stroke(pos2(x, y), radius, Stroke::new(1.6, c)));
        } else {
            p.add(Shape::ellipse_filled(pos2(x, y), radius, c));
        }
        if let Some(alter) = accidentals[i] {
            let glyph = match alter {
                1 => "♯",
                -1 => "♭",
                _ => "♮",
            };
            p.text(pos2(x - 1.6 * G, y), Align2::CENTER_CENTER, glyph, music(2.4 * G), c);
        }
        if dotted(d) {
            let dy = if offset % 2 == 0 { -G / 2.0 } else { 0.0 };
            p.circle_filled(pos2(x + 1.3 * G, y + dy), 0.18 * G, c);
        }
        if d == Duration::Whole {
            continue;
        }
        let (up, tip) = match beamed.get(&i) {
            Some(&(up, tip)) => (up, tip),
            None => {
                let up = stem_up(offset);
                (up, if up { y - 3.5 * G } else { y + 3.5 * G })
            }
        };
        let sx = x + if up { 0.58 * G } else { -0.58 * G };
        p.line_segment([pos2(sx, y), pos2(sx, tip)], Stroke::new(1.2, c));
        if !beamed.contains_key(&i) {
            for f in 0..flags(d) {
                let fy = tip + f as f32 * if up { 0.8 * G } else { -0.8 * G };
                let end = pos2(sx + 0.9 * G, fy + if up { 1.6 * G } else { -1.6 * G });
                p.line_segment([pos2(sx, fy), end], Stroke::new(1.6, c));
            }
        }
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
