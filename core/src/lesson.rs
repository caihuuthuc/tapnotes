//! A lesson: two hands of notes and rests with pitch, and the rules that make it valid.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::clock::{MAX_BPM, MIN_BPM, TICKS_PER_QUARTER};

pub const MAX_BARS: u8 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Step {
    C,
    D,
    E,
    F,
    G,
    A,
    B,
}

const STEPS: [Step; 7] = [Step::C, Step::D, Step::E, Step::F, Step::G, Step::A, Step::B];
const SEMITONES: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
pub const NAMES_VI: [&str; 7] = ["Đô", "Rê", "Mi", "Fa", "Sol", "La", "Si"];

impl Step {
    fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pitch {
    pub step: Step,
    pub octave: i8,
    /// -1 flat, 0 natural, 1 sharp.
    pub alter: i8,
}

impl Pitch {
    /// Position on the staff, ignoring accidentals: C0 = 0, one per letter.
    pub fn diatonic(&self) -> i32 {
        self.octave as i32 * 7 + self.step.index() as i32
    }

    /// MIDI note number: C4 = 60.
    pub fn midi(&self) -> i32 {
        (self.octave as i32 + 1) * 12 + SEMITONES[self.step.index()] + self.alter as i32
    }

    /// Equal temperament, A4 = 440 Hz.
    pub fn freq(&self) -> f64 {
        440.0 * 2f64.powf((self.midi() - 69) as f64 / 12.0)
    }

    pub fn name_vi(&self) -> String {
        let sign = match self.alter {
            1 => "♯",
            -1 => "♭",
            _ => "",
        };
        format!("{}{sign}{}", NAMES_VI[self.step.index()], self.octave)
    }

