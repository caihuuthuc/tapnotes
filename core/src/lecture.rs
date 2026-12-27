//! Lectures (bài giảng): each teaches one topic from the beginning and ends with a Piano guide or a Guitar guide, which
//! shows how to play it. Nothing is asked and nothing is scored.

use std::collections::BTreeSet;

use crate::clock::{TICKS_PER_QUARTER, Transport};
use crate::guitar::{Fret, sounding};
use crate::lesson::{Hand, Lesson, Pitch};
use crate::notation::{ledger_lines, stem_up, step_offset};
use crate::render::Mix;
use crate::schedule::{Event, EventKind, Score};
use crate::sheet::fingered_line;
use crate::text::parse_pitch;
use crate::timeline::onsets;
use crate::view::{
    Drawing, Glyph, Spot, SpotKind, STEM, STEM_DX, STEM_WIDTH, Shape, StaffNote, Under, aside, empty_staff, fill, head, lecture_keyboard, line, offset_y,
    rest_shape, sign_glyph,
};

mod example;
mod guitar;
mod player;
mod topics;

pub use example::{Example, Playback, StringPlace};
pub use player::{LISTEN, Place, Player, SPEEDS, STOP};
use guitar::GuitarPassage;

pub use topics::all;

/// Quarter notes a minute, slow enough to follow on the keys.
const TEMPO: u16 = 72;

/// What is played at one moment of a `Sound`.
#[derive(Clone, Debug, Default, PartialEq)]
struct Held {
    /// The keys that are down.
    keys: BTreeSet<Spot>,
    /// Those of the group they are in, as of a scale or an interval, or of the chord they lead to when it is played
    /// note by note first; else `keys`.
    chord: BTreeSet<Spot>,
}

/// What an example plays.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Sound {
    score: Score,
    /// How loud it is from a tick on, up to 1, changing evenly to the next; full where empty.
    loudness: Vec<(u32, f32)>,
    /// The ticks at which groups of notes start that each have a keyboard of their own.
    groups: Vec<u32>,
    /// Where each note of `score` is played on a guitar; `None` for one that is heard along on the piano. Empty when
    /// the piano plays all of them.
    frets: Vec<Option<Fret>>,
}

impl Sound {
    /// What is tapped on an instrument in a Lecture.
    fn spot(Spot(spot): Spot, capo: u8) -> Sound {
        match spot {
            SpotKind::Piano(midi) => Sound::melody(&[Pitch::from_midi(midi)]),
            SpotKind::Fret(at) => Sound { frets: vec![Some(at)], ..Sound::melody(&[sounding(at.raised(capo))]) },
        }
    }

    fn of(strikes: &[Strike]) -> Sound {
        let mut events = Vec::new();
        let mut tick = 0;
        for Strike { notes, ticks } in strikes {
            let kind = |p: Pitch| EventKind::Note { pitch: p, ticks: *ticks };
            events.extend(notes.iter().map(|n| Event { tick, kind: kind(n.0) }));
            tick += ticks;
        }
        Sound::from(Score { events, length_ticks: tick })
    }

    /// Notes one after the other, each with the ticks it sounds and the ticks to the next.
    fn timed(notes: &[(Pitch, u32, u32)]) -> Sound {
        let mut tick = 0;
        let mut event = |&(p, ticks, step): &(Pitch, u32, u32)| {
            tick += step;
            Event { tick: tick - step, kind: EventKind::Note { pitch: p, ticks } }
        };
        let events = notes.iter().map(&mut event).collect();
        Sound::from(Score { events, length_ticks: tick })
    }

    /// One quarter note after the other.
    fn melody(notes: &[Pitch]) -> Sound {
        Sound::placed(&(0..).zip(notes.iter().copied()).collect::<Vec<_>>())
    }

    /// Quarter notes, each with the place it starts at, counted in such notes. The last one comes last.
    fn placed(notes: &[(u32, Pitch)]) -> Sound {
        let ticks = TICKS_PER_QUARTER;
        let event = |&(at, p): &(u32, Pitch)| Event { tick: at * ticks, kind: EventKind::Note { pitch: p, ticks } };
        let length_ticks = notes.last().map_or(0, |n| (n.0 + 1) * ticks);
        Sound::from(Score { events: notes.iter().map(event).collect(), length_ticks })
    }

    /// The notes of `lesson` with a click on every beat.
    fn with_beats(lesson: &Lesson) -> Sound {
        Sound::from(Score::from_lesson(lesson, true))
    }

    /// The same with `loudness`, at one tick at least.
    fn with_loudness(self, loudness: &[(u32, f32)]) -> Sound {
        Sound { loudness: loudness.to_vec(), ..self }
    }

    /// The same with a piano playing all of it.
    fn on_the_piano(&self) -> Sound {
        Sound { frets: Vec::new(), ..self.clone() }
    }

    /// The same with groups of notes starting at `groups`.
    fn grouped(self, groups: Vec<u32>) -> Sound {
        Sound { groups, ..self }
    }

    /// The same while `chord` is held under it, all on one keyboard.
    fn over(mut self, chord: &[Pitch]) -> Sound {
        let ticks = self.score.length_ticks;
        let held = chord.iter().map(|&p| Event { tick: 0, kind: EventKind::Note { pitch: p, ticks } });
        self.score.events.splice(0..0, held);
        self.grouped(vec![0])
    }

    /// This one and then `other`, both at full loudness.
    fn then(mut self, other: Sound) -> Sound {
        debug_assert!(self.loudness.is_empty() && other.loudness.is_empty());
        debug_assert_eq!(self.frets.is_empty(), other.frets.is_empty(), "one instrument");
        self.frets.extend(other.frets);
        let start = self.score.length_ticks;
        self.score.events.extend(other.score.events.into_iter().map(|e| Event { tick: start + e.tick, ..e }));
        self.groups.extend(other.groups.into_iter().map(|g| start + g));
        self.score.length_ticks += other.score.length_ticks;
        self
    }

    #[cfg(test)]
    fn transport() -> Transport {
        Self::at_speed(1.0)
    }

    fn at_speed(speed: f64) -> Transport {
        Transport::new(f64::from(TEMPO) * speed, TICKS_PER_QUARTER, 0.05)
    }

    /// The pitches of the keys it is played on, from low to high.
    fn pitches(&self) -> Vec<Pitch> {
        let pitch = |e: &Event| if let EventKind::Note { pitch, .. } = e.kind { Some(pitch) } else { None };
        let mut pitches: Vec<Pitch> = self.score.events.iter().filter_map(pitch).collect();
        pitches.sort_by_key(Pitch::midi);
        pitches.dedup_by_key(|p| p.midi());
        pitches
    }

