//! Chord shapes: a chord diagram to name, and a chord to pick the diagram of. Seven levels, a group of chords more at a
//! time; any of them may be opened at any time.

use super::places::Guide;
use super::{ChordShape, SHAPES, sounding};
use crate::keys::Sound;
use crate::level::{self, Exercise, Limits};
use crate::view::{Drawing, diagram, diagram_under};

/// Title and what is in it.
const LEVELS: [(&str, &str); 7] = [
    ("Bốn thế đầu tiên", "Em, E, Am, A"),
    ("Bốn thế tiếp theo", "C, G, D, Dm"),
    ("Tám hợp âm mở", "Trưởng và thứ"),
    ("Hợp âm bảy", "E7, A7, D7, G7, B7, C7"),
    ("Fa và chặn", "F, Fm, B♭, Bm"),
    ("Chặn dời đi", "Cùng một thế, nhiều hợp âm"),
    ("Tất cả", "Mọi thế đã học"),
];
/// Diagrams to pick from.
const OFFERED: usize = 4;

/// The names of the shapes of a level, in `SHAPES`.
fn names(level: usize) -> Vec<&'static str> {
    match level {
        0 => vec!["Em", "E", "Am", "A"],
        1 => vec!["C", "G", "D", "Dm"],
        2 => [names(0), names(1)].concat(),
        3 => vec!["E7", "A7", "D7", "G7", "B7", "C7"],
        4 => vec!["F (4 dây)", "F", "Fm", "Bb", "Bm"],
        5 => vec!["F", "Fm", "G (chặn)", "A (chặn)", "Bb", "Bm", "C (chặn)"],
        _ => SHAPES.iter().map(|s| s.0).collect(),
    }
}

