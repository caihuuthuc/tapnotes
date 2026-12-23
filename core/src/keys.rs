//! Learning scales and keys (gam và giọng): whole and half steps, degrees, what key a signature
//! stands for, and the three kinds of scale. Seven levels, with keys of up to four signs.

use crate::intervals::{Keyboard, Note};
use crate::lesson::{Hand, Pitch};
use crate::level::{self, Exercise, LevelRow, Limits, Pass};
use crate::notation::{bottom_line, step_offset};
use crate::reading::{key_alter, rare, signed};
use crate::view::{Drawing, pairs, row, step_text, steps_keyboard};

/// Title and what is in it.
const LEVELS: [(&str, &str); 7] = [
    ("Cung và nửa cung", "Hai nốt liền nhau"),
    ("Bậc", "I đến VII, giọng trưởng"),
    ("Hoá biểu 0–2 dấu", "Giọng trưởng"),
    ("Hoá biểu 3–4 dấu", "Giọng trưởng"),
    ("Giọng song song", "Từ trưởng sang thứ"),
    ("Giọng thứ", "Hoá biểu 0–4 dấu"),
    ("Ba loại gam", "Trưởng, thứ tự nhiên, thứ hoà thanh"),
];
const STEPS: usize = 0;
const DEGREES: usize = 1;
const FEW_SIGNS: usize = 2;
const MORE_SIGNS: usize = 3;
const RELATIVES: usize = 4;
const MINOR_KEYS: usize = 5;
const KINDS: usize = 6;

/// How long each note of a scale sounds. `Transport` plays nothing faster.
const SCALE_NOTE_SECS: f64 = 0.3;

const DEGREE_NAMES: [&str; 7] = ["I", "II", "III", "IV", "V", "VI", "VII"];
/// Of the notes of a scale, the tonic at both ends.
const SCALE_DEGREES: [&str; 8] = ["I", "II", "III", "IV", "V", "VI", "VII", "I"];

/// Key signatures as sharps, or flats when negative, in the order of the buttons.
pub(crate) const SIGNATURES: [i8; 9] = [0, 1, 2, 3, 4, -1, -2, -3, -4];

