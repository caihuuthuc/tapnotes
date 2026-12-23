//! Learning chords (hợp âm): triads and their inversions, the dominant seventh, and what the chords
//! on degrees I, IV and V are in a key. Seven levels.

use crate::intervals::{Keyboard, Note};
use crate::keys::{Guide, Key, SIGNATURES, Sound, letter};
use crate::lesson::{Hand, Pitch};
use crate::level::{self, Exercise, LevelRow, Limits, Pass};
use crate::notation::{bottom_line, step_offset};
use crate::reading::{key_alter, rare, signed};
use crate::view::{Drawing, chords, keyboard};

/// Title and what is in it.
const LEVELS: [(&str, &str); 7] = [
    ("Trưởng hay thứ", "Ba nốt, thể gốc"),
    ("Bốn loại", "Thêm giảm, tăng"),
    ("Tên hợp âm", "Nốt không có dấu"),
    ("Thể đảo", "Thể gốc, đảo 1, đảo 2"),
    ("Bảy át", "Ba nốt hay bảy át"),
    ("I, IV, V giọng trưởng", "Hoá biểu 0–4 dấu"),
    ("I, IV, V giọng thứ", "Bậc V là trưởng"),
];
const TWO_KINDS: usize = 0;
const FOUR_KINDS: usize = 1;
const NAMES: usize = 2;
const INVERSIONS: usize = 3;
const SEVENTHS: usize = 4;
const MAJOR_KEYS: usize = 5;
const MINOR_KEYS: usize = 6;

/// How long each note sounds, and then the whole chord.
const NOTE_SECS: f64 = 0.5;

const INVERSION_NAMES: [&str; 3] = ["Thể gốc", "Đảo 1", "Đảo 2"];
/// The answers where a chord is a triad or a dominant seventh.
pub(crate) const SEVENTH_NAMES: [&str; 2] = ["Ba nốt", "Bảy át"];
/// The degrees asked about, and how many steps above the tonic they are.
const DEGREES: [(&str, i32); 3] = [("I", 0), ("IV", 3), ("V", 4)];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Kind {
    Major,
    Minor,
    Diminished,
    Augmented,
    /// The dominant seventh.
    Seventh,
}

impl Kind {
    pub const TRIADS: [Kind; 4] = [Kind::Major, Kind::Minor, Kind::Diminished, Kind::Augmented];