    #[cfg(test)]
    fn held_at(&self, secs: f64) -> Held {
        self.held_at_speed(secs, 1.0)
    }

    /// What is held down `secs` after the start. A key comes up a little before its note ends, so that the same
    /// note struck again is seen to be struck.
    fn held_at_speed(&self, secs: f64, speed: f64) -> Held {
        let now = Self::at_speed(speed).tick_at(secs);
        let note = |e: &Event| match e.kind {
            EventKind::Note { pitch, ticks } => Some((e.tick, ticks, pitch)),
            EventKind::Click { .. } => None,
        };
        let key = |(i, (tick, ticks, pitch)): (usize, (u32, u32, Pitch))| match self.frets.get(i) {
            None => Some((tick, ticks, Spot::piano(pitch))),
            Some(at) => at.map(|at| (tick, ticks, Spot(SpotKind::Fret(at)))),
        };
        let notes: Vec<(u32, u32, Spot)> =
            self.score.events.iter().filter_map(note).enumerate().filter_map(key).collect();
        let is_down = |&&(start, ticks, _): &&(u32, u32, Spot)| {
            let (start, ticks) = (start as f64, ticks as f64);
            (start..start + ticks - (ticks / 4.0).min(1.0)).contains(&now)
        };
        let keys: BTreeSet<Spot> = notes.iter().filter(is_down).map(|n| n.2).collect();
        if let Some(group) = self.groups.iter().rposition(|&g| g as f64 <= now) {
            let end = self.groups.get(group + 1).copied().unwrap_or(u32::MAX);
            let chord = notes.iter().filter(|n| (self.groups[group]..end).contains(&n.0)).map(|n| n.2).collect();
            return Held { keys, chord };
        }
        let from = notes.iter().filter(is_down).map(|n| n.0).min();
        let mut strikes = notes.chunk_by(|a, b| a.0 == b.0).filter(|s| from.is_some_and(|from| s[0].0 >= from));
        let chord = strikes.find(|s| s.len() > 2).map_or_else(|| keys.clone(), |s| s.iter().map(|n| n.2).collect());
        Held { keys, chord }
    }

    #[cfg(test)]
    fn samples(&self, sample_rate: u32) -> Vec<f32> {
        self.samples_at_speed(sample_rate, 1.0)
    }

    /// Mono samples.
    fn samples_at_speed(&self, sample_rate: u32, speed: f64) -> Vec<f32> {
        let transport = Self::at_speed(speed);
        let mix = if self.frets.is_empty() {
            Mix::score(&self.score, &transport, sample_rate)
        } else {
            let plucked: Vec<bool> = self.frets.iter().map(Option::is_some).collect();
            Mix::plucked(&self.score, &plucked, &transport, sample_rate)
        };
        let mut samples = mix.samples();
        if !self.loudness.is_empty() {
            for (i, sample) in samples.iter_mut().enumerate() {
                *sample *= self.loudness_at(transport.tick_at(i as f64 / sample_rate as f64) as f32);
            }
        }
        samples
    }
}

impl Sound {
    fn loudness_at(&self, tick: f32) -> f32 {
        let next = self.loudness.partition_point(|l| l.0 as f32 <= tick);
        let (from, to) = (self.loudness[next.saturating_sub(1)], self.loudness[next.min(self.loudness.len() - 1)]);
        if from.0 == to.0 {
            return from.1;
        }
        from.1 + (to.1 - from.1) * (tick - from.0 as f32) / (to.0 - from.0) as f32
    }
}

impl From<Score> for Sound {
    fn from(score: Score) -> Sound {
        Sound { score, loudness: Vec::new(), groups: Vec::new(), frets: Vec::new() }
    }
}

/// One thought of a Lecture.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub title: &'static str,
    pub text: &'static str,
    pub example: Example,
    /// The example in parts to compare, each with its title and text. They are shown instead of it.
    pub comparison: Vec<(&'static str, &'static str, Example)>,
    pub scale: Option<Passage>,
}

/// Notes struck together, from low to high, each with its finger, and how long they last. No notes are a rest.
#[derive(Clone, Debug, PartialEq)]
struct Strike {
    notes: Vec<(Pitch, u8)>,
    ticks: u32,
}

/// Strikes as `C4+E4+G4=135/2`: the notes, a finger for each, and the beats they last if not one. `r` is a
/// rest of a beat.
fn strikes(text: &str) -> Vec<Strike> {
    let strike = |token: &str| {
        if token == "r" {
            return Some(Strike { notes: Vec::new(), ticks: TICKS_PER_QUARTER });
        }
        let (notes, rest) = token.split_once('=')?;
        let (fingers, beats) = rest.split_once('/').unwrap_or((rest, "1"));
        let notes = notes.split('+').map(parse_pitch).collect::<Option<Vec<_>>>()?;
        let fingers: Vec<u8> = fingers.chars().map(|c| Some(c.to_digit(10)? as u8)).collect::<Option<_>>()?;
        let ticks = (beats.parse::<f64>().ok()? * TICKS_PER_QUARTER as f64) as u32;
        (notes.len() == fingers.len()).then(|| Strike { notes: notes.into_iter().zip(fingers).collect(), ticks })
    };
    text.split_whitespace().map(|t| strike(t).unwrap_or_else(|| panic!("not a strike: {t}"))).collect()
}

/// One passage of the guide that ends a Lecture.
#[derive(Clone, Debug, PartialEq)]
pub struct Passage(Line);

#[derive(Clone, Debug, PartialEq)]
enum Line {
    Piano(PianoPassage),
    Guitar(GuitarPassage),
}

impl From<PianoPassage> for Passage {
    fn from(passage: PianoPassage) -> Passage {
        Passage(Line::Piano(passage))
    }
}

impl Passage {
    pub fn text(&self) -> &'static str {
        match &self.0 {
            Line::Piano(p) => p.text,
            Line::Guitar(p) => p.text,
        }
    }

    /// How it is played: "Tay phải", "Quạt dây".
    pub fn how(&self) -> &'static str {
        match &self.0 {
            Line::Piano(p) => p.hand_name(),
            Line::Guitar(p) => p.how(),
        }
    }

    pub fn example(&self) -> Example {
        match &self.0 {
            Line::Piano(p) => Example::new(std::iter::once(p.staff()).chain(p.keyboards()).collect(), p.sound()),
            Line::Guitar(p) => p.example(),
        }
    }

    /// The same with tab under the staff, where there is one for a guitar.
    pub fn with_tab(&self) -> Option<Example> {
        if let Line::Guitar(p) = &self.0 { p.with_tab() } else { None }
    }

    /// Short ascending runs from middle C can place each note directly above its key.
    pub fn white_run(&self) -> Option<Vec<(Pitch, u8)>> {
        if let Line::Piano(p) = &self.0 { p.white_run() } else { None }
    }
}