/// The signatures a level asks about.
fn signatures(level: usize) -> &'static [i8] {
    match level {
        FEW_SIGNS => &[0, 1, 2, -1, -2],
        MORE_SIGNS => &[3, 4, -3, -4],
        _ => &SIGNATURES,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Key {
    pub signature: i8,
    pub minor: bool,
}

impl Key {
    /// Name and sign of the tonic; names count from C = 0.
    pub fn tonic(self) -> (usize, i8) {
        // Each sharp more is a fifth up, and the relative minor starts on the sixth degree.
        let name = (self.signature as i32 * 4 + if self.minor { 5 } else { 0 }).rem_euclid(7) as usize;
        (name, key_alter(self.signature, name))
    }

    /// "Mi♭".
    pub fn tonic_name(self) -> String {
        let (name, sign) = self.tonic();
        signed(name, sign)
    }

    /// "E♭", or "Cm" for a minor key.
    fn symbol(self) -> String {
        let (name, sign) = self.tonic();
        format!("{}{}", letter(name, sign), if self.minor { "m" } else { "" })
    }

    /// "Mi♭ trưởng (E♭)".
    pub fn full_name(self) -> String {
        format!("{} {} ({})", self.tonic_name(), if self.minor { "thứ" } else { "trưởng" }, self.symbol())
    }
}

/// "E♭"; `name` counts from C = 0.
pub(crate) fn letter(name: usize, sign: i8) -> String {
    let sign = match sign {
        1 => "♯",
        -1 => "♭",
        _ => "",
    };
    format!("{}{sign}", ["C", "D", "E", "F", "G", "A", "B"][name])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Major,
    NaturalMinor,
    HarmonicMinor,
}

const KIND_NAMES: [(Kind, &str); 3] =
    [(Kind::Major, "Trưởng"), (Kind::NaturalMinor, "Thứ tự nhiên"), (Kind::HarmonicMinor, "Thứ hoà thanh")];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Scale {
    signature: i8,
    kind: Kind,
}

impl Scale {
    fn key(self) -> Key {
        Key { signature: self.signature, minor: self.kind != Kind::Major }
    }

    /// "La thứ hoà thanh (Am)".
    fn full_name(self) -> String {
        match self.kind {
            Kind::Major => self.key().full_name(),
            Kind::NaturalMinor => self.key().full_name().replace("thứ", "thứ tự nhiên"),
            Kind::HarmonicMinor => self.key().full_name().replace("thứ", "thứ hoà thanh"),
        }
    }

    /// From one tonic up to the next, each note with the sign that stands before it.
    fn notes(self, hand: Hand) -> [(Note, Option<i8>); 8] {
        let (tonic, _) = self.key().tonic();
        // The one place for the tonic that leaves the scale on the staff, give or take a ledger line.
        let first = (-3..=3).map(|offset| bottom_line(hand) + offset);
        let first = first.into_iter().find(|d| d.rem_euclid(7) as usize == tonic).expect("seven names in a row");
        std::array::from_fn(|i| {
            let d = first + i as i32;
            let alter = key_alter(self.signature, d.rem_euclid(7) as usize);
            if self.kind == Kind::HarmonicMinor && i == 6 {
                ((d, alter + 1), Some(alter + 1))
            } else {
                ((d, alter), None)
            }
        })
    }

    fn pitches(self, hand: Hand) -> Vec<Pitch> {
        self.notes(hand).iter().map(|&(note, _)| pitch(note)).collect()
    }

    fn draw(self, hand: Hand, labels: &[&str]) -> Drawing {
        row(hand, self.signature, &self.notes(hand).map(|((d, _), sign)| (step_offset(hand, d), sign)), labels)
    }
}

pub(crate) fn pitch((d, alter): Note) -> Pitch {
    Pitch::from_diatonic(d, alter)
}

fn note_name((d, alter): Note) -> String {
    signed(d.rem_euclid(7) as usize, alter)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Asked {
    /// How far apart two neighbours are, the lower one first.
    Step([Note; 2]),
    /// The degree of the note at this `Pitch::diatonic` in the major key of the signature.
    Degree { signature: i8, d: i32 },
    /// The key of a signature.
    Key(Key),
    /// The relative minor of the major key of the signature.
    Relative { signature: i8 },
    Kind(Scale),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Question {
    bass: bool,
    asked: Asked,
}

impl Question {
    fn hand(self) -> Hand {
        if self.bass { Hand::Left } else { Hand::Right }
    }

    /// The scale to hear after the answer; `None` for two neighbours.
    fn scale(self) -> Option<Scale> {
        let of = |key: Key| Scale {
            signature: key.signature,
            kind: if key.minor { Kind::NaturalMinor } else { Kind::Major },
        };
        match self.asked {
            Asked::Step(_) => None,
            Asked::Degree { signature, .. } => Some(Scale { signature, kind: Kind::Major }),
            Asked::Key(key) => Some(of(key)),
            Asked::Relative { signature } => Some(of(Key { signature, minor: true })),
            Asked::Kind(scale) => Some(scale),
        }
    }
}

/// Every question of a level on one staff, with its answer.
fn questions(level: usize, hand: Hand) -> Vec<(Asked, usize)> {
    // No ledger lines.
    let on_staff = (-1..=9).map(|offset| bottom_line(hand) + offset);
    let keys = signatures(level).iter().copied();
    match level {
        STEPS => {
            let signs = [-1, 0, 1];
            let pairs = on_staff.take(10).flat_map(|d| signs.map(|low| signs.map(|high| [(d, low), (d + 1, high)])));
            let plain = |notes: &[Note; 2]| !notes.iter().any(|&(d, sign)| rare(d.rem_euclid(7) as usize, sign));
            let steps = pairs.flatten().filter(plain).map(|n| (n, pitch(n[1]).midi() - pitch(n[0]).midi()));
            steps.filter(|s| (1..=2).contains(&s.1)).map(|(n, s)| (Asked::Step(n), s as usize - 1)).collect()
        }
        DEGREES => keys
            .flat_map(|signature| {
                let tonic = Key { signature, minor: false }.tonic().0 as i32;
                on_staff.clone().map(move |d| (Asked::Degree { signature, d }, (d - tonic).rem_euclid(7) as usize))
            })
            .collect(),
        RELATIVES => keys.enumerate().map(|(i, signature)| (Asked::Relative { signature }, i)).collect(),
        KINDS => keys
            .flat_map(|signature| {
                let kinds = KIND_NAMES.iter().enumerate();
                kinds.map(move |(i, &(kind, _))| (Asked::Kind(Scale { signature, kind }), i))
            })
            .collect(),
        _ => {
            let key = |signature| Asked::Key(Key { signature, minor: level == MINOR_KEYS });
            keys.enumerate().map(|(i, signature)| (key(signature), i)).collect()
        }
    }
}

impl level::Question for Question {
    const LEVELS: &'static [(&'static str, &'static str)] = &LEVELS;

    fn limits(level: usize) -> Limits {
        let two = match level {
            RELATIVES | MINOR_KEYS => 8000.0,
            KINDS => 10_000.0,
            _ => 5000.0,
        };
        Limits { two, three: two / 2.0, slowest: two * 3.0 }
    }

    fn all(level: usize) -> Vec<(Question, usize)> {
        let on = |hand| {
            questions(level, hand).into_iter().map(move |(asked, i)| (Question { bass: hand == Hand::Left, asked }, i))
        };
        [Hand::Right, Hand::Left].into_iter().flat_map(on).collect()
    }
}

/// Notes to play, as `render_notes` takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct Sound {
    pub notes: Vec<(u32, Pitch)>,
    /// Of each note.
    pub secs: f64,
}

impl Sound {
    fn pair(notes: [Note; 2]) -> Sound {
        Sound { notes: vec![(0, pitch(notes[0])), (1, pitch(notes[1]))], secs: 0.4 }
    }

    /// One after the other, with a rest between them.
    fn scales(scales: &[Vec<Pitch>]) -> Sound {
        let at = |(i, scale): (usize, &Vec<Pitch>)| {
            let first = i as u32 * 9;
            (first..).zip(scale.iter().copied()).collect::<Vec<_>>()
        };
        Sound { notes: scales.iter().enumerate().flat_map(at).collect(), secs: SCALE_NOTE_SECS }
    }

    /// How long it takes until the last note has faded, in ms.
    pub fn ms(&self) -> u32 {
        let places = self.notes.last().map_or(0, |n| n.0 + 1);
        (places as f64 * self.secs * 1000.0) as u32 + 250
    }
}

/// The page that explains a level.
pub struct Guide {
    pub staff: Drawing,
    /// A scale with the size of each step, or the first example on the staff.
    pub keyboard: Keyboard,
    pub text: &'static str,
    pub sound: Sound,
}

fn guide(level: usize) -> Guide {
    use Kind::*;
    const HAND: Hand = Hand::Right;
    // The scale on the staff and on the keyboard, and one to hear before it.
    let (scale, before, text) = match level {
        STEPS => (
            (0, Major),
            None,
            "Nửa cung là bước nhỏ nhất, từ một phím đàn sang phím ngay cạnh, tính cả phím đen. \
             Một cung bằng hai nửa cung. \
             Giữa các nốt không dấu, chỉ Mi–Fa và Si–Đô là nửa cung.",
        ),
        DEGREES => (
            (2, Major),
            None,
            "Bậc là vị trí của nốt trong gam, viết bằng số La Mã. \
             Nốt mang tên giọng là bậc I, đếm lên tới bậc VII rồi trở lại I. \
             Ở Rê trưởng (D), Rê là bậc I và La là bậc V.",
        ),
        FEW_SIGNS => (
            (2, Major),
            None,
            "Không có dấu là Đô trưởng (C). \
             Có dấu thăng thì lên nửa cung từ dấu cuối: Fa♯, Đô♯ là Rê trưởng (D). \
             Một dấu giáng là Fa trưởng (F), hai dấu giáng là Si♭ trưởng (B♭).",
        ),
        MORE_SIGNS => (
            (-3, Major),
            None,
            "Có dấu thăng thì lên nửa cung từ dấu cuối: ba dấu, cuối là Sol♯, là La trưởng (A). \
             Có từ hai dấu giáng thì lấy dấu áp chót: Si♭, Mi♭, La♭ là Mi♭ trưởng (E♭).",
        ),
        RELATIVES => (
            (0, NaturalMinor),
            Some((0, Major)),
            "Giọng trưởng và giọng thứ song song dùng chung hoá biểu. \
             Bậc VI của giọng trưởng là bậc I của giọng thứ. \
             Nhìn nhanh: từ Đô xuống một cung rưỡi là La, nên Đô trưởng (C) song song với La thứ (Am).",
        ),
        MINOR_KEYS => (
            (2, NaturalMinor),
            None,
            "Tìm giọng trưởng của hoá biểu trước, rồi xuống một cung rưỡi. \
             Hai dấu thăng là Rê trưởng (D), xuống một cung rưỡi là Si thứ (Bm).",
        ),
        _ => (
            (0, HarmonicMinor),
            Some((0, NaturalMinor)),
            "Gam trưởng có nửa cung ở III–IV và VII–I, gam thứ tự nhiên ở II–III và V–VI. \
             Gam thứ hoà thanh nâng bậc VII thêm nửa cung, nên trước nốt đó có dấu ♯ hoặc ♮.",
        ),
    };
    let new = |(signature, kind)| Scale { signature, kind };
    let scale: Scale = new(scale);
    let pitches = scale.pitches(HAND);
    let steps: Vec<_> = pitches.windows(2).map(|p| step_text(p[0], p[1])).collect();
    let keyboard = Keyboard {
        drawing: steps_keyboard(&pitches),
        caption: format!("{}: {} cung", scale.full_name(), steps.join(" ")),
    };
    if level == STEPS {
        // E, F and G.
        let [e, f, g] = [2, 3, 4].map(|i| (step_offset(HAND, scale.notes(HAND)[i].0.0), 0));
        let staff = pairs(HAND, &[([e, f], "nửa cung"), ([f, g], "một cung")]);
        let [_, _, e, f, g, ..] = pitches[..] else { unreachable!("a scale has eight notes") };
        let sound = Sound { notes: vec![(0, e), (1, f), (3, f), (4, g)], secs: 0.4 };
        return Guide { staff, keyboard, text, sound };
    }
    let heard: Vec<_> = before.map(|s| new(s).pitches(HAND)).into_iter().chain([pitches]).collect();
    Guide { staff: scale.draw(HAND, &SCALE_DEGREES), keyboard, text, sound: Sound::scales(&heard) }
}

/// A picture for the topic: the first notes of a scale.
pub fn picture() -> Drawing {
    let notes = [(1, None), (2, None), (3, None), (4, None)];
    row(Hand::Right, 0, &notes, &[])
}

/// What a button says.
struct Answer {
    name: String,
    symbol: Option<String>,
}

fn answers(level: usize) -> Vec<Answer> {
    let plain = |name: &str| Answer { name: name.into(), symbol: None };
    match level {
        STEPS => ["Nửa cung", "Một cung"].map(plain).into(),
        DEGREES => DEGREE_NAMES.map(plain).into(),
        KINDS => KIND_NAMES.map(|k| plain(k.1)).into(),
        _ => signatures(level)
            .iter()
            .map(|&signature| Key { signature, minor: matches!(level, RELATIVES | MINOR_KEYS) })
            .map(|key| Answer { name: key.tonic_name(), symbol: Some(key.symbol()) })
            .collect(),
    }
}

pub struct Keys {
    exercise: Exercise<Question>,
}

impl Keys {
    /// `stored` is what `to_stored` returned earlier; anything else is a fresh start. Every
    /// `random` here is in `0.0..1.0`.
    pub fn load(stored: Option<&str>, random: f64) -> Keys {
        Keys { exercise: Exercise::load(stored, random) }
    }

    pub fn to_stored(&self) -> String {
        self.exercise.to_stored()
    }

    /// Opens a level, where it was left. `true` the first time: its page comes before the question.
    pub fn start(&mut self, level: usize, random: f64) -> bool {
        self.exercise.start(level, random)
    }

    pub fn level(&self) -> usize {
        self.exercise.level()
    }

    /// The level to go on with: the one after a level just passed.
    pub fn current(&self) -> usize {
        self.exercise.current()
    }

    /// Where the learner is: "cấp 3/7".
    pub fn place(&self) -> String {
        self.exercise.place()
    }

    pub fn rows(&self) -> Vec<LevelRow> {
        self.exercise.rows()
    }

    pub fn title(&self) -> String {
        self.exercise.title()
    }

    pub fn points(&self) -> u32 {
        self.exercise.points()
    }

    pub fn guide(&self) -> Guide {
        guide(self.level())
    }

    /// `choice` counts the buttons of `options`; `ms` is how long the question has been on screen.
    /// Whether the answer is right now. After that, answers do nothing until `next`.
    pub fn answer(&mut self, choice: u32, ms: f64) -> bool {
        self.exercise.answer(choice, ms)
    }

    /// The next question once this one is right, or `passed`.
    pub fn next(&mut self, random: f64) {
        self.exercise.next(random);
    }

    /// Whether the answer was given right, so that it is time for `next`.
    pub fn is_right(&self) -> bool {
        self.exercise.is_right()
    }

    /// The level was passed: there is no question until `start`.
    pub fn passed(&self) -> Option<Pass> {
        self.exercise.passed()
    }

    /// The button to point out, once there was an answer.
    pub fn solution(&self) -> Option<u32> {
        self.exercise.solution()
    }

    /// The wrong button pressed last.
    pub fn wrong(&self) -> Option<u32> {
        self.exercise.wrong()
    }

    /// Whether the answers are numbers alone: degrees.
    pub fn counting(&self) -> bool {
        self.level() == DEGREES
    }

    /// Whether the staff is a long one, that needs the width of the screen.
    pub fn wide(&self) -> bool {
        self.level() == KINDS
    }

    /// What the buttons say.
    pub fn options(&self) -> Vec<String> {
        let answers = answers(self.level());
        self.exercise.options(&answers.iter().map(|a| a.name.as_str()).collect::<Vec<_>>())
    }

    /// The international symbol under each of `options`; empty where the answers are not keys.
    pub fn symbols(&self) -> Vec<String> {
        answers(self.level()).into_iter().filter_map(|a| a.symbol).collect()
    }

    pub fn message(&self) -> String {
        let name = &answers(self.level())[self.exercise.choice()].name;
        let major = |signature| Key { signature, minor: false }.full_name();
        let (ask, fact) = match self.exercise.question().asked {
            Asked::Step([low, high]) => (
                "Hai nốt cách nhau nửa cung hay một cung?".into(),
                format!("{} đến {} là {}", note_name(low), note_name(high), name.to_lowercase()),
            ),
            Asked::Degree { signature, d } => {
                let (key, note) = (major(signature), note_name((d, key_alter(signature, d.rem_euclid(7) as usize))));
                (format!("{key}. Nốt này ở bậc mấy?"), format!("{note} là bậc {name} của {key}"))
            }
            Asked::Key(key) => (
                format!("Hoá biểu này là giọng {} nào?", if key.minor { "thứ" } else { "trưởng" }),
                format!("đây là {}", key.full_name()),
            ),
            Asked::Relative { signature } => {
                let (key, minor) = (major(signature), Key { signature, minor: true }.full_name());
                (format!("{key} song song với giọng thứ nào?"), format!("{key} song song với {minor}"))
            }
            Asked::Kind(scale) => ("Gam này là gam gì?".into(), format!("đây là {}", scale.full_name())),
        };
        match (self.solution(), self.wrong()) {
            (None, _) => ask,
            (_, Some(_)) => format!("Chưa đúng, {fact}. Bấm {name} để tiếp"),
            _ => format!("Đúng, {fact}"),
        }
    }

    /// What to hear after an answer: the two notes, or the scale of the key.
    pub fn sound(&self) -> Sound {
        let q = self.exercise.question();
        match (q.asked, q.scale()) {
            (Asked::Step(notes), _) => Sound::pair(notes),
            (_, scale) => Sound::scales(&scale.map(|s| s.pitches(q.hand())).into_iter().collect::<Vec<_>>()),
        }
    }

    /// The staff with what is asked about.
    pub fn staff(&self) -> Drawing {
        let q = self.exercise.question();
        let hand = q.hand();
        match q.asked {
            Asked::Step(notes) => pairs(hand, &[(notes.map(|(d, sign)| (step_offset(hand, d), sign)), "")]),
            Asked::Degree { signature, d } => row(hand, signature, &[(step_offset(hand, d), None)], &[]),
            Asked::Key(Key { signature, .. }) | Asked::Relative { signature } => row(hand, signature, &[], &[]),
            Asked::Kind(scale) => scale.draw(hand, &[]),
        }
    }

    /// The two notes on the piano, only after a wrong answer: before, it would give the step away.
    pub fn keyboard(&self) -> Option<Keyboard> {
        match self.exercise.question().asked {
            Asked::Step(notes) if self.exercise.was_missed() => Some(Keyboard::new(notes)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::{GOAL, Question as _};
    use crate::view::{STAFF_HEIGHT, Shape};

    /// Signature, major key and its scale, relative minor and its scale, the raised seventh of the
    /// minor and the sign before it.
    #[rustfmt::skip]
    const KEYS: [(i8, &str, &str, &str, &str, &str, &str); 9] = [
        (0, "Đô trưởng (C)", "Đô Rê Mi Fa Sol La Si Đô", "La thứ (Am)", "La Si Đô Rê Mi Fa Sol La", "Sol♯", "♯"),
        (1, "Sol trưởng (G)", "Sol La Si Đô Rê Mi Fa♯ Sol", "Mi thứ (Em)", "Mi Fa♯ Sol La Si Đô Rê Mi", "Rê♯", "♯"),
        (2, "Rê trưởng (D)", "Rê Mi Fa♯ Sol La Si Đô♯ Rê", "Si thứ (Bm)", "Si Đô♯ Rê Mi Fa♯ Sol La Si", "La♯", "♯"),
        (3, "La trưởng (A)", "La Si Đô♯ Rê Mi Fa♯ Sol♯ La", "Fa♯ thứ (F♯m)", "Fa♯ Sol♯ La Si Đô♯ Rê Mi Fa♯", "Mi♯", "♯"),
        (4, "Mi trưởng (E)", "Mi Fa♯ Sol♯ La Si Đô♯ Rê♯ Mi", "Đô♯ thứ (C♯m)", "Đô♯ Rê♯ Mi Fa♯ Sol♯ La Si Đô♯", "Si♯", "♯"),
        (-1, "Fa trưởng (F)", "Fa Sol La Si♭ Đô Rê Mi Fa", "Rê thứ (Dm)", "Rê Mi Fa Sol La Si♭ Đô Rê", "Đô♯", "♯"),
        (-2, "Si♭ trưởng (B♭)", "Si♭ Đô Rê Mi♭ Fa Sol La Si♭", "Sol thứ (Gm)", "Sol La Si♭ Đô Rê Mi♭ Fa Sol", "Fa♯", "♯"),
        (-3, "Mi♭ trưởng (E♭)", "Mi♭ Fa Sol La♭ Si♭ Đô Rê Mi♭", "Đô thứ (Cm)", "Đô Rê Mi♭ Fa Sol La♭ Si♭ Đô", "Si", "♮"),
        (-4, "La♭ trưởng (A♭)", "La♭ Si♭ Đô Rê♭ Mi♭ Fa Sol La♭", "Fa thứ (Fm)", "Fa Sol La♭ Si♭ Đô Rê♭ Mi♭ Fa", "Mi", "♮"),
    ];

    /// Evenly spread and the same every time.
    fn randoms() -> impl Iterator<Item = f64> {
        let mut seed = 1u64;
        std::iter::repeat_with(move || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 11) as f64 / (1u64 << 53) as f64
        })
    }

    fn at(level: usize) -> Keys {
        let mut x = Keys::load(None, 0.0);
        x.start(level, 0.0);
        x
    }

    /// Every question of a level, open.
    fn all(level: usize) -> impl Iterator<Item = (Question, Keys)> {
        Question::all(level).into_iter().map(move |(q, choice)| {
            let mut x = at(level);
            x.exercise.ask_for(q, choice);
            (q, x)
        })
    }

    fn ask(level: usize, bass: bool, asked: Asked) -> Keys {
        let found = all(level).find(|(q, _)| *q == Question { bass, asked });
        found.unwrap_or_else(|| panic!("{asked:?} is not asked at {level}")).1
    }

    /// Answers right and returns the message without "Đúng, ".
    fn solve(x: &mut Keys) -> String {
        assert!(x.answer(x.exercise.choice() as u32, 0.0));
        x.message().strip_prefix("Đúng, ").unwrap().to_string()
    }

    fn heard(x: &Keys) -> String {
        let name = |p: &Pitch| p.name_vi().trim_end_matches(|c: char| c.is_ascii_digit()).to_string();
        x.sound().notes.iter().map(|(_, p)| name(p)).collect::<Vec<_>>().join(" ")
    }

    /// How many heads and signs are on the staff; the clef is one glyph more.
    fn glyphs(x: &Keys) -> usize {
        x.staff().shapes.iter().filter(|s| matches!(s, Shape::Fill { .. })).count() - 1
    }

    fn pass(x: &mut Keys, ms: f64) -> Pass {
        for i in 0..GOAL {
            assert_eq!((x.points(), x.passed()), (i, None));
            assert!(x.answer(x.exercise.choice() as u32, ms));
            x.next((i as f64 * 0.618) % 1.0);
        }
        x.passed().unwrap()
    }

    #[test]
    fn every_signature_names_its_major_and_minor_key_and_plays_the_scale() {
        for (signature, major, major_scale, minor, minor_scale, ..) in KEYS {
            let level = if signature.abs() <= 2 { 2 } else { 3 };
            for bass in [false, true] {
                let mut x = ask(level, bass, Asked::Key(Key { signature, minor: false }));
                assert_eq!((x.message().as_str(), glyphs(&x)), ("Hoá biểu này là giọng trưởng nào?", signature.unsigned_abs() as usize));
                assert_eq!((solve(&mut x), heard(&x)), (format!("đây là {major}"), major_scale.to_string()));

                let mut x = ask(5, bass, Asked::Key(Key { signature, minor: true }));
                assert_eq!(x.message(), "Hoá biểu này là giọng thứ nào?");
                assert_eq!((solve(&mut x), heard(&x)), (format!("đây là {minor}"), minor_scale.to_string()));

                let mut x = ask(4, bass, Asked::Relative { signature });
                assert_eq!(x.message(), format!("{major} song song với giọng thứ nào?"));
                assert_eq!((solve(&mut x), heard(&x)), (format!("{major} song song với {minor}"), minor_scale.to_string()));
            }
        }
    }

    #[test]
    fn every_scale_is_told_apart_and_only_harmonic_minor_has_a_sign_before_a_note() {
        for (signature, major, major_scale, minor, minor_scale, seventh, sign) in KEYS {
            let mut raised: Vec<_> = minor_scale.split(' ').collect();
            raised[6] = seventh;
            for (kind, name, scale) in [
                (Kind::Major, major.to_string(), major_scale.to_string()),
                (Kind::NaturalMinor, minor.replace("thứ", "thứ tự nhiên"), minor_scale.to_string()),
                (Kind::HarmonicMinor, minor.replace("thứ", "thứ hoà thanh"), raised.join(" ")),
            ] {
                for bass in [false, true] {
                    let mut x = ask(6, bass, Asked::Kind(Scale { signature, kind }));
                    assert_eq!((x.message().as_str(), x.wide()), ("Gam này là gam gì?", true));
                    assert_eq!((solve(&mut x), heard(&x)), (format!("đây là {name}"), scale.clone()));
                    let harmonic = kind == Kind::HarmonicMinor;
                    assert_eq!(glyphs(&x), 8 + signature.unsigned_abs() as usize + harmonic as usize);
                    // The scale rises, a step or an octave at a time.
                    let midi: Vec<_> = x.sound().notes.iter().map(|n| n.1.midi()).collect();
                    assert!(midi.windows(2).all(|m| m[0] < m[1]) && midi[7] - midi[0] == 12, "{name}");
                }
            }
            let scale = Scale { signature, kind: Kind::HarmonicMinor };
            let written = scale.notes(Hand::Right).map(|n| n.1);
            assert_eq!(written, [None, None, None, None, None, None, Some(if sign == "♮" { 0 } else { 1 }), None]);
        }
    }

    #[test]
    fn degrees_count_from_the_tonic_of_every_major_key() {
        for (signature, major, scale, ..) in KEYS {
            let scale: Vec<_> = scale.split(' ').collect();
            for (q, mut x) in all(1) {
                let Asked::Degree { signature: s, .. } = q.asked else { panic!("{q:?}") };
                if s != signature {
                    continue;
                }
                assert_eq!(x.message(), format!("{major}. Nốt này ở bậc mấy?"));
                let said = solve(&mut x);
                let (note, rest) = said.split_once(" là bậc ").unwrap();
                let (degree, key) = rest.split_once(" của ").unwrap();
                let place = scale.iter().position(|n| *n == note).unwrap();
                assert_eq!((degree, key), (["I", "II", "III", "IV", "V", "VI", "VII"][place], major));
                assert_eq!(heard(&x), scale.join(" "));
            }
        }
        // A4 in D major.
        let mut x = ask(1, false, Asked::Degree { signature: 2, d: 33 });
        assert_eq!((solve(&mut x).as_str(), x.counting()), ("La là bậc V của Rê trưởng (D)", true));
    }

    #[test]
    fn neighbours_are_a_half_or_a_whole_step_apart() {
        let ask = |low, high| {
            let mut x = ask(0, false, Asked::Step([low, high]));
            assert_eq!(x.message(), "Hai nốt cách nhau nửa cung hay một cung?");
            (solve(&mut x), heard(&x))
        };
        let is = |text: &str, heard: &str| (text.to_string(), heard.to_string());
        // E4 is 30.
        assert_eq!(ask((30, 0), (31, 0)), is("Mi đến Fa là nửa cung", "Mi Fa"));
        assert_eq!(ask((31, 0), (32, 0)), is("Fa đến Sol là một cung", "Fa Sol"));
        assert_eq!(ask((34, 0), (35, 0)), is("Si đến Đô là nửa cung", "Si Đô"));
        assert_eq!(ask((31, 1), (32, 0)), is("Fa♯ đến Sol là nửa cung", "Fa♯ Sol"));
        assert_eq!(ask((34, -1), (35, 0)), is("Si♭ đến Đô là một cung", "Si♭ Đô"));
    }

    #[test]
    fn every_level_offers_its_answers() {
        assert_eq!(at(0).options(), ["Nửa cung", "Một cung"]);
        assert_eq!(at(1).options(), ["I", "II", "III", "IV", "V", "VI", "VII"]);
        assert_eq!((at(2).options(), at(2).symbols()), (strings("Đô Sol Rê Fa Si♭"), strings("C G D F B♭")));
        assert_eq!((at(3).options(), at(3).symbols()), (strings("La Mi Mi♭ La♭"), strings("A E E♭ A♭")));
        for level in [4, 5] {
            assert_eq!(at(level).options(), strings("La Mi Si Fa♯ Đô♯ Rê Sol Đô Fa"));
            assert_eq!(at(level).symbols(), strings("Am Em Bm F♯m C♯m Dm Gm Cm Fm"));
        }
        assert_eq!(at(6).options(), ["Trưởng", "Thứ tự nhiên", "Thứ hoà thanh"]);
        for level in [0, 1, 6] {
            assert!(at(level).symbols().is_empty());
        }
    }

    fn strings(words: &str) -> Vec<String> {
        words.split(' ').map(String::from).collect()
    }

    #[test]
    fn a_miss_says_what_is_right_and_which_button_goes_on() {
        let mut x = ask(2, false, Asked::Key(Key { signature: 2, minor: false }));
        assert!(!x.answer(3, 0.0));
        assert_eq!(x.message(), "Chưa đúng, đây là Rê trưởng (D). Bấm Rê để tiếp");
        assert_eq!(x.options(), ["Đô", "Sol", "✓ Rê", "✗ Fa", "Si♭"]);
        assert_eq!(x.symbols()[2], "D");
        assert_eq!(x.keyboard(), None);

        let mut x = ask(0, false, Asked::Step([(30, 0), (31, 0)]));
        assert_eq!(x.keyboard(), None);
        assert!(!x.answer(1, 0.0));
        assert_eq!(x.message(), "Chưa đúng, Mi đến Fa là nửa cung. Bấm Nửa cung để tiếp");
        assert_eq!(x.keyboard().unwrap().caption, "Mi đến Fa: 1 nửa cung");
    }

    #[test]
    fn every_answer_comes_up_as_often_as_the_others_and_none_passes_alone() {
        let check = |level| {
            let mut x = at(level);
            let n = x.options().len();
            let mut hits = vec![0; n];
            for random in randoms().take(1000 * n) {
                hits[x.exercise.choice()] += 1;
                x.answer(x.exercise.choice() as u32, 0.0);
                x.next(random);
                if x.passed().is_some() {
                    x.start(level, random);
                }
            }
            assert!(hits.iter().all(|h| (800..=1200).contains(h)), "{level}: {hits:?}");
            for same in 0..n as u32 {
                let mut x = at(level);
                for random in randoms().take(2000) {
                    if !x.answer(same, 0.0) {
                        x.answer(x.solution().unwrap(), 0.0);
                    }
                    x.next(random);
                    assert!(x.passed().is_none(), "level {level}, answer {same}");
                }
            }
        };
        std::thread::scope(|s| (0..LEVELS.len()).for_each(|level| drop(s.spawn(move || check(level)))));
    }

    #[test]
    fn stars_have_limits_for_each_level() {
        for (level, two) in [5000.0, 5000.0, 5000.0, 5000.0, 8000.0, 8000.0, 10_000.0].into_iter().enumerate() {
            let stars = [two / 2.0 - 100.0, two / 2.0, two - 100.0, two].map(|ms| pass(&mut at(level), ms).stars);
            assert_eq!(stars, ["★★★", "★★☆", "★★☆", "★☆☆"], "{level}");
        }
    }

    #[test]
    fn pages_tell_the_truth() {
        let captions = [
            "Đô trưởng (C): 1 1 ½ 1 1 1 ½ cung",
            "Rê trưởng (D): 1 1 ½ 1 1 1 ½ cung",
            "Rê trưởng (D): 1 1 ½ 1 1 1 ½ cung",
            "Mi♭ trưởng (E♭): 1 1 ½ 1 1 1 ½ cung",
            "La thứ tự nhiên (Am): 1 ½ 1 1 ½ 1 1 cung",
            "Si thứ tự nhiên (Bm): 1 ½ 1 1 ½ 1 1 cung",
            "La thứ hoà thanh (Am): 1 ½ 1 1 ½ 1½ ½ cung",
        ];
        for (level, caption) in captions.into_iter().enumerate() {
            let guide = at(level).guide();
            assert_eq!(guide.keyboard.caption, caption);
            assert!((2..=3).contains(&guide.text.matches(". ").count().saturating_add(1)), "{}", guide.text);
            let notes = guide.sound.notes;
            assert!(notes.windows(2).all(|n| n[0].0 < n[1].0), "one at a time");
        }
        // Two scales, with a rest between them.
        assert_eq!(at(4).guide().sound.notes.iter().map(|n| n.0).collect::<Vec<_>>(), (0..8).chain(9..17).collect::<Vec<_>>());
    }

    #[test]
    fn a_sound_lasts_until_its_last_note_is_over() {
        for level in 0..LEVELS.len() {
            for sound in [at(level).sound(), at(level).guide().sound] {
                let samples = crate::render::render_notes(&sound.notes, sound.secs, 8000);
                let last = samples.iter().rposition(|s| s.abs() > 0.001).unwrap();
                let end = last as f64 / 8.0;
                assert!((end..end + 400.0).contains(&(sound.ms() as f64)), "{level}: {end} {}", sound.ms());
            }
        }
    }

    #[test]
    fn progress_survives_storing_and_junk() {
        let mut x = at(3);
        x.answer(x.exercise.choice() as u32, 100.0);
        let back = Keys::load(Some(&x.to_stored()), 0.0);
        assert_eq!((back.level(), back.points(), back.place().as_str()), (3, 1, "cấp 4/7"));
        assert_eq!(back.title(), "Cấp 4 · Hoá biểu 3–4 dấu");
        for junk in ["junk", "{}", r#"{"level":99,"levels":[],"seen":[]}"#] {
            assert_eq!(Keys::load(Some(junk), 0.99).points(), 0, "{junk}");
        }
    }

    #[test]
    fn every_question_stays_inside_the_drawing() {
        for level in 0..LEVELS.len() {
            for (q, x) in all(level) {
                for s in x.staff().shapes {
                    if let Shape::Fill { y, .. } | Shape::Line { y1: y, .. } = s {
                        assert!((6.0..=STAFF_HEIGHT - 6.0).contains(&y), "{q:?}");
                    }
                }
            }
        }
    }
}
