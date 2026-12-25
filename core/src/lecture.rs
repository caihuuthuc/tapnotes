//! Lectures (bài giảng): each teaches one topic of music theory from the beginning and ends with a
//! Piano guide, which shows how to play it. Nothing is asked and nothing is scored.

use std::collections::BTreeSet;

use crate::clock::{TICKS_PER_QUARTER, Transport};
use crate::lesson::{Hand, Lesson, Pitch};
use crate::notation::{ledger_lines, stem_up, step_offset};
use crate::render::Mix;
use crate::schedule::{Event, EventKind, Score};
use crate::text::parse_pitch;
use crate::view::{
    Drawing, STEM, STEM_DX, STEM_WIDTH, Shape, empty_staff, fill, fingered_keyboard, head, line, offset_y, sign_glyph,
};

mod topics;

pub use topics::all;

/// Quarter notes a minute, slow enough to follow on the keys.
const TEMPO: f64 = 72.0;

/// What `Nghe` plays.
#[derive(Clone, Debug, PartialEq)]
pub struct Sound {
    score: Score,
}

impl Sound {
    fn of(strikes: &[Strike]) -> Sound {
        let mut events = Vec::new();
        let mut tick = 0;
        for Strike { notes, ticks } in strikes {
            let kind = |p: Pitch| EventKind::Note { freq: p.freq(), ticks: *ticks };
            events.extend(notes.iter().map(|n| Event { tick, kind: kind(n.0) }));
            tick += ticks;
        }
        Sound { score: Score { events, length_ticks: tick } }
    }

    /// One quarter note after the other.
    fn melody(notes: &[Pitch]) -> Sound {
        Sound::placed(&(0..).zip(notes.iter().copied()).collect::<Vec<_>>())
    }

    /// Quarter notes, each with the place it starts at, counted in such notes. The last one comes last.
    fn placed(notes: &[(u32, Pitch)]) -> Sound {
        let ticks = TICKS_PER_QUARTER;
        let event = |&(at, p): &(u32, Pitch)| Event { tick: at * ticks, kind: EventKind::Note { freq: p.freq(), ticks } };
        let length_ticks = notes.last().map_or(0, |n| (n.0 + 1) * ticks);
        Sound { score: Score { events: notes.iter().map(event).collect(), length_ticks } }
    }

    /// The notes of `lesson` with a click on every beat.
    fn with_beats(lesson: &Lesson) -> Sound {
        Sound { score: Score::from_lesson(lesson, true) }
    }

    /// Mono samples.
    pub fn samples(&self, sample_rate: u32) -> Vec<f32> {
        Mix::score(&self.score, &Transport::new(TEMPO, TICKS_PER_QUARTER, 0.05), sample_rate).samples()
    }
}

/// One thought of a Lecture.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub title: &'static str,
    pub text: &'static str,
    pub drawings: Vec<Drawing>,
    pub sound: Option<Sound>,
}

/// Notes struck together, from low to high, each with its finger, and how long they last.
#[derive(Clone, Debug, PartialEq)]
struct Strike {
    notes: Vec<(Pitch, u8)>,
    ticks: u32,
}

/// Strikes as `C4+E4+G4=135/2`: the notes, a finger for each, and the beats they last if not one.
fn strikes(text: &str) -> Vec<Strike> {
    let strike = |token: &str| {
        let (notes, rest) = token.split_once('=')?;
        let (fingers, beats) = rest.split_once('/').unwrap_or((rest, "1"));
        let notes = notes.split('+').map(parse_pitch).collect::<Option<Vec<_>>>()?;
        let fingers: Vec<u8> = fingers.chars().map(|c| Some(c.to_digit(10)? as u8)).collect::<Option<_>>()?;
        let ticks = beats.parse::<u32>().ok()? * TICKS_PER_QUARTER;
        (notes.len() == fingers.len()).then(|| Strike { notes: notes.into_iter().zip(fingers).collect(), ticks })
    };
    text.split_whitespace().map(|t| strike(t).unwrap_or_else(|| panic!("not a strike: {t}"))).collect()
}

