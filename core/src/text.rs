//! A lesson written with the count labels, see `docs/score-text-format.md`.

use std::fmt;

use crate::clock::TICKS_PER_QUARTER;
use crate::lesson::{Duration, Element, Hand, Item, Lesson, LessonError, Meter, Pitch, Step, validate};
use crate::timeline::{count_label, fill_rests};

const STEPS: [(char, Step); 7] =
    [('C', Step::C), ('D', Step::D), ('E', Step::E), ('F', Step::F), ('G', Step::G), ('A', Step::A), ('B', Step::B)];

const DURATIONS: [Duration; 8] = [
    Duration::Whole,
    Duration::DottedHalf,
    Duration::Half,
    Duration::DottedQuarter,
    Duration::Quarter,
    Duration::DottedEighth,
    Duration::Eighth,
    Duration::Sixteenth,
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    BadToken(String),
    NotStartingAtOne,
    NotIncreasing,
    CountOutOfRange,
    BadDuration,
    BadTriplet,
    BarCountMismatch,
    DuplicateHand,
    /// The token of a note outside its staff.
    PitchOutOfRange(String),
    /// A tie with no note right before it.
    LooseTie,
    Invalid(LessonError),
}

/// `line` and `bar` count from 1; 0 when the error is not about one.
#[derive(Debug)]
pub struct TextError {
    pub line: usize,
    pub bar: usize,
    pub kind: ErrorKind,
}

