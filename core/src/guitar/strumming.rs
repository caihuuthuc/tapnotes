//! Strumming patterns to tap: one hand, scored like a rhythm lesson. Whether a stroke goes down or up is told by the
//! pattern, not sensed.

use super::{ChordShape, sounding};
use crate::clock::TICKS_PER_QUARTER;
use crate::lesson::{Duration, Element, Hand, Item, Lesson, Meter, Pitch};
use crate::render::Mix;
use crate::schedule::{Event, EventKind, Score};
use crate::view::{self, Bar, layout, line, stroke};

const EIGHTH: u32 = TICKS_PER_QUARTER / 2;

/// A pattern of one bar, played once for each of its chords.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pattern {
    /// Under this name it is remembered as passed; never changed.
    pub name: &'static str,
    /// An eighth note each: `D` down, `U` up, `-` none.
    strokes: &'static str,
    tempo: u16,
    chords: [&'static str; 4],
}

const fn pattern(name: &'static str, strokes: &'static str, tempo: u16, chords: [&'static str; 4]) -> Pattern {
    Pattern { name, strokes, tempo, chords }
}

/// From easy to hard.
pub const PATTERNS: [Pattern; 12] = [
    pattern("Mỗi phách một quạt", "D-D-D-D-", 70, ["Em", "Em", "Am", "Am"]),
    pattern("Hai phách một quạt", "D---D---", 80, ["Em", "C", "G", "D"]),
    pattern("Xuống lên đều", "DUDUDUDU", 60, ["Em", "Em", "G", "G"]),
    pattern("Nhịp 3/4", "D-D-D-", 80, ["C", "Am", "Dm", "G"]),
    pattern("Lên ở cuối phách 2 và 4", "D-DUD-DU", 70, ["G", "Em", "C", "D"]),
    pattern("Nhịp 3/4 có quạt lên", "D-DUDU", 70, ["C", "Am", "Dm", "G7"]),
    pattern("Ngân dài", "D--UD--U", 70, ["Am", "F", "C", "G"]),
    pattern("Bỏ phách 3", "D-DU-UD-", 70, ["G", "D", "Em", "C"]),
    pattern("Kiểu đệm phổ biến", "D-DU-UDU", 70, ["G", "Em", "C", "D"]),
    pattern("Nghỉ phách 1", "--D-DUDU", 75, ["Am", "Dm", "E7", "Am"]),
    pattern("Chỉ quạt lên", "-U-U-U-U", 65, ["Am", "Dm", "Am", "E7"]),
    pattern("Kiểu phổ biến, nhanh hơn", "D-DU-UDU", 110, ["C", "G", "Am", "F"]),
];

impl Pattern {
    pub fn named(name: &str) -> Option<Pattern> {
        PATTERNS.into_iter().find(|p| p.name == name)
    }

    /// Each stroke of a bar: when it starts, and whether it goes down.
    fn strokes(&self) -> Vec<(u32, bool)> {
        let stroke = |(i, c): (usize, char)| (c != '-').then_some((i as u32 * EIGHTH, c == 'D'));
        self.strokes.chars().enumerate().filter_map(stroke).collect()
    }

    fn bar_ticks(&self) -> u32 {
        self.strokes.len() as u32 * EIGHTH
    }

    fn meter(&self) -> Meter {
        Meter((self.bar_ticks() / TICKS_PER_QUARTER) as u8)
    }

    /// "4/4 · ↓ ↓↑ –↑ ↓↑": the strokes beat by beat, – where a beat has none.
    pub fn about(&self) -> String {
        let beats = self.strokes.as_bytes().chunks(2).map(|beat| {
            let sign = |s: u8, none| match s { b'D' => "↓", b'U' => "↑", _ => none };
            format!("{}{}", sign(beat[0], "–"), sign(beat[1], ""))
        });
        format!("{} · {}", self.meter(), beats.collect::<Vec<_>>().join(" "))
    }

    /// The pattern as something to run: the right hand taps, the left one rests.
    pub fn lesson(&self) -> Lesson {
        let bar = self.bar_ticks();
        let starts: Vec<u32> = self.strokes().iter().map(|s| s.0).collect();
        let mut one = Vec::new();
        push(&mut one, 0, starts[0], Element::Rest);
        for (i, &start) in starts.iter().enumerate() {
            // The pitch is neither heard nor shown.
            let note = Element::Note(Pitch::from_midi(60));
            push(&mut one, start, starts.get(i + 1).copied().unwrap_or(bar), note);
        }
        let mut left = Vec::new();
        push(&mut left, 0, bar, Element::Rest);
        let bars = self.chords.len();
        Lesson {
            name: self.name.into(),
            meter: self.meter(),
            bars: bars as u8,
            tempo: self.tempo,
            left: vec![left; bars].concat(),
            right: vec![one; bars].concat(),
        }
    }

    /// Everything to draw, bar by bar: the rhythm with an arrow under each stroke.
    pub fn bars(&self) -> Vec<Bar> {
        self.with_arrows(view::bars(&self.lesson(), Hand::Right), ARROW_TOP)
    }

    /// As `bars`, after a run: each note graded, with its offset between it and its arrow. A bar is `MARKED_ROW` high.
    pub fn marked_bars(&self, offsets_ms: &[Option<f64>]) -> Vec<Bar> {
        self.with_arrows(view::marked_bars(&self.lesson(), Hand::Right, offsets_ms), view::MARKED_TOP + view::MARKED_ROW + 2.0)
    }

    fn with_arrows(&self, mut out: Vec<Bar>, top: f64) -> Vec<Bar> {
        let lesson = self.lesson();
        let glyphs = layout(&lesson, Hand::Right);
        let struck = out.iter_mut().flat_map(|b| &mut b.notes).zip(glyphs).filter(|(_, g)| !g.rest && !g.tied);
        for ((note, glyph), (_, down)) in struck.zip(self.strokes().into_iter().cycle()) {
            note.shapes.extend(arrow(glyph.x, top, down));
        }
        out
    }

    /// The count-in, then the clicks with the chords strummed over them; `clicks_only` leaves these out.
    pub fn mix(&self, bpm: f64, sample_rate: u32, clicks_only: bool) -> Mix {
        let lesson = self.lesson();
        let mut score = Score::of_hands(&lesson, true, &[]);
        if !clicks_only {
            let bar = self.bar_ticks();
            let strokes: Vec<(u32, bool, &str)> = (0..).zip(self.chords).flat_map(|(i, chord)| {
                self.strokes().into_iter().map(move |(tick, down)| (i * bar + tick, down, chord))
            }).collect();
            for (i, &(tick, down, chord)) in strokes.iter().enumerate() {
                let ticks = strokes.get(i + 1).map_or(score.length_ticks, |s| s.0) - tick;
                let strings = ChordShape::named(chord).struck(down);
                let note = |at: super::Fret| EventKind::Note { pitch: sounding(at.written()), ticks };
                score.events.extend(strings.into_iter().map(|at| Event { tick, kind: note(at) }));
            }
            score.events.sort_by_key(|e| e.tick);
        }
        let notes = score.events.iter().filter(|e| matches!(e.kind, EventKind::Note { .. })).count();
        let transport = lesson.meter.transport(bpm, lesson.meter.count_in_secs(bpm));
        Mix::plucked(&score, &vec![true; notes], &transport, sample_rate).with_count_in(lesson.meter, bpm)
    }
}

/// Fills `from..to` with `element` and what holds it on. What starts between two beats ends at the next one, so that
/// every beat can be seen.
fn push(items: &mut Vec<Item>, from: u32, to: u32, element: Element) {
    let mut at = from;
    let mut elem = element;
    while at < to {
        let until = if at.is_multiple_of(TICKS_PER_QUARTER) { to } else { to.min(at.next_multiple_of(TICKS_PER_QUARTER)) };
        let dur = [Duration::Whole, Duration::DottedHalf, Duration::Half, Duration::DottedQuarter, Duration::Quarter, Duration::Eighth]
            .into_iter().find(|d| d.ticks() <= until - at).expect("whole eighth notes");
        items.push(Item::Single { dur, elem });
        at += dur.ticks();
        if element != Element::Rest {
            elem = Element::Tie;
        }
    }
}

/// Under the head of a note, clear of its tie.
const ARROW_TOP: f64 = 56.0;
const ARROW_HEIGHT: f64 = 15.0;
/// How high a bar of the results is: that of a lesson with room for the arrows.
pub const MARKED_ROW: f64 = view::MARKED_ROW + ARROW_HEIGHT + 4.0;

fn arrow(x: f64, top: f64, down: bool) -> [view::Shape; 2] {
    let end = top + ARROW_HEIGHT;
    let (tip, dy) = if down { (end, -4.5) } else { (top, 4.5) };
    [line(x, top, x, end, 1.8), stroke(&format!("M-4,{dy}L0,0L4,{dy}"), x, tip, 1.8)]
}

/// A picture for the exercise: the most common pattern.
pub fn picture() -> view::Drawing {
    let pattern = Pattern::named("Kiểu đệm phổ biến").expect("it is one of them");
    view::strokes(4, 1, &pattern.strokes(), &[])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progress::Progress;
    use crate::run::{Run, RunFrame};
    use crate::timeline::onsets;
    use crate::view::Shape;

    #[test]
    fn every_pattern_is_a_valid_lesson_with_a_note_for_each_stroke() {
        for p in PATTERNS {
            let lesson = p.lesson();
            assert_eq!(crate::lesson::validate(&lesson), Ok(()), "{}", p.name);
            let notes: Vec<u32> = onsets(&lesson.right).into_iter().filter(|o| o.1.is_some()).map(|o| o.0).collect();
            let bar = p.bar_ticks();
            let wanted: Vec<u32> = (0..4).flat_map(|i| p.strokes().into_iter().map(move |s| i * bar + s.0)).collect();
            assert_eq!(notes, wanted, "{}", p.name);
            assert_eq!(PATTERNS.iter().filter(|q| q.name == p.name).count(), 1);
        }
    }

    #[test]
    fn every_stroke_has_its_arrow() {
        let p = Pattern::named("Kiểu đệm phổ biến").unwrap();
        let bars = p.bars();
        let arrows = |b: &Bar| -> Vec<bool> {
            b.notes.iter().flat_map(|n| &n.shapes).filter_map(|s| match s {
                Shape::Stroke { d, y, .. } if d.starts_with("M-4") => Some(*y > 60.0),
                _ => None,
            }).collect()
        };
        assert_eq!(bars.len(), 4);
        assert!(bars.iter().all(|b| arrows(b) == [true, true, false, false, true, false]));
        assert_eq!(p.about(), "4/4 · ↓ ↓↑ –↑ ↓↑");
        assert_eq!(Pattern::named("Nghỉ phách 1").unwrap().about(), "4/4 · – ↓ ↓↑ ↓↑");
    }

    #[test]
    fn the_arrows_of_the_results_stand_clear_of_the_offsets() {
        let p = Pattern::named("Kiểu đệm phổ biến").unwrap();
        let bars = p.marked_bars(&[Some(90.0); 24]);
        assert!(bars.iter().flat_map(|b| &b.notes).all(|n| n.rest || n.grade.is_some()));
        let bottom = view::MARKED_TOP + MARKED_ROW;
        let shapes = || bars.iter().flat_map(|b| &b.notes).flat_map(|n| &n.shapes);
        let offsets = shapes().filter_map(|s| match s { Shape::Text { y, .. } => Some(*y), _ => None });
        let arrows: Vec<(f64, f64)> = shapes().filter_map(|s| match s {
            Shape::Line { x1, y1, x2, y2, .. } if x1 == x2 && *y1 > 60.0 => Some((*y1, *y2)),
            _ => None,
        }).collect();
        let lowest = offsets.fold(0.0, f64::max);
        assert_eq!(arrows.len(), 24);
        assert!(arrows.iter().all(|&(from, to)| from > lowest && to < bottom), "{lowest} {arrows:?} {bottom}");
    }

    #[test]
    fn taps_are_scored_like_those_of_a_run() {
        let p = Pattern::named("Kiểu đệm phổ biến").unwrap();
        let lesson = p.lesson();
        let bpm = 60.0;
        let mix = p.mix(bpm, 8000, false);
        let secs = crate::render::Sound::frames(&mix) as f64 / 8000.0;
        let mut run = Run::new(lesson.clone(), Some(Hand::Right), bpm, secs);
        assert!(matches!(run.frame(0.1, 0.0), RunFrame::Playing { count: Some(3), .. }));
        for (tick, pitch, _) in onsets(&lesson.right) {
            if pitch.is_some() {
                run.tap(Hand::Right, 3.0 + tick as f64 / TICKS_PER_QUARTER as f64);
            }
        }
        let hands = run.finish(0.0);
        assert!(hands[0].is_none());
        assert_eq!(crate::practice::percent(&hands), Some(100));
        let mut progress = Progress::default();
        progress.pass(p.name, Some(Hand::Right), 60);
        assert!(progress.passed(&lesson));
    }

    #[test]
    fn the_chords_can_be_left_out() {
        let p = PATTERNS[0];
        let loud = |clicks_only| p.mix(70.0, 8000, clicks_only).samples().iter().map(|s| s.abs()).sum::<f32>();
        assert!(loud(false) > 2.0 * loud(true) && loud(true) > 0.0);
        let peak = PATTERNS.iter().flat_map(|p| p.mix(p.tempo as f64, 8000, false).samples()).fold(0.0f32, |a, s| a.max(s.abs()));
        assert!(peak <= 1.0, "{peak}");
    }
}