/// One passage of a Piano guide: a few notes for one hand.
#[derive(Clone, Debug, PartialEq)]
pub struct Passage {
    pub text: &'static str,
    pub hand: Hand,
    strikes: Vec<Strike>,
}

/// The first strike of the staff of a passage, and from one to the next.
const FIRST_X: f64 = 66.0;
const GAP: f64 = 36.0;
/// More room before a barline, and after it.
const BAR_ROOM: f64 = 8.0;
const BAR_TICKS: u32 = 4 * TICKS_PER_QUARTER;
/// The baseline of the fingers, clear of the stems.
const FINGERS_Y: f64 = 116.0;

impl Passage {
    /// "Tay phải".
    pub fn hand_name(&self) -> &'static str {
        match self.hand {
            Hand::Left => "Tay trái",
            Hand::Right => "Tay phải",
        }
    }

    pub fn sound(&self) -> Sound {
        Sound::of(&self.strikes)
    }

    /// The notes with their lengths in bars of 4/4, their fingers underneath.
    pub fn staff(&self) -> Drawing {
        let mut notes = Vec::new();
        let (mut x, mut tick) = (FIRST_X, 0);
        for (i, strike) in self.strikes.iter().enumerate() {
            if i > 0 && tick % BAR_TICKS == 0 {
                notes.push(line(x - GAP / 2.0 + BAR_ROOM, offset_y(8), x - GAP / 2.0 + BAR_ROOM, offset_y(0), 1.0));
                x += 2.0 * BAR_ROOM;
            }
            notes.extend(self.draw(strike, x));
            let fingers: Vec<String> = strike.notes.iter().map(|n| n.1.to_string()).collect();
            notes.push(Shape::Text { x, y: FINGERS_Y, size: 12.0, text: fingers.join(" ") });
            tick += strike.ticks;
            x += GAP;
        }
        let width = x - GAP / 2.0 + 4.0;
        let mut shapes = empty_staff(self.hand, width);
        shapes.push(Shape::Text { x: 24.0, y: FINGERS_Y, size: 11.0, text: "Ngón".into() });
        shapes.extend(notes);
        Drawing { shapes, width, height: FINGERS_Y + 6.0 }
    }

    /// Notes over each other on one stem.
    fn draw(&self, strike: &Strike, x: f64) -> Vec<Shape> {
        let offsets: Vec<i32> = strike.notes.iter().map(|n| step_offset(self.hand, n.0.diatonic())).collect();
        let (low, high) = (offsets[0], offsets[offsets.len() - 1]);
        let ledgers: BTreeSet<i32> = offsets.iter().flat_map(|&o| ledger_lines(o)).collect();
        let mut out: Vec<Shape> =
            ledgers.into_iter().map(|o| line(x - 12.0, offset_y(o), x + 12.0, offset_y(o), 0.8)).collect();
        for (&(pitch, _), &offset) in strike.notes.iter().zip(&offsets) {
            if pitch.alter != 0 {
                out.push(fill(sign_glyph(pitch.alter), x - 16.0, offset_y(offset)));
            }
            out.push(fill(head(strike.ticks), x, offset_y(offset)));
        }
        if strike.ticks < BAR_TICKS {
            let up = stem_up((low + high) / 2);
            let (dir, from, tip) = if up { (1.0, low, offset_y(high) - STEM) } else { (-1.0, high, offset_y(low) + STEM) };
            let stem_x = x + dir * STEM_DX;
            out.push(line(stem_x, offset_y(from) - dir * 1.6, stem_x, tip, STEM_WIDTH));
        }
        out
    }

    /// The keys of the passage, each with its name and its finger.
    pub fn keyboard(&self) -> Drawing {
        let mut keys: Vec<(Pitch, u8)> = self.strikes.iter().flat_map(|s| s.notes.iter().copied()).collect();
        keys.sort_by_key(|k| k.0.midi());
        keys.dedup_by_key(|k| k.0.midi());
        fingered_keyboard(&keys)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lecture {
    /// Under this name it is remembered as finished; never changed.
    pub id: &'static str,
    pub title: &'static str,
    pub about: &'static str,
    pub sections: Vec<Section>,
    pub guide: Vec<Passage>,
}

/// The Lectures the learner has finished, by id.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Finished(BTreeSet<String>);

impl Finished {
    /// `stored` is what `to_stored` returned earlier; anything else is no Lecture.
    pub fn load(stored: Option<&str>) -> Finished {
        Finished(stored.and_then(|s| serde_json::from_str(s).ok()).unwrap_or_default())
    }

    pub fn to_stored(&self) -> String {
        serde_json::to_string(&self.0).expect("ids always serialize")
    }

    pub fn finish(&mut self, lecture: &Lecture) {
        self.0.insert(lecture.id.into());
    }

    /// Takes over what `other` has finished, as in another tab.
    pub fn join(&mut self, other: Finished) {
        self.0.extend(other.0);
    }

    pub fn has(&self, lecture: &Lecture) -> bool {
        self.0.contains(lecture.id)
    }

    /// The first of `lectures` not finished yet: the one to go on with.
    pub fn next(&self, lectures: &[Lecture]) -> Option<usize> {
        lectures.iter().position(|l| !self.has(l))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn passages() -> impl Iterator<Item = (&'static str, Passage)> {
        all().into_iter().flat_map(|l| l.guide.into_iter().map(move |p| (l.id, p)))
    }

    fn texts(drawing: &Drawing) -> Vec<&str> {
        fn text(s: &Shape) -> Option<&str> {
            match s {
                Shape::Text { text, .. } => Some(text),
                _ => None,
            }
        }
        drawing.shapes.iter().filter_map(text).collect()
    }

    fn fingers(drawing: &Drawing) -> Vec<u8> {
        texts(drawing).iter().flat_map(|t| t.split(' ')).filter_map(|t| t.parse().ok()).collect()
    }

    #[test]
    fn six_lectures_each_end_with_a_guide() {
        let all = all();
        assert_eq!(all.len(), 6);
        assert_eq!(all.iter().map(|l| l.id).collect::<BTreeSet<_>>().len(), 6);
        for l in &all {
            assert!(l.sections.len() >= 2 && l.guide.len() >= 3, "{}", l.id);
            assert!(l.sections.iter().all(|s| !s.drawings.is_empty()), "{}", l.id);
        }
    }

    #[test]
    fn every_text_is_a_few_sentences() {
        for l in all() {
            for text in l.sections.iter().map(|s| s.text).chain(l.guide.iter().map(|p| p.text)) {
                let sentences = text.split(['.', '\n']).filter(|s| !s.trim().is_empty()).count();
                assert!((1..=5).contains(&sentences) && text.ends_with('.') && !text.contains("  "), "{text}");
            }
        }
    }

    #[test]
    fn staff_keys_and_sound_have_the_same_notes() {
        for (id, p) in passages() {
            let struck: Vec<Pitch> = p.strikes.iter().flat_map(|s| s.notes.iter().map(|n| n.0)).collect();
            let sound = p.sound();
            let heard: Vec<f64> = sound.score.events.iter().map(|e| match e.kind {
                EventKind::Note { freq, .. } => freq,
                EventKind::Click { .. } => panic!("{id}: a click"),
            }).collect();
            assert_eq!(heard, struck.iter().map(Pitch::freq).collect::<Vec<_>>(), "{id}");
            // Under the staff the fingers stand in the order of the notes.
            let given: Vec<u8> = p.strikes.iter().flat_map(|s| s.notes.iter().map(|n| n.1)).collect();
            assert_eq!(fingers(&p.staff()), given, "{id}: {}", p.text);
            let keys: BTreeSet<i32> = struck.iter().map(Pitch::midi).collect();
            let keyboard = p.keyboard();
            let on = keyboard.shapes.iter().filter(|s| matches!(s, Shape::PianoKey { on: true, .. })).count();
            assert_eq!((on, fingers(&keyboard).len()), (keys.len(), keys.len()), "{id}: {}", p.text);
        }
    }

    #[test]
    fn notes_sound_one_after_the_other_and_a_chord_together() {
        let p = Passage { text: "", hand: Hand::Right, strikes: strikes("C4=1/2 C4+E4+G4=135/4") };
        let score = p.sound().score;
        assert_eq!(score.events.iter().map(|e| e.tick).collect::<Vec<_>>(), [0, 24, 24, 24]);
        assert_eq!(score.length_ticks, 72);
        // 72 quarter notes a minute: six of them take five seconds.
        let secs = p.sound().samples(1000).len() as f64 / 1000.0;
        assert!((5.0..5.5).contains(&secs), "{secs}");
    }

    #[test]
    fn a_hand_can_play_every_passage() {
        for (id, p) in passages() {
            let mut keys = std::collections::BTreeMap::new();
            for strike in &p.strikes {
                for &(pitch, finger) in &strike.notes {
                    assert!((1..=5).contains(&finger));
                    assert_eq!(*keys.entry(pitch.midi()).or_insert(finger), finger, "{id}: two fingers for a key");
                }
                for pair in strike.notes.windows(2) {
                    assert!(pair[0].0.midi() < pair[1].0.midi());
                    assert_eq!(pair[0].1 < pair[1].1, p.hand == Hand::Right, "{id}: crossed fingers");
                }
            }
        }
    }

    #[test]
    fn everything_stays_inside_its_drawing() {
        for (id, p) in passages() {
            for d in [p.staff(), p.keyboard()] {
                for s in &d.shapes {
                    let (x, top, bottom) = match *s {
                        Shape::Fill { x, y, .. } => (x, y, y),
                        Shape::Line { x1, y1, x2, y2, .. } => (x1.max(x2), y1.min(y2), y1.max(y2)),
                        Shape::Text { x, y, size, .. } => (x, y - size * 0.75, y),
                        _ => continue,
                    };
                    assert!(x >= 0.0 && x <= d.width && top >= 0.0 && bottom <= d.height, "{id}: {s:?}");
                }
            }
        }
    }

    #[test]
    fn words_in_a_drawing_stand_apart() {
        for l in all() {
            let passages = l.guide.iter().flat_map(|p| [p.staff(), p.keyboard()]);
            for d in l.sections.iter().flat_map(|s| s.drawings.clone()).chain(passages) {
                let mut words: Vec<(f64, f64, f64)> = d.shapes.iter().filter_map(|s| match s {
                    Shape::Text { x, y, size, text } => {
                        let half = text.chars().count() as f64 * size * 0.25;
                        Some((*y, x - half, x + half))
                    }
                    _ => None,
                }).collect();
                words.sort_by(|a, b| a.partial_cmp(b).unwrap());
                assert!(words.iter().all(|w| w.1 >= 0.0 && w.2 <= d.width), "{}: {words:?}", l.id);
                assert!(words.windows(2).all(|w| w[0].0 != w[1].0 || w[0].2 < w[1].1), "{}: {words:?}", l.id);
            }
        }
    }

    #[test]
    fn a_bar_never_takes_a_sign_back() {
        // The staff of a passage writes signs, but no naturals.
        for (id, p) in passages() {
            let mut signs = std::collections::BTreeMap::new();
            for (pitch, _) in p.strikes.iter().flat_map(|s| &s.notes) {
                let before = signs.insert(pitch.diatonic(), pitch.alter);
                assert!(before.is_none_or(|b| b == 0 || b == pitch.alter), "{id}: {}", p.text);
            }
        }
    }

    #[test]
    fn finished_lectures_are_remembered_and_junk_is_none() {
        let all = all();
        let mut finished = Finished::load(Some("junk"));
        assert_eq!(finished.next(&all), Some(0));
        finished.finish(&all[0]);
        let mut other = Finished::default();
        other.finish(&all[2]);
        finished.join(other);
        let finished = Finished::load(Some(&finished.to_stored()));
        assert!(finished.has(&all[0]) && !finished.has(&all[1]) && finished.has(&all[2]));
        assert_eq!(finished.next(&all), Some(1));
        let mut every = finished;
        all.iter().for_each(|l| every.finish(l));
        assert_eq!(every.next(&all), None);
    }
}
