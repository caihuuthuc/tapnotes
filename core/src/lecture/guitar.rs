//! What a guitar plays in a Lecture: written notes, each at a stated place on the neck, and strummed chords.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use super::{BAR_ROOM, Example, FIRST_X, GAP, Sound, Stem, bar_line, beam_between, struck};
use crate::clock::TICKS_PER_QUARTER;
use crate::guitar::{ChordShape, FRETS, Fret, STRINGS, sounding};
use crate::lesson::{Hand, Pitch};
use crate::notation::step_offset;
use crate::schedule::{Event, EventKind, Score};
use crate::text::parse_pitch;
use crate::theory::key_alter;
use crate::view::{
    Drawing, Glyph, STEM_DX, Shape, Under, diagram, dot, dotted, empty_staff, fill, flag, key_name, neck, offset_y,
    lecture_keyboard, rest_shape, signature, strokes,
};

const QUARTER: u32 = TICKS_PER_QUARTER;
const EIGHTH: u32 = QUARTER / 2;

#[derive(Clone, Debug, PartialEq)]
struct Note {
    pitch: Pitch,
    /// `None` in a tune that is only heard along.
    at: Option<Fret>,
    /// Of the left hand, 0 for an open string.
    finger: u8,
    /// Of the right hand: p, i, m or a.
    pick: Option<char>,
}

/// Notes struck together, from low to high. No notes are a rest.
#[derive(Clone, Debug, PartialEq)]
struct Pluck {
    notes: Vec<Note>,
    ticks: u32,
}

/// Plucks as `C4@5=3p+E5@1:m/2`: the pitch as written and its string, then, if they are given, the finger of the left
/// hand, the one of the right, and the beats if not one. Without a finger it is the one of the first position, which has
/// the number of the fret. `C4` without a string is only heard along; `r` is a rest; `|` begins a new staff.
fn plucks(text: &str) -> Vec<Pluck> {
    let note = |text: &str| {
        let (text, pick) = text.split_once(':').map_or((text, None), |(t, p)| (t, p.chars().next()));
        let (text, finger) = text.split_once('=').map_or((text, None), |(t, f)| (t, Some(f)));
        let (pitch, string) = text.split_once('@').map_or((text, None), |(p, s)| (p, Some(s)));
        let pitch = parse_pitch(pitch)?;
        let at = string.map(|s| Fret::on(s.parse().ok()?, pitch)).map_or(Some(None), |at| at.map(Some))?;
        let finger = finger.map_or(Some(at.map_or(0, |at: Fret| at.fret)), |f| f.parse().ok())?;
        (finger <= 4).then_some(Note { pitch, at, finger, pick })
    };
    let pluck = |token: &str| {
        let (notes, beats) = token.split_once('/').unwrap_or((token, "1"));
        let ticks = (beats.parse::<f64>().ok()? * QUARTER as f64) as u32;
        let notes = if notes == "r" { Vec::new() } else { notes.split('+').map(note).collect::<Option<_>>()? };
        Some(Pluck { notes, ticks })
    };
    text.split_whitespace().filter(|&t| t != "|").map(|t| pluck(t).unwrap_or_else(|| panic!("not a pluck: {t}"))).collect()
}

/// Chords and the beats each is held, from the first beat on.
type Chords = Vec<(ChordShape, u32)>;

fn shapes(chords: &[(&str, u32)]) -> Chords {
    chords.iter().map(|&(name, beats)| (ChordShape::named(name), beats)).collect()
}

/// The tick each of them starts at, with the one it ends at.
fn spans(chords: &Chords) -> Vec<(u32, u32, &ChordShape)> {
    let mut tick = 0;
    chords.iter().map(|(shape, beats)| {
        tick += beats * QUARTER;
        (tick - beats * QUARTER, tick, shape)
    }).collect()
}

/// The diagrams of `chords`, each once.
fn diagrams(chords: &Chords) -> Vec<Drawing> {
    let mut shown: Vec<&ChordShape> = Vec::new();
    for (shape, _) in chords {
        if !shown.contains(&shape) {
            shown.push(shape);
        }
    }
    shown.into_iter().map(diagram).collect()
}

/// A note that is heard, at a tick and for so many, and where it is played.
type Heard = (u32, u32, Pitch, Option<Fret>);

