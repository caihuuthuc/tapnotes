//! Notes on the neck: a written note to name or to find on the neck, and a place on the neck to name. Ten levels, a
//! string or a group of notes more at a time; any of them may be opened at any time.

use std::ops::RangeInclusive;

use super::{Fret, sounding};
use crate::keys::Sound;
use crate::lesson::{Hand, Pitch};
use crate::level::{self, Exercise, Limits};
use crate::notation::{ledger_lines, step_offset};
use crate::theory::signed;
use crate::view::{Drawing, Shape, empty_staff, key_name, neck, whole_note};

/// Title and what is in it.
const LEVELS: [(&str, &str); 11] = [
    ("Dây 1", "Mi, Fa, Sol"),
    ("Dây 2", "Si, Đô, Rê"),
    ("Dây 3", "Sol, La, cùng dây 1 và 2"),
    ("Dây 4", "Rê, Mi, Fa"),
    ("Dây 5", "La, Si, Đô"),
    ("Dây 6", "Mi, Fa, Sol thấp"),
    ("Thế một", "Cả sáu dây, ngăn 0 đến 3"),
    ("Thăng và giáng", "♯ và ♭ ở thế một"),
    ("Thế năm", "Ba dây trên, ngăn 5 đến 8"),
    ("Thế năm, sáu dây", "Thêm dây 4, 5, 6"),
    ("Tới ngăn 12", "Cả sáu dây, ngăn 5 đến 12"),
];
const SIGNS: usize = 7;
/// From here on a note lies at more than one place, so the question tells the string.
const HIGH_FROM: usize = 8;
/// Fifth position on all strings.
const FIFTH_ON_ALL: usize = HIGH_FROM + 1;

/// The names of a level without signs, and of one with them: there two names share a place, so they share a button.
const NAMES: usize = 7;
const SEMITONES: usize = 12;
/// The answers from here on are places on the neck.
const PLACES_FROM: usize = SEMITONES;
const PLACES_ON_A_STRING: usize = super::FRETS as usize + 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    /// Written on the staff, to be named.
    Name,
    /// Written on the staff, to be found on the neck.
    Find,
    /// Marked on the neck, to be named.
    Where,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Question {
    kind: Kind,
    at: Fret,
    /// Written with a flat, where the place has no name without a sign.
    flat: bool,
    /// Whether the names of the level have signs.
    signs: bool,
    /// Whether the question tells the string.
    high: bool,
}

impl Question {
    /// As it is written.
    fn pitch(self) -> Pitch {
        let pitch = self.at.written();
        if self.flat { Pitch::from_diatonic(pitch.diatonic() + 1, -1) } else { pitch }
    }

    /// "Fa", "Fa♯", or "Fa♯ (Sol♭)" for a place, which has both names.
    fn name(self) -> String {
        let name = key_name(self.pitch());
        if self.kind != Kind::Where || self.pitch().alter == 0 {
            return name;
        }
        format!("{name} ({})", key_name(Question { flat: true, ..self }.pitch()))
    }

    fn answer(self) -> usize {
        match self.kind {
            Kind::Find => place(self.at),
            _ if self.signs => self.at.written().midi().rem_euclid(SEMITONES as i32) as usize,
            _ => self.at.written().diatonic().rem_euclid(NAMES as i32) as usize,
        }
    }
}

/// The number of an answer that is a place.
fn place(at: Fret) -> usize {
    PLACES_FROM + (at.string as usize - 1) * PLACES_ON_A_STRING + at.fret as usize
}

/// The frets a level shows.
fn shown(level: usize) -> (u8, u8) {
    match level {
        0..HIGH_FROM => (1, 4),
        HIGH_FROM | FIFTH_ON_ALL => (5, 8),
        _ => (5, super::FRETS),
    }
}

/// Where the notes of a level lie.
fn places(level: usize) -> Vec<Fret> {
    let on = |strings: RangeInclusive<u8>, frets: RangeInclusive<u8>, signs: bool| {
        let all = strings.flat_map(move |string| frets.clone().map(move |fret| Fret { string, fret }));
        all.filter(move |at| signs || at.written().alter == 0).collect()
    };
    match level {
        0 => on(1..=1, 0..=3, false),
        1 => on(2..=2, 0..=3, false),
        2 => on(1..=3, 0..=3, false),
        3 => on(4..=4, 0..=3, false),
        4 => on(5..=5, 0..=3, false),
        5 => on(6..=6, 0..=3, false),
        6 => on(1..=6, 0..=3, false),
        // Without Si on string 3, which is played on the open string 2.
        SIGNS => on(1..=6, 0..=4, true).into_iter().filter(|at| at.fret < 4 || at.written().alter != 0).collect(),
        HIGH_FROM => on(1..=3, 5..=8, false),
        FIFTH_ON_ALL => on(1..=6, 5..=8, false),
        _ => on(1..=6, 5..=super::FRETS, false),
    }
}