    /// Semitones from each note to the next, in root position.
    fn thirds(self) -> &'static [i32] {
        match self {
            Kind::Major => &[4, 3],
            Kind::Minor => &[3, 4],
            Kind::Diminished => &[3, 3],
            Kind::Augmented => &[4, 4],
            Kind::Seventh => &[4, 3, 3],
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Kind::Major => "Trưởng",
            Kind::Minor => "Thứ",
            Kind::Diminished => "Giảm",
            Kind::Augmented => "Tăng",
            Kind::Seventh => "Bảy",
        }
    }

    /// What follows the letter in a symbol.
    fn suffix(self) -> &'static str {
        match self {
            Kind::Major => "",
            Kind::Minor => "m",
            Kind::Diminished => "°",
            Kind::Augmented => "+",
            Kind::Seventh => "7",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Chord {
    /// Where the root is in root position.
    pub root: Note,
    pub kind: Kind,
    /// How many of the lowest notes are an octave higher.
    pub inversion: usize,
}

impl Chord {
    /// In root position, if every note can be written with one sign at most.
    pub fn new(root: Note, kind: Kind) -> Option<Chord> {
        let chord = Chord { root, kind, inversion: 0 };
        chord.notes().iter().all(|n| n.1.abs() <= 1).then_some(chord)
    }

    /// From low to high.
    pub fn notes(self) -> Vec<Note> {
        let mut midi = pitch(self.root).midi();
        let mut notes = vec![self.root];
        for (i, third) in (1..).zip(self.kind.thirds()) {
            midi += third;
            let d = self.root.0 + 2 * i;
            notes.push((d, (midi - pitch((d, 0)).midi()) as i8));
        }
        notes[..self.inversion].iter_mut().for_each(|n| n.0 += 7);
        notes.rotate_left(self.inversion);
        notes
    }

    pub fn pitches(self) -> Vec<Pitch> {
        self.notes().into_iter().map(pitch).collect()
    }

    fn root_name(self) -> (usize, i8) {
        (self.root.0.rem_euclid(7) as usize, self.root.1)
    }

    /// "La thứ".
    fn name(self) -> String {
        let (name, sign) = self.root_name();
        format!("{} {}", signed(name, sign), self.kind.name().to_lowercase())
    }

    /// "Am".
    fn symbol(self) -> String {
        let (name, sign) = self.root_name();
        format!("{}{}", letter(name, sign), self.kind.suffix())
    }

    /// "La thứ (Am)".
    pub fn full_name(self) -> String {
        format!("{} ({})", self.name(), self.symbol())
    }

    /// The notes one by one from `place` on, then all of them together; each with its place.
    pub fn spread(self, place: u32) -> Vec<(u32, Pitch)> {
        let notes = self.pitches();
        let together = place + notes.len() as u32;
        (place..).zip(notes.clone()).chain(notes.into_iter().map(|p| (together, p))).collect()
    }

    fn keyboard(self) -> Keyboard {
        let notes = self.pitches();
        let gaps: Vec<_> = notes.windows(2).map(|p| (p[1].midi() - p[0].midi()).to_string()).collect();
        Keyboard { drawing: keyboard(&notes), caption: format!("{} nửa cung", gaps.join(" + ")) }
    }
}

fn pitch((d, sign): Note) -> Pitch {
    Pitch::from_diatonic(d, sign)
}

/// Chords on the staff under a key signature, each with a label under it. A note has a sign before
/// it where the signature does not give it, as the raised third of V in a minor key.
pub(crate) fn draw(hand: Hand, signature: i8, list: &[(Chord, &str)]) -> Drawing {
    let written = |(d, sign): Note| {
        let given = key_alter(signature, d.rem_euclid(7) as usize);
        (step_offset(hand, d), (sign != given).then_some(sign))
    };
    let list: Vec<_> =
        list.iter().map(|&(chord, label)| (chord.notes().into_iter().map(written).collect(), label)).collect();
    chords(hand, signature, &list)
}

/// The chord on a degree of a key, `up` steps above the tonic, whose place is `tonic`. In a minor
/// key V is major, from harmonic minor.
fn on_degree(key: Key, tonic: i32, up: i32) -> Chord {
    let d = tonic + up;
    let kind = if key.minor && up != 4 { Kind::Minor } else { Kind::Major };
    Chord { root: (d, key_alter(key.signature, d.rem_euclid(7) as usize)), kind, inversion: 0 }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Question {
    bass: bool,
    chord: Chord,
    /// Whose degree is asked for.
    key: Option<Key>,
}

impl Question {
    fn hand(self) -> Hand {
        if self.bass { Hand::Left } else { Hand::Right }
    }

    /// At most one ledger line below the staff and one above.
    fn fits(self) -> bool {
        self.chord.notes().iter().all(|n| (-2..=10).contains(&step_offset(self.hand(), n.0)))
    }
}

/// Every chord of a level with its answer and the key it is in, wherever its root may be.
fn questions(level: usize, d: i32) -> Vec<(Chord, Option<Key>, usize)> {
    let of = |kinds: &'static [Kind], signs: &'static [i8]| {
        let chords = kinds.iter().flat_map(move |&kind| signs.iter().filter_map(move |&sign| Chord::new((d, sign), kind)));
        chords.filter(|c| !c.notes().iter().any(|&(d, sign)| rare(d.rem_euclid(7) as usize, sign)))
    };
    const SIGNS: &[i8] = &[-1, 0, 1];
    let place = |kind| Kind::TRIADS.iter().position(|&k| k == kind).expect("a triad");
    match level {
        TWO_KINDS => of(&[Kind::Major, Kind::Minor], SIGNS).map(|c| (c, None, place(c.kind))).collect(),
        FOUR_KINDS => of(&Kind::TRIADS, SIGNS).map(|c| (c, None, place(c.kind))).collect(),
        NAMES => {
            let plain = of(&Kind::TRIADS, &[0]).filter(|c| c.notes().iter().all(|n| n.1 == 0));
            plain.map(|c| (c, None, c.root_name().0)).collect()
        }
        INVERSIONS => of(&Kind::TRIADS, SIGNS)
            .flat_map(|c| [0, 1, 2].map(|inversion| (Chord { inversion, ..c }, None, inversion)))
            .collect(),
        SEVENTHS => of(&[Kind::Major, Kind::Minor, Kind::Seventh], SIGNS)
            .map(|c| (c, None, (c.kind == Kind::Seventh) as usize))
            .collect(),
        _ => {
            let keys = SIGNATURES.map(|signature| Key { signature, minor: level == MINOR_KEYS });
            let keys = keys.into_iter().filter(|key| key.tonic().0 == d.rem_euclid(7) as usize);
            let degrees = |key| DEGREES.iter().enumerate().map(move |(i, &(_, up))| (on_degree(key, d, up), Some(key), i));
            keys.flat_map(degrees).collect()
        }
    }
}

impl level::Question for Question {
    const LEVELS: &'static [(&'static str, &'static str)] = &LEVELS;

    fn limits(level: usize) -> Limits {
        let two = match level {
            SEVENTHS => 5000.0,
            MAJOR_KEYS | MINOR_KEYS => 10_000.0,
            _ => 8000.0,
        };
        Limits { two, three: two / 2.0, slowest: two * 3.0 }
    }

    fn all(level: usize) -> Vec<(Question, usize)> {
        let on = |hand: Hand| {
            // The root of an inversion may be below what is seen, the tonic too.
            let roots = (-9..=10).map(move |offset| bottom_line(hand) + offset);
            let new = move |(chord, key, i)| (Question { bass: hand == Hand::Left, chord, key }, i);
            roots.flat_map(move |d| questions(level, d)).map(new).filter(|(q, _)| q.fits())
        };
        on(Hand::Right).chain(on(Hand::Left)).collect()
    }
}

/// A page about chords: they are on the staff with their labels, the first one is on the keyboard.
pub(crate) fn page(signature: i8, list: &[(Chord, &str)], text: &'static str, sound: Sound) -> Guide {
    Guide { staff: draw(Hand::Right, signature, list), keyboard: list[0].0.keyboard(), text, sound }
}

/// Each chord spread out, with a rest before the next.
pub(crate) fn spread(list: &[(Chord, &str)]) -> Sound {
    let mut place = 0;
    let mut notes = Vec::new();
    for (chord, _) in list {
        notes.extend(chord.spread(place));
        place = notes.last().map_or(0, |n: &(u32, Pitch)| n.0 + 2);
    }
    Sound { notes, secs: NOTE_SECS }
}

fn guide(level: usize) -> Guide {
    use Kind::*;
    // C4 to B4.
    const C: i32 = 28;
    const G: i32 = 32;
    const A: i32 = 33;
    const B: i32 = 34;
    let chord = |d, kind| Chord { root: (d, 0), kind, inversion: 0 };
    let (list, text) = match level {
        TWO_KINDS => (
            vec![(chord(C, Major), "trưởng"), (chord(C, Minor), "thứ")],
            "Hợp âm ba có ba nốt chồng lên nhau, nốt nọ cách nốt kia một quãng 3. \
             Hợp âm trưởng có 4 nửa cung ở dưới, 3 ở trên. \
             Hợp âm thứ ngược lại: 3 ở dưới, 4 ở trên.",
        ),
        FOUR_KINDS => (
            vec![(chord(B, Diminished), "giảm"), (chord(C, Augmented), "tăng")],
            "Đếm nửa cung của hai quãng 3, từ dưới lên. \
             Trưởng là 4 + 3, thứ là 3 + 4. \
             Giảm có hai quãng hẹp, 3 + 3; tăng có hai quãng rộng, 4 + 4.",
        ),
        NAMES => (
            vec![(chord(A, Minor), "La thứ"), (chord(G, Major), "Sol trưởng")],
            "Khi ba nốt cách đều, nốt dưới cùng là nốt gốc và cho tên hợp âm. \
             Ký hiệu là chữ cái của nốt gốc: để trống là trưởng, thêm m là thứ, thêm ° là giảm. \
             La Đô Mi là La thứ (Am), Sol Si Rê là Sol trưởng (G).",
        ),
        INVERSIONS => {
            let c = chord(C, Major);
            let turned = |inversion| Chord { inversion, ..c };
            (
                vec![(c, "thể gốc"), (turned(1), "đảo 1"), (turned(2), "đảo 2")],
                "Thể gốc có nốt gốc ở dưới cùng, ba nốt cách đều. \
                 Đưa nốt gốc lên trên là đảo 1, đưa thêm nốt kế tiếp lên là đảo 2. \
                 Nhìn nhanh: đảo 1 có khoảng rộng ở trên, đảo 2 có khoảng rộng ở dưới.",
            )
        }
        SEVENTHS => (
            vec![(chord(G, Seventh), "Sol bảy"), (chord(G, Major), "Sol trưởng")],
            "Bảy át có bốn nốt: một hợp âm trưởng, thêm một quãng 3 thứ ở trên. \
             Từ nốt gốc tới nốt trên cùng là quãng 7 thứ. \
             Ký hiệu thêm số 7: Sol Si Rê Fa là Sol bảy (G7).",
        ),
        MAJOR_KEYS => (
            degrees(Key { signature: 0, minor: false }, C),
            "Hợp âm bậc I, IV và V dựng trên nốt bậc I, IV và V của gam. \
             Ở giọng trưởng, cả ba đều là hợp âm trưởng. \
             Ở giọng Đô trưởng, đó là Đô trưởng (C), Fa trưởng (F) và Sol trưởng (G).",
        ),
        _ => (
            degrees(Key { signature: 0, minor: true }, A),
            "Ở giọng thứ, hợp âm bậc I và IV là thứ. \
             Bậc V là trưởng, lấy từ gam thứ hoà thanh, nên nốt giữa có dấu ♯ hoặc ♮. \
             Ở giọng La thứ, đó là La thứ (Am), Rê thứ (Dm) và Mi trưởng (E) với Sol♯.",
        ),
    };
    let sound = if level >= MAJOR_KEYS {
        // One after the other, to hear how they lead to each other.
        let at = |(i, (chord, _)): (u32, &(Chord, &str))| chord.pitches().into_iter().map(move |p| (i, p));
        Sound { notes: (0..).zip(&list).flat_map(at).collect(), secs: 2.0 * NOTE_SECS }
    } else {
        spread(&list)
    };
    page(0, &list, text, sound)
}

fn degrees(key: Key, tonic: i32) -> Vec<(Chord, &'static str)> {
    DEGREES.map(|(name, up)| (on_degree(key, tonic, up), name)).to_vec()
}

/// A picture for the topic: C major.
pub fn picture() -> Drawing {
    draw(Hand::Right, 0, &[(Chord { root: (32, 0), kind: Kind::Major, inversion: 0 }, "")])
}

/// What the buttons say, and the symbols under them if they have any.
fn answers(level: usize) -> (Vec<String>, Vec<String>) {
    let plain = |names: &[&str]| (names.iter().map(|n| n.to_string()).collect(), Vec::new());
    match level {
        TWO_KINDS => plain(&[Kind::Major, Kind::Minor].map(Kind::name)),
        FOUR_KINDS => plain(&Kind::TRIADS.map(Kind::name)),
        NAMES => {
            use Kind::*;
            // The kinds of the chords without a sign, from Đô up.
            let kinds = [Major, Minor, Minor, Major, Major, Minor, Diminished];
            (0..).zip(kinds).map(|(d, kind)| Chord { root: (d, 0), kind, inversion: 0 }).map(|c| (c.name(), c.symbol())).unzip()
        }
        INVERSIONS => plain(&INVERSION_NAMES),
        SEVENTHS => plain(&SEVENTH_NAMES),
        _ => plain(&DEGREES.map(|d| d.0)),
    }
}

pub struct Chords {
    exercise: Exercise<Question>,
}

impl Chords {
    /// `stored` is what `to_stored` returned earlier; anything else is a fresh start. Every
    /// `random` here is in `0.0..1.0`.
    pub fn load(stored: Option<&str>, random: f64) -> Chords {
        Chords { exercise: Exercise::load(stored, random) }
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
        self.level() >= MAJOR_KEYS
    }

    /// What the buttons say.
    pub fn options(&self) -> Vec<String> {
        let names = answers(self.level()).0;
        self.exercise.options(&names.iter().map(String::as_str).collect::<Vec<_>>())
    }

    /// The international symbol under each of `options`; empty where the answers are not chords.
    pub fn symbols(&self) -> Vec<String> {
        answers(self.level()).1
    }

    pub fn message(&self) -> String {
        let Question { chord, key, .. } = self.exercise.question();
        let name = &answers(self.level()).0[self.exercise.choice()];
        let full = chord.full_name();
        let this = format!("đây là {full}");
        let (ask, fact) = match (self.level(), key) {
            (_, Some(key)) => {
                let key = key.full_name();
                (format!("{key}. Hợp âm này ở bậc mấy?"), format!("{full} là bậc {name} của {key}"))
            }
            (TWO_KINDS, _) => ("Hợp âm này là trưởng hay thứ?".into(), this),
            (NAMES, _) => ("Hợp âm này tên gì?".into(), this),
            (INVERSIONS, _) => (format!("{full} đang ở thể nào?"), format!("{full} đang ở {}", name.to_lowercase())),
            (SEVENTHS, _) => ("Hợp âm này là ba nốt hay bảy át?".into(), this),
            _ => ("Hợp âm này là loại nào?".into(), this),
        };
        match (self.solution(), self.wrong()) {
            (None, _) => ask,
            (_, Some(_)) => format!("Chưa đúng, {fact}. Bấm {name} để tiếp"),
            _ => format!("Đúng, {fact}"),
        }
    }

    /// What to hear after an answer: the notes one by one, then together.
    pub fn sound(&self) -> Sound {
        spread(&[(self.exercise.question().chord, "")])
    }

    /// The staff with the chord on it.
    pub fn staff(&self) -> Drawing {
        let q = self.exercise.question();
        draw(q.hand(), q.key.map_or(0, |key| key.signature), &[(q.chord, "")])
    }

    /// Only after a wrong answer: before, it would give the chord away.
    pub fn keyboard(&self) -> Option<Keyboard> {
        self.exercise.was_missed().then(|| self.exercise.question().chord.keyboard())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::{GOAL, Question as _};
    use crate::view::{STAFF_HEIGHT, Shape};
    use std::collections::BTreeSet;

    /// Chords as a textbook spells them.
    const SPELLED: [(&str, &str); 24] = [
        ("Đô trưởng (C)", "Đô Mi Sol"), ("Rê trưởng (D)", "Rê Fa♯ La"), ("Mi♭ trưởng (E♭)", "Mi♭ Sol Si♭"),
        ("La♭ trưởng (A♭)", "La♭ Đô Mi♭"), ("Si trưởng (B)", "Si Rê♯ Fa♯"),
        ("Đô thứ (Cm)", "Đô Mi♭ Sol"), ("Fa♯ thứ (F♯m)", "Fa♯ La Đô♯"), ("La thứ (Am)", "La Đô Mi"),
        ("Fa thứ (Fm)", "Fa La♭ Đô"), ("Si♭ thứ (B♭m)", "Si♭ Rê♭ Fa"),
        ("Si giảm (B°)", "Si Rê Fa"), ("Đô giảm (C°)", "Đô Mi♭ Sol♭"), ("Fa♯ giảm (F♯°)", "Fa♯ La Đô"),
        ("Sol♯ giảm (G♯°)", "Sol♯ Si Rê"),
        ("Đô tăng (C+)", "Đô Mi Sol♯"), ("Fa tăng (F+)", "Fa La Đô♯"), ("Si♭ tăng (B♭+)", "Si♭ Rê Fa♯"),
        ("Mi♭ tăng (E♭+)", "Mi♭ Sol Si"),
        ("Sol bảy (G7)", "Sol Si Rê Fa"), ("Đô bảy (C7)", "Đô Mi Sol Si♭"), ("Rê bảy (D7)", "Rê Fa♯ La Đô"),
        ("Si bảy (B7)", "Si Rê♯ Fa♯ La"), ("Mi♭ bảy (E♭7)", "Mi♭ Sol Si♭ Rê♭"), ("La♭ bảy (A♭7)", "La♭ Đô Mi♭ Sol♭"),
    ];

    /// Of every key: its name, the chords on I, IV and V, and the third of V.
    #[rustfmt::skip]
    const KEYS: [(i8, bool, &str, [&str; 3], &str); 18] = [
        (0, false, "Đô trưởng (C)", ["Đô trưởng (C)", "Fa trưởng (F)", "Sol trưởng (G)"], "Si"),
        (1, false, "Sol trưởng (G)", ["Sol trưởng (G)", "Đô trưởng (C)", "Rê trưởng (D)"], "Fa♯"),
        (2, false, "Rê trưởng (D)", ["Rê trưởng (D)", "Sol trưởng (G)", "La trưởng (A)"], "Đô♯"),
        (3, false, "La trưởng (A)", ["La trưởng (A)", "Rê trưởng (D)", "Mi trưởng (E)"], "Sol♯"),
        (4, false, "Mi trưởng (E)", ["Mi trưởng (E)", "La trưởng (A)", "Si trưởng (B)"], "Rê♯"),
        (-1, false, "Fa trưởng (F)", ["Fa trưởng (F)", "Si♭ trưởng (B♭)", "Đô trưởng (C)"], "Mi"),
        (-2, false, "Si♭ trưởng (B♭)", ["Si♭ trưởng (B♭)", "Mi♭ trưởng (E♭)", "Fa trưởng (F)"], "La"),
        (-3, false, "Mi♭ trưởng (E♭)", ["Mi♭ trưởng (E♭)", "La♭ trưởng (A♭)", "Si♭ trưởng (B♭)"], "Rê"),
        (-4, false, "La♭ trưởng (A♭)", ["La♭ trưởng (A♭)", "Rê♭ trưởng (D♭)", "Mi♭ trưởng (E♭)"], "Sol"),
        (0, true, "La thứ (Am)", ["La thứ (Am)", "Rê thứ (Dm)", "Mi trưởng (E)"], "Sol♯"),
        (1, true, "Mi thứ (Em)", ["Mi thứ (Em)", "La thứ (Am)", "Si trưởng (B)"], "Rê♯"),
        (2, true, "Si thứ (Bm)", ["Si thứ (Bm)", "Mi thứ (Em)", "Fa♯ trưởng (F♯)"], "La♯"),
        (3, true, "Fa♯ thứ (F♯m)", ["Fa♯ thứ (F♯m)", "Si thứ (Bm)", "Đô♯ trưởng (C♯)"], "Mi♯"),
        (4, true, "Đô♯ thứ (C♯m)", ["Đô♯ thứ (C♯m)", "Fa♯ thứ (F♯m)", "Sol♯ trưởng (G♯)"], "Si♯"),
        (-1, true, "Rê thứ (Dm)", ["Rê thứ (Dm)", "Sol thứ (Gm)", "La trưởng (A)"], "Đô♯"),
        (-2, true, "Sol thứ (Gm)", ["Sol thứ (Gm)", "Đô thứ (Cm)", "Rê trưởng (D)"], "Fa♯"),
        (-3, true, "Đô thứ (Cm)", ["Đô thứ (Cm)", "Fa thứ (Fm)", "Sol trưởng (G)"], "Si"),
        (-4, true, "Fa thứ (Fm)", ["Fa thứ (Fm)", "Si♭ thứ (B♭m)", "Đô trưởng (C)"], "Mi"),
    ];

    /// Evenly spread and the same every time.
    fn randoms() -> impl Iterator<Item = f64> {
        let mut seed = 1u64;
        std::iter::repeat_with(move || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 11) as f64 / (1u64 << 53) as f64
        })
    }

    fn at(level: usize) -> Chords {
        let mut x = Chords::load(None, 0.0);
        x.start(level, 0.0);
        x
    }

    /// Every question of a level, open.
    fn all(level: usize) -> impl Iterator<Item = (Question, Chords)> {
        Question::all(level).into_iter().map(move |(q, choice)| {
            let mut x = at(level);
            x.exercise.ask_for(q, choice);
            (q, x)
        })
    }

    /// The first question whose right answer says this.
    fn ask(level: usize, fact: &str) -> Chords {
        let found = all(level).find(|(q, _)| {
            let mut x = at(level);
            let choice = Question::all(level).iter().find(|a| a.0 == *q).unwrap().1;
            x.exercise.ask_for(*q, choice);
            solve(&mut x) == fact
        });
        found.unwrap_or_else(|| panic!("{fact:?} is not asked at {level}")).1
    }

    /// Answers right and returns the message without "Đúng, ".
    fn solve(x: &mut Chords) -> String {
        assert!(x.answer(x.exercise.choice() as u32, 0.0));
        x.message().strip_prefix("Đúng, ").unwrap().to_string()
    }

    /// The names of the notes heard one by one.
    fn heard(x: &Chords) -> Vec<String> {
        let notes = x.sound().notes;
        let alone = notes.len() / 2;
        notes[..alone].iter().map(|(_, p)| p.name_vi().trim_end_matches(|c: char| c.is_ascii_digit()).to_string()).collect()
    }

    /// How many signs are on the staff.
    fn signs(x: &Chords) -> usize {
        x.staff().shapes.iter().filter(|s| matches!(s, Shape::Fill { .. })).count() - 1 - heard(x).len()
    }

    #[test]
    fn chords_are_spelled_and_named_as_in_a_textbook() {
        let mut seen = BTreeSet::new();
        for level in [0, 1, 2, 4] {
            for (q, mut x) in all(level) {
                let said = solve(&mut x);
                let name = said.strip_prefix("đây là ").unwrap();
                let answer = x.options()[x.exercise.choice()].replace("✓ ", "").to_lowercase();
                match level {
                    0 | 1 => assert!(name.contains(&format!(" {answer} (")), "{name}: {answer}"),
                    2 => assert!(name.to_lowercase().starts_with(&answer), "{name}: {answer}"),
                    _ => assert_eq!(name.contains(" bảy ("), answer == "bảy át", "{name}: {answer}"),
                }
                if let Some((name, notes)) = SPELLED.iter().find(|s| s.0 == name) {
                    assert_eq!(heard(&x).join(" "), *notes, "{name}");
                    seen.insert(*name);
                }
                let gaps: Vec<_> = q.chord.pitches().windows(2).map(|p| p[1].midi() - p[0].midi()).collect();
                let expected: &[i32] = match name.split(' ').nth(1).unwrap() {
                    "trưởng" => &[4, 3],
                    "thứ" => &[3, 4],
                    "giảm" => &[3, 3],
                    "tăng" => &[4, 4],
                    _ => &[4, 3, 3],
                };
                assert_eq!(gaps, expected, "{name}");
                // Every note with a sign has it drawn.
                assert_eq!(signs(&x), heard(&x).iter().filter(|n| n.ends_with(['♯', '♭'])).count(), "{name}");
            }
        }
        assert_eq!(seen.len(), SPELLED.len(), "{seen:?}");
    }

    #[test]
    fn an_inversion_is_told_by_its_lowest_note() {
        let mut kinds = BTreeSet::new();
        for (q, mut x) in all(3) {
            let ask = x.message();
            let name = ask.strip_suffix(" đang ở thể nào?").unwrap().to_string();
            let said = solve(&mut x);
            let place = ["thể gốc", "đảo 1", "đảo 2"].iter().position(|p| said == format!("{name} đang ở {p}")).unwrap();
            kinds.insert((q.chord.kind, place));
            if let Some((_, notes)) = SPELLED.iter().find(|s| s.0 == name) {
                let mut notes: Vec<_> = notes.split(' ').collect();
                notes.rotate_left(place);
                assert_eq!(heard(&x), notes, "{said}");
            }
            let midi: Vec<_> = q.chord.pitches().iter().map(|p| p.midi()).collect();
            assert!(midi.windows(2).all(|m| m[0] < m[1]) && midi[2] - midi[0] < 12, "{said}: {midi:?}");
        }
        assert_eq!(kinds.len(), 12);
    }

    #[test]
    fn degrees_one_four_and_five_of_every_key() {
        for (signature, minor, key, chords, third) in KEYS {
            let mut bass = BTreeSet::new();
            let mut asked = BTreeSet::new();
            for (q, mut x) in all(if minor { 6 } else { 5 }).filter(|(q, _)| q.key == Some(Key { signature, minor })) {
                assert_eq!((x.message(), x.counting()), (format!("{key}. Hợp âm này ở bậc mấy?"), true));
                let said = solve(&mut x);
                let (chord, degree) = said.strip_suffix(&format!(" của {key}")).unwrap().split_once(" là bậc ").unwrap();
                let place = ["I", "IV", "V"].iter().position(|d| *d == degree).unwrap();
                assert_eq!(chord, chords[place], "{key}");
                // Only the raised third of V has a sign of its own.
                assert_eq!(signs(&x), signature.unsigned_abs() as usize + (minor && place == 2) as usize, "{said}");
                if place == 2 {
                    assert_eq!(heard(&x)[1], third, "{key}");
                }
                asked.insert(place);
                bass.insert(q.bass);
            }
            assert_eq!((asked.len(), bass.len()), (3, 2), "{key}");
        }
    }

    #[test]
    fn every_level_offers_its_answers() {
        assert_eq!(at(0).options(), ["Trưởng", "Thứ"]);
        assert_eq!(at(1).options(), ["Trưởng", "Thứ", "Giảm", "Tăng"]);
        assert_eq!(at(2).options(), ["Đô trưởng", "Rê thứ", "Mi thứ", "Fa trưởng", "Sol trưởng", "La thứ", "Si giảm"]);
        assert_eq!(at(2).symbols(), ["C", "Dm", "Em", "F", "G", "Am", "B°"]);
        assert_eq!(at(3).options(), ["Thể gốc", "Đảo 1", "Đảo 2"]);
        assert_eq!(at(4).options(), ["Ba nốt", "Bảy át"]);
        for level in [5, 6] {
            assert_eq!(at(level).options(), ["I", "IV", "V"]);
        }
        for level in [0, 1, 3, 4, 5, 6] {
            assert!(at(level).symbols().is_empty());
        }
    }

    #[test]
    fn a_miss_says_what_is_right_and_shows_the_keyboard() {
        let mut x = ask(1, "đây là Si giảm (B°)");
        assert_eq!((x.message().as_str(), x.keyboard()), ("Hợp âm này là loại nào?", None));
        assert!(!x.answer(1, 0.0));
        assert_eq!(x.message(), "Chưa đúng, đây là Si giảm (B°). Bấm Giảm để tiếp");
        assert_eq!(x.options(), ["Trưởng", "✗ Thứ", "✓ Giảm", "Tăng"]);
        assert_eq!(x.keyboard().unwrap().caption, "3 + 3 nửa cung");

        let mut x = ask(4, "đây là Sol bảy (G7)");
        assert_eq!(x.message(), "Hợp âm này là ba nốt hay bảy át?");
        x.answer(0, 0.0);
        assert_eq!(x.message(), "Chưa đúng, đây là Sol bảy (G7). Bấm Bảy át để tiếp");

        let mut x = ask(6, "Mi trưởng (E) là bậc V của La thứ (Am)");
        x.answer(0, 0.0);
        assert_eq!(x.message(), "Chưa đúng, Mi trưởng (E) là bậc V của La thứ (Am). Bấm V để tiếp");
        assert_eq!((at(0).message().as_str(), at(2).message().as_str()), ("Hợp âm này là trưởng hay thứ?", "Hợp âm này tên gì?"));
    }

    #[test]
    fn a_chord_sounds_note_by_note_and_then_together() {
        for level in 0..LEVELS.len() {
            for (q, x) in all(level) {
                let notes = x.sound().notes;
                let n = q.chord.notes().len();
                assert_eq!(notes.iter().map(|n| n.0).collect::<Vec<_>>(), (0..n as u32).chain(vec![n as u32; n]).collect::<Vec<_>>());
                assert_eq!(notes[..n].iter().map(|n| n.1).collect::<Vec<_>>(), notes[n..].iter().map(|n| n.1).collect::<Vec<_>>());
            }
        }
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
        };
        std::thread::scope(|s| (0..LEVELS.len()).for_each(|level| drop(s.spawn(move || check(level)))));
    }

    #[test]
    fn stars_have_limits_for_each_level() {
        let pass = |level, ms| {
            let mut x = at(level);
            for i in 0..GOAL {
                assert!(x.answer(x.exercise.choice() as u32, ms));
                x.next((i as f64 * 0.618) % 1.0);
            }
            x.passed().unwrap().stars
        };
        for (level, two) in [8000.0, 8000.0, 8000.0, 8000.0, 5000.0, 10_000.0, 10_000.0].into_iter().enumerate() {
            let stars = [two / 2.0 - 100.0, two / 2.0, two - 100.0, two].map(|ms| pass(level, ms));
            assert_eq!(stars, ["★★★", "★★☆", "★★☆", "★☆☆"], "{level}");
        }
    }

    #[test]
    fn pages_tell_the_truth() {
        let pages = [
            ("4 + 3 nửa cung", vec!["trưởng", "thứ"]),
            ("3 + 3 nửa cung", vec!["giảm", "tăng"]),
            ("3 + 4 nửa cung", vec!["La thứ", "Sol trưởng"]),
            ("4 + 3 nửa cung", vec!["thể gốc", "đảo 1", "đảo 2"]),
            ("4 + 3 + 3 nửa cung", vec!["Sol bảy", "Sol trưởng"]),
            ("4 + 3 nửa cung", vec!["I", "IV", "V"]),
            ("3 + 4 nửa cung", vec!["I", "IV", "V"]),
        ];
        for (level, (caption, labels)) in pages.into_iter().enumerate() {
            let guide = at(level).guide();
            assert_eq!(guide.keyboard.caption, caption);
            assert!((2..=3).contains(&guide.text.matches(". ").count().saturating_add(1)), "{}", guide.text);
            let shown: Vec<_> = guide.staff.shapes.iter().filter_map(|s| match s {
                Shape::Text { text, .. } => Some(text.as_str()),
                _ => None,
            }).collect();
            assert_eq!(shown, labels);
            inside(&guide.staff);
            // A label is 11 high with its baseline at 98.
            let clear = |s: &Shape| !matches!(s, Shape::Fill { y, .. } if y + 4.9 > 87.0);
            assert!(guide.staff.shapes.iter().all(clear), "{level}: a note runs into its label");
        }
    }

    #[test]
    fn a_sound_lasts_until_its_last_note_is_over() {
        for level in 0..LEVELS.len() {
            for sound in [at(level).sound(), at(level).guide().sound] {
                let samples = crate::render::render_notes(&sound.notes, sound.secs, 8000);
                let end = samples.iter().rposition(|s| s.abs() > 0.001).unwrap() as f64 / 8.0;
                assert!((end..end + 400.0).contains(&(sound.ms() as f64)), "{level}: {end} {}", sound.ms());
            }
        }
    }

    #[test]
    fn progress_survives_storing_and_junk() {
        let mut x = at(3);
        x.answer(x.exercise.choice() as u32, 100.0);
        let back = Chords::load(Some(&x.to_stored()), 0.0);
        assert_eq!((back.level(), back.points(), back.place().as_str()), (3, 1, "cấp 4/7"));
        assert_eq!(back.title(), "Cấp 4 · Thể đảo");
        for junk in ["junk", "{}", r#"{"level":99,"levels":[],"seen":[]}"#] {
            assert_eq!(Chords::load(Some(junk), 0.99).points(), 0, "{junk}");
        }
    }

    fn inside(staff: &Drawing) {
        for s in &staff.shapes {
            if let Shape::Fill { y, .. } | Shape::Line { y1: y, .. } = s {
                assert!((6.0..=STAFF_HEIGHT - 6.0).contains(y), "{y}");
            }
        }
    }

    #[test]
    fn every_question_stays_inside_the_drawing_on_both_staves() {
        for level in 0..LEVELS.len() {
            assert_eq!(all(level).map(|(q, x)| { inside(&x.staff()); q.bass }).collect::<BTreeSet<_>>().len(), 2);
        }
    }
}
