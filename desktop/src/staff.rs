//! Staff geometry: where pitches and ticks go on the grand staff, and what to draw for them.

use std::collections::HashMap;

use tapnotes_core::clock::TICKS_PER_QUARTER;
use tapnotes_core::lesson::{Duration, Element, Hand, Item, Pitch, Step};

/// Pixels between two staff lines. One step (line to space) is half of it.
pub const LINE_GAP: f32 = 10.0;
/// Space inside a bar before its first note.
pub const BAR_PAD: f32 = 20.0;
/// Space inside a bar after its last note.
const BAR_END_PAD: f32 = 10.0;
/// Height of one system, including the beat counts and per-bar playback buttons.
pub const SYSTEM_HEIGHT: f32 = 29.0 * LINE_GAP;
/// From the top of a system to the bottom line of its treble staff.
const TREBLE_BOTTOM: f32 = 9.0 * LINE_GAP;
/// From the bottom line of the treble staff to the bottom line of the bass staff.
const STAFF_DISTANCE: f32 = 12.0 * LINE_GAP;

fn d(step: Step, octave: i8) -> i32 {
    Pitch { step, octave, alter: 0 }.diatonic()
}

/// Diatonic position of the bottom line: E4 for the treble staff, G2 for the bass staff.
pub fn bottom_line(hand: Hand) -> i32 {
    match hand {
        Hand::Right => d(Step::E, 4),
        Hand::Left => d(Step::G, 2),
    }
}

/// Steps above the bottom line.
pub fn step_offset(hand: Hand, diatonic: i32) -> i32 {
    diatonic - bottom_line(hand)
}

pub fn diatonic_at(hand: Hand, offset: i32) -> i32 {
    bottom_line(hand) + offset
}

pub fn clamp_to_range(hand: Hand, diatonic: i32) -> i32 {
    let (lo, hi) = hand.range();
    diatonic.clamp(lo, hi)
}

/// Offsets of the ledger lines a note at `offset` needs.
pub fn ledger_lines(offset: i32) -> Vec<i32> {
    if offset <= -2 {
        (offset..=-2).rev().filter(|o| o % 2 == 0).collect()
    } else if offset >= 10 {
        (10..=offset).filter(|o| o % 2 == 0).collect()
    } else {
        Vec::new()
    }
}

/// Stems point up for notes below the middle line.
pub fn stem_up(offset: i32) -> bool {
    offset < 4
}

/// One note or rest as drawn: a triplet gives three.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct El {
    pub tick: u32,
    pub ticks: u32,
    pub pitch: Option<Pitch>,
    /// `None` inside a triplet, where each element is a triplet eighth.
    pub dur: Option<Duration>,
}

impl El {
    /// The written value: eighth for a triplet element.
    pub fn written(&self) -> Duration {
        self.dur.unwrap_or(Duration::Eighth)
    }
}

pub fn elements(items: &[Item]) -> Vec<El> {
    let mut out = Vec::new();
    let mut tick = 0;
    let pitch = |e: &Element| match e {
        Element::Note(p) => Some(*p),
        Element::Rest => None,
    };
    for item in items {
        match item {
            Item::Single { dur, elem } => {
                out.push(El { tick, ticks: dur.ticks(), pitch: pitch(elem), dur: Some(*dur) })
            }
            Item::Triplet(elems) => {
                for (i, e) in elems.iter().enumerate() {
                    out.push(El { tick: tick + i as u32 * 4, ticks: 4, pitch: pitch(e), dur: None });
                }
            }
        }
        tick += item.ticks();
    }
    out
}

/// The accidental to draw before each element: shown when it differs from what the bar
/// has had so far on that line or space (natural at the start of every bar).
pub fn shown_accidentals(items: &[Item], bar_ticks: u32) -> Vec<Option<i8>> {
    let mut state: HashMap<i32, i8> = HashMap::new();
    let mut bar = 0;
    elements(items)
        .iter()
        .map(|el| {
            if el.tick / bar_ticks != bar {
                bar = el.tick / bar_ticks;
                state.clear();
            }
            let p = el.pitch?;
            let current = state.insert(p.diatonic(), p.alter).unwrap_or(0);
            (current != p.alter).then_some(p.alter)
        })
        .collect()
}