    pub fn from_diatonic(d: i32, alter: i8) -> Pitch {
        Pitch {
            step: STEPS[d.rem_euclid(7) as usize],
            octave: d.div_euclid(7) as i8,
            alter,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Duration {
    Whole,
    DottedHalf,
    Half,
    DottedQuarter,
    Quarter,
    DottedEighth,
    Eighth,
    Sixteenth,
}

impl Duration {
    pub fn ticks(self) -> u32 {
        match self {
            Duration::Whole => 48,
            Duration::DottedHalf => 36,
            Duration::Half => 24,
            Duration::DottedQuarter => 18,
            Duration::Quarter => 12,
            Duration::DottedEighth => 9,
            Duration::Eighth => 6,
            Duration::Sixteenth => 3,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Element {
    Note(Pitch),
    Rest,
    /// The note before it held on: written as a note of its own, joined to that one by a tie.
    Tie,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Item {
    Single { dur: Duration, elem: Element },
    /// Three eighth-note triplets filling one beat.
    Triplet([Element; 3]),
}

impl Item {
    pub fn ticks(&self) -> u32 {
        match self {
            Item::Single { dur, .. } => dur.ticks(),
            Item::Triplet(_) => TICKS_PER_QUARTER,
        }
    }

    pub fn elements(&self) -> Vec<Element> {
        match self {
            Item::Single { elem, .. } => vec![*elem],
            Item::Triplet(e) => e.to_vec(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Hand {
    Left,
    Right,
}

impl Hand {
    /// Allowed diatonic range: two ledger lines beyond each staff.
    pub fn range(self) -> (i32, i32) {
        let p = |step, octave| Pitch { step, octave, alter: 0 }.diatonic();
        match self {
            Hand::Right => (p(Step::A, 3), p(Step::C, 6)),
            Hand::Left => (p(Step::C, 2), p(Step::E, 4)),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lesson {
    pub name: String,
    pub beats: u8,
    pub bars: u8,
    pub tempo: u16,
    pub left: Vec<Item>,
    pub right: Vec<Item>,
}

impl Lesson {
    pub fn bar_ticks(&self) -> u32 {
        self.beats as u32 * TICKS_PER_QUARTER
    }

    pub fn hand(&self, h: Hand) -> &Vec<Item> {
        match h {
            Hand::Left => &self.left,
            Hand::Right => &self.right,
        }
    }

    pub fn hand_mut(&mut self, h: Hand) -> &mut Vec<Item> {
        match h {
            Hand::Left => &mut self.left,
            Hand::Right => &mut self.right,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LessonError {
    EmptyName,
    BadBeats,
    BadBars,
    BadTempo,
    BarNotFull { hand: Hand, bar: u8 },
    CrossesBar { hand: Hand, index: usize },
    TripletOffBeat { hand: Hand, index: usize },
    PitchOutOfRange { hand: Hand, index: usize },
    BadAlter { hand: Hand, index: usize },
    /// A tie with no note right before it.
    LooseTie { hand: Hand, index: usize },
    TooLong { hand: Hand },
}

fn hand_vi(h: Hand) -> &'static str {
    match h {
        Hand::Left => "tay trái",
        Hand::Right => "tay phải",
    }
}

impl fmt::Display for LessonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use LessonError::*;
        match self {
            EmptyName => write!(f, "Tên bài không được để trống"),
            BadBeats => write!(f, "Loại nhịp phải là 2/4, 3/4 hoặc 4/4"),
            BadBars => write!(f, "Số ô nhịp phải từ 1 đến {MAX_BARS}"),
            BadTempo => write!(f, "Tempo phải từ {MIN_BPM} đến {MAX_BPM}"),
            BarNotFull { hand, bar } => write!(f, "Ô nhịp {bar} của {} chưa đủ", hand_vi(*hand)),
            CrossesBar { hand, index } => {
                write!(f, "Phần tử {} của {} vượt qua vạch nhịp", index + 1, hand_vi(*hand))
            }
            TripletOffBeat { hand, index } => {
                write!(f, "Chùm ba thứ {} của {} không ở đầu phách", index + 1, hand_vi(*hand))
            }
            PitchOutOfRange { hand, index } => {
                write!(f, "Nốt {} của {} nằm ngoài khuông", index + 1, hand_vi(*hand))
            }
            BadAlter { hand, index } => {
                write!(f, "Dấu hóa của nốt {} của {} không hợp lệ", index + 1, hand_vi(*hand))
            }
            LooseTie { hand, index } => {
                write!(f, "Dấu nối ở nốt {} của {} không có nốt liền trước", index + 1, hand_vi(*hand))
            }
            TooLong { hand } => write!(f, "{} dài hơn số ô nhịp", hand_vi(*hand)),
        }
    }
}

impl std::error::Error for LessonError {}

pub fn validate(lesson: &Lesson) -> Result<(), LessonError> {
    if lesson.name.trim().is_empty() {
        return Err(LessonError::EmptyName);
    }
    if !(2..=4).contains(&lesson.beats) {
        return Err(LessonError::BadBeats);
    }
    if !(1..=MAX_BARS).contains(&lesson.bars) {
        return Err(LessonError::BadBars);
    }
    if !(MIN_BPM as u16..=MAX_BPM as u16).contains(&lesson.tempo) {
        return Err(LessonError::BadTempo);
    }
    for hand in [Hand::Left, Hand::Right] {
        validate_hand(lesson, hand)?;
    }
    Ok(())
}

fn validate_hand(lesson: &Lesson, hand: Hand) -> Result<(), LessonError> {
    let bar = lesson.bar_ticks();
    let total = bar * lesson.bars as u32;
    let (lo, hi) = hand.range();
    let mut tick = 0;
    let mut sounding = false;
    for (index, item) in lesson.hand(hand).iter().enumerate() {
        if tick >= total {
            return Err(LessonError::TooLong { hand });
        }
        let end = tick + item.ticks();
        if tick / bar != (end - 1) / bar {
            return Err(LessonError::CrossesBar { hand, index });
        }
        if matches!(item, Item::Triplet(_)) && tick % TICKS_PER_QUARTER != 0 {
            return Err(LessonError::TripletOffBeat { hand, index });
        }
        for elem in item.elements() {
            if elem == Element::Tie && !sounding {
                return Err(LessonError::LooseTie { hand, index });
            }
            sounding = elem != Element::Rest;
            if let Element::Note(p) = elem {
                if !(-1..=1).contains(&p.alter) {
                    return Err(LessonError::BadAlter { hand, index });
                }
                if !(lo..=hi).contains(&p.diatonic()) {
                    return Err(LessonError::PitchOutOfRange { hand, index });
                }
            }
        }
        tick = end;
    }
    if tick < total {
        return Err(LessonError::BarNotFull { hand, bar: (tick / bar + 1) as u8 });
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn n(step: Step, octave: i8) -> Element {
        Element::Note(Pitch { step, octave, alter: 0 })
    }
    pub fn q(e: Element) -> Item {
        Item::Single { dur: Duration::Quarter, elem: e }
    }
    fn ok_lesson() -> Lesson {
        Lesson {
            name: "A".into(),
            beats: 4,
            bars: 1,
            tempo: 80,
            left: vec![Item::Single { dur: Duration::Whole, elem: n(Step::C, 3) }],
            right: vec![q(n(Step::C, 4)); 4],
        }
    }

    #[test]
    fn pitch_math() {
        let a4 = Pitch { step: Step::A, octave: 4, alter: 0 };
        assert_eq!(a4.midi(), 69);
        assert!((a4.freq() - 440.0).abs() < 1e-9);
        assert_eq!(Pitch { step: Step::C, octave: 4, alter: 0 }.midi(), 60);
        assert_eq!(Pitch { step: Step::F, octave: 4, alter: 1 }.name_vi(), "Fa♯4");
        assert_eq!(Pitch { step: Step::B, octave: 3, alter: -1 }.name_vi(), "Si♭3");
        let e4 = Pitch { step: Step::E, octave: 4, alter: 0 };
        assert_eq!(Pitch::from_diatonic(e4.diatonic(), 0), e4);
    }

    #[test]
    fn valid_lesson_passes() {
        assert_eq!(validate(&ok_lesson()), Ok(()));
    }

    #[test]
    fn bar_must_be_full() {
        let mut l = ok_lesson();
        l.right.pop();
        assert_eq!(validate(&l), Err(LessonError::BarNotFull { hand: Hand::Right, bar: 1 }));
    }

    #[test]
    fn note_cannot_cross_bar() {
        let mut l = ok_lesson();
        l.bars = 2;
        l.left = vec![
            Item::Single { dur: Duration::DottedHalf, elem: Element::Rest },
            Item::Single { dur: Duration::Half, elem: Element::Rest },
            Item::Single { dur: Duration::DottedHalf, elem: Element::Rest },
        ];
        l.right = [l.right.clone(), l.right.clone()].concat();
        assert_eq!(validate(&l), Err(LessonError::CrossesBar { hand: Hand::Left, index: 1 }));
    }

    #[test]
    fn triplet_must_start_on_beat() {
        let mut l = ok_lesson();
        l.right = vec![
            Item::Single { dur: Duration::Eighth, elem: Element::Rest },
            Item::Triplet([Element::Rest; 3]),
            Item::Single { dur: Duration::DottedQuarter, elem: Element::Rest },
            q(Element::Rest),
        ];
        assert_eq!(validate(&l), Err(LessonError::TripletOffBeat { hand: Hand::Right, index: 1 }));
    }

    #[test]
    fn pitch_range_per_hand() {
        let mut l = ok_lesson();
        l.right[0] = q(n(Step::G, 3));
        assert_eq!(validate(&l), Err(LessonError::PitchOutOfRange { hand: Hand::Right, index: 0 }));
        let mut l = ok_lesson();
        l.left[0] = Item::Single { dur: Duration::Whole, elem: n(Step::F, 4) };
        assert_eq!(validate(&l), Err(LessonError::PitchOutOfRange { hand: Hand::Left, index: 0 }));
    }

    #[test]
    fn a_tie_needs_a_note_right_before_it() {
        let mut l = ok_lesson();
        l.right[1..3].fill(q(Element::Tie));
        assert_eq!(validate(&l), Ok(()));
        l.right[1] = q(Element::Rest);
        assert_eq!(validate(&l), Err(LessonError::LooseTie { hand: Hand::Right, index: 2 }));
        l.right[0] = q(Element::Tie);
        assert_eq!(validate(&l), Err(LessonError::LooseTie { hand: Hand::Right, index: 0 }));
    }

    #[test]
    fn header_limits() {
        let cases: [(fn(&mut Lesson), LessonError); 4] = [
            (|l| l.name = "  ".into(), LessonError::EmptyName),
            (|l| l.beats = 5, LessonError::BadBeats),
            (|l| l.bars = 9, LessonError::BadBars),
            (|l| l.tempo = 39, LessonError::BadTempo),
        ];
        for (f, e) in cases {
            let mut l = ok_lesson();
            f(&mut l);
            assert_eq!(validate(&l), Err(e));
        }
    }
}
