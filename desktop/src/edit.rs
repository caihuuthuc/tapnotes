//! Editing a lesson one bar at a time: add notes, change pitch, rests, bars.
//! Rests are the empty space of a bar: the editor rewrites them around the notes.
//! An element index counts every note and rest, three for a triplet.

use std::ops::Range;

use tapnotes_core::clock::TICKS_PER_QUARTER;
use tapnotes_core::lesson::{Duration, Element, Hand, Item, Lesson, MAX_BARS, Meter, Pitch, Step};
use tapnotes_core::timeline::{can_tie, rests, silence};

use crate::staff::{clamp_to_range, elements};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Whole,
    Half,
    Quarter,
    Eighth,
    Sixteenth,
    Triplet,
}

impl Tool {
    /// Whether a dot can make its note longer.
    pub fn can_dot(self) -> bool {
        matches!(self, Tool::Half | Tool::Quarter | Tool::Eighth)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Editor {
    pub tool: Tool,
    pub dotted: bool,
    pub rest_mode: bool,
    pub selected: Option<(Hand, usize)>,
    /// The bar being written, per hand (left, right).
    pub bars: [u8; 2],
    /// Where the next note goes in that bar, in ticks, per hand (left, right).
    pub cursor: [u32; 2],
    /// The rests added since that bar was opened, from first to last, as the ticks they fill, per hand (left,
    /// right). The lesson may hold one of them as several.
    pub added_rests: [Vec<(u32, u32)>; 2],
}

impl Default for Editor {
    fn default() -> Self {
        Editor {
            tool: Tool::Quarter,
            dotted: false,
            rest_mode: false,
            selected: None,
            bars: [0, 0],
            cursor: [0, 0],
            added_rests: Default::default(),
        }
    }
}

fn slot(hand: Hand) -> usize {
    match hand {
        Hand::Left => 0,
        Hand::Right => 1,
    }
}

fn has_note(item: &Item) -> bool {
    item.elements().iter().any(|e| *e != Element::Rest)
}

/// The items of `bar` as an index range, and its notes with their tick in the bar.
fn bar_span(l: &Lesson, hand: Hand, bar: u8) -> (Range<usize>, Vec<(u32, Item)>) {
    let bar_ticks = l.bar_ticks();
    let start = bar as u32 * bar_ticks;
    let items = l.hand(hand);
    let (mut first, mut end) = (None, items.len());
    let mut notes = Vec::new();
    let mut tick = 0;
    for (i, item) in items.iter().enumerate() {
        if tick >= start + bar_ticks {
            end = i;
            break;
        }
        if tick >= start {
            first.get_or_insert(i);
            if has_note(item) {
                notes.push((tick - start, item.clone()));
            }
        }
        tick += item.ticks();
    }
    (first.unwrap_or(end)..end, notes)
}

/// Fills `hand` with rests up to `target` ticks.
fn pad_to(l: &mut Lesson, hand: Hand, target: u32) {
    let bar_ticks = l.bar_ticks();
    let mut used: u32 = l.hand(hand).iter().map(Item::ticks).sum();
    while used < target {
        let bar_end = (used / bar_ticks + 1) * bar_ticks;
        let to = bar_end.min(target);
        let filler = rests(l.meter, used % bar_ticks, used % bar_ticks + (to - used));
        l.hand_mut(hand).extend(filler);
        used = to;
    }
}

/// Rewrites `bar` of `hand` as `notes` (sorted, tick in bar) with rests in between.
fn write_bar(l: &mut Lesson, hand: Hand, bar: u8, notes: Vec<(u32, Item)>, written_end: u32) {
    let bar_ticks = l.bar_ticks();
    // Earlier bars must be complete for this one to start on time.
    pad_to(l, hand, bar as u32 * bar_ticks);
    let (range, _) = bar_span(l, hand, bar);
    let mut items = Vec::new();
    let mut at = 0;
    for (tick, item) in notes {
        items.extend(rests(l.meter, at, tick));
        at = tick + item.ticks();
        items.push(item);
    }
    // Pad a complete bar only when later music depends on its length.
    let end = if range.end < l.hand(hand).len() { bar_ticks } else { written_end };
    items.extend(rests(l.meter, at, end));
    l.hand_mut(hand).splice(range, items);
}

/// Removes every note of `bar` in both hands; later bars keep their place.
pub fn clear_bar(l: &mut Lesson, bar: u8) {
    for hand in [Hand::Left, Hand::Right] {
        if !bar_span(l, hand, bar).0.is_empty() {
            write_bar(l, hand, bar, Vec::new(), 0);
        }
    }
}

/// `bar` alone as a one-bar lesson, and how many elements each hand (left, right) has before it.
pub fn bar_lesson(l: &Lesson, bar: u8) -> (Lesson, [usize; 2]) {
    let mut one = Lesson { bars: 1, left: Vec::new(), right: Vec::new(), ..l.clone() };
    let mut first = [0; 2];
    for hand in [Hand::Left, Hand::Right] {
        let (range, _) = bar_span(l, hand, bar);
        first[slot(hand)] = elements(&l.hand(hand)[..range.start]).len();
        *one.hand_mut(hand) = l.hand(hand)[range].to_vec();
        // The note a tie holds on is in the bar before: strike it here.
        if let Some(p) = elements(l.hand(hand)).get(first[slot(hand)]).filter(|el| el.tied).and_then(|el| el.pitch)
            && let Some(e) = one.element_mut(hand, 0)
        {
            *e = Element::Note(p);
        }
    }
    (one, first)
}

/// C4 for the right hand, C3 for the left: where a rest turned into a note lands.
fn default_pitch(hand: Hand) -> Pitch {
    Pitch { step: Step::C, octave: if hand == Hand::Right { 4 } else { 3 }, alter: 0 }
}

impl Editor {
    /// The note value to add; `None` for a triplet or a dot that does not apply.
    pub fn duration(&self) -> Option<Duration> {
        use Duration::*;
        Some(match (self.tool, self.dotted) {
            (Tool::Whole, false) => Whole,
            (Tool::Half, false) => Half,
            (Tool::Half, true) => DottedHalf,
            (Tool::Quarter, false) => Quarter,
            (Tool::Quarter, true) => DottedQuarter,
            (Tool::Eighth, false) => Eighth,
            (Tool::Eighth, true) => DottedEighth,
            (Tool::Sixteenth, false) => Sixteenth,
            _ => return None,
        })
    }

    /// The bar `hand` is writing.
    pub fn bar(&self, hand: Hand) -> u8 {
        self.bars[slot(hand)]
    }

    /// Makes `bar` the one both hands write.
    pub fn activate(&mut self, l: &Lesson, bar: u8) {
        for hand in [Hand::Left, Hand::Right] {
            self.activate_hand(l, hand, bar);
        }
    }

    /// Makes `bar` the one `hand` writes; it continues after its last note there.
    pub fn activate_hand(&mut self, l: &Lesson, hand: Hand, bar: u8) {
        let bar = bar.min(l.bars.saturating_sub(1));
        let (_, notes) = bar_span(l, hand, bar);
        // The tool may have been chosen in a lesson that has triplets.
        if l.meter.is_compound() && self.tool == Tool::Triplet {
            self.tool = Tool::Quarter;
        }
        self.bars[slot(hand)] = bar;
        self.cursor[slot(hand)] = notes.last().map_or(0, |(tick, item)| tick + item.ticks());
        self.added_rests[slot(hand)].clear();
        self.selected = None;
    }

    pub fn select(&mut self, l: &Lesson, at: (Hand, usize)) {
        let tick = elements(l.hand(at.0))[at.1].tick;
        let bar = (tick / l.bar_ticks()) as u8;
        if self.bar(at.0) != bar {
            self.activate_hand(l, at.0, bar);
        }
        self.selected = Some(at);
    }

    /// Where the next note of `hand` goes, in ticks from the start of the lesson.
    pub fn next_tick(&self, l: &Lesson, hand: Hand) -> u32 {
        self.bar(hand) as u32 * l.bar_ticks() + self.cursor[slot(hand)]
    }

    fn ticks(&self) -> Option<u32> {
        match self.tool {
            Tool::Triplet => Some(TICKS_PER_QUARTER),
            _ => self.duration().map(Duration::ticks),
        }
    }

    /// Whether the current tool fits at the cursor without covering a note.
    pub fn can_add(&self, l: &Lesson, hand: Hand) -> bool {
        let at = self.cursor[slot(hand)];
        let Some(len) = self.ticks() else { return false };
        if self.bar(hand) >= l.bars || l.meter.misfit(at, len, self.tool == Tool::Triplet).is_some() {
            return false;
        }
        let (_, notes) = bar_span(l, hand, self.bar(hand));
        notes.iter().all(|(tick, item)| tick + item.ticks() <= at || at + len <= *tick)
    }

    /// Writes the tool at the cursor of `hand`; a triplet gets three equal notes.
    /// In rest mode the cursor skips ahead and the gap stays a rest.
    /// Returns the pitch to play, `None` for a rest or when nothing fits.
    pub fn add(&mut self, l: &mut Lesson, hand: Hand, diatonic: i32) -> Option<Pitch> {
        if !self.can_add(l, hand) {
            return None;
        }
        let at = self.cursor[slot(hand)];
        let pitch = Pitch::from_diatonic(clamp_to_range(hand, diatonic), 0);
        let (_, mut notes) = bar_span(l, hand, self.bar(hand));
        let len = self.ticks().unwrap_or(0);
        if self.rest_mode {
            self.added_rests[slot(hand)].push((at, at + len));
        } else {
            let elem = Element::Note(pitch);
            let item = match self.duration() {
                Some(dur) => Item::Single { dur, elem },
                None => Item::Triplet([elem; 3]),
            };
            notes.push((at, item));
            notes.sort_by_key(|(tick, _)| *tick);
        }
        write_bar(l, hand, self.bar(hand), notes, at + len);
        self.cursor[slot(hand)] = at + len;
        self.selected = None;
        (!self.rest_mode).then_some(pitch)
    }

    /// Removes what `hand` has last in the bar being written: a note, a whole triplet, or a rest just added.
    pub fn delete_last(&mut self, l: &mut Lesson, hand: Hand) {
        let (_, mut notes) = bar_span(l, hand, self.bar(hand));
        let sounded = notes.last().map_or(0, |(tick, item)| tick + item.ticks());
        let cursor = self.cursor[slot(hand)];
        let added = &mut self.added_rests[slot(hand)];
        while added.pop_if(|rest| rest.1 > cursor).is_some() {}
        let added = added.pop_if(|rest| rest.1 == cursor && rest.0 >= sounded);
        let tick = match rests(l.meter, sounded, cursor).last() {
            Some(rest) => added.map_or(cursor - rest.ticks(), |rest| rest.0),
            None => match notes.pop() {
                Some((tick, _)) => tick,
                None => return,
            },
        };
        write_bar(l, hand, self.bar(hand), notes, tick);
        self.cursor[slot(hand)] = tick;
        self.selected = None;
    }
}

pub fn pitch_at(l: &Lesson, at: (Hand, usize)) -> Option<Pitch> {
    elements(l.hand(at.0)).get(at.1)?.pitch
}

/// The note that `at` holds on when it is tied, else `at` itself.
fn struck(l: &Lesson, (hand, index): (Hand, usize)) -> (Hand, usize) {
    let els = elements(l.hand(hand));
    let tied = els.iter().take(index + 1).rev().take_while(|el| el.tied).count();
    (hand, index - tied)
}

pub fn is_tied(l: &Lesson, at: (Hand, usize)) -> bool {
    elements(l.hand(at.0)).get(at.1).is_some_and(|el| el.tied)
}

/// Ties the note to the one before it, taking its pitch; a tied note is struck again.
pub fn toggle_tie(l: &mut Lesson, at: (Hand, usize)) {
    if !can_tie(l.hand(at.0), at.1) {
        return;
    }
    let new = match pitch_at(l, at) {
        Some(p) if is_tied(l, at) => Element::Note(p),
        _ => Element::Tie,
    };
    if let Some(e) = l.element_mut(at.0, at.1) {
        *e = new;
    }
}

/// Moves the note to `diatonic`, keeping its accidental, with all that is tied to it; a rest
/// becomes a note.
pub fn set_pitch(l: &mut Lesson, at: (Hand, usize), diatonic: i32) {
    let at = struck(l, at);
    let diatonic = clamp_to_range(at.0, diatonic);
    if let Some(e) = l.element_mut(at.0, at.1) {
        let alter = match e {
            Element::Note(p) => p.alter,
            Element::Rest | Element::Tie => 0,
        };
        *e = Element::Note(Pitch::from_diatonic(diatonic, alter));
    }
}

pub fn set_alter(l: &mut Lesson, at: (Hand, usize), alter: i8) {
    let at = struck(l, at);
    if let Some(Element::Note(p)) = l.element_mut(at.0, at.1) {
        p.alter = alter;
    }
}

pub fn toggle_rest(l: &mut Lesson, at: (Hand, usize)) {
    match l.element_mut(at.0, at.1) {
        Some(e @ Element::Rest) => *e = Element::Note(default_pitch(at.0)),
        Some(_) => silence(l, at.0, at.1),
        None => {}
    }
}

/// One more bar, up to the limit.
pub fn add_bar(l: &mut Lesson) -> bool {
    if l.bars >= MAX_BARS {
        return false;
    }
    l.bars += 1;
    true
}

pub enum Resize {
    /// Nothing is lost.
    Same(Lesson),
    /// Some notes or rests would be removed: ask first.
    NeedsConfirm(Lesson),
}

/// The lesson with a new meter and bar count. A new meter clears both hands;
/// fewer bars drop what is in the bars removed. Only losing a note needs a confirm.
pub fn resize(l: &Lesson, meter: Meter, bars: u8) -> Resize {
    let mut out = l.clone();
    out.meter = meter;
    out.bars = bars;
    let mut lost = false;
    for hand in [Hand::Left, Hand::Right] {
        let items = out.hand_mut(hand);
        if meter != l.meter {
            lost |= items.iter().any(has_note);
            items.clear();
            continue;
        }
        let end = l.bar_ticks() * bars as u32;
        let mut tick = 0;
        let keep = items
            .iter()
            .take_while(|item| {
                let start = tick;
                tick += item.ticks();
                start < end
            })
            .count();
        lost |= items[keep..].iter().any(has_note);
        items.truncate(keep);
    }
    if lost { Resize::NeedsConfirm(out) } else { Resize::Same(out) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tapnotes_core::lesson::{Duration, Element, Item, Lesson, Pitch, Step};
    use tapnotes_core::timeline::drop_loose_ties;

    fn d(step: Step, octave: i8) -> i32 {
        Pitch { step, octave, alter: 0 }.diatonic()
    }
    fn empty(beats: u8, bars: u8) -> Lesson {
        Lesson { name: "T".into(), meter: Meter(beats), bars, tempo: 80, left: vec![], right: vec![] }
    }

    fn note(step: Step, octave: i8) -> Element {
        Element::Note(Pitch { step, octave, alter: 0 })
    }
    fn q(elem: Element) -> Item {
        Item::Single { dur: Duration::Quarter, elem }
    }
    fn rest(dur: Duration) -> Item {
        Item::Single { dur, elem: Element::Rest }
    }

    #[test]
    fn add_until_bar_full() {
        let mut l = empty(4, 1);
        let mut e = Editor::default();
        for _ in 0..4 {
            assert!(e.can_add(&l, Hand::Right));
            assert_eq!(e.add(&mut l, Hand::Right, d(Step::C, 4)), Some(Pitch { step: Step::C, octave: 4, alter: 0 }));
        }
        assert!(!e.can_add(&l, Hand::Right));
    }

    #[test]
    fn unwritten_beats_stay_empty_until_save() {
        let mut l = empty(4, 1);
        let mut e = Editor::default();
        e.add(&mut l, Hand::Right, d(Step::C, 4));
        assert_eq!(l.right, vec![q(note(Step::C, 4))]);
        e.add(&mut l, Hand::Right, d(Step::D, 4));
        assert_eq!(l.right, vec![q(note(Step::C, 4)), q(note(Step::D, 4))]);
        tapnotes_core::timeline::fill_rests(&mut l);
        assert_eq!(l.right[2], rest(Duration::Half));
    }

    #[test]
    fn later_bar_pads_earlier_bars_with_rests() {
        let mut l = empty(4, 3);
        let mut e = Editor::default();
        e.add(&mut l, Hand::Right, d(Step::C, 4));
        e.activate(&l, 2);
        e.add(&mut l, Hand::Right, d(Step::E, 4));
        assert_eq!(
            l.right,
            vec![
                q(note(Step::C, 4)),
                rest(Duration::Quarter),
                rest(Duration::Half),
                rest(Duration::Whole),
                q(note(Step::E, 4)),
            ]
        );
        assert!(l.left.is_empty());
    }

    #[test]
    fn going_back_continues_after_last_note() {
        let mut l = empty(4, 2);
        let mut e = Editor::default();
        e.add(&mut l, Hand::Right, d(Step::C, 4));
        e.activate(&l, 1);
        e.add(&mut l, Hand::Right, d(Step::G, 4));
        e.activate(&l, 0);
        e.add(&mut l, Hand::Right, d(Step::D, 4));
        assert_eq!(&l.right[..3], &[q(note(Step::C, 4)), q(note(Step::D, 4)), rest(Duration::Half)]);
        assert_eq!(l.right[3], q(note(Step::G, 4))); // bar 2 unchanged
    }

    #[test]
    fn selection_moves_only_that_hand_to_the_selected_bar() {
        let mut l = empty(4, 2);
        let mut editor = Editor::default();
        editor.activate(&l, 1);
        editor.add(&mut l, Hand::Right, d(Step::C, 4));
        editor.activate(&l, 0);
        let index = elements(l.hand(Hand::Right)).iter().position(|el| el.pitch.is_some()).unwrap();
        editor.select(&l, (Hand::Right, index));
        assert_eq!(editor.selected, Some((Hand::Right, index)));
        assert_eq!((editor.bar(Hand::Right), editor.bar(Hand::Left)), (1, 0));
        assert_eq!(editor.next_tick(&l, Hand::Right), 60);
        assert_eq!(editor.next_tick(&l, Hand::Left), 0);
    }

    #[test]
    fn each_hand_writes_its_own_bar() {
        let mut l = empty(4, 2);
        let mut e = Editor::default();
        e.activate_hand(&l, Hand::Right, 1);
        e.add(&mut l, Hand::Right, d(Step::C, 4));
        e.add(&mut l, Hand::Left, d(Step::C, 3));
        assert_eq!((e.bar(Hand::Right), e.bar(Hand::Left)), (1, 0));
        assert_eq!(l.right[..2], [rest(Duration::Whole), q(note(Step::C, 4))]);
        assert_eq!(l.left[0], q(note(Step::C, 3)));
    }

    #[test]
    fn clear_bar_keeps_later_bars_in_place() {
        let mut l = empty(4, 2);
        let mut e = Editor { tool: Tool::Whole, ..Editor::default() };
        e.add(&mut l, Hand::Right, d(Step::C, 4));
        e.add(&mut l, Hand::Left, d(Step::C, 3));
        e.activate(&l, 1);
        e.add(&mut l, Hand::Right, d(Step::G, 4));
        clear_bar(&mut l, 0);
        assert_eq!(l.right, vec![rest(Duration::Whole), Item::Single { dur: Duration::Whole, elem: note(Step::G, 4) }]);
        assert!(l.left.is_empty()); // no later bar to keep in place for this hand
        e.activate(&l, 0);
        assert!(e.can_add(&l, Hand::Right));
    }

    #[test]
    fn bar_lesson_holds_one_bar() {
        let mut l = empty(4, 2);
        let mut e = Editor::default();
        e.add(&mut l, Hand::Right, d(Step::C, 4));
        e.activate(&l, 1);
        e.add(&mut l, Hand::Right, d(Step::G, 4));
        let (one, first) = bar_lesson(&l, 1);
        assert_eq!(one.bars, 1);
        assert_eq!(one.right[0], q(note(Step::G, 4)));
        assert!(one.left.is_empty());
        assert_eq!(first, [0, 3]); // elements before bar 2: none left, three right
    }

    #[test]
    fn too_long_duration_disabled() {
        let mut l = empty(3, 1);
        let mut e = Editor { tool: Tool::Half, ..Editor::default() };
        e.add(&mut l, Hand::Left, d(Step::C, 3));
        assert!(!e.can_add(&l, Hand::Left)); // 12 ticks left, half needs 24
        e.tool = Tool::Quarter;
        assert!(e.can_add(&l, Hand::Left));
    }

    #[test]
    fn dotted_durations() {
        let e = Editor { tool: Tool::Quarter, dotted: true, ..Editor::default() };
        assert_eq!(e.duration(), Some(Duration::DottedQuarter));
        assert_eq!(Editor { tool: Tool::Whole, dotted: true, ..Editor::default() }.duration(), None);
        assert_eq!(Editor { tool: Tool::Sixteenth, dotted: true, ..Editor::default() }.duration(), None);
    }

    #[test]
    fn rest_mode_skips_ahead_and_clamps_pitch() {
        let mut l = empty(4, 1);
        let mut e = Editor { rest_mode: true, ..Editor::default() };
        assert_eq!(e.add(&mut l, Hand::Right, d(Step::C, 4)), None);
        e.rest_mode = false;
        let p = e.add(&mut l, Hand::Right, d(Step::C, 1)).unwrap();
        assert_eq!(p.diatonic(), d(Step::A, 3));
        assert_eq!(l.right[..2], [rest(Duration::Quarter), q(note(Step::A, 3))]);
    }

    #[test]
    fn triplet_only_on_beat() {
        let mut l = empty(4, 1);
        let mut e = Editor { tool: Tool::Eighth, ..Editor::default() };
        e.add(&mut l, Hand::Right, d(Step::C, 4));
        e.tool = Tool::Triplet;
        assert!(!e.can_add(&l, Hand::Right));
        e.tool = Tool::Eighth;
        e.add(&mut l, Hand::Right, d(Step::C, 4));
        e.tool = Tool::Triplet;
        assert!(e.can_add(&l, Hand::Right));
    }

    #[test]
    fn pitch_edit_keeps_time() {
        let mut l = empty(4, 1);
        let mut e = Editor::default();
        e.add(&mut l, Hand::Right, d(Step::C, 4));
        set_pitch(&mut l, (Hand::Right, 0), d(Step::G, 4));
        set_alter(&mut l, (Hand::Right, 0), 1);
        assert_eq!(
            l.right[0],
            Item::Single { dur: Duration::Quarter, elem: Element::Note(Pitch { step: Step::G, octave: 4, alter: 1 }) }
        );
        set_pitch(&mut l, (Hand::Right, 0), d(Step::A, 4));
        assert_eq!(pitch_at(&l, (Hand::Right, 0)), Some(Pitch { step: Step::A, octave: 4, alter: 1 }));
    }

    #[test]
    fn triplet_elements_edit_one_by_one() {
        let mut l = empty(4, 1);
        let mut e = Editor { tool: Tool::Triplet, ..Editor::default() };
        e.add(&mut l, Hand::Right, d(Step::C, 4));
        set_pitch(&mut l, (Hand::Right, 1), d(Step::E, 4));
        toggle_rest(&mut l, (Hand::Right, 2));
        let c4 = Element::Note(Pitch { step: Step::C, octave: 4, alter: 0 });
        let e4 = Element::Note(Pitch { step: Step::E, octave: 4, alter: 0 });
        assert_eq!(l.right[0], Item::Triplet([c4, e4, Element::Rest]));
        toggle_rest(&mut l, (Hand::Right, 2));
        assert_eq!(l.right[0], Item::Triplet([c4, e4, c4]));
    }

    #[test]
    fn ties_follow_their_note() {
        let mut l = empty(4, 2);
        let mut e = Editor::default();
        for step in [Step::C, Step::D, Step::E, Step::F] {
            e.add(&mut l, Hand::Right, d(step, 4));
        }
        e.activate(&l, 1);
        e.add(&mut l, Hand::Right, d(Step::G, 4));
        assert!(!can_tie(l.hand(Hand::Right), 0));
        toggle_tie(&mut l, (Hand::Right, 3));
        toggle_tie(&mut l, (Hand::Right, 4)); // over the barline
        assert_eq!(l.right[2..], [q(note(Step::E, 4)), q(Element::Tie), q(Element::Tie)]);
        // Dragging a tied note moves the one it holds on.
        set_pitch(&mut l, (Hand::Right, 4), d(Step::A, 4));
        assert_eq!(l.right[2], q(note(Step::A, 4)));
        // Alone, the second bar still sounds.
        assert_eq!(bar_lesson(&l, 1).0.right[0], q(note(Step::A, 4)));
        // Writing elsewhere in the bar keeps the tie.
        e.activate(&l, 1);
        e.add(&mut l, Hand::Right, d(Step::C, 4));
        assert_eq!(l.right[4..], [q(Element::Tie), q(note(Step::C, 4))]);
        toggle_tie(&mut l, (Hand::Right, 4));
        assert_eq!(l.right[4], q(note(Step::A, 4)));
        toggle_rest(&mut l, (Hand::Right, 2));
        drop_loose_ties(&mut l);
        assert_eq!(l.right[2..4], [rest(Duration::Quarter), rest(Duration::Quarter)]);
    }

    #[test]
    fn delete_last_takes_a_rest_before_the_note() {
        let mut l = empty(4, 2);
        let mut e = Editor::default();
        e.add(&mut l, Hand::Right, d(Step::C, 4));
        e.rest_mode = true;
        e.add(&mut l, Hand::Right, d(Step::C, 4));
        e.delete_last(&mut l, Hand::Right);
        assert_eq!(l.right, [q(note(Step::C, 4))]);
        assert_eq!(e.next_tick(&l, Hand::Right), 12);
        e.delete_last(&mut l, Hand::Right);
        assert!(l.right.is_empty());
        e.delete_last(&mut l, Hand::Right);
    }

    #[test]
    fn a_note_made_a_rest_in_six_eight_stays_inside_its_beats() {
        let mut l = empty(6, 1);
        let mut e = Editor { tool: Tool::Half, dotted: true, ..Editor::default() };
        e.add(&mut l, Hand::Right, d(Step::C, 4));
        toggle_rest(&mut l, (Hand::Right, 0));
        assert_eq!(l.right, [rest(Duration::DottedHalf)]);
        e.tool = Tool::Half;
        e.dotted = false;
        let mut l = empty(6, 1);
        e.activate(&l, 0);
        e.add(&mut l, Hand::Right, d(Step::C, 4));
        toggle_rest(&mut l, (Hand::Right, 0));
        assert_eq!(l.right, [rest(Duration::DottedQuarter), rest(Duration::Eighth)]);
    }

    #[test]
    fn delete_last_takes_the_whole_of_a_rest_written_as_two() {
        let mut l = empty(4, 2);
        let mut e = Editor::default();
        e.add(&mut l, Hand::Right, d(Step::C, 4));
        e.rest_mode = true;
        e.tool = Tool::Half;
        e.add(&mut l, Hand::Right, 0);
        assert_eq!(l.right[1..], [rest(Duration::Quarter), rest(Duration::Quarter)]);
        e.tool = Tool::Quarter;
        e.add(&mut l, Hand::Right, 0);
        e.delete_last(&mut l, Hand::Right);
        assert_eq!(e.next_tick(&l, Hand::Right), 36);
        e.delete_last(&mut l, Hand::Right);
        assert_eq!((l.right.len(), e.next_tick(&l, Hand::Right)), (1, 12));
        e.delete_last(&mut l, Hand::Right);
        assert!(l.right.is_empty());
    }

    #[test]
    fn delete_last_removes_whole_triplet() {
        let mut l = empty(4, 1);
        let mut e = Editor { tool: Tool::Triplet, ..Editor::default() };
        e.add(&mut l, Hand::Right, d(Step::C, 4));
        e.delete_last(&mut l, Hand::Right);
        assert!(l.right.is_empty());
        e.tool = Tool::Whole;
        assert!(e.can_add(&l, Hand::Right)); // the bar is free again
        e.delete_last(&mut l, Hand::Right); // nothing left: no panic
    }

    #[test]
    fn add_bar_stops_at_thirty_two() {
        let mut l = empty(4, 31);
        assert!(add_bar(&mut l));
        assert_eq!(l.bars, 32);
        assert!(!add_bar(&mut l));
        assert_eq!(l.bars, 32);
    }

    #[test]
    fn shrink_needs_confirm() {
        let mut l = empty(4, 2);
        let mut e = Editor { tool: Tool::Whole, ..Editor::default() };
        e.add(&mut l, Hand::Right, d(Step::C, 4));
        e.activate(&l, 1);
        e.add(&mut l, Hand::Right, d(Step::C, 4));
        match resize(&l, Meter(4), 1) {
            Resize::NeedsConfirm(n) => assert_eq!((n.bars, n.right.len()), (1, 1)),
            Resize::Same(_) => panic!("a note is lost"),
        }
        assert!(matches!(resize(&empty(4, 2), Meter(4), 1), Resize::Same(_)));
        assert!(matches!(resize(&l, Meter(4), 3), Resize::Same(_)));
        assert!(matches!(resize(&l, Meter(3), 2), Resize::NeedsConfirm(_)));
    }

    #[test]
    fn six_eight_has_no_triplets_and_rests_inside_its_beats() {
        let mut l = empty(6, 2);
        let mut e = Editor { tool: Tool::Triplet, ..Editor::default() };
        assert!(!e.can_add(&l, Hand::Right));
        e.activate(&l, 0);
        assert_eq!(e.tool, Tool::Quarter);
        e.add(&mut l, Hand::Right, d(Step::C, 4));
        e.activate(&l, 1);
        e.add(&mut l, Hand::Right, d(Step::C, 4));
        assert_eq!(l.right[1..3], [rest(Duration::Eighth), rest(Duration::DottedQuarter)]);
    }

    #[test]
    fn a_loose_tie_in_six_eight_leaves_no_rest_across_the_middle() {
        let mut l = empty(6, 1);
        let mut e = Editor::default();
        for _ in 0..3 {
            e.add(&mut l, Hand::Right, d(Step::C, 4));
        }
        toggle_tie(&mut l, (Hand::Right, 1));
        toggle_rest(&mut l, (Hand::Right, 0));
        drop_loose_ties(&mut l);
        assert_eq!(l.right[..3], [rest(Duration::Quarter), rest(Duration::Eighth), rest(Duration::Eighth)]);
        assert_eq!(l.right.len(), 4);
    }

    #[test]
    fn three_four_and_six_eight_do_not_share_notes() {
        let mut l = empty(3, 1);
        Editor::default().add(&mut l, Hand::Right, d(Step::C, 4));
        assert!(matches!(resize(&l, Meter(6), 1), Resize::NeedsConfirm(n) if n.meter == Meter(6) && n.right.is_empty()));
    }

    #[test]
    fn dropping_only_rests_needs_no_confirm() {
        let mut l = empty(4, 2);
        let mut e = Editor::default();
        e.add(&mut l, Hand::Right, d(Step::C, 4));
        clear_bar(&mut l, 0);
        assert!(matches!(resize(&l, Meter(4), 1), Resize::Same(_)));
        assert!(matches!(resize(&l, Meter(3), 2), Resize::Same(_)));
    }
}