/// `heard` in the order it is struck in, with `clicks` on the beats of bars of so many.
fn sound(mut heard: Vec<Heard>, length_ticks: u32, clicks: Option<u32>, groups: Vec<u32>) -> Sound {
    heard.sort_by_key(|n| n.0);
    let click = |bar: u32| (0..length_ticks).step_by(QUARTER as usize)
        .map(move |tick| Event { tick, kind: EventKind::Click { accent: tick % (bar * QUARTER) == 0 } });
    let mut events: Vec<Event> = clicks.into_iter().flat_map(click).collect();
    events.extend(heard.iter().map(|&(tick, ticks, pitch, _)| Event { tick, kind: EventKind::Note { pitch, ticks } }));
    events.sort_by_key(|e| e.tick);
    Sound { frets: heard.iter().map(|n| n.3).collect(), groups, ..Sound::from(Score { events, length_ticks }) }
}

/// Notes on the staff and where they lie on the neck.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Written {
    /// One, or a melody and the bass under it.
    voices: Vec<Vec<Pluck>>,
    /// As in `view::signature`.
    key: i8,
    /// In a bar.
    beats: u32,
    /// Held while the notes are picked out of them, or, in a tune, played to it.
    chords: Chords,
    /// The names of the notes stand under them, not the fingers.
    names: bool,
    /// The passage is about reading tab, so it always shows.
    tab: bool,
    /// The tick each staff begins at.
    staves: Vec<u32>,
}

impl Written {
    pub fn new(notes: &str) -> Written {
        let ticks = |staff: &str| plucks(staff).iter().map(|p| p.ticks).sum::<u32>();
        let staves = notes.split('|').scan(0, |start, staff| Some(std::mem::replace(start, *start + ticks(staff)))).collect();
        Written { voices: vec![plucks(notes)], key: 0, beats: 4, chords: Vec::new(), names: false, tab: false, staves }
    }

    pub fn named(self) -> Written {
        Written { names: true, ..self }
    }

    pub fn with_tab(self) -> Written {
        Written { tab: true, ..self }
    }

    pub fn over(mut self, bass: &str) -> Written {
        self.voices.push(plucks(bass));
        self
    }

    pub fn in_key(self, key: i8) -> Written {
        Written { key, ..self }
    }

    pub fn in_bars_of(self, beats: u32) -> Written {
        Written { beats, ..self }
    }

    /// The left hand holds `chords`, so that a string rings on until the next one.
    pub fn holding(self, chords: &[(&str, u32)]) -> Written {
        Written { chords: shapes(chords), ..self }
    }

    fn length(&self) -> u32 {
        self.voices[0].iter().map(|p| p.ticks).sum()
    }

    /// Every pluck of a voice with the tick it starts at.
    fn timed(voice: &[Pluck]) -> impl Iterator<Item = (u32, &Pluck)> {
        voice.iter().scan(0, |tick, pluck| {
            *tick += pluck.ticks;
            Some((*tick - pluck.ticks, pluck))
        })
    }

    pub fn sound(&self) -> Sound {
        let spans = spans(&self.chords);
        let mut heard: Vec<Heard> = Vec::new();
        for (tick, pluck) in self.voices.iter().flat_map(|v| Self::timed(v)) {
            let rings = spans.iter().find(|s| (s.0..s.1).contains(&tick)).map_or(pluck.ticks, |s| s.1 - tick);
            let pitch = |n: &Note| if n.at.is_some() { sounding(n.pitch) } else { n.pitch };
            heard.extend(pluck.notes.iter().map(|n| (tick, if n.at.is_some() { rings } else { pluck.ticks }, pitch(n), n.at)));
        }
        // A string plucked again no longer rings.
        for i in 0..heard.len() {
            let (tick, ticks, _, at) = heard[i];
            let again = |n: &&Heard| at.is_some() && n.0 > tick && n.3.map(|f| f.string) == at.map(|f| f.string);
            heard[i].1 = heard.iter().filter(again).map(|n| n.0 - tick).fold(ticks, u32::min);
        }
        sound(heard, self.length(), None, spans.iter().map(|s| s.0).collect())
    }

    /// Without a staff, for who does not read it yet.
    pub fn on_the_neck(&self) -> Example {
        Example::new(vec![self.neck()], self.sound())
    }

    pub fn example(&self, tab: bool) -> Example {
        let mut drawings = self.staves(tab);
        if self.chords.is_empty() { drawings.push(self.neck()) } else { drawings.extend(diagrams(&self.chords)) }
        Example::new(drawings, self.sound())
    }

