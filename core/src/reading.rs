//! Learning to read: one note on a staff at a time, to be named. Eight levels, from five notes
//! to key signatures; any of them may be opened at any time.

use crate::intervals::Keyboard;
use crate::keys::{Guide, Key, Sound};
use crate::lesson::{Hand, Pitch, Step};
use crate::level::{self, Exercise, Limits};
use crate::notation::{bottom_line, ledger_lines, step_offset};
use crate::theory::{Note, key_alter, pitch, rare, signed};
use crate::view::{Shape, keyboard, neighbours_keyboard, row, staff};

/// How long to leave a right answer on screen before `next`, in ms.
pub const SHOW_MS: u32 = 700;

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
pub struct Question {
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

/// The number of an answer: one for each name with each sign.
fn choice(name: usize, sign: i8) -> usize {
    7 * (sign + 1) as usize + name
}

impl level::Question for Question {
    const LEVELS: &'static [(&'static str, &'static str)] = &LEVELS;
    const UNIT: &'static str = "nốt";

    fn limits(_: usize) -> Limits {
        Limits { two: 3000.0, three: 1500.0, slowest: 10_000.0 }
    }

    fn all(level: usize) -> Vec<(Question, usize)> {
        questions(level).into_iter().map(|q| (q, choice(q.name(), q.alter()))).collect()
    }

    /// Every name can be pressed, also one no note of the level has.
    fn answers(_: &[(Question, usize)]) -> usize {
        3 * 7
    }

