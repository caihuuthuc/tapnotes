//! What the exercises made of levels share: points, stars, and which question comes next.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// Points to pass a level: a right answer gives one, a wrong one takes one.
pub const GOAL: u32 = 20;
/// A question answered wrongly comes up this much more until it is answered right.
pub(crate) const MISSED_WEIGHT: f64 = 3.0;

/// Times in ms.
pub struct Limits {
    /// The mean must be under these for two and for three stars.
    pub two: f64,
    pub three: f64,
    /// A longer answer counts as this, so that one break does not spoil the mean.
    pub slowest: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Progress {
    pub points: u32,
    /// The best so far; 0 until the level is passed.
    pub stars: u32,
    /// Right answers since the last pass and the time they took.
    answers: u32,
    ms: f64,
}

impl Progress {
    /// Puts right what a stored one may have wrong.
    pub fn checked(self) -> Progress {
        Progress { points: self.points.min(GOAL - 1), stars: self.stars.min(3), ..self }
    }

    fn state(&self) -> String {
        match (self.stars, self.points) {
            (0, 0) => "Chưa học".into(),
            (0, n) => format!("Đang học {n}/{GOAL}"),
            (s, 0) => stars(s),
            (s, n) => format!("{} {n}/{GOAL}", stars(s)),
        }
    }

    /// Stars and mean time, when this answer passes the level.
    pub fn right(&mut self, ms: f64, limits: &Limits) -> Option<(u32, f64)> {
        self.points += 1;
        self.answers += 1;
        self.ms += ms.clamp(0.0, limits.slowest);
        if self.points < GOAL {
            return None;
        }
        let mean = self.ms / self.answers as f64;
        let stars = 1 + (mean < limits.two) as u32 + (mean < limits.three) as u32;
        *self = Progress { stars: stars.max(self.stars), ..Default::default() };
        Some((stars, mean))
    }

    pub fn wrong(&mut self) {
        self.points = self.points.saturating_sub(1);
    }
}

/// A level in the list.
pub struct LevelRow {
    pub title: &'static str,
    pub about: &'static str,
    pub state: String,
    /// "7/20"; `None` without points.
    pub points: Option<String>,
    /// One star is enough.
    pub passed: bool,
}

/// The level to go on with: the one after `level` if that is just passed.
pub(crate) fn current(level: usize, levels: &[Progress]) -> usize {
    let done = levels[level].stars > 0 && levels[level].points == 0;
    if done { (level + 1).min(levels.len() - 1) } else { level }
}

/// `about` is the title of each level and what is in it.
pub(crate) fn rows(about: &[(&'static str, &'static str)], levels: &[Progress]) -> Vec<LevelRow> {
    let row = |(&(title, about), p): (_, &Progress)| LevelRow {
        title,
        about,
        state: p.state(),
        points: (p.points > 0).then(|| format!("{}/{GOAL}", p.points)),
        passed: p.stars > 0,
    };
    about.iter().zip(levels).map(row).collect()
}

/// What to show for a level just passed.
#[derive(Clone, Debug, PartialEq)]
pub struct Pass {
    pub title: String,
    pub stars: String,
    pub mean: String,
    /// How to get one more star.
    pub hint: Option<String>,
    /// The title of the level after this one.
    pub next: Option<String>,
}

impl Pass {
    /// `names` are those of all levels, `unit` is what one question asks about.
    pub(crate) fn new(level: usize, names: &[&str], (n, mean): (u32, f64), limits: &Limits, unit: &str) -> Pass {
        let hint = |ms: f64, n| Some(format!("Dưới {} giây được {}", ms / 1000.0, "★".repeat(n)).replace('.', ","));
        Pass {
            title: format!("Qua cấp {} · {}", level + 1, names[level]),
            stars: stars(n),
            mean: format!("Trung bình {:.1} giây mỗi {unit}", mean / 1000.0).replace('.', ","),
            hint: match n {
                1 => hint(limits.two, 2),
                2 => hint(limits.three, 3),
                _ => None,
            },
            next: names.get(level + 1).map(|name| title(level + 1, name)),
        }
    }
}

pub(crate) fn title(level: usize, name: &str) -> String {
    format!("Cấp {} · {name}", level + 1)
}

fn stars(n: u32) -> String {
    (0..3).map(|i| if i < n { '★' } else { '☆' }).collect()
}

/// One of `weighted`, each as likely as its weight says. `random` is in `0.0..1.0`.
pub(crate) fn pick<Q: Copy>(weighted: &[(Q, f64)], random: f64) -> Option<Q> {
    let mut left = random * weighted.iter().map(|(_, w)| w).sum::<f64>();
    let picked = weighted.iter().find(|(_, w)| {
        left -= w;
        left < 0.0
    });
    picked.or(weighted.last()).map(|&(q, _)| q)
}

/// What an exercise with one button per answer asks.
pub trait Question: Copy + Ord {
    /// Title of each level and what is in it.
    const LEVELS: &'static [(&'static str, &'static str)];