    /// `example` with a piano under the neck, on which the keys that sound the same are marked and light with it: for
    /// a section that compares the two.
    pub fn beside_a_piano(&self) -> Example {
        let mut example = self.example(false);
        let keys: BTreeMap<i32, Pitch> = self.notes()
            .map(|n| if n.at.is_some() { sounding(n.pitch) } else { n.pitch }).map(|p| (p.midi(), p)).collect();
        let keys: Vec<(Pitch, Option<u8>)> = keys.into_values().map(|p| (p, None)).collect();
        example.compared = Some(example.drawings.len());
        example.drawings.push(lecture_keyboard(&keys, Under::Names));
        example
    }

    fn notes(&self) -> impl Iterator<Item = &Note> {
        self.voices.iter().flatten().flat_map(|p| &p.notes)
    }

    /// The part of the neck the notes lie on, at least four frets of it.
    fn neck(&self) -> Drawing {
        let places: Vec<(Fret, &Note)> = self.notes().filter_map(|n| Some((n.at?, n))).collect();
        let pressed = || places.iter().map(|p| p.0.fret).filter(|&f| f > 0);
        let (low, high) = (pressed().min().unwrap_or(1), pressed().max().unwrap_or(1));
        let from = if high <= 5 { 1 } else { low.min(FRETS - 3) };
        let text = |n: &Note| if self.names { key_name(n.pitch) } else { n.finger.to_string() };
        neck(from, high.max(from + 3), &places.iter().map(|&(at, n)| (at, text(n))).collect::<Vec<_>>(), None)
    }

    /// The sign before each note of each pluck of each voice, where the key and the bar so far do not give it.
    fn signs(&self) -> BTreeMap<(usize, u32), Vec<Option<i8>>> {
        let mut plucks: Vec<(u32, usize, &Pluck)> = self.voices.iter().enumerate()
            .flat_map(|(v, voice)| Self::timed(voice).map(move |(tick, p)| (tick, v, p))).collect();
        plucks.sort_by_key(|p| (p.0, p.1));
        let mut given: BTreeMap<(u32, i32), i8> = BTreeMap::new();
        plucks.into_iter().map(|(tick, voice, pluck)| {
            let signs = pluck.notes.iter().map(|n| {
                let d = n.pitch.diatonic();
                let before = given.insert((tick / (self.beats * QUARTER), d), n.pitch.alter);
                (before.unwrap_or(key_alter(self.key, d.rem_euclid(7) as usize)) != n.pitch.alter).then_some(n.pitch.alter)
            }).collect();
            ((voice, tick), signs)
        }).collect()
    }

    /// The treble staff with the names or the fingers underneath, and `tab` under these when it is asked for.
    fn staves(&self, tab: bool) -> Vec<Drawing> {
        let ends = self.staves.iter().skip(1).copied().chain([self.length()]);
        self.staves.iter().zip(ends).map(|(&start, end)| self.staff(start..end, tab)).collect()
    }