    /// Under a key signature most notes are plain: without this, not looking at it would do.
    fn shares(asked: &[(Question, usize)]) -> Vec<f64> {
        let by_key = |q: &Question| q.key != 0 && q.alter() != 0;
        let altered = asked.iter().filter(|a| by_key(&a.0)).count();
        let boost = if altered == 0 { 1.0 } else { (asked.len() - altered) as f64 / altered as f64 };
        asked.iter().map(|a| if by_key(&a.0) { boost } else { 1.0 }).collect()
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
            .filter(|q| !rare(q.name(), q.sign))
            .collect(),
        6 => keyed([1, 2, -1, -2]),
        _ => keyed([3, 4, -3, -4]),
    }
}

/// The page that explains a level.
fn guide(level: usize) -> Guide {
    // C3 and C4; seven more is an octave up.
    const LOW: i32 = 21;
    const C: i32 = 28;
    let plain = |list: &[i32]| list.iter().map(|&d| (d, 0)).collect::<Vec<Note>>();
    let (hand, key, notes, text) = match level {
        0 => (
            Hand::Right,
            0,
            plain(&[C, C + 1, C + 2, C + 3, C + 4]),
            "Khuông nhạc có năm dòng kẻ; nốt nằm trên dòng hoặc trong khe, càng cao thì tiếng càng cao. \
             Đi lên từng bậc là Đô, Rê, Mi, Fa, Sol, La, Si, rồi trở lại Đô. \
             Ký hiệu ở đầu khuông là khoá Sol: dòng thứ hai từ dưới lên là nốt Sol.",
        ),
        1 => (
            Hand::Left,
            0,
            plain(&[LOW, LOW + 1, LOW + 2, LOW + 3, LOW + 4]),
            "Khoá Fa dành cho các nốt thấp, thường do tay trái chơi. \
             Dòng nằm giữa hai dấu chấm của khoá là nốt Fa. \
             Thứ tự tên nốt vẫn vậy nhưng chỗ trên khuông thì khác: Đô nằm trong khe thứ hai từ dưới lên.",
        ),
        2 => (
            Hand::Right,
            0,
            plain(&[C + 2, C + 4, C + 6, C + 8, C + 10]),
            "Năm dòng từ dưới lên là Mi, Sol, Si, Rê, Fa. Bốn khe từ dưới lên là Fa, La, Đô, Mi. \
             Khi chưa nhớ, lấy một nốt đã thuộc làm mốc, như Sol ở dòng thứ hai, rồi đếm từng bậc lên hoặc xuống.",
        ),
        3 => (
            Hand::Left,
            0,
            plain(&[LOW - 3, LOW - 1, LOW + 1, LOW + 3, LOW + 5]),
            "Năm dòng từ dưới lên là Sol, Si, Rê, Fa, La. Bốn khe từ dưới lên là La, Đô, Mi, Sol. \
             Khi chưa nhớ, lấy nốt Fa giữa hai dấu chấm làm mốc rồi đếm từng bậc lên hoặc xuống.",
        ),
        4 => (
            Hand::Right,
            0,
            plain(&[C - 1, C, C + 1, C + 2]),
            "Nốt ở xa khuông cần thêm những dòng ngắn, gọi là dòng kẻ phụ; nốt sát mép khuông như Rê thì chưa cần. \
             Cứ đếm tiếp từng bậc từ mép khuông: dưới dòng Mi là Rê, Đô, Si, La. \
             Đô ngay dưới khoá Sol và Đô ngay trên khoá Fa là cùng một nốt.",
        ),
        5 => (
            Hand::Right,
            0,
            vec![(C + 3, 1), (C + 6, -1)],
            "Dấu thăng ♯ nâng nốt lên nửa cung, dấu giáng ♭ hạ nốt xuống nửa cung. \
             Nửa cung là bước sang phím đàn ngay cạnh, tính cả phím đen. \
             Chọn ♭ Giáng hoặc ♯ Thăng trước rồi mới bấm tên nốt; nốt không có dấu thì để Thường.",
        ),
        6 => (
            Hand::Right,
            2,
            vec![(C + 3, 1), (C + 7, 1), (C + 10, 1)],
            "Hoá biểu là các dấu ♯ hoặc ♭ ở đầu khuông; mỗi dấu đổi mọi nốt cùng tên, dù ở cao hay thấp. \
             Ở đây có Fa♯ và Đô♯, nên gặp Fa hay Đô nào cũng chọn ♯ Thăng. \
             Câu hỏi có nêu tên giọng, như Rê trưởng, nhưng chưa cần nhớ.",
        ),
        _ => (
            Hand::Right,
            -3,
            vec![(C + 2, -1), (C + 5, -1), (C + 6, -1)],
            "Dấu trong hoá biểu luôn thêm theo một thứ tự, nên chỉ cần đếm số dấu. \
             Dấu thăng: Fa, Đô, Sol, Rê; dấu giáng: Si, Mi, La, Rê. \
             Ở đây có ba dấu giáng, nên Si, Mi và La đều là nốt giáng.",
        ),
    };
    let pitches: Vec<_> = notes.iter().copied().map(pitch).collect();
    let labels: Vec<_> = notes.iter().map(|&(d, alter)| signed(d.rem_euclid(7) as usize, alter)).collect();
    // What the signature gives has no sign of its own.
    let written = |&(d, alter): &Note| (step_offset(hand, d), (key == 0 && alter != 0).then_some(alter));
    let written: Vec<_> = notes.iter().map(written).collect();
    let neighbours = notes.windows(2).all(|n| n[1].0 == n[0].0 + 1);
    Guide {
        staff: row(hand, key, &written, &labels.iter().map(String::as_str).collect::<Vec<_>>()),
        keyboard: Keyboard {
            drawing: if neighbours { neighbours_keyboard(&pitches) } else { keyboard(&pitches) },
            caption: "Các nốt này trên phím đàn".into(),
        },
        text,
        sound: Sound { notes: (0..).zip(pitches).collect(), secs: 0.4 },
    }
}

/// The course of the exercise, with the sign that is chosen before a name is pressed.
pub struct Reading {
    exercise: Exercise<Question>,
    sign: i8,
}

/// Everything but what the sign has a part in is as in the other exercises.
impl std::ops::Deref for Reading {
    type Target = Exercise<Question>;

    fn deref(&self) -> &Exercise<Question> {
        &self.exercise
    }
}

impl Reading {
    /// `stored` is what `to_stored` returned earlier; anything else is a fresh start. Every
    /// `random` here is in `0.0..1.0`.
    pub fn load(stored: Option<&str>, random: f64) -> Reading {
        Reading { exercise: Exercise::load(stored, random), sign: 0 }
    }

    /// Opens a level, where it was left. `true` the first time: its page comes before the note.
    pub fn start(&mut self, level: usize, random: f64) -> bool {
        self.sign = 0;
        self.exercise.start(level, random)
    }

    pub fn guide(&self) -> Guide {
        guide(self.level())
    }

    fn asks(&self) -> bool {
        self.solution().is_none()
    }