    /// For the mean time per question.
    fn limits(level: usize) -> Limits;

    /// What is asked about, in "Trung bình 2,4 giây mỗi câu".
    const UNIT: &'static str = "câu";

    /// Every question of a level with its answer. Each answer has at least one.
    fn all(level: usize) -> Vec<(Self, usize)>;

    /// How many answers can be given, where `all` are the questions of the level.
    fn answers(all: &[(Self, usize)]) -> usize {
        all.iter().map(|a| a.1 + 1).max().unwrap_or(0)
    }

    /// How often each of `asked` comes up. Some answers have few questions: all answers together get
    /// the same share each.
    fn shares(asked: &[(Self, usize)]) -> Vec<f64> {
        let mut counts = vec![0; Self::answers(asked)];
        asked.iter().for_each(|&(_, c)| counts[c] += 1);
        asked.iter().map(|&(_, c)| 1.0 / counts[c] as f64).collect()
    }
}

#[derive(Default, Serialize, Deserialize)]
struct Stored {
    level: usize,
    /// As many as there were levels when it was stored.
    levels: Vec<Progress>,
    /// Whether the page of the level was opened; earlier versions had no pages.
    #[serde(default)]
    seen: Vec<bool>,
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Asked,
    /// Answered wrongly: the answer is given away, and has to be pressed to go on.
    Missed,
    Right,
    /// The level is passed.
    Passed,
}

/// The course of such an exercise: the questions asked, the answers and the levels passed. Each kind
/// of question has a module that names its exercise and adds what to show and to hear.
pub struct Exercise<Q> {
    level: usize,
    levels: Vec<Progress>,
    seen: Vec<bool>,
    /// Every question of the level with its answer.
    all: Vec<(Q, usize)>,
    /// Answered wrongly since the level was opened.
    missed: BTreeSet<Q>,
    asked: Option<(Q, usize)>,
    state: State,
    /// The last wrong answer to this question.
    chosen: Option<usize>,
    /// Stars and mean time of the pass to show after this answer.
    pass: Option<(u32, f64)>,
}

impl<Q: Question> Exercise<Q> {
    /// `stored` is what `to_stored` returned earlier; anything else is a fresh start. Every
    /// `random` here is in `0.0..1.0`.
    pub fn load(stored: Option<&str>, random: f64) -> Exercise<Q> {
        let mut stored: Stored = stored.and_then(|s| serde_json::from_str(s).ok()).unwrap_or_default();
        stored.levels.resize(Q::LEVELS.len(), Progress::default());
        stored.seen.resize(Q::LEVELS.len(), false);
        let mut out = Exercise {
            level: 0,
            levels: stored.levels.into_iter().map(Progress::checked).collect(),
            seen: stored.seen,
            all: Vec::new(),
            missed: BTreeSet::new(),
            asked: None,
            state: State::Asked,
            chosen: None,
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
        self.level = level.min(Q::LEVELS.len() - 1);
        self.all = Q::all(self.level);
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
        current(self.level, &self.levels)
    }

    /// Where the learner is: "cấp 3/7".
    pub fn place(&self) -> String {
        format!("cấp {}/{}", self.current() + 1, Q::LEVELS.len())
    }

    pub fn rows(&self) -> Vec<LevelRow> {
        rows(Q::LEVELS, &self.levels)
    }

    pub fn title(&self) -> String {
        title(self.level, Q::LEVELS[self.level].0)
    }

    pub fn points(&self) -> u32 {
        // A full bar while the answer that passed the level is on screen.
        if self.pass.is_some() { GOAL } else { self.levels[self.level].points }
    }

    pub(crate) fn question(&self) -> Q {
        self.asked.expect("asked on load").0
    }

    /// The right answer.
    pub(crate) fn choice(&self) -> usize {
        self.asked.expect("asked on load").1
    }

    /// Any question but the last one.
    fn ask(&mut self, random: f64) {
        let last = self.asked.map(|a| a.0);
        let others: Vec<_> = self.all.iter().copied().filter(|a| Some(a.0) != last).collect();
        let weigh = |(a, share): (&(Q, usize), f64)| {
            (*a, share * if self.missed.contains(&a.0) { MISSED_WEIGHT } else { 1.0 })
        };
        let weighted: Vec<_> = others.iter().zip(Q::shares(&others)).map(weigh).collect();
        self.asked = pick(&weighted, random);
        self.state = State::Asked;
        self.chosen = None;
    }

    /// `choice` counts the buttons; `ms` is how long the learner took. Whether the answer is right
    /// now. After that, answers do nothing until `next`.
    pub fn answer(&mut self, choice: u32, ms: f64) -> bool {
        let (question, right) = (self.question(), choice as usize == self.choice());
        let offered = (choice as usize) < Q::answers(&self.all);
        let p = &mut self.levels[self.level];
        match self.state {
            State::Right | State::Passed => return true,
            _ if !offered => {}
            State::Missed if right => self.state = State::Right,
            State::Missed => self.chosen = Some(choice as usize),
            State::Asked if right => {
                self.state = State::Right;
                self.pass = p.right(ms, &Q::limits(self.level));
                self.missed.remove(&question);
            }
            State::Asked => {
                self.state = State::Missed;
                self.chosen = Some(choice as usize);
                p.wrong();
                self.missed.insert(question);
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

    /// Whether the answer was given right, so that it is time for `next`.
    pub fn is_right(&self) -> bool {
        self.state == State::Right
    }

    /// The level was passed: there is no question until `start`.
    pub fn passed(&self) -> Option<Pass> {
        let pass = self.pass.filter(|_| self.state == State::Passed)?;
        let names: Vec<_> = Q::LEVELS.iter().map(|l| l.0).collect();
        Some(Pass::new(self.level, &names, pass, &Q::limits(self.level), Q::UNIT))
    }

    /// The button to point out, once there was an answer.
    pub fn solution(&self) -> Option<u32> {
        (self.state != State::Asked).then(|| self.choice() as u32)
    }

    /// The wrong button pressed last.
    pub fn wrong(&self) -> Option<u32> {
        self.chosen.filter(|_| self.state == State::Missed).map(|c| c as u32)
    }

    /// The last wrong answer to this question, also once the right one was given.
    pub(crate) fn chosen(&self) -> Option<usize> {
        self.chosen
    }

    /// There was an answer, and the first one was wrong.
    pub(crate) fn was_missed(&self) -> bool {
        self.state != State::Asked && self.missed.contains(&self.question())
    }

    /// What the buttons called `names` say.
    pub(crate) fn labels(&self, names: &[&str]) -> Vec<String> {
        let label = |(i, name)| {
            let mark = match Some(i as u32) {
                n if n == self.solution() => "✓ ",
                n if n == self.wrong() => "✗ ",
                _ => "",
            };
            format!("{mark}{name}")
        };
        names.iter().enumerate().map(label).collect()
    }
}

#[cfg(test)]
impl<Q: Question> Exercise<Q> {
    /// Asks this, wherever the open level has it from.
    pub(crate) fn ask_for(&mut self, question: Q, choice: usize) {
        self.asked = Some((question, choice));
        self.state = State::Asked;
        self.chosen = None;
    }

    /// Asks any question, the last one too.
    pub(crate) fn ask_anew(&mut self, random: f64) {
        self.asked = None;
        self.ask(random);
    }
}

/// Evenly spread and the same every time.
#[cfg(test)]
pub(crate) fn randoms() -> impl Iterator<Item = f64> {
    let mut seed = 1u64;
    std::iter::repeat_with(move || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 11) as f64 / (1u64 << 53) as f64
    })
}