    /// The one with what starts in `shown`.
    fn staff(&self, shown: Range<u32>, tab: bool) -> Drawing {
        let bar = self.beats * QUARTER;
        let ticks: BTreeSet<u32> =
            self.voices.iter().flat_map(|v| Self::timed(v).map(|p| p.0)).filter(|t| shown.contains(t)).collect();
        let mut shapes = Vec::new();
        let mut at: BTreeMap<u32, f64> = BTreeMap::new();
        let mut x = FIRST_X + self.key.unsigned_abs() as f64 * 7.0;
        for &tick in &ticks {
            if tick > shown.start {
                x += GAP;
                if tick % bar == 0 {
                    shapes.push(bar_line(x - GAP / 2.0 + BAR_ROOM));
                    x += 2.0 * BAR_ROOM;
                }
            }
            at.insert(tick, x);
        }
        let width = x + GAP / 2.0 + 4.0;
        // From the top of the clef to its end, and further where notes go.
        let (mut top, mut bottom) = (8.0f64, 92.0f64);
        let signs = self.signs();
        for (v, voice) in self.voices.iter().enumerate() {
            let up = (self.voices.len() > 1).then_some(v == 0);
            let offsets = |p: &Pluck| p.notes.iter().map(|n| step_offset(Hand::Right, n.pitch.diatonic())).collect::<Vec<_>>();
            let plucks: Vec<(u32, &Pluck)> = Self::timed(voice).filter(|p| shown.contains(&p.0)).collect();
            let mut beam: Option<(Stem, f64)> = None;
            for (i, &(tick, pluck)) in plucks.iter().enumerate() {
                let x = at[&tick];
                if pluck.notes.is_empty() {
                    let rest = Glyph { start: tick, ticks: pluck.ticks, rest: true, tied: false, bar: 0, x };
                    shapes.extend(rest_shape(rest, x, offset_y(4), bar));
                    continue;
                }
                let own = offsets(pluck);
                let shares = |next: &&(u32, &Pluck)| pluck.ticks == EIGHTH && tick.is_multiple_of(QUARTER)
                    && next.1.ticks == EIGHTH && !next.1.notes.is_empty();
                let stem = if let Some((stem, from)) = beam.take() {
                    shapes.push(beam_between(from, x, stem));
                    stem
                } else if let Some((_, next)) = plucks.get(i + 1).filter(shares) {
                    let stem = Stem::of([own.clone(), offsets(next)].concat(), up);
                    beam = Some((stem, x));
                    stem
                } else {
                    let stem = Stem::of(own.clone(), up);
                    let dx = if stem.up { STEM_DX } else { -STEM_DX };
                    shapes.extend(flag(pluck.ticks, stem.up).map(|d| fill(d.to_string(), x + dx, stem.tip)));
                    stem
                };
                let notes: Vec<(i32, Option<i8>)> = own.iter().copied().zip(signs[&(v, tick)].iter().copied()).collect();
                shapes.extend(struck(&notes, pluck.ticks, x, stem));
                if dotted(pluck.ticks) {
                    // In the space above for a note on a line.
                    shapes.extend(own.iter().map(|&o| dot(x + 12.0, offset_y(o + (o + 1) % 2), 1.8)));
                }
                for y in own.iter().map(|&o| offset_y(o)).flat_map(|y| [y - 6.0, y + 6.0]).chain([stem.tip]) {
                    top = top.min(y);
                    bottom = bottom.max(y);
                }
            }
        }
        for (tick, _, shape) in spans(&self.chords).into_iter().filter(|s| shown.contains(&s.0)) {
            shapes.push(Shape::Text { x: at[&tick], y: top - 4.0, size: 13.0, text: shape.symbol() });
        }
        if !self.chords.is_empty() {
            top -= 16.0;
        }

        // What belongs to the notes of a tick, from low to high.
        let row = |text: &dyn Fn(&Note) -> Option<String>| -> Vec<(f64, String)> {
            let words = |&tick: &u32| {
                let mut notes: Vec<&Note> = self.voices.iter().flat_map(|v| Self::timed(v)).filter(|p| p.0 == tick)
                    .flat_map(|p| &p.1.notes).collect();
                notes.sort_by_key(|n| n.pitch.midi());
                let words: Vec<String> = notes.into_iter().filter_map(text).collect();
                (!words.is_empty()).then(|| (at[&tick], words.join(" ")))
            };
            ticks.iter().filter_map(words).collect()
        };
        let played = |n: &Note| n.at.is_some();
        let mut rows = Vec::new();
        if self.names {
            rows.push(("", 11.0, row(&|n| Some(key_name(n.pitch)))));
        } else if self.chords.is_empty() {
            rows.push(("Ngón", 12.0, row(&|n| played(n).then(|| n.finger.to_string()))));
        }
        rows.push(("Gảy", 12.0, row(&|n| n.pick.map(String::from))));
        for (label, size, words) in rows.into_iter().filter(|r| !r.2.is_empty()) {
            bottom += 14.0;
            if !label.is_empty() {
                shapes.push(Shape::Text { x: 24.0, y: bottom, size: 11.0, text: label.into() });
            }
            shapes.extend(words.into_iter().map(|(x, text)| Shape::Text { x, y: bottom, size, text }));
        }
        if tab {
            shapes.extend(self.tab(bottom + 14.0, width, &at));
            bottom += 14.0 + 5.0 * TAB_GAP;
        }
        shapes.splice(0..0, empty_staff(Hand::Right, width).into_iter().chain(signature(Hand::Right, self.key)));
        let down = 2.0 - top;
        Drawing { shapes: shapes.into_iter().map(|s| s.lowered(down)).collect(), width, height: bottom + down + 6.0 }
    }

