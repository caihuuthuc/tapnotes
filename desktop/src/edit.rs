//! Editing a lesson: add notes at the end of a hand, change pitch, rests, bars.
//! An element index counts every note and rest, three for a triplet.

use tapnotes_core::clock::TICKS_PER_QUARTER;
use tapnotes_core::lesson::{Duration, Element, Hand, Item, Lesson, MAX_BARS, Pitch, Step};
use tapnotes_core::timeline::remaining_in_bar;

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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Editor {
    pub tool: Tool,
    pub dotted: bool,
    pub rest_mode: bool,
    pub selected: Option<(Hand, usize)>,
}

impl Default for Editor {
    fn default() -> Self {
        Editor { tool: Tool::Quarter, dotted: false, rest_mode: false, selected: None }
    }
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

    /// Whether the current tool fits in what is left of the bar being written.
    pub fn can_add(&self, l: &Lesson, hand: Hand) -> bool {
        let Some(left) = remaining_in_bar(l, hand) else { return false };
        match self.tool {
            Tool::Triplet => left >= TICKS_PER_QUARTER && left % TICKS_PER_QUARTER == 0,
            _ => self.duration().is_some_and(|d| d.ticks() <= left),
        }
    }

    /// Adds the tool at the end of `hand`; a triplet gets three equal notes.
    /// Returns the pitch to play, `None` for a rest or when nothing fits.
    pub fn add(&mut self, l: &mut Lesson, hand: Hand, diatonic: i32) -> Option<Pitch> {
        if !self.can_add(l, hand) {
            return None;
        }
        let pitch = Pitch::from_diatonic(clamp_to_range(hand, diatonic), 0);
        let elem = if self.rest_mode { Element::Rest } else { Element::Note(pitch) };
        let item = match self.duration() {
            Some(dur) => Item::Single { dur, elem },
            None => Item::Triplet([elem; 3]),
        };
        l.hand_mut(hand).push(item);
        self.selected = None;
        (!self.rest_mode).then_some(pitch)
    }
}

/// The element at `at`, for reading or changing.
fn element_mut(l: &mut Lesson, (hand, index): (Hand, usize)) -> Option<&mut Element> {
    let mut i = 0;
    for item in l.hand_mut(hand) {
        match item {
            Item::Single { elem, .. } => {
                if i == index {
                    return Some(elem);
                }
                i += 1;
            }
            Item::Triplet(elems) => {
                if index < i + 3 {
                    return Some(&mut elems[index - i]);
                }
                i += 3;
            }
        }
    }
    None
}

pub fn pitch_at(l: &Lesson, at: (Hand, usize)) -> Option<Pitch> {
    elements(l.hand(at.0)).get(at.1)?.pitch
}

/// Moves the element to `diatonic`, keeping its accidental; a rest becomes a note.
pub fn set_pitch(l: &mut Lesson, at: (Hand, usize), diatonic: i32) {
    let diatonic = clamp_to_range(at.0, diatonic);
    if let Some(e) = element_mut(l, at) {
        let alter = match e {
            Element::Note(p) => p.alter,
            Element::Rest => 0,
        };
        *e = Element::Note(Pitch::from_diatonic(diatonic, alter));
    }
}

pub fn set_alter(l: &mut Lesson, at: (Hand, usize), alter: i8) {
    if let Some(Element::Note(p)) = element_mut(l, at) {
        p.alter = alter;
    }
}

pub fn toggle_rest(l: &mut Lesson, at: (Hand, usize)) {
    if let Some(e) = element_mut(l, at) {
        *e = match e {
            Element::Note(_) => Element::Rest,
            Element::Rest => Element::Note(default_pitch(at.0)),
        };
    }
}

/// Removes the last item of `hand`, a whole triplet at once.
pub fn delete_last(l: &mut Lesson, hand: Hand) {
    l.hand_mut(hand).pop();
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
/// fewer bars drop what is in the bars removed.
pub fn resize(l: &Lesson, beats: u8, bars: u8) -> Resize {
    let mut out = l.clone();
    out.beats = beats;
    out.bars = bars;
    let mut lost = false;
    for hand in [Hand::Left, Hand::Right] {
        let items = out.hand_mut(hand);
        if beats != l.beats {
            lost |= !items.is_empty();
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
        lost |= keep < items.len();
        items.truncate(keep);
    }
    if lost { Resize::NeedsConfirm(out) } else { Resize::Same(out) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tapnotes_core::lesson::{Duration, Element, Item, Lesson, Pitch, Step};

    fn d(step: Step, octave: i8) -> i32 {
        Pitch { step, octave, alter: 0 }.diatonic()
    }
    fn empty(beats: u8, bars: u8) -> Lesson {
        Lesson { name: "T".into(), beats, bars, tempo: 80, left: vec![], right: vec![] }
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
    fn rest_mode_adds_rest_and_clamps_pitch() {
        let mut l = empty(4, 1);
        let mut e = Editor { rest_mode: true, ..Editor::default() };
        assert_eq!(e.add(&mut l, Hand::Right, d(Step::C, 4)), None);
        assert_eq!(l.right[0], Item::Single { dur: Duration::Quarter, elem: Element::Rest });
        e.rest_mode = false;
        let p = e.add(&mut l, Hand::Right, d(Step::C, 1)).unwrap();
        assert_eq!(p.diatonic(), d(Step::A, 3));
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
    fn delete_last_removes_whole_triplet() {
        let mut l = empty(4, 1);
        let mut e = Editor { tool: Tool::Triplet, ..Editor::default() };
        e.add(&mut l, Hand::Right, d(Step::C, 4));
        delete_last(&mut l, Hand::Right);
        assert!(l.right.is_empty());
        delete_last(&mut l, Hand::Right); // nothing left: no panic
    }

    #[test]
    fn add_bar_stops_at_eight() {
        let mut l = empty(4, 7);
        assert!(add_bar(&mut l));
        assert_eq!(l.bars, 8);
        assert!(!add_bar(&mut l));
        assert_eq!(l.bars, 8);
    }

    #[test]
    fn shrink_needs_confirm() {
        let mut l = empty(4, 2);
        let mut e = Editor { tool: Tool::Whole, ..Editor::default() };
        e.add(&mut l, Hand::Right, d(Step::C, 4));
        e.add(&mut l, Hand::Right, d(Step::C, 4));
        match resize(&l, 4, 1) {
            Resize::NeedsConfirm(n) => assert_eq!((n.bars, n.right.len()), (1, 1)),
            Resize::Same(_) => panic!("a note is lost"),
        }
        assert!(matches!(resize(&empty(4, 2), 4, 1), Resize::Same(_)));
        assert!(matches!(resize(&l, 4, 3), Resize::Same(_)));
        assert!(matches!(resize(&l, 3, 2), Resize::NeedsConfirm(_)));
    }
}