impl level::Question for Question {
    const LEVELS: &'static [(&'static str, &'static str)] = &LEVELS;
    const UNIT: &'static str = "nốt";

    fn limits(level: usize) -> Limits {
        if level < SIGNS {
            Limits { two: 5000.0, three: 2500.0, slowest: 15_000.0 }
        } else {
            Limits { two: 8000.0, three: 4000.0, slowest: 20_000.0 }
        }
    }

    fn all(level: usize) -> Vec<(Question, usize)> {
        let mut out = Vec::new();
        for at in places(level) {
            for kind in [Kind::Name, Kind::Find, Kind::Where] {
                let q = Question { kind, at, flat: false, signs: level == SIGNS, high: level >= HIGH_FROM };
                out.push((q, q.answer()));
                if at.written().alter != 0 && kind != Kind::Where {
                    out.push((Question { flat: true, ..q }, q.answer()));
                }
            }
        }
        out
    }

    /// Every name and every place can be pressed, also where the level has no note.
    fn answers(_: &[(Question, usize)]) -> usize {
        PLACES_FROM + super::STRINGS as usize * PLACES_ON_A_STRING
    }

    /// The three kinds come up equally often.
    fn shares(asked: &[(Question, usize)]) -> Vec<f64> {
        asked.iter().map(|a| 1.0 / asked.iter().filter(|b| b.0.kind == a.0.kind).count() as f64).collect()
    }
}

/// Written notes over the lowest and under the highest note of the neck, `labels` underneath if there are any.
fn staff(notes: &[Pitch], labels: &[String]) -> Drawing {
    // An open string 6 and fret 12 of string 1 go further than the staves of the piano.
    const DOWN: f64 = 8.0;
    const FIRST_X: f64 = 82.0;
    const GAP: f64 = 30.0;
    let x = |i: usize| FIRST_X + i as f64 * GAP;
    let width = x(notes.len() - 1) + 48.0;
    let mut shapes = empty_staff(Hand::Right, width);
    for (i, note) in notes.iter().enumerate() {
        let offset = step_offset(Hand::Right, note.diatonic());
        shapes.extend(whole_note(x(i), offset, &ledger_lines(offset), (note.alter != 0).then_some(note.alter)));
    }
    shapes.extend(labels.iter().enumerate().map(|(i, text)| Shape::Text { x: x(i), y: 122.0, size: 11.0, text: text.clone() }));
    let height = if labels.is_empty() { 122.0 } else { 134.0 };
    Drawing { shapes: shapes.into_iter().map(|s| s.lowered(DOWN)).collect(), width, height }
}

/// The page that explains a level.
pub struct Guide {
    pub drawings: Vec<Drawing>,
    pub text: &'static str,
    /// To be plucked.
    pub sound: Sound,
}