/// One passage of a Piano guide: a few notes for one hand.
#[derive(Clone, Debug, PartialEq)]
struct PianoPassage {
    text: &'static str,
    hand: Hand,
    strikes: Vec<Strike>,
    /// The same notes with their meter, when the passage is about rhythm. Its beats sound along.
    rhythm: Option<Lesson>,
}

/// The first strike of the staff of a passage, and from one to the next.
const FIRST_X: f64 = 66.0;
const GAP: f64 = 36.0;
/// More room for the fingers of a chord of four notes.
const FOUR_ROOM: f64 = 14.0;
/// More room before a barline, and after it.
const BAR_ROOM: f64 = 8.0;
const BAR_TICKS: u32 = 4 * TICKS_PER_QUARTER;
const EIGHTH: u32 = TICKS_PER_QUARTER / 2;
/// The baseline of the fingers, clear of the stems.
const FINGERS_Y: f64 = 116.0;

impl PianoPassage {
    fn new(text: &'static str, hand: Hand, strikes: Vec<Strike>) -> PianoPassage {
        PianoPassage { text, hand, strikes, rhythm: None }
    }

    /// What `hand` plays in `lesson`, with a finger for every note struck.
    fn of_rhythm(text: &'static str, hand: Hand, lesson: Lesson, fingers: &[u8]) -> PianoPassage {
        let mut left = fingers.iter().copied();
        let strike = |(_, pitch, ticks): (u32, Option<Pitch>, u32)| {
            let notes = pitch.map(|p| (p, left.next().expect("every note has a finger")));
            Strike { notes: notes.into_iter().collect(), ticks }
        };
        let strikes = onsets(lesson.hand(hand)).into_iter().map(strike).collect();
        assert_eq!(left.next(), None, "a finger without a note: {text}");
        PianoPassage { text, hand, strikes, rhythm: Some(lesson) }
    }

    /// As `Passage::white_run`.
    fn white_run(&self) -> Option<Vec<(Pitch, u8)>> {
        if self.hand != Hand::Right || self.rhythm.is_some() || !(4..=8).contains(&self.strikes.len()) {
            return None;
        }
        self.strikes.iter().enumerate().map(|(i, strike)| {
            let &[(pitch, finger)] = strike.notes.as_slice() else { return None };
            (pitch.diatonic() == 28 + i as i32 && pitch.alter == 0 && strike.ticks == TICKS_PER_QUARTER)
                .then_some((pitch, finger))
        }).collect()
    }

    /// "Tay phải".
    fn hand_name(&self) -> &'static str {
        match self.hand {
            Hand::Left => "Tay trái",
            Hand::Right => "Tay phải",
        }
    }

    fn sound(&self) -> Sound {
        self.rhythm.as_ref().map_or_else(|| Sound::of(&self.strikes), Sound::with_beats)
    }

    /// The notes with their lengths, in bars of 4/4 if it is not about rhythm, their fingers underneath.
    fn staff(&self) -> Drawing {
        if let Some(lesson) = &self.rhythm {
            return fingered_line(lesson, self.hand, self.strikes.iter().flat_map(|s| s.notes.iter().map(|n| n.1)));
        }
        let mut notes = Vec::new();
        let (mut x, mut tick) = (FIRST_X, 0);
        // The stem of the first eighth note of a beat, and where it stands: the second one shares its beam.
        let mut beam = None;
        for (i, strike) in self.strikes.iter().enumerate() {
            let room = if strike.notes.len() > 3 { FOUR_ROOM } else { 0.0 };
            if i > 0 && tick % BAR_TICKS == 0 {
                notes.push(bar_line(x - GAP / 2.0 + BAR_ROOM));
                x += 2.0 * BAR_ROOM;
            }
            x += room / 2.0;
            if strike.notes.is_empty() {
                let rest = Glyph { start: tick, ticks: strike.ticks, rest: true, tied: false, bar: 0, x };
                notes.extend(rest_shape(rest, x, offset_y(4), BAR_TICKS));
            } else {
                let stem = if strike.ticks != EIGHTH {
                    self.stem(&self.strikes[i..=i])
                } else if let Some((stem, from)) = beam.take() {
                    notes.push(beam_between(from, x, stem));
                    stem
                } else {
                    let pair = self.strikes.get(i..i + 2).filter(|p| p[1].ticks == EIGHTH && !p[1].notes.is_empty());
                    let stem = self.stem(pair.expect("eighth notes come in pairs"));
                    beam = Some((stem, x));
                    stem
                };
                notes.extend(self.draw(strike, x, stem));
                let fingers: Vec<String> = strike.notes.iter().map(|n| n.1.to_string()).collect();
                notes.push(Shape::Text { x, y: FINGERS_Y, size: 12.0, text: fingers.join(" ") });
            }
            tick += strike.ticks;
            x += GAP + room / 2.0;
        }
        let width = x - GAP / 2.0 + 4.0;
        let mut shapes = empty_staff(self.hand, width);
        shapes.push(Shape::Text { x: 24.0, y: FINGERS_Y, size: 11.0, text: "Ngón".into() });
        shapes.extend(notes);
        Drawing { shapes, width, height: FINGERS_Y + 6.0 }
    }

    /// Of the notes above the bottom line, in steps.
    fn offsets(&self, strike: &Strike) -> Vec<i32> {
        strike.notes.iter().map(|n| step_offset(self.hand, n.0.diatonic())).collect()
    }

    /// The stem that `strikes`, which are no rests, share the end of.
    fn stem(&self, strikes: &[Strike]) -> Stem {
        Stem::of(strikes.iter().flat_map(|s| self.offsets(s)), None)
    }

    fn draw(&self, strike: &Strike, x: f64, stem: Stem) -> Vec<Shape> {
        let signs = strike.notes.iter().map(|n| (n.0.alter != 0).then_some(n.0.alter));
        struck(&self.offsets(strike).into_iter().zip(signs).collect::<Vec<_>>(), strike.ticks, x, stem)
    }

    /// The keys of the passage, each with its name and its finger. When it goes from one chord to
    /// another each has a keyboard of its own.
    fn keyboards(&self) -> Vec<Drawing> {
        let mut chords: Vec<&[(Pitch, u8)]> =
            self.strikes.iter().map(|s| s.notes.as_slice()).filter(|n| n.len() > 2).collect();
        chords.dedup();
        if chords.len() > 1 {
            return chords.into_iter().map(|c| fingered(c.to_vec())).collect();
        }
        vec![fingered(self.strikes.iter().flat_map(|s| s.notes.iter().copied()).collect())]
    }
}