    /// Six lines for the strings from `top` on, the first on top, broken by the frets of the notes at `at`.
    fn tab(&self, top: f64, width: f64, at: &BTreeMap<u32, f64>) -> Vec<Shape> {
        let y = |string: u8| top + (string - 1) as f64 * TAB_GAP;
        let letter = |(i, text): (usize, &str)| Shape::Text { x: 13.0, y: top + 13.0 + i as f64 * 15.0, size: 12.0, text: text.into() };
        let mut out: Vec<Shape> = ["T", "A", "B"].into_iter().enumerate().map(letter).collect();
        for string in 1..=STRINGS {
            let mut from = 24.0;
            let on_it = |(tick, p): (u32, &Pluck)| {
                p.notes.iter().filter_map(|n| n.at).find(|f| f.string == string).map(|f| (at[&tick], f.fret))
            };
            let mut notes: Vec<(f64, u8)> = self.voices.iter().flat_map(|v| Self::timed(v)).filter(|p| at.contains_key(&p.0)).filter_map(on_it).collect();
            notes.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (x, fret) in notes {
                let room = if fret > 9 { 8.0 } else { 5.0 };
                out.push(Shape::StaffLine { x1: from, x2: x - room, y: y(string), width: 0.8 });
                out.push(Shape::Text { x, y: y(string) + 3.6, size: 10.0, text: fret.to_string() });
                from = x + room;
            }
            out.push(Shape::StaffLine { x1: from, x2: width - 4.0, y: y(string), width: 0.8 });
        }
        out
    }

    /// What the left hand presses at each pluck, with what it still holds from before.
    #[cfg(test)]
    pub fn grips(&self) -> Vec<Vec<(Fret, u8)>> {
        let plucks: Vec<(u32, &Pluck)> = self.voices.iter().flat_map(|v| Self::timed(v)).collect();
        let ticks: BTreeSet<u32> = plucks.iter().map(|p| p.0).collect();
        let held = |tick: u32| plucks.iter().filter(move |p| (p.0..p.0 + p.1.ticks).contains(&tick)).flat_map(|p| &p.1.notes);
        ticks.into_iter().map(|t| held(t).filter_map(|n| Some((n.at?, n.finger))).collect()).collect()
    }
}

const TAB_GAP: f64 = 10.0;

/// Chords strummed in a pattern that is the same in every bar.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Strummed {
    /// In a bar.
    beats: u32,
    /// The tick of a bar each stroke falls on, and whether it goes down.
    strokes: Vec<(u32, bool)>,
    chords: Chords,
    /// Heard along, with the chords over it.
    tune: Option<Written>,
    /// The fret a capo is put at, 0 for none.
    capo: u8,
}

impl Strummed {
    /// `pattern` has a sign for every half beat of a bar: `D` down, `U` up, `-` none.
    pub fn new(pattern: &str, chords: &[(&str, u32)]) -> Strummed {
        let stroke = |(i, c): (usize, char)| match c {
            'D' => Some((i as u32 * EIGHTH, true)),
            'U' => Some((i as u32 * EIGHTH, false)),
            '-' => None,
            _ => panic!("not a stroke: {c}"),
        };
        let strokes = pattern.chars().enumerate().filter_map(stroke).collect();
        Strummed { beats: pattern.len() as u32 / 2, strokes, chords: shapes(chords), tune: None, capo: 0 }
    }

    /// To a tune in `key`, spelled as in `plucks`, as long as the chords.
    pub fn to(self, key: i8, tune: &str) -> Strummed {
        let tune = Written { chords: self.chords.clone(), ..Written::new(tune).in_key(key).in_bars_of(self.beats) };
        assert_eq!(tune.length(), self.length(), "a chord for every beat of the tune");
        Strummed { tune: Some(tune), ..self }
    }

    pub fn with_capo(self, capo: u8) -> Strummed {
        Strummed { capo, ..self }
    }

    fn length(&self) -> u32 {
        self.chords.iter().map(|c| c.1 * QUARTER).sum()
    }

    /// Each stroke with its tick.
    fn timed(&self) -> Vec<(u32, bool)> {
        let bar = self.beats * QUARTER;
        assert!(self.length().is_multiple_of(bar), "the chords fill whole bars");
        (0..self.length() / bar).flat_map(|i| self.strokes.iter().map(move |&(tick, down)| (i * bar + tick, down))).collect()
    }

    pub fn sound(&self) -> Sound {
        let spans = spans(&self.chords);
        let strokes = self.timed();
        let mut heard: Vec<Heard> = Vec::new();
        for (i, &(tick, down)) in strokes.iter().enumerate() {
            let until = strokes.get(i + 1).map_or(self.length(), |s| s.0);
            let &(.., shape) = spans.iter().find(|s| (s.0..s.1).contains(&tick)).expect("a chord at every stroke");
            let pitch = |at: Fret| sounding(at.raised(self.capo));
            heard.extend(shape.struck(down).into_iter().map(|at| (tick, until - tick, pitch(at), Some(at))));
        }
        let tune = self.tune.iter().flat_map(|t| Written::timed(&t.voices[0]));
        heard.extend(tune.flat_map(|(tick, p)| p.notes.iter().map(move |n| (tick, p.ticks, n.pitch, None))));
        sound(heard, self.length(), Some(self.beats), spans.iter().map(|s| s.0).collect())
    }