fn guide(level: usize) -> Guide {
    let at = |string, fret| Fret { string, fret };
    let (notes, text) = match level {
        0 => (
            vec![at(1, 0), at(1, 1), at(1, 3)],
            "Dây 1 là dây mảnh nhất, trên hình nằm trên cùng. \
             Dây buông là Mi, ngăn 1 là Fa, ngăn 3 là Sol. \
             Trên khuông, Mi ở khe trên cùng, Fa ở dòng trên cùng, Sol nằm ngay trên khuông.",
        ),
        1 => (
            vec![at(2, 0), at(2, 1), at(2, 3)],
            "Dây 2 buông là Si, ngăn 1 là Đô, ngăn 3 là Rê. \
             Si nằm ngay dòng giữa của khuông, Đô ở khe trên nó, Rê ở dòng tiếp theo.",
        ),
        2 => (
            vec![at(3, 0), at(3, 2), at(2, 0), at(1, 0)],
            "Dây 3 buông là Sol, ngăn 2 là La. Sol nằm ở dòng thứ hai, dòng mà khoá Sol cuộn quanh. \
             Từ đây câu hỏi có cả ba dây trên: trước hết tìm dây, rồi mới tìm ngăn.",
        ),
        3 => (
            vec![at(4, 0), at(4, 2), at(4, 3)],
            "Dây 4 buông là Rê, ngăn 2 là Mi, ngăn 3 là Fa. \
             Rê nằm ngay dưới khuông, Mi ở dòng dưới cùng, Fa ở khe đầu tiên.",
        ),
        4 => (
            vec![at(5, 0), at(5, 2), at(5, 3)],
            "Dây 5 buông là La, ngăn 2 là Si, ngăn 3 là Đô. \
             Cả ba ở dưới khuông: Đô có một dòng kẻ phụ, Si nằm dưới dòng đó, La có hai dòng.",
        ),
        5 => (
            vec![at(6, 0), at(6, 1), at(6, 3)],
            "Dây 6 là dây dày và trầm nhất. Dây buông là Mi, ngăn 1 là Fa, ngăn 3 là Sol, \
             cùng tên và cùng ngăn với dây 1. \
             Các nốt này ở rất thấp: đếm số dòng kẻ phụ, Mi có ba dòng.",
        ),
        6 => (
            vec![at(6, 0), at(5, 0), at(4, 0), at(3, 0), at(2, 0), at(1, 0)],
            "Sáu dây buông từ trầm lên cao: Mi, La, Rê, Sol, Si, Mi. \
             Lấy chúng làm mốc: nốt cần tìm nằm trên dây buông ngay dưới nó, rồi đếm lên ngăn. \
             Mi–Fa và Si–Đô cách nhau một ngăn, các bậc khác cách hai ngăn.",
        ),
        SIGNS => (
            vec![at(1, 1), at(1, 2), at(1, 3)],
            "Dấu thăng ♯ là lên một ngăn, dấu giáng ♭ là xuống một ngăn. \
             Ngăn 2 của dây 1 vừa là Fa♯ vừa là Sol♭, nên hai tên chung một nút. \
             Giáng một nốt của dây buông thì phải sang dây trầm hơn: Si♭ ở ngăn 3 của dây 3.",
        ),
        HIGH_FROM => (
            vec![at(3, 5), at(2, 5), at(1, 5), at(1, 8)],
            "Ở thế năm, ngón 1 đứng ở ngăn 5. Ngăn 5 của dây 3 là Đô, dây 2 là Mi, dây 1 là La. \
             Một nốt giờ có nhiều chỗ bấm, nên câu hỏi nói rõ dây nào.",
        ),
        FIFTH_ON_ALL => (
            vec![at(6, 5), at(5, 5), at(4, 5)],
            "Thêm ba dây trầm, tay vẫn ở thế năm. Ngăn 5 của dây 6 là La, dây 5 là Rê, dây 4 là Sol. \
             Mỗi chỗ đó nghe như dây buông mảnh hơn kế nó, nên dây buông giúp nhớ tên.",
        ),
        _ => (
            vec![at(6, 12), at(5, 12), at(4, 12), at(3, 12), at(2, 12), at(1, 12)],
            "Ở ngăn 12 các nốt lặp lại tên của dây buông, cao hơn một quãng tám. \
             Vì vậy có thể đếm ngược từ ngăn 12: ngăn 10 thấp hơn đó một cung. \
             Trên đàn thật, các dấu tròn ở ngăn 5, 7, 9 và 12 giúp tìm chỗ.",
        ),
    };
    let pitches: Vec<Pitch> = notes.iter().map(|at| at.written()).collect();
    let names: Vec<String> = pitches.iter().map(|&p| key_name(p)).collect();
    let (from, to) = shown(level);
    let marks: Vec<(Fret, String)> = notes.iter().copied().zip(names.iter().cloned()).collect();
    Guide {
        drawings: vec![staff(&pitches, &names), neck(from, to, &marks, None)],
        text,
        sound: Sound { notes: (0..).zip(pitches.into_iter().map(sounding)).collect(), secs: 0.6 },
    }
}

pub type Places = Exercise<Question>;

impl Places {
    pub fn guide(&self) -> Guide {
        guide(self.level())
    }

    fn answered(&self) -> bool {
        self.solution().is_some()
    }

    /// The number of the answer `at`. Where the question does not tell the string, every place of the note will do.
    pub fn choice_at(&self, at: Fret) -> u32 {
        let q = self.question();
        let same = !q.high && at.fret <= super::FRETS && at.written().midi() == q.at.written().midi();
        place(if same { q.at } else { at }) as u32
    }

    /// The written note; of a place on the neck only once there was an answer.
    pub fn staff(&self) -> Option<Drawing> {
        let q = self.question();
        (q.kind != Kind::Where || self.answered()).then(|| staff(&[q.pitch()], &[]))
    }