/// Element indices joined by a beam: notes shorter than a quarter, next to each other in the
/// same beat, two or more; and every triplet.
pub fn beam_groups(items: &[Item]) -> Vec<Vec<usize>> {
    let els = elements(items);
    let mut groups = Vec::new();
    let mut run: Vec<usize> = Vec::new();
    let flush = |run: &mut Vec<usize>, groups: &mut Vec<Vec<usize>>| {
        if run.len() >= 2 {
            groups.push(std::mem::take(run));
        }
        run.clear();
    };
    for (i, el) in els.iter().enumerate() {
        let beamable = el.dur.is_some() && el.pitch.is_some() && el.ticks < TICKS_PER_QUARTER;
        let same_beat = run
            .last()
            .is_some_and(|&j| els[j].tick / TICKS_PER_QUARTER == el.tick / TICKS_PER_QUARTER);
        if !(beamable && same_beat) {
            flush(&mut run, &mut groups);
        }
        if beamable {
            run.push(i);
        }
    }
    flush(&mut run, &mut groups);
    // Triplets: every group of three elements.
    let mut tick_groups: Vec<Vec<usize>> = Vec::new();
    for (i, el) in els.iter().enumerate() {
        if el.dur.is_none() {
            match tick_groups.last_mut() {
                Some(g) if g.len() < 3 && els[g[0]].tick / TICKS_PER_QUARTER == el.tick / TICKS_PER_QUARTER => {
                    g.push(i)
                }
                _ => tick_groups.push(vec![i]),
            }
        }
    }
    groups.extend(tick_groups);
    groups.sort();
    groups
}

/// Where bars go on screen. Every bar is as wide as the others.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub bars_per_row: u8,
    pub bar_width: f32,
    pub left_margin: f32,
    pub top: f32,
}

impl Layout {
    /// Row and x of `tick`. A tick at a barline belongs to the bar after it.
    pub fn x_of(&self, tick: u32, bar_ticks: u32) -> (u8, f32) {
        let bar = tick / bar_ticks;
        let row = (bar / self.bars_per_row as u32) as u8;
        let col = (bar % self.bars_per_row as u32) as f32;
        let inner = self.bar_width - BAR_PAD - BAR_END_PAD;
        let frac = (tick % bar_ticks) as f32 / bar_ticks as f32;
        (row, self.left_margin + col * self.bar_width + BAR_PAD + frac * inner)
    }

    /// x of the barline before bar `col` of a row.
    pub fn barline_x(&self, col: u8) -> f32 {
        self.left_margin + col as f32 * self.bar_width
    }

    pub fn system_top(&self, row: u8) -> f32 {
        self.top + row as f32 * SYSTEM_HEIGHT
    }

    /// y of the bottom line of that hand's staff.
    pub fn staff_bottom(&self, row: u8, hand: Hand) -> f32 {
        let treble = self.system_top(row) + TREBLE_BOTTOM;
        match hand {
            Hand::Right => treble,
            Hand::Left => treble + STAFF_DISTANCE,
        }
    }

    pub fn y_of(&self, row: u8, hand: Hand, offset: i32) -> f32 {
        self.staff_bottom(row, hand) - offset as f32 * LINE_GAP / 2.0
    }

    /// y of the count labels of a row.
    pub fn count_y(&self, row: u8) -> f32 {
        self.staff_bottom(row, Hand::Left) + 3.5 * LINE_GAP
    }

    pub fn play_button_rect(&self, bar: u8) -> eframe::egui::Rect {
        let (row, col) = (bar / self.bars_per_row, bar % self.bars_per_row);
        let x = self.barline_x(col) + self.bar_width / 2.0;
        let y = self.count_y(row) + 2.6 * LINE_GAP;
        eframe::egui::Rect::from_center_size(eframe::egui::pos2(x, y), eframe::egui::vec2(36.0, 30.0))
    }

