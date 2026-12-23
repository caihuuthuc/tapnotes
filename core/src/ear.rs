//! Training the ear (luyện tai): two notes or a chord are heard, to be named. Ten levels, from the
//! direction of the second note to every interval up to the octave, then three of chords.

use crate::chords::{self, Chord, Kind, SEVENTH_NAMES};
use crate::intervals::{self, INTERVALS, Note, draw};
use crate::keys::{Guide, Sound};
use crate::lesson::{Hand, Pitch};
use crate::level::{self, Exercise, LevelRow, Limits, Pass};
use crate::reading::rare;
use crate::view::{Drawing, Shape};

/// How long to leave a right interval on screen before `next`, in ms.
const SHOW_MS: u32 = 1100;
/// How long each note of `sound` lasts, for `render_notes`.
pub const NOTE_SECS: f64 = 0.6;

/// Title and what is in it.
const LEVELS: [(&str, &str); 10] = [
    ("Lên hay xuống", "Nốt sau cao hơn, thấp hơn hay bằng"),
    ("3, 5 và 8", "3 trưởng, 5 đúng, 8 đúng"),
    ("Quãng 3", "Trưởng hay thứ"),
    ("Quãng 2", "Trưởng hay thứ"),
    ("Quãng 4 và 5", "Đúng, tăng, giảm"),
    ("Quãng 6 và 7", "Trưởng hay thứ"),
    ("Mọi quãng", "Lên, xuống, cùng lúc"),
    ("Hợp âm", "Trưởng hay thứ"),
    ("Bốn loại", "Thêm giảm, tăng"),
    ("Bảy át", "Ba nốt hay bảy át"),
];
/// Asks for the direction instead of the interval.
const DIRECTION: usize = 0;
/// Has notes that fall and notes that sound together.
const EVERY_WAY: usize = 6;
/// The first level of chords. An augmented triad sounds the same in every inversion, so that only
/// the kind of a chord is asked, in root position.
const TWO_KINDS: usize = 7;
const FOUR_KINDS: usize = 8;
const SEVENTHS: usize = 9;

/// The answers of `DIRECTION`: the button, and how a sentence says it.
const DIRECTIONS: [(&str, &str); 3] =
    [("Cao hơn", "nốt sau cao hơn"), ("Thấp hơn", "nốt sau thấp hơn"), ("Bằng nhau", "hai nốt bằng nhau")];
/// Semitones, at most, between the notes of `DIRECTION`.
const FARTHEST: i32 = 7;

/// The notes are from A3 to C6, as `Pitch::diatonic` and `Pitch::midi`.
const NOTES: std::ops::RangeInclusive<i32> = 26..=42;
const MIDI: std::ops::RangeInclusive<i32> = 57..=84;

/// The intervals a level offers, in semitones.
fn intervals(level: usize) -> &'static [i32] {
    match level {
        DIRECTION => &[],
        1 => &[4, 7, 12],
        2 => &[3, 4],
        3 => &[1, 2],
        4 => &[5, 6, 7],
        5 => &[8, 9, 10, 11],
        _ => &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
    }
}

/// The chords of a level, each with its answer.
fn kinds(level: usize) -> &'static [(Kind, usize)] {
    match level {
        TWO_KINDS => &[(Kind::Major, 0), (Kind::Minor, 1)],
        FOUR_KINDS => &[(Kind::Major, 0), (Kind::Minor, 1), (Kind::Diminished, 2), (Kind::Augmented, 3)],
        SEVENTHS => &[(Kind::Major, 0), (Kind::Minor, 0), (Kind::Seventh, 1)],
        _ => &[],
    }
}

fn name(semitones: i32) -> &'static str {
    match semitones {
        // They sound the same.
        6 => "4 tăng / 5 giảm",
        _ => INTERVALS.iter().find(|i| i.1 == semitones).expect("up to an octave").2,
    }
}