    /// The neck with the place asked about; when a note is to be named only once there was an answer.
    pub fn neck(&self) -> Option<Drawing> {
        let q = self.question();
        let mut marks = Vec::new();
        if self.answered() {
            marks.push((q.at, key_name(q.pitch())));
            let wrong = self.wrong().and_then(|w| (w as usize).checked_sub(PLACES_FROM));
            let at = |w: usize| Fret { string: (w / PLACES_ON_A_STRING) as u8 + 1, fret: (w % PLACES_ON_A_STRING) as u8 };
            marks.extend(wrong.map(|w| (at(w), "✗".to_string())));
        } else if q.kind == Kind::Where {
            marks.push((q.at, "?".into()));
        }
        let (from, to) = shown(self.level());
        (q.kind != Kind::Name || self.answered()).then(|| neck(from, to, &marks, None))
    }

    /// Whether the answer is a place on the neck.
    pub fn finds(&self) -> bool {
        self.question().kind == Kind::Find
    }

    /// What the buttons say, from Đô; none when the answer is a place.
    pub fn options(&self) -> Vec<String> {
        if self.finds() {
            return Vec::new();
        }
        let sharp = |midi: i32| {
            let p = Pitch::from_midi(midi);
            if p.alter == 0 { return key_name(p) }
            format!("{} {}", key_name(p), key_name(Pitch::from_diatonic(p.diatonic() + 1, -1)))
        };
        let names: Vec<String> = if self.question().signs {
            (60..60 + SEMITONES as i32).map(sharp).collect()
        } else {
            (0..NAMES).map(|name| signed(name, 0)).collect()
        };
        self.labels(&names.iter().map(String::as_str).collect::<Vec<_>>())
    }

    pub fn message(&self) -> String {
        let q = self.question();
        let (name, at) = (q.name(), q.at.place());
        let place = at.replacen('D', "d", 1);
        match (q.kind, self.answered(), self.wrong().is_some()) {
            (Kind::Name, false, _) => "Nốt này tên gì?".into(),
            (Kind::Find, false, _) if q.high => format!("Bấm nốt này trên dây {}", q.at.string),
            (Kind::Find, false, _) => "Bấm chỗ của nốt này trên cần đàn".into(),
            (Kind::Where, false, _) => "Chỗ này là nốt gì?".into(),
            (_, true, false) => format!("Đúng, {name} ở {place}"),
            (Kind::Find, true, true) => format!("Chưa đúng, {name} ở {place}. Bấm chỗ đó để tiếp"),
            (_, true, true) => format!("Chưa đúng, đây là {name}. Bấm {name} để tiếp"),
        }
    }

    /// What to hear after an answer: the note, to be plucked.
    pub fn sound(&self) -> Sound {
        Sound { notes: vec![(0, sounding(self.question().pitch()))], secs: 0.9 }
    }
}

