//! Learning to read: one note on a staff at a time, to be named. Eight levels, from five notes
//! to key signatures; any of them may be opened at any time.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::lesson::{Hand, NAMES_VI, Pitch, Step};
use crate::notation::{bottom_line, ledger_lines, step_offset};
use crate::view::{Shape, staff};

/// Points to pass a level: a right answer gives one, a wrong one takes one.
pub const GOAL: u32 = 20;
/// How long to leave a right answer on screen before `next`, in ms.
pub const SHOW_MS: u32 = 700;
/// Mean time per note for two and for three stars, in ms.
const TWO_STARS: f64 = 3000.0;
const THREE_STARS: f64 = 1500.0;
/// A longer answer counts as this, so that one break does not spoil the mean.
const SLOWEST: f64 = 10_000.0;
/// A note named wrongly comes up this much more until it is named right.
const MISSED_WEIGHT: f64 = 3.0;

/// Title and what is in it.
const LEVELS: [(&str, &str); 8] = [
    ("Khoá Sol", "Đô đến Sol, 5 nốt"),
    ("Khoá Fa", "Đô đến Sol, 5 nốt"),
    ("Khoá Sol", "Cả khuông"),
    ("Khoá Fa", "Cả khuông"),
    ("Dòng kẻ phụ", "Cả hai khoá"),
    ("Thăng và giáng", "♯ hoặc ♭ trước nốt"),
    ("Hoá biểu 1–2 dấu", "Sol, Rê, Fa, Si♭ trưởng"),
    ("Hoá biểu 3–4 dấu", "La, Mi, Mi♭, La♭ trưởng"),
];
/// The first level with sharps and flats.
const SIGNS_FROM: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Question {
    bass: bool,
    /// Position of the note, as `Pitch::diatonic`.
    d: i32,
    /// The sign before the note: -1 flat, 0 none, 1 sharp.
    sign: i8,
    /// Sharps of the key signature, or flats when negative.
    key: i8,
}

impl Question {
    fn hand(&self) -> Hand {
        if self.bass { Hand::Left } else { Hand::Right }
    }

    fn name(&self) -> usize {
        self.d.rem_euclid(7) as usize
    }

    fn alter(&self) -> i8 {
        self.sign + key_alter(self.key, self.name())
    }
}

/// What the key signature does to the note of that name.
fn key_alter(key: i8, name: usize) -> i8 {
    // F C G D A E B, by name; flats come in the other way round.
    const SHARPS: [usize; 7] = [3, 0, 4, 1, 5, 2, 6];
    let n = key.unsigned_abs() as usize;
    let hit = if key > 0 { SHARPS[..n].contains(&name) } else { SHARPS[7 - n..].contains(&name) };
    if hit { key.signum() } else { 0 }
}

fn key_name(key: i8) -> &'static str {
    match key {
        1 => "Sol",
        2 => "Rê",
        3 => "La",
        4 => "Mi",
        -1 => "Fa",
        -2 => "Si♭",
        -3 => "Mi♭",
        -4 => "La♭",
        _ => "Đô",
    }
}