/// The answers of a level.
fn names(level: usize) -> Vec<&'static str> {
    match level {
        DIRECTION => DIRECTIONS.map(|d| d.0).to_vec(),
        SEVENTHS => SEVENTH_NAMES.to_vec(),
        TWO_KINDS.. => kinds(level).iter().map(|k| k.0.name()).collect(),
        _ => intervals(level).iter().map(|&s| name(s)).collect(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Way {
    Rising,
    Falling,
    Together,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Pair {
    /// `Pitch::diatonic` of the first note, which has no sign.
    first: i32,
    semitones: i32,
    way: Way,
}

impl Pair {
    /// The second note as it is written, if it can be without a rare sign and lies in `MIDI`.
    fn second(&self) -> Option<Note> {
        let turn = if self.way == Way::Falling { -1 } else { 1 };
        let midi = Pitch::from_diatonic(self.first, 0).midi() + turn * self.semitones;
        let written = |&(number, _, _): &(i32, i32, &str)| {
            let d = self.first + turn * (number - 1);
            let sign = midi - Pitch::from_diatonic(d, 0).midi();
            let plain = sign.abs() <= 1 && !rare(d.rem_euclid(7) as usize, sign as i8);
            plain.then_some((d, sign as i8))
        };
        INTERVALS.iter().filter(|i| i.1 == self.semitones).find_map(written).filter(|_| MIDI.contains(&midi))
    }

    fn notes(&self) -> [Note; 2] {
        [(self.first, 0), self.second().expect("only such questions are asked")]
    }

    /// The notes with the place each is heard at, from `place` on.
    fn sound(&self, place: u32) -> [(u32, Pitch); 2] {
        let [a, b] = self.notes().map(|(d, sign)| Pitch::from_diatonic(d, sign));
        [(place, a), (place + (self.way != Way::Together) as u32, b)]
    }

    /// What it would be if `choice` were right: the same first note, heard the same way.
    fn with(self, level: usize, choice: usize) -> Pair {
        if level != DIRECTION {
            return Pair { semitones: intervals(level)[choice], ..self };
        }
        // As far away as the note asked; a major third if that was no other note.
        let semitones = if self.semitones == 0 { 4 } else { self.semitones };
        match choice {
            0 => Pair { semitones, way: Way::Rising, ..self },
            1 => Pair { semitones, way: Way::Falling, ..self },
            _ => Pair { semitones: 0, way: Way::Rising, ..self },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Question {
    Interval(Pair),
    Chord(Chord),
}

impl Question {
    /// The notes with the place each is heard at. A chord sounds together while it is asked for, as
    /// its notes could be counted; `answered`, they come one by one before that.
    fn sound(self, answered: bool, place: u32) -> Vec<(u32, Pitch)> {
        match self {
            Question::Interval(pair) => pair.sound(place).to_vec(),
            Question::Chord(chord) if answered => chord.spread(place),
            Question::Chord(chord) => chord.pitches().into_iter().map(|p| (place, p)).collect(),
        }
    }

    /// What it would be if `choice` were right: the same first note or root.
    fn with(self, level: usize, choice: usize) -> Question {
        match self {
            Question::Interval(pair) => Question::Interval(pair.with(level, choice)),
            Question::Chord(chord) => {
                let kind = kinds(level).iter().find(|k| k.1 == choice).expect("each answer has a kind").0;
                Question::Chord(Chord { kind, ..chord })
            }
        }
    }

    fn staff(self) -> Drawing {
        match self {
            Question::Interval(pair) => draw(Hand::Right, &[(pair.notes(), "")]),
            Question::Chord(chord) => chords::draw(Hand::Right, 0, &[(chord, "")]),
        }
    }
}

/// Every chord of a level with its answer.
fn all_chords(level: usize) -> Vec<(Question, usize)> {
    let of = |root| {
        let new = |&(kind, choice)| Some((Chord::new((root, 0), kind)?, choice));
        // The root must not tell which answers are possible, so all of them are.
        let every: Option<Vec<_>> = kinds(level).iter().map(new).collect();
        every.filter(|all| all.iter().all(|(chord, _)| chord.pitches().iter().all(|p| MIDI.contains(&p.midi()))))
    };
    NOTES.filter_map(of).flatten().map(|(chord, choice)| (Question::Chord(chord), choice)).collect()
}

impl level::Question for Question {
    const LEVELS: &'static [(&'static str, &'static str)] = &LEVELS;

    fn limits(_: usize) -> Limits {
        Limits { two: 5000.0, three: 2500.0, slowest: 15_000.0 }
    }

    fn all(level: usize) -> Vec<(Question, usize)> {
        if level >= TWO_KINDS {
            return all_chords(level);
        }
        let ways: &[Way] = if level == EVERY_WAY { &[Way::Rising, Way::Falling, Way::Together] } else { &[Way::Rising] };
        let mut out = Vec::new();
        for first in NOTES {
            for &way in ways {
                // The first note must not tell which answers are possible, so all of them are.
                let every: Vec<_> = if level == DIRECTION {
                    let same = Pair { first, semitones: 0, way };
                    let other = |semitones| {
                        let up = Pair { semitones, ..same };
                        [(up, 0), (Pair { way: Way::Falling, ..up }, 1)]
                    };
                    (1..=FARTHEST).flat_map(other).chain([(same, 2)]).collect()
                } else {
                    let asked = intervals(level).iter().map(|&semitones| Pair { first, semitones, way });
                    asked.enumerate().map(|(choice, q)| (q, choice)).collect()
                };
                if every.iter().all(|(q, _)| q.second().is_some()) {
                    out.extend(every.into_iter().map(|(pair, choice)| (Question::Interval(pair), choice)));
                }
            }
        }
        out
    }
}

/// The page that explains a level. The examples go up unless the label says otherwise.
fn guide(level: usize) -> Guide {
    // C4 to B4; the octave above is 7 more.
    const C: i32 = 28;
    const E: i32 = 30;
    const F: i32 = 31;
    const G: i32 = 32;
    const A: i32 = 33;
    const B: i32 = 34;
    let (list, text): ([([Note; 2], &str); 2], _) = match level {
        DIRECTION => (
            [([(E, 0), (B, 0)], "cao hơn"), ([(B, 0), (E, 0)], "thấp hơn")],
            "Nghe hai nốt rồi cho biết nốt sau cao hơn, thấp hơn hay bằng nốt trước. \
             Hát thầm theo: giọng phải đi lên là cao hơn, đi xuống là thấp hơn.",
        ),
        1 => (
            [([(C, 0), (E, 0)], "3 trưởng"), ([(C, 0), (G, 0)], "5 đúng")],
            "Quãng 3 trưởng gần, nghe tươi sáng; 5 đúng xa hơn, nghe rộng và vững. \
             Quãng 8 đúng xa nhất, nốt sau nghe như chính nốt trước nhưng cao hơn.",
        ),
        2 => (
            [([(C, 0), (E, 0)], "3 trưởng"), ([(C, 0), (E, -1)], "3 thứ")],
            "Quãng 3 trưởng nghe tươi sáng, 3 thứ nghe trầm buồn hơn. \
             3 thứ hẹp hơn 3 trưởng nửa cung.",
        ),
        3 => (
            [([(C, 0), (C + 1, 0)], "2 trưởng"), ([(C, 0), (C + 1, -1)], "2 thứ")],
            "Quãng 2 trưởng là một bước rộng, như Đô lên Rê. \
             Quãng 2 thứ là bước hẹp nhất, hai nốt sát nhau, như Mi lên Fa.",
        ),
        4 => (
            [([(F, 0), (B, 0)], "4 tăng"), ([(F, 0), (B, -1)], "4 đúng")],
            "Quãng 4 đúng và 5 đúng nghe vững, 5 đúng rộng hơn. \
             Ở giữa là 4 tăng, nghe căng và chưa yên. \
             4 tăng và 5 giảm nghe giống hệt nhau nên chung một nút.",
        ),
        5 => (
            [([(C, 0), (A, 0)], "6 trưởng"), ([(C, 0), (B, 0)], "7 trưởng")],
            "Quãng 6 nghe êm, quãng 7 nghe gắt và muốn đi tiếp. \
             Quãng 7 trưởng chỉ thiếu nửa cung là đủ quãng 8. \
             Ở mỗi số, quãng trưởng rộng hơn quãng thứ nửa cung.",
        ),
        EVERY_WAY => (
            [([(C, 0), (G, 0)], "đi lên"), ([(G, 0), (C, 0)], "đi xuống")],
            "Hai nốt có thể đi lên, đi xuống hoặc vang cùng lúc; tên quãng không đổi. \
             Khi hai nốt vang cùng lúc, hát thầm từng nốt, nốt thấp trước.",
        ),
        _ => return chord_guide(level),
    };
    let page = intervals::Guide::new(Hand::Right, &list, text);
    // Each pair one note after the other, then a rest.
    let notes = (0..).zip(&page.sound).flat_map(|(i, &[a, b])| [(3 * i, a), (3 * i + 1, b)]).collect();
    Guide { staff: page.staff, keyboard: page.keyboard, text, sound: Sound { notes, secs: 0.4 } }
}

fn chord_guide(level: usize) -> Guide {
    // From C4 and G4.
    let c = |kind| Chord { root: (28, 0), kind, inversion: 0 };
    let g = |kind| Chord { root: (32, 0), kind, inversion: 0 };
    let (list, text) = match level {
        TWO_KINDS => (
            [(c(Kind::Major), "trưởng"), (c(Kind::Minor), "thứ")],
            "Ba nốt vang cùng lúc: hợp âm trưởng nghe tươi sáng, hợp âm thứ nghe trầm buồn hơn. \
             Chỉ nốt giữa khác nhau, ở hợp âm thứ nó thấp hơn nửa cung.",
        ),
        FOUR_KINDS => (
            [(c(Kind::Diminished), "giảm"), (c(Kind::Augmented), "tăng")],
            "Trưởng và thứ nghe vững, giảm và tăng nghe chưa yên. \
             Giảm nghe chật và căng, vì ba nốt sát nhau. \
             Tăng nghe lơ lửng, vì ba nốt cách nhau rộng và đều.",
        ),
        _ => (
            [(g(Kind::Seventh), "bảy át"), (g(Kind::Major), "ba nốt")],
            "Hợp âm ba nốt nghe trọn vẹn, có thể dừng ở đó. \
             Bảy át có thêm quãng 7 thứ, nghe dày hơn và muốn đi tiếp.",
        ),
    };
    chords::page(0, &list, text, chords::spread(list.map(|c| c.0)))
}

/// A loudspeaker, for the section and for the button that plays.
pub fn picture() -> Drawing {
    let wave = |d: &str| Shape::Stroke { d: d.into(), x: 0.0, y: 0.0, width: 3.0 };
    let shapes = vec![
        Shape::Fill { d: "M4,16L13,16L25,5L25,43L13,32L4,32Z".into(), x: 0.0, y: 0.0 },
        wave("M32,17Q37,24 32,31"),
        wave("M39,10Q49,24 39,38"),
    ];
    Drawing { shapes, width: 48.0, height: 48.0 }
}

/// One of the staves after an answer.
pub struct AnswerStaff {
    pub staff: Drawing,
    /// "✓ Đúng là: 5 đúng".
    pub label: String,
    /// What was asked, not what was chosen wrongly.
    pub right: bool,
}

pub struct Ear {
    exercise: Exercise<Question>,
    /// The last wrong answer to this question.
    chosen: Option<usize>,
}

impl Ear {
    /// `stored` is what `to_stored` returned earlier; anything else is a fresh start. Every
    /// `random` here is in `0.0..1.0`.
    pub fn load(stored: Option<&str>, random: f64) -> Ear {
        Ear { exercise: Exercise::load(stored, random), chosen: None }
    }

    pub fn to_stored(&self) -> String {
        self.exercise.to_stored()
    }

    /// Opens a level, where it was left. `true` the first time: its page comes before the question.
    pub fn start(&mut self, level: usize, random: f64) -> bool {
        self.chosen = None;
        self.exercise.start(level, random)
    }

    pub fn level(&self) -> usize {
        self.exercise.level()
    }

    /// The level to go on with: the one after a level just passed.
    pub fn current(&self) -> usize {
        self.exercise.current()
    }

    /// Where the learner is: "cấp 3/10".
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

    /// `choice` counts the buttons of `options`; `ms` is the time since the end of the first
    /// playing, negative before that. Whether the answer is right now. After that, answers do
    /// nothing until `next`.
    pub fn answer(&mut self, choice: u32, ms: f64) -> bool {
        let right = self.exercise.answer(choice, ms);
        if let Some(wrong) = self.exercise.wrong() {
            self.chosen = Some(wrong as usize);
        }
        right
    }

    /// The next question once this one is right, or `passed`.
    pub fn next(&mut self, random: f64) {
        self.exercise.next(random);
        if self.solution().is_none() {
            self.chosen = None;
        }
    }

    /// Whether the right answer was given, so that it is time for `next`.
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

    pub fn options(&self) -> Vec<String> {
        self.exercise.options(&names(self.level()))
    }

    /// How long to leave an answer on screen before `next`, in ms: a chord is heard once more.
    pub fn show_ms(&self) -> u32 {
        if self.resounds() { Sound { notes: self.sound(), secs: NOTE_SECS }.ms() } else { SHOW_MS }
    }

    /// Whether `sound` is to be heard after a right answer too.
    pub fn resounds(&self) -> bool {
        matches!(self.exercise.question(), Question::Chord(_))
    }

    pub fn message(&self) -> String {
        let (choice, direction) = (self.exercise.choice(), self.level() == DIRECTION);
        let name = names(self.level())[choice];
        let chord = matches!(self.exercise.question(), Question::Chord(_));
        let said = match self.exercise.question() {
            Question::Chord(chord) => format!("đây là {}", chord.full_name()),
            _ if direction => DIRECTIONS[choice].1.into(),
            _ => name.to_string(),
        };
        match (self.solution(), self.wrong()) {
            (None, _) if direction => "Nốt sau cao hơn, thấp hơn hay bằng nốt trước?".into(),
            (None, _) if chord => "Bạn nghe thấy hợp âm nào?".into(),
            (None, _) => "Bạn nghe thấy quãng nào?".into(),
            (_, Some(_)) if direction || chord => format!("Chưa đúng, {said}. Bấm {name} để tiếp"),
            (_, Some(_)) => format!("Chưa đúng, đây là {said}. Bấm {name} để tiếp"),
            _ => format!("Đúng, {said}"),
        }
    }

    /// The question as `render_notes` takes it. After an answer a chord comes note by note first.
    pub fn sound(&self) -> Vec<(u32, Pitch)> {
        self.exercise.question().sound(self.solution().is_some(), 0)
    }

    /// The question as it would be if the wrong answer were right.
    fn mistaken(&self) -> Option<Question> {
        Some(self.exercise.question().with(self.level(), self.chosen?))
    }

    /// The wrong answer alone.
    pub fn wrong_sound(&self) -> Option<Vec<(u32, Pitch)>> {
        Some(self.mistaken()?.sound(true, 0))
    }

    /// The wrong answer, a rest, then the right one.
    pub fn both_sounds(&self) -> Option<Vec<(u32, Pitch)>> {
        let wrong = self.mistaken()?.sound(true, 0);
        // The same for every interval, those heard together too.
        let next = wrong.last().map_or(0, |n| n.0 + 2).max(3);
        Some([wrong, self.exercise.question().sound(true, next)].concat())
    }

    /// The notes, the wrong answer first. Nothing before an answer: it would give the answer away.
    pub fn staves(&self) -> Vec<AnswerStaff> {
        let Some(solution) = self.solution() else { return Vec::new() };
        let names = names(self.level());
        let wrong = self.chosen.zip(self.mistaken()).map(|(choice, q)| AnswerStaff {
            staff: q.staff(),
            label: format!("✗ Bạn chọn: {}", names[choice]),
            right: false,
        });
        let right = AnswerStaff {
            staff: self.exercise.question().staff(),
            label: format!("✓ Đúng là: {}", names[solution as usize]),
            right: true,
        };
        wrong.into_iter().chain([right]).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::{GOAL, Question as _};
    use crate::lesson::Step;
    use crate::view::STAFF_HEIGHT;

    const ALL: [&str; 12] = [
        "2 thứ", "2 trưởng", "3 thứ", "3 trưởng", "4 đúng", "4 tăng / 5 giảm", "5 đúng", "6 thứ", "6 trưởng",
        "7 thứ", "7 trưởng", "8 đúng",
    ];

    fn at(level: usize) -> Ear {
        let mut x = Ear::load(None, 0.0);
        x.start(level, 0.0);
        x
    }

    /// The question from E4, its answer counted among the options.
    fn from_e(level: usize, semitones: i32, way: Way, choice: usize) -> Ear {
        let mut x = at(level);
        x.exercise.ask_for(Question::Interval(Pair { first: 30, semitones, way }), choice);
        x
    }

    /// The intervals of a level, each with its answer.
    fn pairs(level: usize) -> Vec<(Pair, usize)> {
        let pair = |(q, choice)| match q {
            Question::Interval(pair) => (pair, choice),
            Question::Chord(_) => panic!("{q:?} at {level}"),
        };
        Question::all(level).into_iter().map(pair).collect()
    }

    /// Every chord question of a level, open.
    fn chords(level: usize) -> impl Iterator<Item = Ear> {
        Question::all(level).into_iter().map(move |(q, choice)| {
            let mut x = at(level);
            x.exercise.ask_for(q, choice);
            x
        })
    }

    fn midi(sound: &[(u32, Pitch)]) -> Vec<(u32, i32)> {
        sound.iter().map(|(at, p)| (*at, p.midi())).collect()
    }

    fn pass(level: usize, ms: f64) -> Pass {
        let mut x = at(level);
        for i in 0..GOAL {
            assert!(x.answer(x.exercise.choice() as u32, ms));
            x.next((i as f64 * 0.618) % 1.0);
        }
        x.passed().unwrap()
    }

    #[test]
    fn every_level_offers_its_answers() {
        let offered = [0, 1, 2, 3, 4, 5].map(|level| at(level).options().join(", "));
        assert_eq!(offered, [
            "Cao hơn, Thấp hơn, Bằng nhau",
            "3 trưởng, 5 đúng, 8 đúng",
            "3 thứ, 3 trưởng",
            "2 thứ, 2 trưởng",
            "4 đúng, 4 tăng / 5 giảm, 5 đúng",
            "6 thứ, 6 trưởng, 7 thứ, 7 trưởng",
        ]);
        assert_eq!(at(6).options(), ALL);
    }

    #[test]
    fn what_is_heard_has_the_interval_of_its_answer() {
        const SEMITONES: [(&str, i32); 13] = [
            ("Bằng nhau", 0), ("2 thứ", 1), ("2 trưởng", 2), ("3 thứ", 3), ("3 trưởng", 4), ("4 đúng", 5),
            ("4 tăng / 5 giảm", 6), ("5 đúng", 7), ("6 thứ", 8), ("6 trưởng", 9), ("7 thứ", 10), ("7 trưởng", 11),
            ("8 đúng", 12),
        ];
        for level in 0..7 {
            let (mut ways, mut firsts) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
            for (q, choice) in pairs(level) {
                let [(at, a), (then, b)] = q.sound(0);
                let (a, b) = (a.midi(), b.midi());
                // A3 is 57, C6 is 84.
                assert!((57..=84).contains(&a) && (57..=84).contains(&b), "{q:?}");
                let answer = names(level)[choice];
                match answer {
                    "Cao hơn" => assert!(b > a),
                    "Thấp hơn" => assert!(b < a),
                    _ => assert_eq!(SEMITONES.iter().find(|s| s.0 == answer).unwrap().1, (b - a).abs(), "{q:?}"),
                }
                ways.insert(if at == then { "together" } else if b < a { "falling" } else { "rising" });
                firsts.insert(a);
            }
            let expected = match level {
                0 => vec!["falling", "rising"],
                6 => vec!["falling", "rising", "together"],
                _ => vec!["rising"],
            };
            assert_eq!(ways.into_iter().collect::<Vec<_>>(), expected, "{level}");
            assert!(firsts.len() >= 9, "{level}: {firsts:?}");
        }
    }

    #[test]
    fn the_first_note_does_not_tell_which_answers_are_possible() {
        for level in 0..7 {
            let all = pairs(level);
            let answers = |first, way| {
                let same = all.iter().filter(|(q, _)| q.first == first && (level == 0 || q.way == way));
                same.map(|a| a.1).collect::<std::collections::BTreeSet<_>>().len()
            };
            assert!(all.iter().all(|(q, _)| answers(q.first, q.way) == at(level).options().len()), "{level}");
        }
    }

    #[test]
    fn a_miss_lets_the_wrong_interval_be_heard_then_the_right_one() {
        let mut x = from_e(4, 7, Way::Rising, 2);
        assert_eq!((x.message().as_str(), midi(&x.sound())), ("Bạn nghe thấy quãng nào?", vec![(0, 64), (1, 71)]));
        assert_eq!((x.staves().len(), x.wrong_sound(), x.both_sounds()), (0, None, None));

        assert!(!x.answer(0, 0.0));
        assert_eq!(x.message(), "Chưa đúng, đây là 5 đúng. Bấm 5 đúng để tiếp");
        assert_eq!(x.options(), ["✗ 4 đúng", "4 tăng / 5 giảm", "✓ 5 đúng"]);
        assert_eq!(midi(&x.both_sounds().unwrap()), [(0, 64), (1, 69), (3, 64), (4, 71)]);
        assert_eq!(midi(&x.wrong_sound().unwrap()), [(0, 64), (1, 69)]);
        let labels = |x: &Ear| x.staves().into_iter().map(|s| (s.label, s.right)).collect::<Vec<_>>();
        let two = [("✗ Bạn chọn: 4 đúng".to_string(), false), ("✓ Đúng là: 5 đúng".to_string(), true)];
        assert_eq!(labels(&x), two);

        assert!(x.answer(2, 0.0));
        assert_eq!((x.message().as_str(), labels(&x)), ("Đúng, 5 đúng", two.to_vec())); // nothing jumps away
        x.next(0.5);
        assert_eq!((x.staves().len(), x.wrong_sound()), (0, None));
        x.answer(x.exercise.choice() as u32, 0.0);
        assert_eq!(x.staves().len(), 1);
    }

    #[test]
    fn a_wrong_interval_is_heard_the_way_the_question_was() {
        let missed = |way| {
            let mut x = from_e(6, 7, way, 6);
            x.answer(5, 0.0);
            midi(&x.both_sounds().unwrap())
        };
        assert_eq!(missed(Way::Falling), [(0, 64), (1, 58), (3, 64), (4, 57)]);
        assert_eq!(missed(Way::Together), [(0, 64), (0, 70), (3, 64), (3, 71)]);
    }

    #[test]
    fn the_first_level_names_the_direction() {
        let mut x = from_e(0, 2, Way::Rising, 0);
        assert_eq!(x.message(), "Nốt sau cao hơn, thấp hơn hay bằng nốt trước?");
        x.answer(1, 0.0);
        assert_eq!(x.message(), "Chưa đúng, nốt sau cao hơn. Bấm Cao hơn để tiếp");
        assert_eq!(midi(&x.both_sounds().unwrap()), [(0, 64), (1, 62), (3, 64), (4, 66)]);
        x.answer(0, 0.0);
        assert_eq!(x.message(), "Đúng, nốt sau cao hơn");

        let mut x = from_e(0, 0, Way::Rising, 2);
        x.answer(0, 0.0);
        assert_eq!(midi(&x.both_sounds().unwrap()), [(0, 64), (1, 68), (3, 64), (4, 64)]);
    }

    #[test]
    fn stars_come_from_the_time_after_the_first_playing() {
        for level in 0..10 {
            let stars = [2400.0, 2500.0, 4900.0, 5000.0].map(|ms| pass(level, ms).stars);
            assert_eq!(stars, ["★★★", "★★☆", "★★☆", "★☆☆"]);
        }
        // Answered while the notes still sounded.
        assert_eq!(pass(0, -500.0).mean, "Trung bình 0,0 giây mỗi câu");
        assert_eq!(pass(0, 0.0).next.as_deref(), Some("Cấp 2 · 3, 5 và 8"));
    }

    #[test]
    fn pages_tell_the_truth() {
        for level in 0..7 {
            let guide = at(level).guide();
            assert!((2..=3).contains(&guide.text.matches('.').count()), "{}", guide.text);
            let labels = guide.staff.shapes.iter().filter_map(|s| match s {
                Shape::Text { text, .. } => Some(text.as_str()),
                _ => None,
            });
            for (label, pair) in labels.zip(guide.sound.notes.chunks(2)) {
                let [a, b] = [pair[0].1, pair[1].1];
                let (number, semitones) = (b.diatonic() - a.diatonic() + 1, b.midi() - a.midi());
                match label {
                    "cao hơn" | "đi lên" => assert!(semitones > 0),
                    "thấp hơn" | "đi xuống" => assert!(semitones < 0),
                    _ => assert!(INTERVALS.contains(&(number, semitones, label)), "{level}: {label}"),
                }
            }
        }
        for (level, labels) in [(7, ["trưởng", "thứ"]), (8, ["giảm", "tăng"]), (9, ["bảy át", "ba nốt"])] {
            let guide = at(level).guide();
            assert!((2..=3).contains(&guide.text.matches('.').count()), "{}", guide.text);
            let shown: Vec<_> = guide.staff.shapes.iter().filter_map(|s| match s {
                Shape::Text { text, .. } => Some(text.as_str()),
                _ => None,
            }).collect();
            assert_eq!(shown, labels);
        }
        assert_eq!(at(2).guide().sound.notes[0].1, Pitch { step: Step::C, octave: 4, alter: 0 });
    }

    #[test]
    fn the_chord_levels_offer_their_answers() {
        assert_eq!(at(7).options(), ["Trưởng", "Thứ"]);
        assert_eq!(at(8).options(), ["Trưởng", "Thứ", "Giảm", "Tăng"]);
        assert_eq!(at(9).options(), ["Ba nốt", "Bảy át"]);
        assert_eq!(at(7).title(), "Cấp 8 · Hợp âm");
    }

    #[test]
    fn a_chord_has_the_sound_of_its_answer_and_its_root_does_not_tell_which() {
        for level in [7, 8, 9] {
            let mut answers = std::collections::BTreeMap::<i32, std::collections::BTreeSet<String>>::new();
            for x in chords(level) {
                let heard = midi(&x.sound());
                assert!(heard.iter().all(|n| n.0 == 0 && (57..=84).contains(&n.1)), "together: {heard:?}");
                let above: Vec<_> = heard.iter().map(|n| n.1 - heard[0].1).collect();
                let answer = &x.options()[x.exercise.choice()];
                let expected: &[&[i32]] = match answer.as_str() {
                    "Trưởng" => &[&[0, 4, 7]],
                    "Thứ" => &[&[0, 3, 7]],
                    "Giảm" => &[&[0, 3, 6]],
                    "Tăng" => &[&[0, 4, 8]],
                    "Ba nốt" => &[&[0, 4, 7], &[0, 3, 7]],
                    _ => &[&[0, 4, 7, 10]],
                };
                assert!(expected.contains(&above.as_slice()), "{answer}: {above:?}");
                answers.entry(heard[0].1).or_default().insert(answer.clone());
            }
            assert!(answers.len() >= 9, "{level}: {answers:?}");
            assert!(answers.values().all(|a| a.len() == at(level).options().len()), "{level}: {answers:?}");
        }
    }

    #[test]
    fn a_chord_comes_note_by_note_only_after_the_answer() {
        // C4 E4 G4.
        let c_major = |level| chords(level).find(|x| midi(&x.sound()) == [(0, 60), (0, 64), (0, 67)]).unwrap();
        let mut x = c_major(7);
        assert_eq!((x.message().as_str(), x.staves().len()), ("Bạn nghe thấy hợp âm nào?", 0));
        assert!(x.answer(0, 0.0) && x.resounds());
        assert_eq!(x.message(), "Đúng, đây là Đô trưởng (C)");
        assert_eq!(midi(&x.sound()), [(0, 60), (1, 64), (2, 67), (3, 60), (3, 64), (3, 67)]);
        // Four places of 0.6 s.
        assert!((2400..2900).contains(&x.show_ms()), "{}", x.show_ms());

        let mut x = c_major(9);
        assert!(!x.answer(1, 0.0));
        assert_eq!(x.message(), "Chưa đúng, đây là Đô trưởng (C). Bấm Ba nốt để tiếp");
        let seventh = [(0, 60), (1, 64), (2, 67), (3, 70), (4, 60), (4, 64), (4, 67), (4, 70)];
        assert_eq!(midi(&x.wrong_sound().unwrap()), seventh);
        let triad = [(6, 60), (7, 64), (8, 67), (9, 60), (9, 64), (9, 67)];
        assert_eq!(midi(&x.both_sounds().unwrap()), [&seventh[..], &triad].concat());
        assert_eq!(x.staves().iter().map(|s| s.label.as_str()).collect::<Vec<_>>(), ["✗ Bạn chọn: Bảy át", "✓ Đúng là: Ba nốt"]);

        let x = at(6);
        assert_eq!((x.resounds(), x.show_ms()), (false, 1100));
    }

    #[test]
    fn progress_stored_with_seven_levels_still_loads() {
        let zero = r#"{"points":0,"stars":0,"answers":0,"ms":0.0}"#;
        let stored = format!(
            r#"{{"level":6,"levels":[{{"points":7,"stars":0,"answers":9,"ms":21000.5}},{},{{"points":0,"stars":2,"answers":0,"ms":0.0}}],"seen":[true,false,false,false,false,false,true]}}"#,
            [zero; 5].join(","),
        );
        let mut x = Ear::load(Some(&stored), 0.0);
        let states: Vec<_> = x.rows().into_iter().map(|l| l.state).collect();
        assert_eq!((states[0].as_str(), states[6].as_str(), states[7..].join(", ")), ("Đang học 7/20", "★★☆", "Chưa học, Chưa học, Chưa học".into()));
        // The last level was passed: now there is one after it, with a page not seen yet.
        assert_eq!((x.current(), x.place().as_str()), (7, "cấp 8/10"));
        assert!(!x.start(6, 0.0) && x.start(7, 0.0));
    }

    #[test]
    fn progress_survives_a_restart() {
        let mut x = at(3);
        x.answer(x.exercise.choice() as u32, 100.0);
        let mut back = Ear::load(Some(&x.to_stored()), 0.0);
        assert_eq!((back.level(), back.points(), back.place().as_str()), (3, 1, "cấp 4/10"));
        assert!(!back.start(3, 0.0) && back.start(0, 0.0));
    }

    #[test]
    fn every_question_stays_inside_the_drawing() {
        for level in 0..10 {
            for (q, _) in Question::all(level) {
                for s in q.staff().shapes {
                    if let Shape::Fill { y, .. } | Shape::Line { y1: y, .. } = s {
                        assert!((6.0..=STAFF_HEIGHT - 6.0).contains(&y), "{q:?}");
                    }
                }
            }
        }
    }
}