fn fingered(mut keys: Vec<(Pitch, u8)>) -> Drawing {
    keys.sort_by_key(|k| k.0.midi());
    keys.dedup_by_key(|k| k.0.midi());
    lecture_keyboard(&keys.into_iter().map(|(p, finger)| (p, Some(finger))).collect::<Vec<_>>(), Under::Names)
}

/// Where a stem points, and its tip.
#[derive(Clone, Copy)]
struct Stem {
    up: bool,
    tip: f64,
}

impl Stem {
    /// For notes so many steps above the bottom line. It points `up` if that is given, else to where there is more room.
    fn of(offsets: impl IntoIterator<Item = i32>, up: Option<bool>) -> Stem {
        let (low, high) = offsets.into_iter().fold((i32::MAX, i32::MIN), |(l, h), o| (l.min(o), h.max(o)));
        let up = up.unwrap_or_else(|| stem_up((low + high) / 2));
        Stem { up, tip: if up { offset_y(high) - STEM } else { offset_y(low) + STEM } }
    }
}

/// The beam that joins the notes at `from` and `to`, which end their stems alike.
fn beam_between(from: f64, to: f64, stem: Stem) -> Shape {
    let (dx, dy) = if stem.up { (STEM_DX, 2.5) } else { (-STEM_DX, -2.5) };
    let edge = STEM_WIDTH / 2.0;
    line(from + dx - edge, stem.tip + dy, to + dx + edge, stem.tip + dy, 5.0)
}

fn bar_line(x: f64) -> Shape {
    line(x, offset_y(8), x, offset_y(0), 1.0)
}

/// Notes over each other on one stem, each with its steps above the bottom line and the sign before it.
fn struck(notes: &[StaffNote], ticks: u32, x: f64, stem: Stem) -> Vec<Shape> {
    let offsets: Vec<i32> = notes.iter().map(|n| n.0).collect();
    let ledgers: BTreeSet<i32> = offsets.iter().flat_map(|&o| ledger_lines(o)).collect();
    let mut out: Vec<Shape> =
        ledgers.into_iter().map(|o| line(x - 12.0, offset_y(o), x + 12.0, offset_y(o), 0.8)).collect();
    // Neighbours stand on either side of the stem.
    let aside = if stem.up { aside(&offsets) } else { vec![false; offsets.len()] };
    debug_assert!(stem.up || offsets.windows(2).all(|o| o[1] - o[0] > 1), "neighbours on a stem that points down");
    for (&(offset, sign), aside) in notes.iter().zip(aside) {
        out.extend(sign.map(|sign| fill(sign_glyph(sign), x - 16.0, offset_y(offset))));
        out.push(fill(head(ticks), if aside { x + 2.0 * STEM_DX } else { x }, offset_y(offset)));
    }
    if ticks < BAR_TICKS {
        let (dir, from) = if stem.up { (1.0, offsets[0]) } else { (-1.0, offsets[offsets.len() - 1]) };
        let stem_x = x + dir * STEM_DX;
        out.push(line(stem_x, offset_y(from) - dir * 1.6, stem_x, stem.tip, STEM_WIDTH));
    }
    out
}

/// What a course teaches to play. Each has Lectures of its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Instrument {
    #[default]
    Piano,
    Guitar,
}

impl Instrument {
    pub const ALL: [Instrument; 2] = [Instrument::Piano, Instrument::Guitar];

    /// As it is remembered and as it is shown.
    pub fn name(self) -> &'static str {
        match self {
            Instrument::Piano => "Piano",
            Instrument::Guitar => "Guitar",
        }
    }

    /// What the last section of its Lectures is called.
    pub fn guide_title(self) -> &'static str {
        match self {
            Instrument::Piano => "Hướng dẫn tập đàn",
            Instrument::Guitar => "Hướng dẫn tập guitar",
        }
    }

    /// `stored` is the `name` of what the learner chose; anything else is the piano.
    pub fn load(stored: Option<&str>) -> Instrument {
        Instrument::ALL.into_iter().find(|i| Some(i.name()) == stored).unwrap_or_default()
    }
}

/// A part of a course, a run of Lectures.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Part {
    pub number: u8,
    pub name: &'static str,
}