    /// The sign the answer will have; `None` on the levels without signs.
    pub fn sign(&self) -> Option<i8> {
        (self.level() >= SIGNS_FROM).then_some(self.sign)
    }

    pub fn choose_sign(&mut self, sign: i8) {
        // After a miss the right one stays.
        if self.level() >= SIGNS_FROM && self.asks() {
            self.sign = sign.clamp(-1, 1);
        }
    }

    /// `name` counts from C = 0; `ms` is how long the note has been on screen.
    /// Whether the note is right now. After that, answers do nothing until `next`.
    pub fn answer(&mut self, name: u32, ms: f64) -> bool {
        let right = self.exercise.answer(choice(name as usize, self.sign) as u32, ms);
        if !self.asks() {
            self.sign = self.question().alter();
        }
        right
    }

    /// The next note once this one is right, or `passed`.
    pub fn next(&mut self, random: f64) {
        if self.is_right() {
            self.exercise.next(random);
            self.sign = 0;
        }
    }

    /// The name to point out, once there was an answer.
    pub fn solution(&self) -> Option<u32> {
        self.exercise.solution().map(|c| c % 7)
    }

    /// The wrong name pressed last, unless only its sign was wrong.
    pub fn wrong(&self) -> Option<u32> {
        self.exercise.wrong().map(|c| c % 7).filter(|&name| Some(name) != self.solution())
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

    /// What to hear after an answer: the note.
    pub fn sound(&self) -> Sound {
        let q = self.question();
        Sound { notes: vec![(0, Pitch::from_diatonic(q.d, q.alter()))], secs: 0.4 }
    }

    pub fn message(&self) -> String {
        let q = self.question();
        let name = signed(q.name(), q.alter());
        match (self.solution(), self.exercise.wrong()) {
            (None, _) if q.key != 0 => {
                format!("{} trưởng. Nốt này tên gì?", Key { signature: q.key, minor: false }.tonic_name())
            }
            (None, _) => "Nốt này tên gì?".into(),
            (_, Some(_)) => format!("Chưa đúng, đây là {name}. Bấm {name} để tiếp"),
            _ => format!("Đúng, {name}"),
        }
    }

    /// The staff with the note on it.
    pub fn shapes(&self) -> Vec<Shape> {
        let q = self.question();
        let offset = step_offset(q.hand(), q.d);
        staff(q.hand(), offset, &ledger_lines(offset), q.key, q.sign)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lesson::NAMES_VI;
    use crate::level::{GOAL, Pass};

    /// Names the note right.
    fn name(r: &mut Reading, ms: f64) {
        r.choose_sign(r.question().alter());
        assert!(r.answer(r.question().name() as u32, ms));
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
        assert_eq!(r.place(), "cấp 1/8");
        let p = pass(&mut r, 2400.0);
        assert_eq!((p.title.as_str(), p.stars.as_str()), ("Qua cấp 1 · Khoá Sol", "★★☆"));
        assert_eq!(p.mean, "Trung bình 2,4 giây mỗi nốt");
        assert_eq!(p.hint.as_deref(), Some("Dưới 1,5 giây được ★★★"));
        assert_eq!(p.next.as_deref(), Some("Cấp 2 · Khoá Fa"));
        assert_eq!((r.place().as_str(), r.rows()[0].state.as_str()), ("cấp 2/8", "★★☆"));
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
        let q = r.question();
        assert_eq!((q.name(), r.solution(), r.points()), (0, None, 2));
        assert!(!r.answer(1, 100.0));
        r.next(0.5); // not yet
        assert_eq!((r.question(), r.solution(), r.wrong(), r.points()), (q, Some(0), Some(1), 1));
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
        let q = Question { bass: false, d: 31, sign: 0, key: 2 };
        r.exercise.ask_for(q, choice(q.name(), q.alter()));
        assert_eq!(r.message(), "Rê trưởng. Nốt này tên gì?");
        assert!(!r.answer(3, 100.0));
        // The sign is given away too, and only the name is left to press.
        r.choose_sign(-1);
        assert_eq!((r.sign(), r.solution(), r.wrong()), (Some(1), Some(3), None));
        assert_eq!(r.names()[3], "✓ Fa♯");
        assert!(r.answer(3, 100.0));
        assert_eq!(r.sound().notes[0].1.name_vi(), "Fa♯4");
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
                r.exercise.ask_anew(*i as f64 / 1000.0);
                r.question().alter() != 0
            });
            assert!((480..=520).contains(&hits.count()));
        }
    }