/// A picture for the exercise: two notes and their places.
pub fn picture() -> Drawing {
    let marks = [(Fret { string: 1, fret: 3 }, "Sol".into()), (Fret { string: 2, fret: 1 }, "Đô".into())];
    neck(1, 4, &marks, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::{GOAL, Question as _, randoms};
    use crate::text::parse_pitch;

    fn at(string: u8, fret: u8) -> Fret {
        Fret { string, fret }
    }

    fn asked(level: usize, wanted: impl Fn(&Question) -> bool) -> Places {
        let mut x = Places::load(None, 0.0);
        x.start(level, 0.0);
        let (q, choice) = Question::all(level).into_iter().find(|a| wanted(&a.0)).unwrap();
        x.ask_for(q, choice);
        x
    }

    fn marked(d: &Drawing) -> Vec<Fret> {
        d.shapes.iter().filter_map(|s| match s { Shape::Fret { on: true, at, .. } => Some(*at), _ => None }).collect()
    }

    #[test]
    fn every_level_asks_each_note_in_all_three_ways_and_shows_its_place() {
        for level in 0..LEVELS.len() {
            let all = Question::all(level);
            for at in places(level) {
                for kind in [Kind::Name, Kind::Find, Kind::Where] {
                    assert!(all.iter().any(|a| a.0.at == at && a.0.kind == kind), "{level} {at:?} {kind:?}");
                }
                let (from, to) = shown(level);
                assert!(at.fret == 0 || (from..=to).contains(&at.fret), "{level} {at:?}");
            }
            assert!(all.iter().all(|a| a.0.signs || a.0.pitch().alter == 0));
            assert!(marked(&guide(level).drawings[1]).len() >= 3);
        }
        // The notes of the first position, from the lowest up: each has one place.
        let mut notes: Vec<i32> = places(6).iter().map(|at| at.written().midi()).collect();
        notes.sort();
        notes.dedup();
        assert_eq!(notes.len(), 17);
    }

    #[test]
    fn a_written_note_is_found_at_its_place() {
        let mut x = asked(1, |q| q.kind == Kind::Find && q.at == at(2, 1));
        assert!(x.finds() && x.options().is_empty() && marked(&x.neck().unwrap()).is_empty());
        assert!(!x.answer(x.choice_at(at(2, 3)), 100.0));
        assert_eq!(marked(&x.neck().unwrap()), [at(2, 1), at(2, 3)]);
        assert_eq!(x.message(), "Chưa đúng, Đô ở dây 2, ngăn 1. Bấm chỗ đó để tiếp");
        assert!(x.answer(x.choice_at(at(2, 1)), 100.0));
        assert_eq!(marked(&x.neck().unwrap()), [at(2, 1)]);
        assert_eq!(x.message(), "Đúng, Đô ở dây 2, ngăn 1");
    }

    #[test]
    fn a_note_with_two_places_may_be_found_at_either_unless_the_string_is_told() {
        // Si: the open string 2, or fret 4 of string 3.
        let mut x = asked(6, |q| q.kind == Kind::Find && q.at == at(2, 0));
        assert!(x.answer(x.choice_at(at(3, 4)), 100.0));
        assert_eq!(x.message(), "Đúng, Si ở dây 2 buông");
        // Mi: fret 5 of string 2, or fret 9 of string 3.
        let mut x = asked(10, |q| q.kind == Kind::Find && q.at == at(3, 9));
        assert_eq!(x.message(), "Bấm nốt này trên dây 3");
        assert!(!x.answer(x.choice_at(at(2, 5)), 100.0));
    }

    #[test]
    fn a_name_is_asked_from_the_staff_and_from_the_neck() {
        let mut x = asked(0, |q| q.kind == Kind::Name && q.at == at(1, 3));
        assert!(x.staff().is_some() && x.neck().is_none());
        assert_eq!(x.options(), ["Đô", "Rê", "Mi", "Fa", "Sol", "La", "Si"]);
        assert!(x.answer(4, 100.0));
        assert_eq!(marked(&x.neck().unwrap()), [at(1, 3)]);
        // It sounds an octave lower than it is written.
        assert_eq!(x.sound().notes, [(0, parse_pitch("G4").unwrap())]);

        let mut x = asked(0, |q| q.kind == Kind::Where && q.at == at(1, 1));
        assert!(x.staff().is_none());
        assert_eq!(marked(&x.neck().unwrap()), [at(1, 1)]);
        assert!(!x.answer(0, 100.0));
        assert!(x.staff().is_some());
        assert_eq!(x.message(), "Chưa đúng, đây là Fa. Bấm Fa để tiếp");
    }

    #[test]
    fn a_sharp_and_the_flat_at_its_place_share_a_button() {
        let sharp = asked(SIGNS, |q| q.kind == Kind::Name && q.at == at(1, 2) && !q.flat);
        let flat = asked(SIGNS, |q| q.kind == Kind::Name && q.at == at(1, 2) && q.flat);
        assert_eq!(sharp.choice(), flat.choice());
        assert_eq!(sharp.options()[sharp.choice()], "Fa♯ Sol♭");
        assert_ne!(sharp.staff(), flat.staff());
        let place = asked(SIGNS, |q| q.kind == Kind::Where && q.at == at(1, 2));
        assert_eq!(place.question().name(), "Fa♯ (Sol♭)");
        assert_eq!(sharp.options().len(), 12);
    }

    #[test]
    fn the_three_kinds_come_up_equally_often_and_twenty_right_answers_pass() {
        let mut x = Places::load(None, 0.0);
        x.start(6, 0.0);
        let mut counts = [0; 3];
        for random in randoms().take(3000) {
            x.ask_anew(random);
            counts[x.question().kind as usize] += 1;
        }
        assert!(counts.iter().all(|c| (850..1150).contains(c)), "{counts:?}");
        for _ in 0..GOAL {
            assert!(x.answer(x.choice() as u32, 1000.0));
            x.next(0.3);
        }
        assert_eq!(x.passed().unwrap().stars, "★★★");
    }

    #[test]
    fn no_note_leaves_its_staff() {
        for note in ["E3", "F3", "E6", "D6"].map(|n| parse_pitch(n).unwrap()) {
            let d = staff(&[note], &[]);
            for s in &d.shapes {
                if let Shape::Line { y1, .. } | Shape::StaffLine { y: y1, .. } | Shape::Fill { y: y1, .. } = s {
                    assert!((4.0..=d.height - 4.0).contains(y1), "{note:?} {y1}");
                }
            }
        }
    }
}