/// "Phần 2. Đệm hát".
impl std::fmt::Display for Part {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Phần {}. {}", self.number, self.name)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lecture {
    /// Under this name it is remembered as finished; never changed.
    pub id: &'static str,
    pub part: Part,
    pub title: &'static str,
    pub about: &'static str,
    pub summary: [&'static str; 3],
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
    use super::example::instrument_of;
    use crate::lesson::NAMES_VI;

    /// The piano course.
    fn all() -> Vec<Lecture> {
        super::all(Instrument::Piano)
    }

    fn both() -> impl Iterator<Item = Lecture> {
        Instrument::ALL.into_iter().flat_map(super::all)
    }

    fn passages() -> impl Iterator<Item = (&'static str, PianoPassage)> {
        all().into_iter().flat_map(|l| l.guide.into_iter().filter_map(move |p| if let Passage(Line::Piano(p)) = p { Some((l.id, p)) } else { None }))
    }

    /// The piano keys with these MIDI numbers.
    fn keys(midi: impl IntoIterator<Item = i32>) -> BTreeSet<Spot> {
        midi.into_iter().map(|m| Spot(SpotKind::Piano(m))).collect()
    }

    /// Those of the Piano guides and of the sections.
    fn every_keyboard() -> Vec<(&'static str, Drawing)> {
        let mut found = Vec::new();
        for l in all() {
            let guide = l.guide.iter().flat_map(|p| p.example().drawings);
            let shown = l.sections.into_iter().flat_map(|s| s.example.drawings);
            found.extend(guide.chain(shown).map(|d| (l.id, d)));
        }
        found.retain(|(_, d)| d.is_keyboard());
        found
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

    /// On a staff only what stands in the line of the fingers, no time signature and no triplet.
    fn fingers(drawing: &Drawing) -> Vec<u8> {
        let line = drawing.shapes.iter().find_map(|s| match s {
            Shape::Text { y, text, .. } if text == "Ngón" => Some(*y),
            _ => None,
        });
        let mut drawing = drawing.clone();
        drawing.shapes.retain(|s| !matches!(s, Shape::Text { y, .. } if line.is_some_and(|line| *y != line)));
        texts(&drawing).iter().flat_map(|t| t.split(' ')).filter_map(|t| t.parse().ok()).collect()
    }

    #[test]
    fn tapped_keys_and_slow_playback_keep_their_pitch() {
        for midi in 21..=108 {
            let sound = Sound::spot(Spot(SpotKind::Piano(midi)), 0);
            assert_eq!(sound.held_at(0.1).keys, keys([midi]));
            assert!(sound.held_at(1.0).keys.is_empty());
            assert_eq!(sound.held_at_speed(1.0, 0.75).keys, keys([midi]));
        }
        let sound = Sound::spot(Spot(SpotKind::Piano(60)), 0);
        assert!(sound.samples_at_speed(8000, 0.75).len() > sound.samples(8000).len());
    }

    #[test]
    fn the_scale_and_comparisons_match_their_examples() {
        let scale = all().into_iter().find(|l| l.id == "scale").unwrap();
        let pair = &scale.sections[0];
        assert_eq!(pair.comparison.len(), pair.example.drawings.len());
        for ((_, _, Example { drawings, sound, .. }), drawing) in pair.comparison.iter().zip(&pair.example.drawings) {
            assert_eq!(drawings, std::slice::from_ref(drawing));
            assert_eq!(sound.pitches().iter().map(Pitch::midi).collect::<Vec<_>>(), keys_on(drawing));
        }
        let passage = scale.sections[2].scale.as_ref().unwrap();
        assert_eq!(passage.white_run().unwrap().len(), 8);
        assert_eq!(scale.guide[1].white_run().unwrap().len(), 4);
    }

    #[test]
    fn every_lecture_has_its_own_id_and_ends_with_a_guide() {
        let all = all();
        assert_eq!(all.len(), 24);
        assert_eq!(all.iter().map(|l| l.id).collect::<BTreeSet<_>>().len(), all.len());
        for l in &all {
            assert!(l.sections.len() >= 2 && l.guide.len() >= 3, "{}", l.id);
            for s in &l.sections {
                assert!(s.example.drawings.iter().any(Drawing::is_keyboard), "{}: {}", l.id, s.title);
            }
        }
    }

    #[test]
    fn every_text_is_a_few_sentences() {
        for l in both() {
            for text in l.sections.iter().map(|s| s.text).chain(l.guide.iter().map(Passage::text)) {
                let sentences = text.replace("D.C.", "DC").replace("D.S.", "DS");
                let sentences = sentences.split(['.', '\n']).filter(|s| !s.trim().is_empty()).count();
                assert!((1..=5).contains(&sentences) && text.ends_with('.') && !text.contains("  "), "{text}");
            }
        }
    }

    #[test]
    fn staff_keys_and_sound_have_the_same_notes() {
        for (id, p) in passages() {
            let struck: Vec<Pitch> = p.strikes.iter().flat_map(|s| s.notes.iter().map(|n| n.0)).collect();
            let sound = p.sound();
            let heard: Vec<Pitch> = sound.score.events.iter().filter_map(|e| match e.kind {
                EventKind::Note { pitch, .. } => Some(pitch),
                EventKind::Click { .. } => {
                    assert!(p.rhythm.is_some(), "{id}: a click");
                    None
                }
            }).collect();
            assert_eq!(heard, struck, "{id}");
            // Under the staff the fingers stand in the order of the notes.
            let given: Vec<u8> = p.strikes.iter().flat_map(|s| s.notes.iter().map(|n| n.1)).collect();
            assert_eq!(fingers(&p.staff()), given, "{id}: {}", p.text);
            let keys: BTreeSet<i32> = struck.iter().map(Pitch::midi).collect();
            let keyboards = p.keyboards();
            let marked: BTreeSet<i32> = keyboards.iter().flat_map(keys_on).collect();
            assert_eq!(marked, keys, "{id}: {}", p.text);
            assert!(keyboards.iter().all(|k| keys_on(k).len() == fingers(k).len()), "{id}: {}", p.text);
        }
    }

    /// The MIDI numbers of the marked keys, counted from middle C by its label.
    fn keys_on(keyboard: &Drawing) -> Vec<i32> {
        let mut keys: Vec<(f64, bool)> = keyboard.shapes.iter().filter_map(|s| match *s {
            Shape::PianoKey { x, w, on, .. } => Some((x + w / 2.0, on)),
            _ => None,
        }).collect();
        keys.sort_by(|a, b| a.0.total_cmp(&b.0));
        let label = keyboard.shapes.iter().find_map(|s| match s {
            Shape::Text { x, text, .. } if text == "Đô giữa" => Some(*x),
            _ => None,
        });
        let middle_c = keys.iter().position(|k| Some(k.0) == label).expect("middle C has its label") as i32;
        (0..).zip(keys).filter(|(_, k)| k.1).map(|(i, _)| 60 + i - middle_c).collect()
    }

    #[test]
    fn middle_c_is_named_right_under_its_key_once_it_is_taught() {
        let label = |d: &Drawing| d.shapes.iter().find_map(|s| match s {
            Shape::Text { y, text, .. } if text == "Đô giữa" => Some(*y),
            _ => None,
        });
        assert_eq!(label(&all()[0].sections[0].example.drawings[0]), None);
        let y = |notes| label(&PianoPassage::new("", Hand::Left, strikes(notes)).keyboards()[0]);
        // The keys end at 61. Only a name under them moves it down.
        assert_eq!(y("C3=5 G3=1"), Some(73.0));
        assert_eq!(y("C3=5 B3=1"), Some(85.0));
        assert_eq!(y("C4=1"), Some(85.0));
    }

    /// The semitones from Đô to the key called `name`, if that is the name of one.
    fn semitones(name: &str) -> Option<i32> {
        let step = NAMES_VI.iter().position(|&n| n == name.trim_end_matches(['♯', '♭']))?;
        let sign: i32 = if name.ends_with('♯') { 1 } else if name.ends_with('♭') { -1 } else { 0 };
        Some(([0, 2, 4, 5, 7, 9, 11][step] + sign).rem_euclid(12))
    }

    #[test]
    fn a_name_stands_under_its_key() {
        let mut named: usize = 0;
        for (id, keyboard) in every_keyboard() {
            let mut names: Vec<(f64, i32)> = keyboard.shapes.iter().filter_map(|s| match s {
                Shape::Text { x, text, .. } => Some((*x, semitones(text)?)),
                _ => None,
            }).collect();
            if names.is_empty() {
                continue;
            }
            named += 1;
            names.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut keys: Vec<f64> = keyboard.shapes.iter().filter_map(|s| match *s {
                Shape::PianoKey { x, w, on: true, .. } => Some(x + w / 2.0),
                _ => None,
            }).collect();
            keys.sort_by(f64::total_cmp);
            let on: Vec<i32> = keys_on(&keyboard).iter().map(|k| k % 12).collect();
            assert_eq!(names.iter().map(|n| n.1).collect::<Vec<_>>(), on, "{id}");
            // A white key is 14 wide.
            assert!(names.iter().zip(&keys).all(|(n, k)| (n.0 - k).abs() <= 7.0), "{id}: {names:?} {keys:?}");
        }
        assert!(named > passages().map(|(_, p)| p.keyboards().len()).sum::<usize>(), "sections have named keys too");
    }

    #[test]
    fn each_chord_of_a_change_has_its_own_keyboard() {
        let of = |notes| PianoPassage::new("", Hand::Right, strikes(notes)).keyboards();
        let change = of("C4+E4+G4=135 C4+Eb4+G4=135");
        assert_eq!(change.iter().map(keys_on).collect::<Vec<_>>(), [[60, 64, 67], [60, 63, 67]]);
        assert_eq!(of("C4=1 E4=3 G4=5 C4+E4+G4=135").len(), 1);
    }

    #[test]
    fn neighbours_in_a_chord_do_not_cover_each_other() {
        let heads = |notes| {
            let staff = PianoPassage::new("", Hand::Right, strikes(notes)).staff();
            let at = |s: &Shape| match s {
                Shape::Fill { d, x, .. } if *d == head(24) => Some(*x),
                _ => None,
            };
            staff.shapes.iter().filter_map(at).collect::<Vec<_>>()
        };
        assert_eq!(heads("C4+E4+G4=135/2"), [66.0; 3]);
        assert_eq!(heads("C4+F4+G4=145/2"), [66.0, 66.0, 66.0 + 2.0 * STEM_DX]);
        assert_eq!(aside(&[0, 1, 2, 4]), [false, true, false, false]);
    }

    #[test]
    fn eighth_notes_share_a_beam_and_a_rest_has_no_finger() {
        let p = PianoPassage::new("", Hand::Right, strikes("C4=1/.5 D4=2/.5 r E4=3"));
        assert_eq!(p.sound().score.events.iter().map(|e| e.tick).collect::<Vec<_>>(), [0, 6, 24]);
        let staff = p.staff();
        assert_eq!(fingers(&staff), [1, 2, 3]);
        let beams = staff.shapes.iter().filter(|s| matches!(s, Shape::Line { width: 5.0, .. })).count();
        assert_eq!(beams, 1);
        assert!(staff.shapes.iter().any(|s| matches!(s, Shape::Stroke { .. })));
    }

    #[test]
    fn notes_sound_one_after_the_other_and_a_chord_together() {
        let p = PianoPassage::new("", Hand::Right, strikes("C4=1/2 C4+E4+G4=135/4"));
        let score = p.sound().score;
        assert_eq!(score.events.iter().map(|e| e.tick).collect::<Vec<_>>(), [0, 24, 24, 24]);
        assert_eq!(score.length_ticks, 72);
        // 72 quarter notes a minute: six of them take five seconds.
        let secs = p.sound().samples(1000).len() as f64 / 1000.0;
        assert!((5.0..5.5).contains(&secs), "{secs}");
    }

    #[test]
    fn the_keys_that_sound_are_down_and_come_up_before_the_next() {
        let sound = PianoPassage::new("", Hand::Right, strikes("C4=1 C4=1 C4+Eb4+G4=135")).sound();
        // A quarter note takes 5/6 of a second, the first one starts at 0.05.
        let at = |quarters: f64| sound.held_at(0.05 + quarters * 5.0 / 6.0).keys;
        assert!(at(-0.03).is_empty());
        assert_eq!(at(0.01), keys([60]));
        assert!(at(0.95).is_empty());
        assert_eq!(at(1.01), keys([60]));
        assert_eq!(at(2.5), keys([60, 63, 67]));
        assert!(at(3.0).is_empty());
    }

    #[test]
    fn a_chord_is_played_on_its_own_keyboard() {
        let keyboards = PianoPassage::new("", Hand::Right, strikes("C4+E4+G4+B4=1235 C4+E4+G4=135 C4+Eb4+G4=135")).keyboards();
        let held = |keys: &[i32]| Held { keys: BTreeSet::new(), chord: self::keys(keys.iter().copied()) };
        let of = |keys: &[i32]| instrument_of(&keyboards, &held(keys));
        assert_eq!([of(&[60, 64, 67, 71]), of(&[60, 64, 67]), of(&[60, 63, 67])], [Some(0), Some(1), Some(2)]);
        // A staff is no keyboard, and one without marks shows every key.
        let first = &all()[0].sections[0].example.drawings[0];
        let staff = Drawing { shapes: Vec::new(), width: 1.0, height: 1.0 };
        assert_eq!(instrument_of(&[staff.clone(), first.clone()], &held(&[60])), Some(1));
        assert_eq!(instrument_of(&[staff], &held(&[60])), None);
    }

    #[test]
    fn notes_that_lead_to_a_chord_are_played_on_its_keyboard() {
        let all = all();
        // C and Cm share two keys. Each is heard as three notes and the chord, with a rest before the next.
        let section = all.iter().flat_map(|l| &l.sections).find(|s| s.title == "Trưởng và thứ").unwrap();
        let sound = &section.example.sound;
        let shown: Vec<Option<usize>> = (0..9).map(|beat| {
            let held = sound.held_at(Sound::transport().secs_at((beat * TICKS_PER_QUARTER + 3) as f64));
            (!held.keys.is_empty()).then(|| instrument_of(&section.example.drawings, &held).unwrap())
        }).collect();
        let (c, cm) = (Some(1), Some(2));
        assert_eq!(shown, [c, c, c, c, None, cm, cm, cm, cm]);
    }

    /// The MIDI numbers of the notes that a section starts, beat by beat.
    fn struck(title: &str) -> Vec<Vec<i32>> {
        let sections = all().into_iter().flat_map(|l| l.sections);
        let score = sections.into_iter().find(|s| s.title == title).unwrap().example.sound.score;
        let at = |tick| score.events.iter().filter(|e| e.tick == tick).filter_map(|e| match e.kind {
            EventKind::Note { pitch, .. } => Some(pitch.midi()),
            EventKind::Click { .. } => None,
        }).collect();
        (0..score.length_ticks).step_by(TICKS_PER_QUARTER as usize).map(at).collect()
    }

    #[test]
    fn a_cadence_has_the_roots_in_the_bass() {
        let bass = |title| struck(title).iter().filter_map(|notes| notes.first().copied()).collect::<Vec<_>>();
        let (c, f, g, a) = (48, 53, 55, 57);
        assert_eq!(bass("Kết trọn"), [g, c]);
        assert_eq!(bass("Kết nửa"), [c, g]);
        assert_eq!(bass("Kết biến cách"), [f, c]);
        assert_eq!(bass("Kết tránh"), [g, a]);
        assert_eq!(bass("Vòng I, vi, IV, V"), [c, a, f, g]);
    }

    #[test]
    fn an_interval_sounds_note_by_note_then_together_and_rests() {
        assert_eq!(struck("Quãng 5 đúng và quãng 8 đúng"), [
            vec![60], vec![67], vec![60, 67], vec![], vec![60], vec![72], vec![60, 72],
        ]);
    }

    #[test]
    fn a_chord_or_group_of_a_section_is_marked_on_the_keyboard_it_is_played_on() {
        let marked = |d: &Drawing| -> BTreeSet<Spot> { d.shapes.iter().filter_map(Shape::marked).collect() };
        let mut chords = 0;
        for l in all() {
            for s in l.sections {
                let Example { drawings, sound, .. } = s.example;
                for tick in 0..sound.score.length_ticks {
                    let held = sound.held_at(Sound::transport().secs_at(tick as f64 + 0.01));
                    if held.keys.len() > 2 || held.chord != held.keys {
                        let at = instrument_of(&drawings, &held).unwrap_or_else(|| panic!("{}: no keyboard", s.title));
                        assert_eq!(marked(&drawings[at]), held.chord, "{}", s.title);
                        chords += 1;
                    }
                }
            }
        }
        assert!(chords > 0);
    }

    #[test]
    fn a_scale_is_played_on_its_own_keyboard_also_where_another_has_the_same_keys() {
        let all = all();
        let section = all.iter().flat_map(|l| &l.sections).find(|s| s.title == "Giọng cùng tên").unwrap();
        let shown: Vec<Option<usize>> = (0..16).map(|beat| {
            let held = section.example.sound.held_at(Sound::transport().secs_at((beat * TICKS_PER_QUARTER + 3) as f64));
            instrument_of(&section.example.drawings, &held)
        }).collect();
        assert_eq!(shown, [[Some(1); 8], [Some(3); 8]].concat());
    }

    #[test]
    fn a_keyboard_has_every_key_that_is_heard() {
        let check = |id, Example { drawings, sound, .. }: Example| {
            let there: BTreeSet<Spot> = drawings.iter().flat_map(|d| d.shapes.iter().filter_map(Shape::spot)).collect();
            let length = sound.score.length_ticks;
            let heard = (0..length).flat_map(|t| sound.held_at(Sound::transport().secs_at(t as f64 + 0.01)).keys);
            assert!(heard.into_iter().all(|k| there.contains(&k)), "{id}");
        };
        for l in both() {
            for p in &l.guide {
                check(l.id, p.example());
            }
            for s in l.sections {
                check(l.id, s.example);
            }
        }
    }

    #[test]
    fn a_sound_swells_from_one_loudness_to_the_next() {
        let sound = Sound::melody(&[crate::text::parse_pitch("C4").unwrap(); 2]).with_loudness(&[(0, 0.2), (12, 1.0)]);
        let at = [-1.0, 0.0, 6.0, 12.0, 30.0].map(|t| sound.loudness_at(t));
        for (at, wanted) in at.into_iter().zip([0.2, 0.2, 0.6, 1.0, 1.0]) {
            assert!((at - wanted).abs() < 1e-6, "{at} {wanted}");
        }
        let full = Sound { loudness: Vec::new(), ..sound.clone() }.samples(1000);
        let samples = sound.samples(1000);
        assert!(samples.iter().zip(&full).all(|(a, b)| a.abs() <= b.abs()));
        assert_eq!(samples.last(), full.last());
    }

    #[test]
    fn a_rhythm_keeps_its_meter_and_sounds_with_its_beats() {
        let lesson = crate::text::read("1/C4 4/D4 7/E4 | 1/t 4/r 7/G4", "T", crate::lesson::Meter(9), TEMPO).unwrap();
        let p = PianoPassage::of_rhythm("", Hand::Right, lesson, &[1, 2, 3, 5]);
        assert_eq!(fingers(&p.staff()), [1, 2, 3, 5]);
        assert!(texts(&p.staff()).starts_with(&["9", "8"]));
        let events = p.sound().score.events;
        let notes: Vec<(u32, u32)> = events.iter().filter_map(|e| match e.kind {
            EventKind::Note { ticks, .. } => Some((e.tick, ticks)),
            _ => None,
        }).collect();
        assert_eq!(notes, [(0, 18), (18, 18), (36, 36), (90, 18)]);
        let accents: Vec<u32> =
            events.iter().filter(|e| e.kind == EventKind::Click { accent: true }).map(|e| e.tick).collect();
        assert_eq!(accents, [0, 18, 36, 54, 72, 90]);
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
            for d in p.keyboards().into_iter().chain([p.staff()]) {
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
        for l in both() {
            let passages = l.guide.iter().flat_map(|p| [Some(p.example()), p.with_tab()]).flatten().flat_map(|e| e.drawings);
            for d in l.sections.iter().flat_map(|s| s.example.drawings.clone()).chain(passages) {
                // Left, right, top and bottom.
                let words: Vec<[f64; 4]> = d.shapes.iter().filter_map(|s| match s {
                    Shape::Text { x, y, size, text } => {
                        let half = text.chars().count() as f64 * size * 0.25;
                        Some([x - half, x + half, y - size * 0.7, *y])
                    }
                    _ => None,
                }).collect();
                assert!(words.iter().all(|w| w[0] >= 0.0 && w[1] <= d.width), "{}: {words:?}", l.id);
                for (i, a) in words.iter().enumerate() {
                    for b in &words[i + 1..] {
                        let apart = a[1] < b[0] || b[1] < a[0] || a[3] <= b[2] || b[3] <= a[2];
                        assert!(apart, "{}: {a:?} {b:?}", l.id);
                    }
                }
            }
        }
    }

    #[test]
    fn a_bar_never_takes_a_sign_back() {
        // The staff of a passage writes signs, but no naturals, unless it keeps its meter.
        for (id, p) in passages().filter(|(_, p)| p.rhythm.is_none()) {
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

    #[test]
    fn the_courses_are_apart_and_the_choice_is_remembered() {
        let ids: Vec<&str> = both().map(|l| l.id).collect();
        assert_eq!(ids.iter().collect::<BTreeSet<_>>().len(), ids.len());
        let mut finished = Finished::default();
        all().iter().for_each(|l| finished.finish(l));
        assert_eq!(finished.next(&super::all(Instrument::Guitar)), Some(0));
        for i in Instrument::ALL {
            assert_eq!(Instrument::load(Some(i.name())), i);
        }
        assert_eq!((Instrument::load(None), Instrument::load(Some("junk"))), (Instrument::Piano, Instrument::Piano));
    }

    #[test]
    fn the_parts_of_a_course_follow_each_other_from_one() {
        for i in Instrument::ALL {
            let numbers: Vec<u8> = super::all(i).chunk_by(|a, b| a.part == b.part).map(|c| c[0].part.number).collect();
            assert_eq!(numbers, (1..=numbers.len() as u8).collect::<Vec<_>>());
        }
        assert_eq!(all()[0].part.to_string(), "Phần 1. Đọc nốt và nhịp");
    }

    /// A text that names a button or a speed is of use only when the page has it.
    #[test]
    fn texts_name_the_button_and_the_speeds_as_they_are_shown() {
        for l in both() {
            let sections = l.sections.iter().flat_map(|s| [s.title, s.text].into_iter().chain(s.comparison.iter().flat_map(|c| [c.0, c.1])));
            let guide = l.guide.iter().map(Passage::text);
            for text in sections.chain(guide).chain(l.summary).chain([l.title, l.about]) {
                for before in ["ấm ", "nút "] {
                    for (at, _) in text.match_indices(&format!("{before}Nghe")) {
                        assert!(text[at + before.len()..].starts_with(LISTEN), "{}: {text}", l.id);
                    }
                }
                for speed in text.split("tốc độ ").skip(1).filter(|t| t.starts_with(|c: char| c.is_ascii_digit())) {
                    assert!(SPEEDS.iter().any(|s| speed.starts_with(s.1)), "{}: {text}", l.id);
                }
            }
        }
    }

    #[test]
    fn only_the_section_on_the_six_strings_shows_just_them() {
        let shown: Vec<_> = both().flat_map(|l| l.sections.into_iter().filter(|s| s.example.open_strings().is_some()).map(move |s| (l.id, s.title))).collect();
        assert_eq!(shown, [("guitar-strings", "Dây dày thấp, dây mảnh cao")]);
        let places = super::all(Instrument::Guitar)[0].sections[0].example.open_strings().unwrap();
        assert_eq!(places.len(), 6 * 5);
        assert_eq!(places.iter().filter(|p| p.fret == 0).map(|p| (p.string, p.spot.note())).collect::<Vec<_>>(),
            [(1, "Mi"), (2, "Si"), (3, "Sol"), (4, "Rê"), (5, "La"), (6, "Mi")].map(|(s, n)| (s, n.to_string())));
    }

    #[test]
    fn every_guitar_lecture_can_be_seen_heard_and_played() {
        let lectures = super::all(Instrument::Guitar);
        for l in &lectures {
            assert!(l.sections.len() >= 2 && l.guide.len() >= 3, "{}", l.id);
            for e in l.sections.iter().map(|s| s.example.clone()).chain(l.guide.iter().map(Passage::example)) {
                assert!(e.drawings.iter().any(Drawing::is_instrument) && !e.sound.frets.is_empty(), "{}", l.id);
            }
        }
    }

    /// The names of the notes under a staff of a guitar section, and what is heard, agree with the places that light.
    #[test]
    fn a_place_that_lights_plays_what_is_heard() {
        for l in super::all(Instrument::Guitar) {
            for e in l.sections.iter().map(|s| s.example.clone()).chain(l.guide.iter().map(Passage::example)) {
                let mut notes = e.sound.score.events.iter().filter_map(|n| match n.kind {
                    EventKind::Note { pitch, ticks } => Some((n.tick, ticks, pitch)),
                    EventKind::Click { .. } => None,
                });
                for at in &e.sound.frets {
                    let (tick, _, pitch) = notes.next().unwrap();
                    let Some(at) = *at else { continue };
                    // Written an octave higher than it sounds.
                    assert_eq!(at.raised(e.capo).midi() - 12, pitch.midi(), "{}", l.id);
                    let lit = e.play(1.0).lit(Sound::transport().secs_at(tick as f64 + 0.01));
                    let (drawing, _) = lit.iter().find(|k| k.1 == Spot(SpotKind::Fret(at))).expect("it lights");
                    let marked: Vec<Spot> = e.drawings[*drawing].shapes.iter().filter_map(Shape::marked).collect();
                    assert!(marked.is_empty() || marked.contains(&Spot(SpotKind::Fret(at))), "{}: {at:?} is not marked", l.id);
                }
                assert!(notes.next().is_none());
            }
        }
    }

    #[test]
    fn a_left_hand_can_play_every_guitar_passage() {
        for l in super::all(Instrument::Guitar) {
            for Passage(line) in &l.guide {
                let Line::Guitar(p) = line else { panic!("{}: a passage for the piano", l.id) };
                assert!(p.grips().iter().all(|g| crate::guitar::can_be_held(g)), "{}: {}", l.id, p.text);
                assert!(p.moves() == 0 || p.text.contains("Dời tay") || p.text.contains("dời tay"), "{}: {}", l.id, p.text);
            }
        }
    }

    #[test]
    fn guitar_music_is_never_too_loud() {
        for l in super::all(Instrument::Guitar) {
            for e in l.sections.iter().map(|s| s.example.clone()).chain(l.guide.iter().map(Passage::example)) {
                let peak = e.play(1.0).samples(8000).into_iter().fold(0.0f32, |peak, s| peak.max(s.abs()));
                assert!((0.1..=1.0).contains(&peak), "{}: {peak}", l.id);
            }
        }
    }

    #[test]
    fn a_guitar_lecture_points_to_piano_lectures_that_exist() {
        let titles: Vec<&str> = all().iter().map(|l| l.title).collect();
        let mut found = 0;
        for l in super::all(Instrument::Guitar) {
            for text in l.sections.iter().map(|s| s.text).chain(l.guide.iter().map(Passage::text)) {
                for rest in text.split("bài giảng piano “").skip(1) {
                    let title = rest.split('”').next().unwrap();
                    assert!(titles.contains(&title), "{}: {title}", l.id);
                    found += 1;
                }
            }
        }
        assert!(found > 0);
    }
}