    #[test]
    fn a_missed_note_comes_up_more() {
        let mut r = Reading::load(None, 0.0);
        let missed = r.question();
        r.answer(6, 100.0);
        let hits = (0..700).filter(|i| {
            r.exercise.ask_anew(*i as f64 / 700.0);
            r.question() == missed
        });
        assert!((299..=301).contains(&hits.count())); // 3 of the 7 shares
    }

    #[test]
    fn survives_storing_and_junk() {
        let mut r = Reading::load(None, 0.3);
        r.start(3, 0.3);
        name(&mut r, 100.0);
        let back = Reading::load(Some(&r.to_stored()), 0.0);
        assert_eq!((back.level(), back.to_stored()), (3, r.to_stored()));
        // The second is what earlier versions kept.
        let p = r#"{"points":99,"stars":9,"answers":0,"ms":0}"#;
        let wild = format!(r#"{{"level":99,"levels":[{}]}}"#, [p; 8].join(","));
        for junk in ["junk", r#"{"only":null,"streaks":[{"28":1},{}]}"#, &wild] {
            let mut r = Reading::load(Some(junk), 0.99);
            assert!(r.level() < 8 && r.points() < GOAL && r.rows().len() == 8, "{junk}");
            name(&mut r, 100.0);
        }
    }

    #[test]
    fn progress_from_before_the_theory_section_still_loads() {
        let zero = r#"{"points":0,"stars":0,"answers":0,"ms":0.0}"#;
        let stored = format!(
            r#"{{"level":1,"levels":[{{"points":0,"stars":2,"answers":0,"ms":0.0}},{{"points":7,"stars":0,"answers":9,"ms":21000.5}},{}]}}"#,
            [zero; 6].join(","),
        );
        let mut r = Reading::load(Some(&stored), 0.0);
        let states: Vec<_> = r.rows().into_iter().map(|l| l.state).collect();
        assert_eq!(states[..3], ["★★☆", "Đang học 7/20", "Chưa học"]);
        assert_eq!(r.place(), "cấp 2/8");
        // The page of a level is new to them, once.
        assert!(r.start(1, 0.0) && !r.start(1, 0.0));
        let mut back = Reading::load(Some(&r.to_stored()), 0.0);
        assert_eq!(back.to_stored(), r.to_stored());
        assert!(!back.start(1, 0.0) && back.start(0, 0.0));
    }

    #[test]
    fn a_page_shows_names_and_plays_notes_of_its_level() {
        for level in 0..LEVELS.len() {
            let guide = guide(level);
            assert!((2..=3).contains(&(guide.text.matches(". ").count() + 1)), "{}", guide.text);
            let texts = |d: &crate::view::Drawing| {
                let text = |s: &Shape| if let Shape::Text { text, .. } = s { Some(text.clone()) } else { None };
                d.shapes.iter().filter_map(text).collect::<Vec<_>>()
            };
            let sounding = |p: &Pitch| p.name_vi().trim_end_matches(|c: char| c.is_ascii_digit()).to_string();
            let heard: Vec<_> = guide.sound.notes.iter().map(|n| sounding(&n.1)).collect();
            assert_eq!(texts(&guide.staff), heard, "{level}");
            assert_eq!(texts(&guide.keyboard.drawing), heard, "{level}");
            let asked: Vec<_> = questions(level).iter().map(|q| Pitch::from_diatonic(q.d, q.alter())).collect();
            assert!(guide.sound.notes.iter().any(|n| asked.contains(&n.1)), "{level}");
        }
    }

    #[test]
    fn every_note_stays_inside_the_drawing() {
        let mut r = Reading::load(None, 0.0);
        for (level, count) in [5, 5, 11, 11, 12, 54, 88, 88].into_iter().enumerate() {
            let all = questions(level);
            assert_eq!(all.len(), count, "{level}");
            for q in all {
                r.exercise.ask_for(q, choice(q.name(), q.alter()));
                for s in r.shapes() {
                    if let Shape::Fill { y, .. } | Shape::Line { y1: y, .. } = s {
                        assert!((6.0..=crate::view::STAFF_HEIGHT - 6.0).contains(&y), "{q:?}");
                    }
                }
            }
        }
    }
}
