//! What the exercises made of levels share: points, stars, and which question comes next.

use serde::{Deserialize, Serialize};

/// Points to pass a level: a right answer gives one, a wrong one takes one.
pub const GOAL: u32 = 20;
/// A question answered wrongly comes up this much more until it is answered right.
pub(crate) const MISSED_WEIGHT: f64 = 3.0;

/// Times in ms.
pub(crate) struct Limits {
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
}

/// The level to go on with: the one after `level` if that is just passed.
pub(crate) fn current(level: usize, levels: &[Progress]) -> usize {
    let done = levels[level].stars > 0 && levels[level].points == 0;
    if done { (level + 1).min(levels.len() - 1) } else { level }
}

/// `about` is the title of each level and what is in it.
pub(crate) fn rows(about: &[(&'static str, &'static str)], levels: &[Progress]) -> Vec<LevelRow> {
    let row = |(&(title, about), p): (_, &Progress)| LevelRow { title, about, state: p.state() };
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