    /// The row, staff and step under a y position. The staves split halfway between them.
    pub fn pick(&self, y: f32) -> Option<(u8, Hand, i32)> {
        if y < self.top {
            return None;
        }
        let row = ((y - self.top) / SYSTEM_HEIGHT) as u8;
        let split = self.staff_bottom(row, Hand::Right) + 4.0 * LINE_GAP;
        let hand = if y < split { Hand::Right } else { Hand::Left };
        let offset = ((self.staff_bottom(row, hand) - y) / (LINE_GAP / 2.0)).round() as i32;
        Some((row, hand, offset))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tapnotes_core::lesson::{Duration, Element, Item, Pitch, Step};

    fn d(step: Step, octave: i8) -> i32 {
        Pitch { step, octave, alter: 0 }.diatonic()
    }
    fn note(dur: Duration, step: Step, octave: i8, alter: i8) -> Item {
        Item::Single { dur, elem: Element::Note(Pitch { step, octave, alter }) }
    }
    fn rest(dur: Duration) -> Item {
        Item::Single { dur, elem: Element::Rest }
    }

    #[test]
    fn staff_positions() {
        assert_eq!(step_offset(Hand::Right, d(Step::E, 4)), 0);
        assert_eq!(step_offset(Hand::Right, d(Step::G, 4)), 2); // second line
        assert_eq!(step_offset(Hand::Left, d(Step::G, 2)), 0);
        assert_eq!(diatonic_at(Hand::Left, 8), d(Step::A, 3)); // bass top line
        assert_eq!(clamp_to_range(Hand::Right, d(Step::C, 2)), d(Step::A, 3));
        assert_eq!(ledger_lines(-2), vec![-2]); // C4 under the treble staff
        assert_eq!(ledger_lines(-4), vec![-2, -4]);
        assert_eq!(ledger_lines(-3), vec![-2]);
        assert_eq!(ledger_lines(11), vec![10]);
        assert_eq!(ledger_lines(5), Vec::<i32>::new());
        assert!(stem_up(3) && !stem_up(4));
    }

    #[test]
    fn accidentals_within_bar() {
        use Duration::*;
        let items = vec![
            note(Quarter, Step::F, 4, 1),
            note(Quarter, Step::F, 4, 0),
            note(Quarter, Step::F, 4, 1),
            rest(Quarter),
            note(Whole, Step::F, 4, 1),
        ];
        assert_eq!(shown_accidentals(&items, 48), vec![Some(1), Some(0), Some(1), None, Some(1)]);
    }

    #[test]
    fn beams_by_beat() {
        use Duration::*;
        let items = vec![
            note(Eighth, Step::C, 4, 0),
            note(Eighth, Step::C, 4, 0),
            note(Quarter, Step::C, 4, 0),
            note(Eighth, Step::C, 4, 0),
            rest(Eighth),
            note(Quarter, Step::C, 4, 0),
            Item::Triplet([Element::Rest; 3]),
        ];
        assert_eq!(beam_groups(&items), vec![vec![0, 1], vec![6, 7, 8]]);
    }

    #[test]
    fn x_layout_proportional() {
        let lay = Layout { bars_per_row: 2, bar_width: 400.0, left_margin: 80.0, top: 0.0 };
        assert_eq!(lay.x_of(0, 48), (0, 80.0 + BAR_PAD));
        assert_eq!(lay.x_of(48, 48), (0, 480.0 + BAR_PAD));
        assert_eq!(lay.x_of(96, 48).0, 1); // third bar wraps
        assert!(lay.x_of(24, 48).1 > lay.x_of(12, 48).1);
    }

    #[test]
    fn playback_buttons_fit_between_counts_and_next_system() {
        let lay = Layout { bars_per_row: 2, bar_width: 400.0, left_margin: 80.0, top: 10.0 };
        for bar in 0..4 {
            let row = bar / lay.bars_per_row;
            let button = lay.play_button_rect(bar);
            assert!(button.top() >= lay.count_y(row) + LINE_GAP);
            assert!(button.bottom() + 2.0 <= lay.system_top(row + 1));
        }
    }

    #[test]
    fn y_and_pick_round_trip() {
        let lay = Layout { bars_per_row: 2, bar_width: 400.0, left_margin: 80.0, top: 0.0 };
        for (row, hand, offset) in [(0, Hand::Right, 2), (1, Hand::Left, -3), (0, Hand::Left, 9)] {
            let y = lay.y_of(row, hand, offset);
            assert_eq!(lay.pick(y), Some((row, hand, offset)));
        }
    }
}