    pub fn example(&self) -> Example {
        const BARS_IN_A_ROW: u32 = 2;
        let bar = self.beats * QUARTER;
        let mut drawings = self.tune.as_ref().map_or(Vec::new(), |t| t.staves(false));
        if self.tune.is_none() {
            let bars = self.length() / bar;
            for first in (0..bars).step_by(BARS_IN_A_ROW as usize) {
                let count = BARS_IN_A_ROW.min(bars - first);
                let ticks = first * bar..(first + count) * bar;
                let chords: Vec<(u32, String)> = spans(&self.chords).into_iter().filter(|s| ticks.contains(&s.0))
                    .map(|s| (s.0 - ticks.start, s.2.symbol())).collect();
                let row: Vec<(u32, bool)> = self.timed().into_iter().filter(|s| ticks.contains(&s.0))
                    .map(|s| (s.0 - ticks.start, s.1)).collect();
                drawings.push(strokes(self.beats, count, &row, &chords));
            }
        } else {
            drawings.push(strokes(self.beats, 1, &self.strokes, &[]));
        }
        if self.capo > 0 {
            drawings.push(neck(1, self.capo + 3, &[], Some(self.capo)));
        }
        drawings.extend(diagrams(&self.chords));
        Example { capo: self.capo, ..Example::new(drawings, self.sound()) }
    }
}

/// One passage of a Guitar guide.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct GuitarPassage {
    pub text: &'static str,
    pub music: Music,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Music {
    Written(Written),
    Strummed(Strummed),
}