/// Every question of a level.
fn questions(level: usize) -> Vec<Question> {
    let at = |hand: Hand, d| Question { bass: hand == Hand::Left, d, sign: 0, key: 0 };
    // C to G, as in the built-in lessons.
    let first = |hand| {
        let c = Pitch { step: Step::C, octave: if hand == Hand::Right { 4 } else { 3 }, alter: 0 }.diatonic();
        (c..=c + 4).map(move |d| at(hand, d))
    };
    // No ledger lines.
    let whole = |hand| (-1..=9).map(move |offset| at(hand, bottom_line(hand) + offset));
    let both = || whole(Hand::Right).chain(whole(Hand::Left));
    let keyed = |keys: [i8; 4]| both().flat_map(move |q| keys.map(|key| Question { key, ..q })).collect();
    match level {
        0 => first(Hand::Right).collect(),
        1 => first(Hand::Left).collect(),
        2 => whole(Hand::Right).collect(),
        3 => whole(Hand::Left).collect(),
        4 => [Hand::Right, Hand::Left]
            .into_iter()
            .flat_map(|hand| (hand.range().0..=hand.range().1).map(move |d| at(hand, d)))
            .filter(|q| !ledger_lines(step_offset(q.hand(), q.d)).is_empty())
            .collect(),
        5 => both()
            .flat_map(|q| [-1, 0, 1].map(|sign| Question { sign, ..q }))
            // Mi♯, Si♯, Đô♭ and Fa♭ are rare and only confuse here.
            .filter(|q| !matches!((q.name(), q.sign), (2 | 6, 1) | (0 | 3, -1)))
            .collect(),
        6 => keyed([1, 2, -1, -2]),
        _ => keyed([3, 4, -3, -4]),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Progress {
    points: u32,
    /// The best so far; 0 until the level is passed.
    stars: u32,
    /// Right answers since the last pass and the time they took.
    answers: u32,
    ms: f64,
}

#[derive(Serialize, Deserialize)]
struct Stored {
    level: usize,
    levels: [Progress; LEVELS.len()],
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Asked,
    /// Named wrongly: the name is given away, and has to be pressed to go on.
    Missed { pressed: u32 },
    Right,
    /// The level is passed.
    Passed,
}

/// A level in the list.
pub struct LevelRow {
    pub title: &'static str,
    pub about: &'static str,
    pub state: String,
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

pub struct Reading {
    level: usize,
    levels: [Progress; LEVELS.len()],
    /// Named wrongly since the level was opened.
    missed: BTreeSet<Question>,
    note: Option<Question>,
    /// The sign chosen for the answer.
    sign: i8,
    state: State,
    /// Stars and mean time of the pass to show after this answer.
    pass: Option<(u32, f64)>,
}

fn title(level: usize) -> String {
    format!("Bậc {} · {}", level + 1, LEVELS[level].0)
}

fn stars(n: u32) -> String {
    (0..3).map(|i| if i < n { '★' } else { '☆' }).collect()
}

fn signed(name: usize, alter: i8) -> String {
    let sign = match alter {
        1 => "♯",
        -1 => "♭",
        _ => "",
    };
    format!("{}{sign}", NAMES_VI[name])
}

impl Reading {
    /// `stored` is what `to_stored` returned earlier; anything else is a fresh start. Every
    /// `random` here is in `0.0..1.0`.
    pub fn load(stored: Option<&str>, random: f64) -> Reading {
        let stored = stored.and_then(|s| serde_json::from_str(s).ok());
        let Stored { level, mut levels } = stored.unwrap_or(Stored { level: 0, levels: Default::default() });
        for p in &mut levels {
            p.points = p.points.min(GOAL - 1);
            p.stars = p.stars.min(3);
        }
        let mut out = Reading {
            level: 0,
            levels,
            missed: BTreeSet::new(),
            note: None,
            sign: 0,
            state: State::Asked,
            pass: None,
        };
        out.start(level, random);
        out
    }

    pub fn to_stored(&self) -> String {
        let stored = Stored { level: self.level, levels: self.levels };
        serde_json::to_string(&stored).expect("numbers always serialize")
    }

    /// Opens a level, where it was left.
    pub fn start(&mut self, level: usize, random: f64) {
        self.level = level.min(LEVELS.len() - 1);
        self.missed.clear();
        self.pass = None;
        self.ask(random);
    }

    pub fn level(&self) -> usize {
        self.level
    }

    /// The level to go on with: the one after a level just passed.
    pub fn current(&self) -> usize {
        let p = self.levels[self.level];
        let done = p.stars > 0 && p.points == 0;
        if done { (self.level + 1).min(LEVELS.len() - 1) } else { self.level }
    }

    pub fn summary(&self) -> String {
        format!("Đang ở bậc {}/{}", self.current() + 1, LEVELS.len())
    }

    pub fn rows(&self) -> Vec<LevelRow> {
        let state = |p: &Progress| match (p.stars, p.points) {
            (0, 0) => "Chưa học".into(),
            (0, n) => format!("Đang học {n}/{GOAL}"),
            (s, 0) => stars(s),
            (s, n) => format!("{} {n}/{GOAL}", stars(s)),
        };
        let row = |(&(title, about), p)| LevelRow { title, about, state: state(p) };
        LEVELS.iter().zip(&self.levels).map(row).collect()
    }

    pub fn title(&self) -> String {
        title(self.level)
    }

    pub fn points(&self) -> u32 {
        // A full bar while the answer that passed the level is on screen.
        if self.pass.is_some() { GOAL } else { self.levels[self.level].points }
    }

    fn note(&self) -> Question {
        self.note.expect("asked on load")
    }

    /// Any question but the last one.
    fn ask(&mut self, random: f64) {
        let all = questions(self.level);
        // Under a key signature most notes are plain: without this, not looking at it would do.
        let altered = all.iter().filter(|q| q.key != 0 && q.alter() != 0).count();
        let boost = if altered == 0 { 1.0 } else { (all.len() - altered) as f64 / altered as f64 };
        let weigh = |q: &Question| {
            let key = if q.key != 0 && q.alter() != 0 { boost } else { 1.0 };
            key * if self.missed.contains(q) { MISSED_WEIGHT } else { 1.0 }
        };
        let weighted: Vec<_> =
            all.iter().filter(|q| Some(**q) != self.note).map(|q| (*q, weigh(q))).collect();
        let mut left = random * weighted.iter().map(|(_, w)| w).sum::<f64>();
        let picked = weighted.iter().find(|(_, w)| {
            left -= w;
            left < 0.0
        });
        self.note = picked.or(weighted.last()).map(|&(q, _)| q);
        self.sign = 0;
        self.state = State::Asked;
    }

    /// The sign the answer will have; `None` on the levels without signs.
    pub fn sign(&self) -> Option<i8> {
        (self.level >= SIGNS_FROM).then_some(self.sign)
    }

    pub fn choose_sign(&mut self, sign: i8) {
        // After a miss the right one stays.
        if self.level >= SIGNS_FROM && self.state == State::Asked {
            self.sign = sign.clamp(-1, 1);
        }
    }

    /// `name` counts from C = 0; `ms` is how long the note has been on screen.
    /// Whether the note is right now. After that, answers do nothing until `next`.
    pub fn answer(&mut self, name: u32, ms: f64) -> bool {
        let q = self.note();
        let right = name as usize == q.name() && self.sign == q.alter();
        let p = &mut self.levels[self.level];
        match self.state {
            State::Right | State::Passed => return true,
            State::Missed { .. } if right => self.state = State::Right,
            State::Missed { .. } => self.state = State::Missed { pressed: name },
            State::Asked if right => {
                self.state = State::Right;
                self.missed.remove(&q);
                p.points += 1;
                p.answers += 1;
                p.ms += ms.clamp(0.0, SLOWEST);
                if p.points >= GOAL {
                    let mean = p.ms / p.answers as f64;
                    let stars = 1 + (mean < TWO_STARS) as u32 + (mean < THREE_STARS) as u32;
                    self.pass = Some((stars, mean));
                    *p = Progress { stars: stars.max(p.stars), ..Default::default() };
                }
            }
            State::Asked => {
                self.state = State::Missed { pressed: name };
                self.missed.insert(q);
                p.points = p.points.saturating_sub(1);
                self.sign = q.alter();
            }
        }
        right
    }

    /// The next note once this one is right, or `passed`.
    pub fn next(&mut self, random: f64) {
        if self.is_right() {
            if self.pass.is_some() {
                self.state = State::Passed;
            } else {
                self.ask(random);
            }
        }
    }

    /// Whether the note was named right, so that it is time for `next`.
    pub fn is_right(&self) -> bool {
        self.state == State::Right
    }

    /// The level was passed: there is no question until `start`.
    pub fn passed(&self) -> Option<Pass> {
        let (n, mean) = self.pass.filter(|_| self.state == State::Passed)?;
        Some(Pass {
            title: format!("Qua {}", title(self.level).replacen('B', "b", 1)),
            stars: stars(n),
            mean: format!("Trung bình {:.1} giây mỗi nốt", mean / 1000.0).replace('.', ","),
            hint: match n {
                1 => Some(format!("Dưới 3 giây được {}", "★★")),
                2 => Some(format!("Dưới 1,5 giây được {}", "★★★")),
                _ => None,
            },
            next: (self.level + 1 < LEVELS.len()).then(|| title(self.level + 1)),
        })
    }

    /// The name to point out, once there was an answer.
    pub fn solution(&self) -> Option<u32> {
        (self.state != State::Asked).then(|| self.note().name() as u32)
    }

    /// The wrong name pressed last, unless only its sign was wrong.
    pub fn wrong(&self) -> Option<u32> {
        match self.state {
            State::Missed { pressed } => Some(pressed).filter(|&p| Some(p) != self.solution()),
            _ => None,
        }
    }

    /// What the seven buttons say, from C.
    pub fn names(&self) -> Vec<String> {
        let label = |name: usize| {
            let mark = match Some(name as u32) {
                n if n == self.solution() => "✓ ",
                n if n == self.wrong() => "✗ ",
                _ => "",
            };
            format!("{mark}{}", signed(name, self.sign))
        };
        (0..7).map(label).collect()
    }

    pub fn pitch(&self) -> Pitch {
        let q = self.note();
        Pitch::from_diatonic(q.d, q.alter())
    }

    pub fn message(&self) -> String {
        let q = self.note();
        let name = signed(q.name(), q.alter());
        match self.state {
            State::Asked if q.key != 0 => format!("{} trưởng. Nốt này tên gì?", key_name(q.key)),
            State::Asked => "Nốt này tên gì?".into(),
            State::Missed { .. } => format!("Chưa đúng, đây là {name}. Bấm {name} để tiếp"),
            State::Right | State::Passed => format!("Đúng, {name}"),
        }
    }

    /// The staff with the note on it.
    pub fn shapes(&self) -> Vec<Shape> {
        let q = self.note();
        let offset = step_offset(q.hand(), q.d);
        staff(q.hand(), offset, &ledger_lines(offset), q.key, q.sign)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Names the note right.
    fn name(r: &mut Reading, ms: f64) {
        r.choose_sign(r.note().alter());
        assert!(r.answer(r.note().name() as u32, ms));
    }

    fn pass(r: &mut Reading, ms: f64) -> Pass {
        for i in 0..GOAL {
            assert_eq!((r.points(), r.passed()), (i, None));
            name(r, ms);
            r.next((i as f64 * 0.618) % 1.0);
        }
        r.passed().unwrap()
    }

    #[test]
    fn twenty_points_pass_a_level() {
        let mut r = Reading::load(None, 0.0);
        assert_eq!(r.summary(), "Đang ở bậc 1/8");
        let p = pass(&mut r, 2400.0);
        assert_eq!((p.title.as_str(), p.stars.as_str()), ("Qua bậc 1 · Khoá Sol", "★★☆"));
        assert_eq!(p.mean, "Trung bình 2,4 giây mỗi nốt");
        assert_eq!(p.hint.as_deref(), Some("Dưới 1,5 giây được ★★★"));
        assert_eq!(p.next.as_deref(), Some("Bậc 2 · Khoá Fa"));
        assert_eq!((r.summary().as_str(), r.rows()[0].state.as_str()), ("Đang ở bậc 2/8", "★★☆"));
        // A slower pass does not take a star away.
        r.start(0, 0.0);
        assert_eq!(pass(&mut r, 60_000.0).stars, "★☆☆");
        assert_eq!(r.rows()[0].state, "★★☆");
        r.start(7, 0.0);
        let p = pass(&mut r, 1000.0);
        assert_eq!((p.hint, p.next, r.current()), (None, None, 7));
    }

    #[test]
    fn a_miss_gives_the_name_away_and_costs_one_point() {
        let mut r = Reading::load(None, 0.0);
        name(&mut r, 100.0);
        r.next(0.0);
        name(&mut r, 100.0);
        r.next(0.0);
        let q = r.note();
        assert_eq!((q.name(), r.solution(), r.points()), (0, None, 2));
        assert!(!r.answer(1, 100.0));
        r.next(0.5); // not yet
        assert_eq!((r.note(), r.solution(), r.wrong(), r.points()), (q, Some(0), Some(1), 1));
        assert_eq!(r.message(), "Chưa đúng, đây là Đô. Bấm Đô để tiếp");
        assert_eq!(r.names()[..3], ["✓ Đô", "✗ Rê", "Mi"]);
        assert!(!r.answer(2, 100.0));
        assert_eq!((r.wrong(), r.points()), (Some(2), 1)); // costs nothing more
        assert!(r.answer(0, 100.0));
        assert_eq!((r.points(), r.message().as_str()), (1, "Đúng, Đô"));
        assert!(r.answer(1, 100.0)); // ignored
        assert!(r.is_right());
    }

    #[test]
    fn the_key_signature_counts_and_the_sign_must_match() {
        let mut r = Reading::load(None, 0.0);
        r.choose_sign(1);
        assert_eq!(r.sign(), None);
        r.start(6, 0.0);
        // F4 in D major.
        r.note = Some(Question { bass: false, d: 31, sign: 0, key: 2 });
        assert_eq!(r.message(), "Rê trưởng. Nốt này tên gì?");
        assert!(!r.answer(3, 100.0));
        // The sign is given away too, and only the name is left to press.
        r.choose_sign(-1);
        assert_eq!((r.sign(), r.solution(), r.wrong()), (Some(1), Some(3), None));
        assert_eq!(r.names()[3], "✓ Fa♯");
        assert!(r.answer(3, 100.0));
        assert_eq!(r.pitch().name_vi(), "Fa♯4");
        r.next(0.0);
        assert_eq!(r.sign(), Some(0));
        let altered = |key| (0..7).filter(|&n| key_alter(key, n) != 0).map(|n| NAMES_VI[n]).collect::<Vec<_>>();
        assert_eq!((altered(2), altered(-2)), (vec!["Đô", "Fa"], vec!["Mi", "Si"]));
        assert_eq!(altered(4), ["Đô", "Rê", "Fa", "Sol"]);
        assert_eq!(altered(-4), ["Rê", "Mi", "La", "Si"]);
    }

    #[test]
    fn half_the_notes_under_a_key_signature_are_altered() {
        for level in [6, 7] {
            let mut r = Reading::load(None, 0.0);
            r.start(level, 0.0);
            let hits = (0..1000).filter(|i| {
                r.note = None;
                r.ask(*i as f64 / 1000.0);
                r.note().alter() != 0
            });
            assert!((480..=520).contains(&hits.count()));
        }
    }

    #[test]
    fn a_missed_note_comes_up_more() {
        let mut r = Reading::load(None, 0.0);
        let missed = r.note();
        r.answer(6, 100.0);
        let hits = (0..700).filter(|i| {
            r.note = None;
            r.ask(*i as f64 / 700.0);
            r.note() == missed
        });
        assert!((299..=301).contains(&hits.count())); // 3 of the 7 shares
    }

    #[test]
    fn survives_storing_and_junk() {
        let mut r = Reading::load(None, 0.3);
        r.start(3, 0.3);
        name(&mut r, 100.0);
        let back = Reading::load(Some(&r.to_stored()), 0.0);
        assert_eq!((back.level, back.levels), (3, r.levels));
        // The second is what earlier versions kept.
        let p = r#"{"points":99,"stars":9,"answers":0,"ms":0}"#;
        let wild = format!(r#"{{"level":99,"levels":[{}]}}"#, [p; 8].join(","));
        for junk in ["junk", r#"{"only":null,"streaks":[{"28":1},{}]}"#, &wild] {
            let mut r = Reading::load(Some(junk), 0.99);
            assert!(r.level < 8 && r.points() < GOAL && r.rows().len() == 8, "{junk}");
            name(&mut r, 100.0);
        }
    }

    #[test]
    fn every_note_stays_inside_the_drawing() {
        let mut r = Reading::load(None, 0.0);
        for (level, count) in [5, 5, 11, 11, 12, 54, 88, 88].into_iter().enumerate() {
            let all = questions(level);
            assert_eq!(all.len(), count, "{level}");
            for q in all {
                r.note = Some(q);
                for s in r.shapes() {
                    if let Shape::Fill { y, .. } | Shape::Line { y1: y, .. } = s {
                        assert!((6.0..=crate::view::STAFF_HEIGHT - 6.0).contains(&y), "{q:?}");
                    }
                }
            }
        }
    }
}