impl fmt::Display for TextError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use ErrorKind::*;
        if self.line > 0 {
            write!(f, "dòng {}", self.line)?;
            if self.bar > 0 {
                write!(f, ", ô {}", self.bar)?;
            }
            write!(f, ": ")?;
        }
        match &self.kind {
            BadToken(t) => write!(f, "không hiểu \"{t}\""),
            NotStartingAtOne => write!(f, "ô nhịp phải bắt đầu ở số đếm 1"),
            NotIncreasing => write!(f, "số đếm phải tăng dần"),
            CountOutOfRange => write!(f, "số đếm vượt quá ô nhịp"),
            BadDuration => write!(f, "khoảng cách giữa hai số đếm không phải một trường độ"),
            BadTriplet => write!(f, "chùm ba phải đủ `b la li` và được nối tiếp bằng phách kế"),
            BarCountMismatch => write!(f, "hai tay khác số ô nhịp"),
            DuplicateHand => write!(f, "mỗi tay chỉ viết một dòng"),
            PitchOutOfRange(t) => write!(f, "nốt \"{t}\" nằm ngoài khuông (phải A3–C6, trái C2–E4)"),
            LooseTie => write!(f, "dấu nối `t` không có nốt liền trước"),
            Invalid(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for TextError {}

pub fn parse(text: &str, name: &str, beats: u8, tempo: u16) -> Result<Lesson, TextError> {
    let whole = |e| TextError { line: 0, bar: 0, kind: ErrorKind::Invalid(e) };
    let meter = Meter(beats);
    if !Meter::ALL.contains(&meter) {
        return Err(whole(LessonError::BadBeats));
    }
    let lesson = read(text, name, meter, tempo)?;
    validate(&lesson).map_err(whole)?;
    Ok(lesson)
}

/// The notes as `parse` reads them, in any meter and not validated.
pub(crate) fn read(text: &str, name: &str, meter: Meter, tempo: u16) -> Result<Lesson, TextError> {
    // (line number, bars) of each hand.
    let mut hands: [Option<(usize, Vec<&str>)>; 2] = [None, None];
    for (i, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let (number, line) = (i + 1, line.trim());
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (hand, body) = match line.strip_prefix("L:") {
            Some(body) => (Hand::Left, body),
            None => (Hand::Right, line.strip_prefix("R:").unwrap_or(line)),
        };
        if hands[hand as usize].replace((number, body.split('|').collect())).is_some() {
            return Err(TextError { line: number, bar: 0, kind: ErrorKind::DuplicateHand });
        }
    }
    let [left, right] = &hands;
    if let (Some(l), Some(r)) = (left, right)
        && l.1.len() != r.1.len()
    {
        return Err(TextError { line: l.0.max(r.0), bar: 0, kind: ErrorKind::BarCountMismatch });
    }
    let bars = left.iter().chain(right).map(|h| h.1.len()).max().unwrap_or(0);
    let mut lesson = Lesson {
        name: name.into(),
        beats: meter.0,
        bars: u8::try_from(bars).unwrap_or(u8::MAX),
        tempo,
        left: Vec::new(),
        right: Vec::new(),
    };
    for (hand, written) in [Hand::Left, Hand::Right].into_iter().zip(&hands) {
        let Some((line, written)) = written else { continue };
        let mut sounding = false;
        for (i, bar) in written.iter().enumerate() {
            let at = |kind| TextError { line: *line, bar: i + 1, kind };
            let items = lesson.hand_mut(hand);
            let first = items.len();
            parse_bar(bar, hand, meter, items).map_err(at)?;
            for elem in items[first..].iter().flat_map(Item::elements) {
                if elem == Element::Tie && !sounding {
                    return Err(at(ErrorKind::LooseTie));
                }
                sounding = elem != Element::Rest;
            }
        }
    }
    // Only a hand with no line of its own has room left.
    fill_rests(&mut lesson);
    Ok(lesson)
}

/// (tick of the whole count, offset after it, element) of one token.
fn token(text: &str, hand: Hand, meter: Meter, last_count: Option<u32>) -> Result<(u32, u32, Element), ErrorKind> {
    let bad = || ErrorKind::BadToken(text.into());
    let (count, pitch) = text.split_once('/').map_or((text, None), |(c, p)| (c, Some(p)));
    // `2&` names its count, for a count that has no note of its own.
    let named = count.strip_suffix(['e', '&', 'a']).filter(|n| !n.is_empty() && *n != "l");
    let (count, named) = match named {
        Some(n) => (&count[n.len()..], Some(n)),
        None => (count, None),
    };
    let offset = match count {
        "e" | "a" | "la" | "li" if meter.is_compound() => return Err(bad()),
        "e" => 3,
        "&" => meter.count_ticks() / 2,
        "a" => 9,
        "la" => 4,
        "li" => 8,
        _ => 0,
    };
    let number = named.or((offset == 0).then_some(count));
    let count_tick = if let Some(number) = number {
        let n: u32 = number.parse().map_err(|_| bad())?;
        if n == 0 {
            return Err(bad());
        }
        if n > meter.0 as u32 {
            return Err(ErrorKind::CountOutOfRange);
        }
        (n - 1) * meter.count_ticks()
    } else {
        last_count.ok_or(ErrorKind::NotStartingAtOne)?
    };
    let element = match pitch {
        Some("r") => Element::Rest,
        Some("t") => Element::Tie,
        Some(p) => Element::Note(parse_pitch(p).ok_or_else(bad)?),
        None => {
            let octave = if hand == Hand::Right { 4 } else { 3 };
            Element::Note(Pitch { step: Step::C, octave, alter: 0 })
        }
    };
    Ok((count_tick, offset, element))
}

pub(crate) fn parse_pitch(text: &str) -> Option<Pitch> {
    let mut chars = text.chars();
    let letter = chars.next()?;
    let step = STEPS.iter().find(|s| s.0 == letter)?.1;
    let (alter, digit) = match chars.next()? {
        '#' => (1, chars.next()?),
        'b' => (-1, chars.next()?),
        c => (0, c),
    };
    let octave = digit.to_digit(10)? as i8;
    chars.next().is_none().then_some(Pitch { step, octave, alter })
}

fn parse_bar(bar: &str, hand: Hand, meter: Meter, items: &mut Vec<Item>) -> Result<(), ErrorKind> {
    let mut tokens = Vec::new();
    for text in bar.split_whitespace() {
        let last_count = tokens.last().map(|t: &(u32, u32, Element)| t.0);
        let t = token(text, hand, meter, last_count)?;
        if let Element::Note(p) = t.2 {
            let (lo, hi) = hand.range();
            if !(lo..=hi).contains(&p.diatonic()) {
                return Err(ErrorKind::PitchOutOfRange(text.into()));
            }
        }
        tokens.push(t);
    }
    if tokens.first().is_none_or(|t| (t.0, t.1) != (0, 0)) {
        return Err(ErrorKind::NotStartingAtOne);
    }
    // A count's tokens: its number, then whatever divides it.
    let groups: Vec<_> = tokens.chunk_by(|a, b| a.0 == b.0).collect();
    let is_triplet = |g: &[(u32, u32, Element)]| g.iter().any(|t| t.1 == 4 || t.1 == 8);
    if groups.iter().any(|g| is_triplet(g) && !g.iter().map(|t| t.1).eq([0, 4, 8])) {
        return Err(ErrorKind::BadTriplet);
    }
    if !tokens.is_sorted_by(|a, b| a.0 + a.1 < b.0 + b.1) {
        return Err(ErrorKind::NotIncreasing);
    }
    let end = meter.bar_ticks();
    for (i, group) in groups.iter().enumerate() {
        let group_end = groups.get(i + 1).map_or(end, |g| g[0].0 + g[0].1);
        if is_triplet(group) {
            if group_end != group[0].0 + TICKS_PER_QUARTER {
                return Err(ErrorKind::BadTriplet);
            }
            items.push(Item::Triplet([group[0].2, group[1].2, group[2].2]));
            continue;
        }
        for (j, &(count_tick, offset, elem)) in group.iter().enumerate() {
            let next = group.get(j + 1).map_or(group_end, |t| t.0 + t.1);
            let ticks = next - (count_tick + offset);
            let dur = DURATIONS.into_iter().find(|d| d.ticks() == ticks).ok_or(ErrorKind::BadDuration)?;
            items.push(Item::Single { dur, elem });
        }
    }
    Ok(())
}

/// The lesson as text that `parse` reads back, with every pitch spelled out.
pub fn write(lesson: &Lesson) -> String {
    let mut out = format!("# {}, --beats {} --tempo {}\n", lesson.name, lesson.beats, lesson.tempo);
    let (meter, unit) = (lesson.meter(), lesson.meter().count_ticks());
    for (prefix, hand) in [("R:", Hand::Right), ("L:", Hand::Left)] {
        let mut bars: Vec<Vec<String>> = vec![Vec::new(); lesson.bars as usize];
        let mut tick = 0;
        // The last count written by its number.
        let mut numbered = None;
        for item in lesson.hand(hand) {
            let triplet = matches!(item, Item::Triplet(_));
            for (i, elem) in item.elements().into_iter().enumerate() {
                let at = tick + i as u32 * (TICKS_PER_QUARTER / 3);
                let mut count = count_label(meter, at % lesson.bar_ticks(), triplet);
                if at.is_multiple_of(unit) {
                    numbered = Some(at / unit);
                } else if numbered != Some(at / unit) {
                    count = format!("{}{count}", at % lesson.bar_ticks() / unit + 1);
                }
                bars[(at / lesson.bar_ticks()) as usize].push(format!("{count}/{}", spell(elem)));
            }
            tick += item.ticks();
        }
        let bars: Vec<String> = bars.iter().map(|b| b.join(" ")).collect();
        out += &format!("{prefix} {}\n", bars.join(" | "));
    }
    out
}

fn spell(elem: Element) -> String {
    let p = match elem {
        Element::Note(p) => p,
        Element::Rest => return "r".into(),
        Element::Tie => return "t".into(),
    };
    let letter = STEPS.iter().find(|s| s.1 == p.step).expect("every step has a letter").0;
    let sign = match p.alter {
        1 => "#",
        -1 => "b",
        _ => "",
    };
    format!("{letter}{sign}{}", p.octave)
}