impl GuitarPassage {
    pub fn how(&self) -> &'static str {
        match &self.music {
            Music::Strummed(_) => "Quạt dây",
            Music::Written(w) if w.notes().any(|n| n.pick.is_some()) => "Gảy bằng ngón",
            Music::Written(_) => "Gảy từng nốt",
        }
    }

    pub fn example(&self) -> Example {
        match &self.music {
            Music::Written(w) => w.example(w.tab),
            Music::Strummed(s) => s.example(),
        }
    }

    /// What the left hand presses, one grip after the other.
    #[cfg(test)]
    pub fn grips(&self) -> Vec<Vec<(Fret, u8)>> {
        match &self.music {
            Music::Written(w) if w.chords.is_empty() => w.grips(),
            Music::Written(Written { chords, .. }) | Music::Strummed(Strummed { chords, .. }) => {
                chords.iter().map(|c| c.0.notes.clone()).collect()
            }
        }
    }

    /// How often the hand goes along the neck to reach a written note: by more than a stretch of one fret.
    #[cfg(test)]
    pub fn moves(&self) -> usize {
        let Music::Written(w) = &self.music else { return 0 };
        if !w.chords.is_empty() {
            return 0;
        }
        // The fret the first finger is over.
        let over = |grip: &Vec<(Fret, u8)>| grip.iter().filter(|n| n.1 > 0).min_by_key(|n| n.1).map(|n| n.0.fret as i32 - n.1 as i32 + 1);
        let hand: Vec<i32> = w.grips().iter().filter_map(over).collect();
        hand.windows(2).filter(|h| (h[0] - h[1]).abs() > 1).count()
    }

    pub fn with_tab(&self) -> Option<Example> {
        match &self.music {
            Music::Written(w) if !w.tab => Some(w.example(true)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::{STEM_WIDTH, Spot, SpotKind, head};

    fn key(string: u8, fret: u8) -> Spot {
        Spot(SpotKind::Fret(Fret { string, fret }))
    }

    #[test]
    fn a_piano_beside_the_neck_lights_what_it_plays_and_what_sounds_the_same() {
        let example = Written::new("C4/2 C4@5/2").named().beside_a_piano();
        let [_, neck, piano] = example.drawings() else { panic!("{}", example.drawings().len()) };
        let marked = |d: &Drawing| d.shapes.iter().filter_map(Shape::marked).collect::<Vec<_>>();
        assert_eq!(marked(neck), [key(5, 3)]);
        assert_eq!(marked(piano), [Spot(SpotKind::Piano(48)), Spot(SpotKind::Piano(60))]);
        let piano = |midi| (2, Spot(SpotKind::Piano(midi)));
        let (first, second) = (vec![piano(60)], vec![(1, key(5, 3)), piano(48)]);
        assert_eq!(lit(&example, 4), [first.clone(), first, second.clone(), second]);
        assert_eq!(example.tap(2, piano(48).1, 1.0).lit(0.1), [piano(48)]);
        assert_eq!(example.tap(1, key(5, 3), 1.0).lit(0.1), [(1, key(5, 3))]);

        let frets = Written::new("E5@1 F5@1 F#5@1 G5@1").beside_a_piano();
        let half_steps: Vec<_> = (0..4).map(|fret| vec![(1, key(1, fret)), piano(64 + fret as i32)]).collect();
        assert_eq!(lit(&frets, 4), half_steps);
    }

    /// What is lit at each of the first `quarters` quarter notes, at 72 a minute from 0.05 seconds on.
    fn lit(example: &Example, quarters: u32) -> Vec<Vec<(usize, Spot)>> {
        (0..quarters).map(|q| example.play(1.0).lit(0.06 + q as f64 * 5.0 / 6.0)).collect()
    }

    fn texts(d: &Drawing) -> Vec<&str> {
        d.shapes.iter().filter_map(|s| if let Shape::Text { text, .. } = s { Some(text.as_str()) } else { None }).collect()
    }

    fn fills(d: &Drawing, outline: &str) -> Vec<(f64, f64)> {
        d.shapes.iter().filter_map(|s| match s {
            Shape::Fill { d, x, y } if d == outline => Some((*x, *y)),
            _ => None,
        }).collect()
    }

    #[test]
    fn a_written_note_sounds_an_octave_lower_and_lights_its_place() {
        let example = Written::new("E5@1 C4@5 r").example(false);
        let pitches: Vec<i32> = example.sound.pitches().iter().map(Pitch::midi).collect();
        assert_eq!(pitches, [48, 64]);
        assert_eq!(lit(&example, 3), [vec![(1, key(1, 0))], vec![(1, key(5, 3))], vec![]]);
        assert_eq!(texts(&example.drawings[0]), ["Ngón", "0", "3"]);
    }

    #[test]
    fn a_tapped_place_sounds_and_lights_alone() {
        let example = Written::new("E5@1").example(false);
        let playback = example.tap(1, key(2, 1), 1.0);
        assert_eq!(playback.lit(0.1), [(1, key(2, 1))]);
        let alone = Written::new("C5@2").sound();
        assert_eq!(playback.samples(8000), alone.samples_at_speed(8000, 1.0));
    }

    #[test]
    fn held_strings_ring_until_the_chord_changes_or_they_are_plucked_again() {
        let picked = Written::new("A3@5:p E4@4:i A3@5:p E4@4:i E3@6:p/4").holding(&[("Am", 4), ("Em", 4)]);
        let example = picked.example(false);
        let (a, e) = ((1, key(5, 0)), (1, key(4, 2)));
        // In order of the strings.
        assert_eq!(lit(&example, 5), [vec![a], vec![e, a], vec![e, a], vec![e, a], vec![(2, key(6, 0))]]);
        assert_eq!(texts(&example.drawings[0])[..2], ["Am", "Em"]);
    }

    #[test]
    fn a_strum_goes_down_from_the_lowest_string_and_up_from_the_highest() {
        let sound = Strummed::new("D-U-", &[("G", 2)]).sound();
        let strings: Vec<u8> = sound.frets.iter().map(|f| f.unwrap().string).collect();
        assert_eq!(strings, [6, 5, 4, 3, 2, 1, 1, 2, 3, 4]);
        let clicks: Vec<(u32, EventKind)> = sound.score.events.iter()
            .filter(|e| matches!(e.kind, EventKind::Click { .. })).map(|e| (e.tick, e.kind)).collect();
        assert_eq!(clicks, [(0, EventKind::Click { accent: true }), (12, EventKind::Click { accent: false })]);
    }

    #[test]
    fn a_strum_lights_the_diagram_of_its_chord() {
        let example = Strummed::new("D-D-D-D-", &[("C", 4), ("Am", 4)]).example();
        let on = |quarter: usize| lit(&example, 8)[quarter].iter().map(|l| l.0).collect::<BTreeSet<_>>();
        assert_eq!((on(0), on(4)), (BTreeSet::from([1]), BTreeSet::from([2])));
    }

    #[test]
    fn a_capo_raises_what_is_struck_and_tapped() {
        let example = Strummed::new("D-D-", &[("Em", 2)]).with_capo(2).example();
        assert_eq!(example.sound.pitches()[0].midi(), 42);
        let tapped = example.tap(0, key(6, 0), 1.0);
        assert_eq!(tapped.samples(8000), Example { capo: 0, ..example.clone() }.tap(0, key(6, 2), 1.0).samples(8000));
        // On the neck the places start behind the capo: the first is the third fret from the head.
        let neck = example.drawings.iter().position(|d| d.is_instrument() && !d.is_diagram()).unwrap();
        let first = example.drawings[neck].shapes.iter().filter_map(Shape::spot).nth(1).unwrap();
        let raised = Written::new("G5@1").sound();
        assert_eq!(example.tap(neck, first, 1.0).samples(8000), raised.samples_at_speed(8000, 1.0));
    }

    #[test]
    fn a_tune_is_heard_as_written_beside_the_strings_and_lights_nothing() {
        let example = Strummed::new("D-D-", &[("G", 2), ("D", 2)]).to(1, "G4 F#4 | A4/2").example();
        assert_eq!(texts(&example.drawings[0]), ["G"]);
        assert_eq!(texts(&example.drawings[1]), ["D"]);
        // The signature gives the sharp.
        assert_eq!(fills(&example.drawings[0], &crate::view::sign_glyph(1)).len(), 1);
        let tune: Vec<&Option<Fret>> = example.sound.frets.iter().filter(|f| f.is_none()).collect();
        assert_eq!(tune.len(), 3);
        assert!(lit(&example, 4).iter().flatten().all(|l| matches!(l.1, Spot(SpotKind::Fret(_)))));
        assert!(example.sound.pitches().iter().any(|p| p.midi() == 69));
    }

    #[test]
    fn a_bar_shows_a_sign_once_and_takes_it_back() {
        let staff = &Written::new("F4@4=3 F#4@4=4 F#4@4=4 F4@4=3 F#4@4=4").staves(false)[0];
        let sharps = fills(staff, &crate::view::sign_glyph(1));
        assert_eq!((sharps.len(), fills(staff, &crate::view::sign_glyph(0)).len()), (2, 1));
    }

    #[test]
    fn melody_and_bass_have_stems_of_their_own() {
        let example = Written::new("E5@1:a D5@2:m").over("C4@5:p/2").example(false);
        let staff = &example.drawings[0];
        let half = fills(staff, &head(24))[0];
        let stems: Vec<(f64, bool)> = staff.shapes.iter().filter_map(|s| match *s {
            Shape::Line { x1, y1, y2, width, .. } if width == STEM_WIDTH => Some((x1, y2 < y1)),
            _ => None,
        }).collect();
        assert_eq!(stems, [(half.0 + STEM_DX, true), (half.0 + GAP + STEM_DX, true), (half.0 - STEM_DX, false)]);
        assert_eq!(texts(staff), ["Ngón", "3 0", "3", "Gảy", "p a", "m"]);
        assert_eq!(lit(&example, 2), [vec![(1, key(1, 0)), (1, key(5, 3))], vec![(1, key(2, 3)), (1, key(5, 3))]]);
    }

    #[test]
    fn a_grip_keeps_the_bass_under_the_melody() {
        let at = |string, fret| Fret { string, fret };
        let grips = Written::new("C5@2 E5@1").over("C4@5/2").grips();
        assert_eq!(grips, [vec![(at(2, 1), 1), (at(5, 3), 3)], vec![(at(1, 0), 0), (at(5, 3), 3)]]);
    }

    #[test]
    fn a_new_staff_begins_where_it_is_asked_for() {
        let staves = Written::new("E5@1 F5@1 | G5@1 E5@1/2").staves(false);
        assert_eq!(staves.iter().map(texts).collect::<Vec<_>>(), [["Ngón", "0", "1"], ["Ngón", "3", "0"]]);
    }

    #[test]
    fn tab_puts_the_fret_on_the_line_of_its_string() {
        let written = Written::new("E5@1 D6@1=4 C4@5");
        let (without, with) = (written.staves(false).remove(0), written.staves(true).remove(0));
        let more: Vec<(&str, f64)> = with.shapes.iter().filter_map(|s| match s {
            Shape::Text { text, y, .. } if *y > without.height + 1.0 && text.parse::<u8>().is_ok() => Some((text.as_str(), *y)),
            _ => None,
        }).collect();
        assert_eq!(more.iter().map(|m| m.0).collect::<Vec<_>>(), ["0", "10", "3"]);
        assert_eq!((more[0].1, more[2].1 - more[0].1), (more[1].1, 4.0 * TAB_GAP));
    }
}
