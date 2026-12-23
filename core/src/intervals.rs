//! Learning intervals (quãng): two notes side by side on a staff, the lower first, to be named.
//! Seven levels, from counting note names to every interval up to the octave.

use std::collections::BTreeSet;
use std::ops::Range;

use serde::{Deserialize, Serialize};

use crate::lesson::{Hand, Pitch};
use crate::level::{self, GOAL, LevelRow, Limits, MISSED_WEIGHT, Pass, Progress, pick, title};
use crate::notation::{bottom_line, step_offset};
use crate::reading::{rare, signed};
use crate::view::{Drawing, keyboard, pairs};

/// How long to leave a right answer on screen before `next`, in ms: until both notes have sounded.
pub const SHOW_MS: u32 = 1100;

/// Title and what is in it.
const LEVELS: [(&str, &str); 7] = [
    ("Đếm tới 5", "Khoá Sol, chỉ nói số"),
    ("Đếm tới 8", "Hai khoá, chỉ nói số"),
    ("Quãng 2 và 3", "Trưởng hay thứ"),
    ("Quãng 4 và 5", "Đúng, tăng, giảm"),
    ("Quãng 6 và 7", "Trưởng hay thứ"),
    ("Tất cả", "Nốt không có dấu"),
    ("Tất cả, có dấu", "Thêm ♯ và ♭"),
];
/// The level whose notes have sharps and flats.
const SIGNED: usize = 6;

/// Number, semitones and name, from narrow to wide.
const INTERVALS: [(i32, i32, &str); 14] = [
    (1, 0, "1 đúng"),
    (2, 1, "2 thứ"),
    (2, 2, "2 trưởng"),
    (3, 3, "3 thứ"),
    (3, 4, "3 trưởng"),
    (4, 5, "4 đúng"),
    (4, 6, "4 tăng"),
    (5, 6, "5 giảm"),
    (5, 7, "5 đúng"),
    (6, 8, "6 thứ"),
    (6, 9, "6 trưởng"),
    (7, 10, "7 thứ"),
    (7, 11, "7 trưởng"),
    (8, 12, "8 đúng"),
];
const NUMBERS: [&str; 8] = ["1", "2", "3", "4", "5", "6", "7", "8"];

/// What a level asks for.
enum Answers {
    /// The number alone, up to this one.
    Numbers(usize),
    /// These of `INTERVALS`.
    Names(Range<usize>),
}

fn answers(level: usize) -> Answers {
    match level {
        0 => Answers::Numbers(5),
        1 => Answers::Numbers(8),
        2 => Answers::Names(1..5),
        3 => Answers::Names(5..9),
        4 => Answers::Names(9..13),
        _ => Answers::Names(0..14),
    }
}

/// For the mean time per question.
fn limits(level: usize) -> Limits {
    match answers(level) {
        Answers::Numbers(_) => Limits { two: 5000.0, three: 2500.0, slowest: 15_000.0 },
        Answers::Names(_) => Limits { two: 8000.0, three: 4000.0, slowest: 24_000.0 },
    }
}

/// A note as `Pitch::diatonic` and its sign.
type Note = (i32, i8);