/// What the buttons of a level say: each chord once, also where it has two shapes.
fn symbols(level: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for symbol in names(level).into_iter().map(|n| ChordShape::named(n).symbol()) {
        if !out.contains(&symbol) {
            out.push(symbol);
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Question {
    level: usize,
    /// In `names` of the level.
    shape: usize,
    /// Where its diagram stands among those to pick from; `None` when the diagram is to be named.
    picked_at: Option<usize>,
}

impl Question {
    fn shape(self) -> ChordShape {
        ChordShape::named(names(self.level)[self.shape])
    }

    /// The shapes to pick from: the one asked for and three of other chords, not always the same.
    fn offered(self, at: usize) -> Vec<ChordShape> {
        let own = self.shape();
        let mut others: Vec<ChordShape> =
            names(self.level).into_iter().map(ChordShape::named).filter(|s| s.symbol() != own.symbol()).collect();
        let from = (self.shape + at * (OFFERED - 1)) % others.len();
        others.rotate_left(from);
        others.truncate(OFFERED - 1);
        others.insert(at, own);
        others
    }
}

impl level::Question for Question {
    const LEVELS: &'static [(&'static str, &'static str)] = &LEVELS;

    fn limits(_: usize) -> Limits {
        Limits { two: 5000.0, three: 2500.0, slowest: 15_000.0 }
    }

    fn all(level: usize) -> Vec<(Question, usize)> {
        let symbols = symbols(level);
        let mut out = Vec::new();
        for shape in 0..names(level).len() {
            let q = Question { level, shape, picked_at: None };
            let name = symbols.iter().position(|s| *s == q.shape().symbol()).expect("every chord has a button");
            out.push((q, name));
            out.extend((0..OFFERED).map(|at| (Question { picked_at: Some(at), ..q }, at)));
        }
        out
    }

    /// Naming and picking come up equally often, and so does each shape.
    fn shares(asked: &[(Question, usize)]) -> Vec<f64> {
        asked.iter().map(|a| if a.0.picked_at.is_some() { 1.0 / OFFERED as f64 } else { 1.0 }).collect()
    }
}

/// Struck together, to be plucked.
pub(crate) fn strummed(shapes: &[ChordShape]) -> Sound {
    let notes = (0..).zip(shapes).flat_map(|(i, s)| s.notes.iter().map(move |n| (i, sounding(n.0.written()))));
    Sound { notes: notes.collect(), secs: 1.2 }
}

/// The diagram without the name it is asked for.
fn nameless(shape: &ChordShape) -> Drawing {
    diagram_under(shape, String::new())
}

fn guide(level: usize) -> Guide {
    let (shown, text): (&[&str], _) = match level {
        0 => (
            &["Em", "E", "Am", "A"],
            "Hình thế bấm vẽ cần đàn dựng đứng: dây 6 bên trái, dây 1 bên phải. \
             Số trong ô là ngón tay, vòng tròn trống là dây buông, dấu × là dây không gảy. \
             Bớt một ngón ở E thì thành Em: chữ m là hợp âm thứ.",
        ),
        1 => (
            &["C", "G", "D", "Dm"],
            "C bắt đầu từ dây 5, D và Dm từ dây 4, còn G gảy cả sáu dây. \
             Nhìn số dấu × bên trái là biết hợp âm có dây trầm nào. \
             D và Dm chỉ khác nhau ở dây 1: ngăn 2 là D, ngăn 1 là Dm.",
        ),
        2 => (
            &["E", "Am", "C", "D"],
            "Tám hợp âm này đủ đệm rất nhiều bài hát. \
             E và Am có cùng hình tay, chỉ dời sang một dây. \
             Am và C có chung hai ngón, chỉ ngón 3 đổi chỗ.",
        ),
        3 => (
            &["E7", "A7", "D7", "G7"],
            "Hợp âm bảy là hợp âm trưởng thêm một nốt, nghe như muốn đi tiếp. \
             E7 và A7 là E và A bớt một ngón. \
             D7 là hình tam giác ngược của D, G7 bấm dây 1 ở ngăn 1 thay vì ngăn 3.",
        ),
        4 => (
            &["F (4 dây)", "F", "Bb", "Bm"],
            "Chặn là một ngón đè nhiều dây cùng lúc, trên hình là một vạch ngang. \
             F đầy đủ là hình của E đặt sau ngón chặn ở ngăn 1. \
             B♭ là hình của A, còn Bm là hình của Am, cả hai chặn từ dây 5.",
        ),
        5 => (
            &["F", "G (chặn)", "A (chặn)", "C (chặn)"],
            "Thế chặn không có dây buông nên dời đi đâu cũng được. \
             Số bên phải hình là ngăn đang chặn: hình của F ở ngăn 3 là G, ở ngăn 5 là A. \
             Hình của B♭ ở ngăn 3 là C. Nhìn hình rồi nhìn số ngăn.",
        ),
        _ => (
            &["G", "G (chặn)", "B7", "Fm"],
            "Ở đây có mọi thế đã học. Một hợp âm có thể có hai thế bấm, như G, và cả hai đều đúng tên. \
             Đọc hình từ trái sang phải: dây trầm nhất được gảy cho biết nốt gốc.",
        ),
    };
    let shapes: Vec<ChordShape> = shown.iter().map(|n| ChordShape::named(n)).collect();
    Guide { drawings: shapes.iter().map(diagram).collect(), text, sound: strummed(&shapes) }
}

pub type ChordShapes = Exercise<Question>;

impl ChordShapes {
    pub fn guide(&self) -> Guide {
        guide(self.level())
    }

    /// The diagram to name; `None` when one is to be picked.
    pub fn diagram(&self) -> Option<Drawing> {
        let q = self.question();
        q.picked_at.is_none().then(|| if self.solution().is_some() { diagram(&q.shape()) } else { nameless(&q.shape()) })
    }

    /// The diagrams to pick from, with their names once there was an answer.
    pub fn diagrams(&self) -> Vec<Drawing> {
        let q = self.question();
        let draw = if self.solution().is_some() { diagram } else { nameless };
        q.picked_at.map_or(Vec::new(), |at| q.offered(at).iter().map(draw).collect())
    }

    /// What the buttons say: the chords, or how the strings of each diagram are held.
    pub fn options(&self) -> Vec<String> {
        let q = self.question();
        let names: Vec<String> = match q.picked_at {
            None => symbols(q.level),
            Some(at) => q.offered(at).iter().map(ChordShape::strings).collect(),
        };
        self.labels(&names.iter().map(String::as_str).collect::<Vec<_>>())
    }

    pub fn message(&self) -> String {
        let q = self.question();
        let name = q.shape().symbol();
        match (q.picked_at, self.solution().is_some(), self.wrong().is_some()) {
            (None, false, _) => "Đây là hợp âm gì?".into(),
            (Some(_), false, _) => format!("Đâu là thế bấm của {name}?"),
            (_, true, false) => format!("Đúng, {name}"),
            (None, true, true) => format!("Chưa đúng, đây là {name}. Bấm {name} để tiếp"),
            (Some(_), true, true) => format!("Chưa đúng. Bấm hình của {name} để tiếp"),
        }
    }

    /// What to hear after an answer: the chord strummed, to be plucked.
    pub fn sound(&self) -> Sound {
        strummed(&[self.question().shape()])
    }
}

/// A picture for the exercise.
pub fn picture() -> Drawing {
    diagram(&ChordShape::named("C"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Question as _;
    use crate::view::Shape;

    fn asked(level: usize, name: &str, picked_at: Option<usize>) -> ChordShapes {
        let mut x = ChordShapes::load(None, 0.0);
        x.start(level, 0.0);
        let wanted = |q: &Question| names(level)[q.shape] == name && q.picked_at == picked_at;
        let (q, choice) = Question::all(level).into_iter().find(|a| wanted(&a.0)).unwrap();
        x.ask_for(q, choice);
        x
    }

    fn says(d: &Drawing, name: &str) -> bool {
        d.shapes.iter().any(|s| matches!(s, Shape::Text { text, .. } if text == name))
    }

    #[test]
    fn one_diagram_of_four_is_right_and_the_others_are_of_other_chords() {
        for level in 0..LEVELS.len() {
            for (q, choice) in Question::all(level) {
                let Some(at) = q.picked_at else { continue };
                let offered = q.offered(at);
                assert_eq!((offered.len(), choice), (OFFERED, at));
                let right: Vec<usize> = (0..OFFERED).filter(|&i| offered[i].symbol() == q.shape().symbol()).collect();
                assert_eq!(right, [at], "{level} {q:?}");
                assert!((0..OFFERED).all(|i| !offered[..i].contains(&offered[i])));
            }
        }
    }

    #[test]
    fn a_diagram_is_named_and_hides_its_name_until_the_answer() {
        let mut x = asked(0, "Am", None);
        assert_eq!(x.options(), ["Em", "E", "Am", "A"]);
        assert!(x.diagrams().is_empty() && !says(&x.diagram().unwrap(), "Am"));
        assert!(!x.answer(0, 100.0));
        assert_eq!(x.message(), "Chưa đúng, đây là Am. Bấm Am để tiếp");
        assert!(says(&x.diagram().unwrap(), "Am"));
        assert!(x.answer(2, 100.0));
        assert_eq!(x.message(), "Đúng, Am");
    }

    #[test]
    fn a_diagram_is_picked_for_a_chord() {
        let mut x = asked(1, "C", Some(2));
        assert_eq!(x.message(), "Đâu là thế bấm của C?");
        assert!(x.diagram().is_none());
        assert_eq!(x.options()[2], "× 3 2 0 1 0");
        assert!(!says(&x.diagrams()[2], "C"));
        assert!(x.answer(2, 100.0));
        assert!(says(&x.diagrams()[2], "C"));
        assert_eq!(x.sound().notes.len(), 5);
    }

    #[test]
    fn two_shapes_of_a_chord_share_its_name() {
        assert_eq!(symbols(4), ["F", "Fm", "B♭", "Bm"]);
        assert_eq!(asked(6, "G (chặn)", None).choice(), asked(6, "G", None).choice());
        assert!(symbols(6).len() < names(6).len());
    }
}