fn pitches(notes: [Note; 2]) -> [Pitch; 2] {
    notes.map(|(d, sign)| Pitch::from_diatonic(d, sign))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Question {
    bass: bool,
    /// The lower one first.
    notes: [Note; 2],
}

impl Question {
    fn hand(&self) -> Hand {
        if self.bass { Hand::Left } else { Hand::Right }
    }

    fn pitches(&self) -> [Pitch; 2] {
        pitches(self.notes)
    }

    /// Which answer of `level` is right; `None` when the level has none for it.
    fn choice(&self, level: usize) -> Option<usize> {
        let [low, high] = self.pitches();
        let number = high.diatonic() - low.diatonic() + 1;
        match answers(level) {
            Answers::Numbers(n) => Some(number as usize - 1).filter(|&i| i < n),
            Answers::Names(names) => {
                let semitones = high.midi() - low.midi();
                INTERVALS[names].iter().position(|i| (i.0, i.1) == (number, semitones))
            }
        }
    }
}

/// Every question of a level, on the staff without ledger lines.
fn questions(level: usize) -> Vec<Question> {
    let signs: &[i8] = if level == SIGNED { &[-1, 0, 1] } else { &[0] };
    let hands: &[Hand] = if level == 0 { &[Hand::Right] } else { &[Hand::Right, Hand::Left] };
    let mut out = Vec::new();
    for &hand in hands {
        let notes: Vec<Note> = (-1..=9)
            .flat_map(|offset| signs.iter().map(move |&sign| (bottom_line(hand) + offset, sign)))
            .filter(|&(d, sign)| !rare(d.rem_euclid(7) as usize, sign))
            .collect();
        for &low in &notes {
            // Without a sign it would be a question of the level before.
            let fits = |high: &&Note| high.0 >= low.0 && (level != SIGNED || low.1 != 0 || high.1 != 0);
            let all = notes.iter().filter(fits);
            out.extend(all.map(|&high| Question { bass: hand == Hand::Left, notes: [low, high] }));
        }
    }
    out.retain(|q| q.choice(level).is_some());
    out
}

fn draw(hand: Hand, list: &[([Note; 2], &str)]) -> Drawing {
    let place = |(d, sign)| (step_offset(hand, d), sign);
    let list: Vec<_> = list.iter().map(|&(notes, label)| (notes.map(place), label)).collect();
    pairs(hand, &list)
}

/// The piano with two notes marked on it. Only to look at.
#[derive(Clone, Debug, PartialEq)]
pub struct Keyboard {
    pub drawing: Drawing,
    /// Which notes and how far apart: "Sol đến Si: 4 nửa cung".
    pub caption: String,
}

impl Keyboard {
    fn new(notes: [Note; 2]) -> Keyboard {
        let [low, high] = pitches(notes);
        let [a, b] = notes.map(|(d, sign)| signed(d.rem_euclid(7) as usize, sign));
        Keyboard {
            drawing: keyboard(low, high),
            caption: format!("{a} đến {b}: {} nửa cung", high.midi() - low.midi()),
        }
    }
}

/// The page that explains a level.
pub struct Guide {
    pub staff: Drawing,
    /// Of the first pair on the staff.
    pub keyboard: Keyboard,
    pub text: &'static str,
    /// The pairs on the staff, to be heard one after the other.
    pub sound: Vec<[Pitch; 2]>,
}

fn guide(level: usize) -> Guide {
    // C4 to B4; the octave above is 7 more.
    const C: i32 = 28;
    const E: i32 = 30;
    const F: i32 = 31;
    const G: i32 = 32;
    const A: i32 = 33;
    const B: i32 = 34;
    let (hand, list, text): (_, [([Note; 2], &str); 2], _) = match level {
        0 => (
            Hand::Right,
            [([(C, 0), (E, 0)], "3"), ([(C, 0), (G, 0)], "5")],
            "Quãng cho biết hai nốt cách nhau bao xa. Đếm tên nốt từ thấp lên cao, tính cả hai đầu: \
             Đô, Rê, Mi là quãng 3. Hai nốt giống nhau là quãng 1.",
        ),
        1 => (
            Hand::Left,
            [([(C - 7, 0), (C, 0)], "8"), ([(C - 7, 0), (B - 7, 0)], "7")],
            "Ở khoá Fa cũng đếm như vậy: từ Đô lên Đô kế tiếp là quãng 8. \
             Nhìn nhanh: quãng 3, 5, 7 có hai nốt cùng nằm trên dòng hoặc cùng nằm trong khe.",
        ),
        2 => (
            Hand::Right,
            [([(C, 0), (E, 0)], "3 trưởng"), ([(C + 1, 0), (F, 0)], "3 thứ")],
            "Cùng là quãng 3 nhưng rộng hẹp khác nhau: 3 trưởng có 4 nửa cung, 3 thứ có 3 nửa cung. \
             Quãng 2 trưởng có 2 nửa cung, 2 thứ chỉ có 1. \
             Giữa các nốt không dấu, chỉ Mi–Fa và Si–Đô là 2 thứ.",
        ),
        3 => (
            Hand::Right,
            [([(F, 0), (B, 0)], "4 tăng"), ([(C, 0), (F, 0)], "4 đúng")],
            "Quãng 4 đúng có 5 nửa cung, 5 đúng có 7 nửa cung. \
             Quãng 4 tăng và 5 giảm đều có 6 nửa cung. \
             Giữa các nốt không dấu, chỉ Fa–Si là 4 tăng và chỉ Si–Fa là 5 giảm.",
        ),
        4 => (
            Hand::Right,
            [([(C, 0), (A, 0)], "6 trưởng"), ([(E, 0), (C + 7, 0)], "6 thứ")],
            "Quãng 6 trưởng có 9 nửa cung, 6 thứ có 8 nửa cung. \
             Quãng 7 trưởng có 11 nửa cung, 7 thứ có 10 nửa cung. \
             Nhìn nhanh: 7 trưởng chỉ thiếu nửa cung là đủ quãng 8.",
        ),
        5 => (
            Hand::Right,
            [([(C, 0), (C + 7, 0)], "8 đúng"), ([(G, 0), (G, 0)], "1 đúng")],
            "Đếm tên nốt trước để có số, rồi đếm nửa cung để biết đúng, trưởng, thứ, tăng hay giảm. \
             Hai nốt giống hệt nhau là 1 đúng, cách nhau 12 nửa cung là 8 đúng.",
        ),
        _ => (
            Hand::Right,
            [([(F, 1), (A, 0)], "3 thứ"), ([(F, 0), (A, 0)], "3 trưởng")],
            "Dấu ♯ và ♭ không đổi số của quãng, chỉ đổi số nửa cung. \
             Thăng nốt dưới hoặc giáng nốt trên thì quãng hẹp đi nửa cung. \
             Giáng nốt dưới hoặc thăng nốt trên thì quãng rộng thêm nửa cung.",
        ),
    };
    Guide {
        staff: draw(hand, &list),
        keyboard: Keyboard::new(list[0].0),
        text,
        sound: list.iter().map(|&(notes, _)| pitches(notes)).collect(),
    }
}

/// A picture for the topic: G and D.
pub fn picture() -> Drawing {
    draw(Hand::Right, &[([(32, 0), (36, 0)], "")])
}

#[derive(Default, Serialize, Deserialize)]
struct Stored {
    level: usize,
    /// As many as there were levels when it was stored.
    levels: Vec<Progress>,
    /// Whether the page of the level was opened.
    seen: Vec<bool>,
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Asked,
    /// Answered wrongly: the answer is given away, and has to be pressed to go on.
    Missed { pressed: u32 },
    Right,
    /// The level is passed.
    Passed,
}

pub struct Intervals {
    level: usize,
    levels: Vec<Progress>,
    seen: Vec<bool>,
    /// Every question of the level with its answer.
    all: Vec<(Question, usize)>,
    /// Answered wrongly since the level was opened.
    missed: BTreeSet<Question>,
    question: Option<Question>,
    state: State,
    /// Stars and mean time of the pass to show after this answer.
    pass: Option<(u32, f64)>,
}

impl Intervals {
    /// `stored` is what `to_stored` returned earlier; anything else is a fresh start. Every
    /// `random` here is in `0.0..1.0`.
    pub fn load(stored: Option<&str>, random: f64) -> Intervals {
        let mut stored: Stored = stored.and_then(|s| serde_json::from_str(s).ok()).unwrap_or_default();
        stored.levels.resize(LEVELS.len(), Progress::default());
        stored.seen.resize(LEVELS.len(), false);
        let mut out = Intervals {
            level: 0,
            levels: stored.levels.into_iter().map(Progress::checked).collect(),
            seen: stored.seen,
            all: Vec::new(),
            missed: BTreeSet::new(),
            question: None,
            state: State::Asked,
            pass: None,
        };
        out.open(stored.level, random);
        out
    }

    pub fn to_stored(&self) -> String {
        let stored = Stored { level: self.level, levels: self.levels.clone(), seen: self.seen.clone() };
        serde_json::to_string(&stored).expect("numbers always serialize")
    }

    fn open(&mut self, level: usize, random: f64) {
        self.level = level.min(LEVELS.len() - 1);
        let with_choice = |q: Question| q.choice(self.level).map(|c| (q, c));
        self.all = questions(self.level).into_iter().filter_map(with_choice).collect();
        self.missed.clear();
        self.pass = None;
        self.ask(random);
    }

    /// Opens a level, where it was left. `true` the first time: its page comes before the question.
    pub fn start(&mut self, level: usize, random: f64) -> bool {
        self.open(level, random);
        !std::mem::replace(&mut self.seen[self.level], true)
    }

    pub fn level(&self) -> usize {
        self.level
    }

    /// The level to go on with: the one after a level just passed.
    pub fn current(&self) -> usize {
        level::current(self.level, &self.levels)
    }

    /// Where the learner is: "cấp 3/7".
    pub fn place(&self) -> String {
        format!("cấp {}/{}", self.current() + 1, LEVELS.len())
    }

    pub fn rows(&self) -> Vec<LevelRow> {
        level::rows(&LEVELS, &self.levels)
    }

    pub fn title(&self) -> String {
        title(self.level, LEVELS[self.level].0)
    }

    pub fn points(&self) -> u32 {
        // A full bar while the answer that passed the level is on screen.
        if self.pass.is_some() { GOAL } else { self.levels[self.level].points }
    }

    pub fn guide(&self) -> Guide {
        guide(self.level)
    }

    fn question(&self) -> Question {
        self.question.expect("asked on load")
    }

    fn choice(&self) -> usize {
        self.question().choice(self.level).expect("only such questions are asked")
    }

    /// Any question but the last one.
    fn ask(&mut self, random: f64) {
        let others = || self.all.iter().filter(|(q, _)| Some(*q) != self.question);
        let mut counts = [0; INTERVALS.len()];
        others().for_each(|&(_, c)| counts[c] += 1);
        // Some intervals are rare on the staff: all answers together get the same share each.
        let weigh = |&(q, c): &(Question, usize)| {
            (q, if self.missed.contains(&q) { MISSED_WEIGHT } else { 1.0 } / counts[c] as f64)
        };
        let weighted: Vec<_> = others().map(weigh).collect();
        self.question = pick(&weighted, random);
        self.state = State::Asked;
    }

    /// `choice` counts the buttons of `options`; `ms` is how long the question has been on screen.
    /// Whether the interval is right now. After that, answers do nothing until `next`.
    pub fn answer(&mut self, choice: u32, ms: f64) -> bool {
        let right = choice as usize == self.choice();
        let p = &mut self.levels[self.level];
        match self.state {
            State::Right | State::Passed => return true,
            _ if choice as usize >= names(self.level).len() => {}
            State::Missed { .. } if right => self.state = State::Right,
            State::Missed { .. } => self.state = State::Missed { pressed: choice },
            State::Asked if right => {
                self.state = State::Right;
                self.pass = p.right(ms, &limits(self.level));
                self.missed.remove(&self.question());
            }
            State::Asked => {
                self.state = State::Missed { pressed: choice };
                p.wrong();
                self.missed.insert(self.question());
            }
        }
        right
    }

    /// The next question once this one is right, or `passed`.
    pub fn next(&mut self, random: f64) {
        if self.is_right() {
            if self.pass.is_some() {
                self.state = State::Passed;
            } else {
                self.ask(random);
            }
        }
    }

    /// Whether the interval was named right, so that it is time for `next`.
    pub fn is_right(&self) -> bool {
        self.state == State::Right
    }

    /// The level was passed: there is no question until `start`.
    pub fn passed(&self) -> Option<Pass> {
        let pass = self.pass.filter(|_| self.state == State::Passed)?;
        Some(Pass::new(self.level, &LEVELS.map(|l| l.0), pass, &limits(self.level), "câu"))
    }

    /// The button to point out, once there was an answer.
    pub fn solution(&self) -> Option<u32> {
        (self.state != State::Asked).then(|| self.choice() as u32)
    }

    /// The wrong button pressed last.
    pub fn wrong(&self) -> Option<u32> {
        match self.state {
            State::Missed { pressed } => Some(pressed),
            _ => None,
        }
    }

    /// Whether the level asks for the number alone.
    pub fn counting(&self) -> bool {
        matches!(answers(self.level), Answers::Numbers(_))
    }

    /// What the buttons say, from narrow to wide.
    pub fn options(&self) -> Vec<String> {
        let label = |(i, name)| {
            let mark = match Some(i as u32) {
                n if n == self.solution() => "✓ ",
                n if n == self.wrong() => "✗ ",
                _ => "",
            };
            format!("{mark}{name}")
        };
        names(self.level).into_iter().enumerate().map(label).collect()
    }

    pub fn message(&self) -> String {
        let name = names(self.level)[self.choice()];
        let (ask, full) = match answers(self.level) {
            Answers::Numbers(_) => ("Hai nốt cách nhau quãng mấy?", format!("quãng {name}")),
            Answers::Names(_) => ("Quãng này là quãng gì?", name.to_string()),
        };
        match self.state {
            State::Asked => ask.into(),
            State::Missed { .. } => format!("Chưa đúng, đây là {full}. Bấm {name} để tiếp"),
            State::Right | State::Passed => format!("Đúng, {full}"),
        }
    }

    /// The two notes, the lower one first.
    pub fn pitches(&self) -> [Pitch; 2] {
        self.question().pitches()
    }

    /// The staff with the two notes on it.
    pub fn staff(&self) -> Drawing {
        let q = self.question();
        draw(q.hand(), &[(q.notes, "")])
    }

    /// Only after a wrong answer: before, it would give the interval away.
    pub fn keyboard(&self) -> Option<Keyboard> {
        let q = self.question();
        (self.state != State::Asked && self.missed.contains(&q)).then(|| Keyboard::new(q.notes))
    }
}

/// The answers of a level.
fn names(level: usize) -> Vec<&'static str> {
    match answers(level) {
        Answers::Numbers(n) => NUMBERS[..n].to_vec(),
        Answers::Names(names) => INTERVALS[names].iter().map(|i| i.2).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lesson::Step;
    use crate::view::{STAFF_HEIGHT, Shape};

    const COUNTED: [&str; 8] = ["1", "2", "3", "4", "5", "6", "7", "8"];
    const ALL: [&str; 14] = [
        "1 đúng", "2 thứ", "2 trưởng", "3 thứ", "3 trưởng", "4 đúng", "4 tăng", "5 giảm", "5 đúng", "6 thứ",
        "6 trưởng", "7 thứ", "7 trưởng", "8 đúng",
    ];

    /// Evenly spread and the same every time.
    fn randoms() -> impl Iterator<Item = f64> {
        let mut seed = 1u64;
        std::iter::repeat_with(move || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 11) as f64 / (1u64 << 53) as f64
        })
    }

    fn at(level: usize) -> Intervals {
        let mut x = Intervals::load(None, 0.0);
        x.start(level, 0.0);
        x
    }

    /// The question of two notes given as step, octave and sign.
    fn ask(level: usize, bass: bool, notes: [(Step, i8, i8); 2]) -> Intervals {
        let mut x = at(level);
        let notes = notes.map(|(step, octave, alter)| {
            let natural = Pitch { step, octave, alter: 0 };
            (natural.diatonic(), alter)
        });
        x.question = Some(Question { bass, notes });
        x
    }

    /// The right answer, found by a miss.
    fn solve(mut x: Intervals) -> String {
        for i in 0..x.options().len() as u32 {
            if x.answer(i, 0.0) {
                break;
            }
        }
        x.options()[x.solution().unwrap() as usize].replace("✓ ", "")
    }

    fn pass(x: &mut Intervals, ms: f64) -> Pass {
        for i in 0..GOAL {
            assert_eq!((x.points(), x.passed()), (i, None));
            assert!(x.answer(x.choice() as u32, ms));
            x.next((i as f64 * 0.618) % 1.0);
        }
        x.passed().unwrap()
    }

    #[test]
    fn every_level_offers_its_answers() {
        assert_eq!(at(0).options(), COUNTED[..5]);
        assert_eq!(at(1).options(), COUNTED);
        assert_eq!(at(2).options(), ["2 thứ", "2 trưởng", "3 thứ", "3 trưởng"]);
        assert_eq!(at(3).options(), ["4 đúng", "4 tăng", "5 giảm", "5 đúng"]);
        assert_eq!(at(4).options(), ["6 thứ", "6 trưởng", "7 thứ", "7 trưởng"]);
        assert_eq!((at(5).options(), at(6).options()), (ALL.map(String::from).to_vec(), ALL.map(String::from).to_vec()));
    }

    #[test]
    fn names_the_interval_of_two_notes() {
        use Step::*;
        let named = |a, b| solve(ask(6, false, [a, b]));
        assert_eq!(named((C, 4, 0), (E, 4, 0)), "3 trưởng");
        assert_eq!(named((D, 4, 0), (F, 4, 0)), "3 thứ");
        assert_eq!(named((F, 4, 0), (B, 4, 0)), "4 tăng");
        assert_eq!(named((B, 4, 0), (F, 5, 0)), "5 giảm");
        assert_eq!(named((F, 4, 0), (B, 4, -1)), "4 đúng");
        assert_eq!(named((F, 4, 1), (A, 4, 0)), "3 thứ");
        assert_eq!(named((E, 4, -1), (D, 5, 0)), "7 trưởng");
        assert_eq!(named((F, 4, 1), (F, 4, 1)), "1 đúng");
        assert_eq!(named((B, 4, -1), (B, 5, -1)), "8 đúng");
        assert_eq!(solve(ask(1, true, [(G, 2, 0), (F, 3, 0)])), "7");
    }

    #[test]
    fn levels_have_the_notes_they_promise() {
        for level in 0..LEVELS.len() {
            let all = questions(level);
            assert_eq!(all.iter().any(|q| q.bass), level > 0, "{level}");
            assert!(all.iter().any(|q| !q.bass));
            for q in all {
                let [low, high] = q.pitches();
                assert!(low.midi() <= high.midi() && high.midi() - low.midi() <= 12, "{q:?}");
                assert_eq!(low.alter != 0 || high.alter != 0, level == 6, "{q:?}");
            }
        }
    }

    #[test]
    fn every_answer_comes_up_as_often_as_the_others() {
        let check = |level| {
            let mut x = at(level);
            let n = x.options().len();
            let mut hits = vec![0; n];
            for random in randoms().take(1000 * n) {
                hits[x.choice()] += 1;
                x.answer(x.choice() as u32, 0.0);
                x.next(random);
                if x.passed().is_some() {
                    x.start(level, random);
                }
            }
            assert!(hits.iter().all(|h| (800..=1200).contains(h)), "{level}: {hits:?}");
        };
        std::thread::scope(|s| (0..LEVELS.len()).for_each(|level| drop(s.spawn(move || check(level)))));
    }

    #[test]
    fn always_giving_the_same_answer_does_not_pass() {
        let check = |level, same| {
            let mut x = at(level);
            for random in randoms().take(2000) {
                if !x.answer(same, 0.0) {
                    x.answer(x.solution().unwrap(), 0.0);
                }
                x.next(random);
                assert!(x.passed().is_none(), "level {level}, answer {same}");
            }
        };
        for level in 0..LEVELS.len() {
            let options = at(level).options().len() as u32;
            std::thread::scope(|s| (0..options).for_each(|same| drop(s.spawn(move || check(level, same)))));
        }
    }

    #[test]
    fn stars_have_their_own_limits_on_the_counting_levels() {
        let stars = |level, ms| pass(&mut at(level), ms).stars;
        for level in [0, 1] {
            assert_eq!([2400.0, 2500.0, 4900.0, 5000.0].map(|ms| stars(level, ms)), ["★★★", "★★☆", "★★☆", "★☆☆"]);
        }
        for level in 2..7 {
            assert_eq!([3900.0, 4000.0, 7900.0, 8000.0].map(|ms| stars(level, ms)), ["★★★", "★★☆", "★★☆", "★☆☆"]);
        }
        let p = pass(&mut at(2), 60_000.0);
        assert_eq!((p.title.as_str(), p.next.as_deref()), ("Qua cấp 3 · Quãng 2 và 3", Some("Cấp 4 · Quãng 4 và 5")));
        assert_eq!((p.mean.as_str(), p.hint.as_deref()), ("Trung bình 24,0 giây mỗi câu", Some("Dưới 8 giây được ★★")));
        assert_eq!(pass(&mut at(0), 3000.0).hint.as_deref(), Some("Dưới 2,5 giây được ★★★"));
    }

    #[test]
    fn a_miss_names_the_interval_and_shows_the_keyboard() {
        let mut x = ask(2, false, [(Step::G, 4, 0), (Step::B, 4, 0)]);
        assert_eq!((x.message().as_str(), x.keyboard()), ("Quãng này là quãng gì?", None));
        assert!(!x.answer(2, 0.0));
        assert_eq!(x.message(), "Chưa đúng, đây là 3 trưởng. Bấm 3 trưởng để tiếp");
        assert_eq!(x.options(), ["2 thứ", "2 trưởng", "✗ 3 thứ", "✓ 3 trưởng"]);
        assert_eq!((x.solution(), x.wrong()), (Some(3), Some(2)));
        assert_eq!(x.keyboard().unwrap().caption, "Sol đến Si: 4 nửa cung");
        assert!(x.answer(3, 0.0));
        assert_eq!(x.message(), "Đúng, 3 trưởng");
        assert!(x.keyboard().is_some()); // does not jump away with the last press
        x.next(0.5);
        assert_eq!(x.keyboard(), None);
        // Right at once: no need for it.
        assert!(x.answer(x.choice() as u32, 0.0));
        assert_eq!((x.keyboard(), x.points()), (None, 1));

        let mut x = ask(0, false, [(Step::G, 4, 0), (Step::B, 4, 0)]);
        assert_eq!((x.message().as_str(), x.counting(), at(2).counting()), ("Hai nốt cách nhau quãng mấy?", true, false));
        x.answer(0, 0.0);
        assert_eq!(x.message(), "Chưa đúng, đây là quãng 3. Bấm 3 để tiếp");
        x.answer(2, 0.0);
        assert_eq!(x.message(), "Đúng, quãng 3");
    }

    #[test]
    fn an_answer_that_is_not_offered_changes_nothing() {
        let mut x = at(2);
        assert!(!x.answer(4, 0.0));
        assert_eq!(x.solution(), None);
    }

    #[test]
    fn the_page_opens_by_itself_only_the_first_time() {
        let mut x = Intervals::load(None, 0.0);
        assert!(x.start(3, 0.0));
        assert!(!x.start(3, 0.0));
        let mut back = Intervals::load(Some(&x.to_stored()), 0.0);
        assert!(!back.start(3, 0.0) && back.start(0, 0.0));
    }

    #[test]
    fn pages_tell_the_truth() {
        for level in 0..LEVELS.len() {
            let guide = at(level).guide();
            assert!((2..=3).contains(&guide.text.matches(['.', '?']).count()), "{}", guide.text);
            let texts: Vec<_> = guide.staff.shapes.iter().filter_map(|s| match s {
                Shape::Text { text, .. } => Some(text.clone()),
                _ => None,
            }).collect();
            assert_eq!(texts.len(), guide.sound.len());
            for (label, [low, high]) in texts.iter().zip(&guide.sound) {
                let (number, semitones) = (high.diatonic() - low.diatonic() + 1, high.midi() - low.midi());
                let name = ALL[[(1, 0), (2, 1), (2, 2), (3, 3), (3, 4), (4, 5), (4, 6), (5, 6), (5, 7), (6, 8),
                    (6, 9), (7, 10), (7, 11), (8, 12)].iter().position(|&p| p == (number, semitones)).unwrap()];
                assert_eq!(label, if level < 2 { &name[..1] } else { name }, "{level}");
            }
        }
        assert_eq!(at(2).guide().keyboard.caption, "Đô đến Mi: 4 nửa cung");
    }

    #[test]
    fn progress_survives_storing_growing_and_junk() {
        let mut x = at(3);
        x.answer(x.choice() as u32, 100.0);
        let back = Intervals::load(Some(&x.to_stored()), 0.0);
        assert_eq!((back.level(), back.points(), back.place().as_str()), (3, 1, "cấp 4/7"));
        // Stored when there were only two levels.
        let few = r#"{"level":1,"levels":[{"points":0,"stars":3,"answers":0,"ms":0},{"points":99,"stars":9,"answers":0,"ms":0}],"seen":[true,true]}"#;
        let x = Intervals::load(Some(few), 0.0);
        assert_eq!((x.rows().len(), x.points(), x.rows()[0].state.as_str()), (7, GOAL - 1, "★★★"));
        for junk in ["junk", "{}", r#"{"level":99,"levels":[],"seen":[]}"#] {
            assert_eq!(Intervals::load(Some(junk), 0.99).points(), 0, "{junk}");
        }
    }

    #[test]
    fn every_question_stays_inside_the_drawing() {
        let mut x = at(0);
        for level in 0..LEVELS.len() {
            x.start(level, 0.0);
            for q in questions(level) {
                x.question = Some(q);
                for s in x.staff().shapes {
                    if let Shape::Fill { y, .. } | Shape::Line { y1: y, .. } = s {
                        assert!((6.0..=STAFF_HEIGHT - 6.0).contains(&y), "{q:?}");
                    }
                }
            }
        }
    }
}
