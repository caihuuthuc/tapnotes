//! The Lectures, in the order they are learned in: here those of the piano, in `guitar` those of the guitar.

use std::collections::HashMap;

use super::{Example, Instrument, Lecture, Part, Passage, PianoPassage, Section, Sound, Strike, TEMPO, strikes};
use crate::chords::{self, Chord, Kind};
use crate::clock::TICKS_PER_QUARTER;
use crate::intervals;
use crate::lesson::{Hand, Lesson, Meter, Pitch};
use crate::notation::{ledger_lines, step_offset};
use crate::sheet::one_line;
use crate::text::{self, parse_pitch};
use crate::theory::{Note, key_alter};
use crate::view::{self, Drawing, STAFF_WIDTH, Shape, StaffNote, Under, empty_staff_at, key_name, lecture_keyboard, line, offset_y, row, whole_keyboard, whole_note};

mod chord_kinds;
mod guitar;
mod harmony;
mod rhythm;
mod scales;
mod scores;

/// The parts of the course.
const READING: Part = Part { number: 1, name: "Đọc nốt và nhịp" };
const SCALES: Part = Part { number: 2, name: "Gam và giọng" };
const CHORDS: Part = Part { number: 3, name: "Quãng và hợp âm" };
const HARMONY: Part = Part { number: 4, name: "Hoà âm" };
const SCORES: Part = Part { number: 5, name: "Đọc bản nhạc thật" };

/// Notes as `Pitch::diatonic`: C4 to B4. The octave above is 7 more, the one below 7 less.
const C: i32 = 28;
const D: i32 = 29;
const E: i32 = 30;
const F: i32 = 31;
const G: i32 = 32;
const A: i32 = 33;

fn pitches(notes: &[Note]) -> Vec<Pitch> {
    notes.iter().map(|&(d, alter)| Pitch::from_diatonic(d, alter)).collect()
}

/// The white keys from `first` on.
fn whites(first: i32, count: i32) -> Vec<Pitch> {
    (first..first + count).map(|d| Pitch::from_diatonic(d, 0)).collect()
}

/// The piano with `notes` marked, from low to high.
fn piano(notes: &[Pitch], under: Under) -> Drawing {
    lecture_keyboard(&notes.iter().map(|&p| (p, None)).collect::<Vec<_>>(), under)
}

/// Notes on the staff of `hand` with their names underneath.
fn named(hand: Hand, notes: &[(Note, &str)]) -> Drawing {
    let place = |&((d, alter), _): &(Note, &str)| (step_offset(hand, d), (alter != 0).then_some(alter));
    row(hand, 0, &notes.iter().map(place).collect::<Vec<_>>(), &notes.iter().map(|n| n.1).collect::<Vec<_>>())
}

/// Pitches as in `docs/score-text-format.md`: `F#4 G4`.
fn spelled(notes: &str) -> Vec<Pitch> {
    notes.split_whitespace().map(|n| parse_pitch(n).unwrap_or_else(|| panic!("not a pitch: {n}"))).collect()
}

/// Notes on the treble staff under a key signature, with `labels` underneath. A sign, or a natural, stands only
/// where the signature and the notes before do not give it.
fn written(signature: i8, notes: &str, labels: &[&str]) -> Drawing {
    let mut signs = HashMap::new();
    let place = |p: Pitch| {
        let d = p.diatonic();
        let given = signs.insert(d, p.alter).unwrap_or(key_alter(signature, d.rem_euclid(7) as usize));
        (step_offset(Hand::Right, d), (given != p.alter).then_some(p.alter))
    };
    row(Hand::Right, signature, &spelled(notes).into_iter().map(place).collect::<Vec<_>>(), labels)
}

/// How notes spelled as `C4 D4/2`, with their beats if not one, sound one after the other.
fn heard(notes: &str) -> Option<Sound> {
    let timed = |n: &str| {
        let (pitch, beats) = n.split_once('/').unwrap_or((n, "1"));
        let ticks = beats.parse::<u32>().expect("whole beats") * TICKS_PER_QUARTER;
        (spelled(pitch)[0], ticks, ticks)
    };
    Some(Sound::timed(&notes.split_whitespace().map(timed).collect::<Vec<_>>()))
}

/// What a section shows, and what it plays.
type Shown = (Vec<Drawing>, Option<Sound>);

/// Two notes at a time side by side on the treble staff, each pair with its label and on a keyboard of its own. They
/// sound one by one and then together.
fn pairs(list: &[([Note; 2], &str)]) -> Shown {
    let mut heard = Vec::new();
    let mut groups = Vec::new();
    let mut drawings = vec![intervals::draw(Hand::Right, list)];
    for (i, &(notes, label)) in (0..).zip(list) {
        let mut pair = pitches(&notes);
        // A beat of rest before the next pair.
        heard.extend((4 * i..).zip(pair.iter().copied()));
        groups.push(4 * i * TICKS_PER_QUARTER);
        pair.dedup();
        heard.extend(pair.iter().map(|&p| (4 * i + 2, p)));
        drawings.push(chord_keyboard(&pair, &format!("Quãng {label}")));
    }
    (drawings, Some(Sound::placed(&heard).grouped(groups)))
}

/// Melodies to compare, heard one after the other: each its notes as in `heard`, its staff, and the label of its own
/// keyboard.
fn compared<const N: usize>(list: [(&str, Drawing, &str); N]) -> Shown {
    let shown = |(notes, staff, label): (&str, Drawing, &str)| {
        let mut shown = on_its_own(notes, label);
        shown.0.insert(0, staff);
        shown
    };
    list.into_iter().map(shown).reduce(then).expect("something to compare")
}

/// Notes as in `heard` on a keyboard of their own with its label.
fn on_its_own(notes: &str, label: &str) -> Shown {
    let sound = heard(notes).expect("notes sound").grouped(vec![0]);
    (vec![chord_keyboard(&sound.pitches(), label)], Some(sound))
}

/// Chords spelled as `C4+E4+G4`, from low to high, on the treble staff under a key signature, each with its
/// label. A sign stands before a note where the signature does not give it.
fn stacked(signature: i8, list: &[(&str, &str)]) -> Drawing {
    let list: Vec<_> = list.iter().map(|&(notes, label)| (on_staff(Hand::Right, signature, &chord(notes)), label)).collect();
    let mut drawing = view::chords(Hand::Right, signature, &list);
    // The label of a chord on the B below middle C would touch it.
    const DOWN: f64 = 8.0;
    drawing.shapes.iter_mut().for_each(|s| if let Shape::Text { y, .. } = s { *y += DOWN });
    drawing.height += DOWN + 3.0;
    drawing
}

fn on_staff(hand: Hand, signature: i8, notes: &[Pitch]) -> Vec<StaffNote> {
    let place = |p: &Pitch| {
        let d = p.diatonic();
        let given = key_alter(signature, d.rem_euclid(7) as usize);
        (step_offset(hand, d), (given != p.alter).then_some(p.alter))
    };
    notes.iter().map(place).collect()
}

/// Chords in C spelled as in `stacked`, the lowest note of each for the left hand on a staff of its own, two beats
/// each.
fn two_hands(list: &[(&str, &str)]) -> Shown {
    // From the treble staff down to the bass staff, clear of the ledger lines between them.
    const DOWN: f64 = 78.0;
    let hand = |hand, notes: fn(&[Pitch]) -> &[Pitch], labelled: bool| {
        let chords: Vec<_> = list.iter().map(|&(spelling, label)| {
            (on_staff(hand, 0, notes(&chord(spelling))), if labelled { label } else { "" })
        }).collect();
        view::chords(hand, 0, &chords)
    };
    let mut drawing = hand(Hand::Right, |notes| &notes[1..], false);
    let bass = hand(Hand::Left, |notes| &notes[..1], true);
    drawing.shapes.extend(bass.shapes.into_iter().map(|s| s.lowered(DOWN)));
    drawing.shapes.push(line(4.0, offset_y(8), 4.0, offset_y(0) + DOWN, 1.0));
    drawing.height = bass.height + DOWN;
    let drawings = std::iter::once(drawing).chain(keyboards(list)).collect();
    (drawings, heard_chords(list.iter().map(|c| c.0)))
}

fn chord(notes: &str) -> Vec<Pitch> {
    spelled(&notes.replace('+', " "))
}

/// Each chord of `list`, spelled as in `stacked`, on a keyboard of its own with its label; one heard again is shown
/// once.
fn keyboards(list: &[(&str, &str)]) -> Vec<Drawing> {
    let mut shown: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for &(notes, label) in list {
        if !shown.contains(&notes) {
            shown.push(notes);
            out.push(chord_keyboard(&chord(notes), label));
        }
    }
    out
}

fn chord_keyboard(notes: &[Pitch], label: &str) -> Drawing {
    let mut drawing = piano(notes, Under::Names);
    // At the left end, or at the right one when a name stands there. "C" alone would look like the name of a key.
    const END: f64 = 42.0;
    let x = if notes[0].diatonic() < A - 7 { drawing.width - END } else { END };
    let text = if label.contains(' ') { label.to_string() } else { format!("Hợp âm {label}") };
    drawing.shapes.push(Shape::Text { x, y: 73.0, size: 10.0, text });
    drawing
}

/// `stacked` chords and their keyboards.
fn staff_and_keyboards(signature: i8, list: &[(&str, &str)]) -> Vec<Drawing> {
    std::iter::once(stacked(signature, list)).chain(keyboards(list)).collect()
}

/// `stacked` chords; the notes of each sound one by one and then together.
fn spread(list: &[(&str, &str)]) -> Shown {
    let mut heard = Vec::new();
    let mut place = 0;
    for notes in list.iter().map(|c| chord(c.0)) {
        let together = place + notes.len() as u32;
        heard.extend((place..).zip(notes.iter().copied()));
        heard.extend(notes.into_iter().map(|p| (together, p)));
        place = together + 2;
    }
    (staff_and_keyboards(0, list), Some(Sound::placed(&heard)))
}

/// `stacked` chords, two beats each.
fn progression(signature: i8, list: &[(&str, &str)]) -> Shown {
    (staff_and_keyboards(signature, list), heard_chords(list.iter().map(|c| c.0)))
}

/// How chords spelled as in `stacked` sound one after the other, two beats each.
fn heard_chords<'a>(chords: impl IntoIterator<Item = &'a str>) -> Option<Sound> {
    let strike = |notes| Strike {
        notes: chord(notes).into_iter().map(|p| (p, 0)).collect(),
        ticks: 2 * TICKS_PER_QUARTER,
    };
    Some(Sound::of(&chords.into_iter().map(strike).collect::<Vec<_>>()))
}

/// Music in 4/4 as in `docs/score-text-format.md`, on one line, and how it sounds with its beats.
fn music(score: &str) -> Shown {
    music_in(4, score)
}

/// As `music`, with `beats` over the bar as in `Meter`.
fn music_in(beats: u8, score: &str) -> Shown {
    let lesson = lesson(beats, score);
    let only = (!score.contains("L:")).then_some(Hand::Right);
    (vec![one_line(&lesson, only)], Some(Sound::with_beats(&lesson)))
}

fn lesson(beats: u8, score: &str) -> Lesson {
    text::read(score, "Bài giảng", Meter(beats), TEMPO).expect("the music of a Lecture is valid")
}

/// Middle C between the two staves, which stand so close that its ledger line is the only line between them.
fn middle_c() -> Drawing {
    const X: f64 = 68.0;
    let offset = step_offset(Hand::Right, C);
    let bottom = offset_y(offset) + 5.0 * step_offset(Hand::Left, C) as f64;
    let mut shapes = view::empty_staff(Hand::Right, STAFF_WIDTH);
    shapes.extend(empty_staff_at(Hand::Left, STAFF_WIDTH, bottom));
    shapes.push(line(4.0, offset_y(8), 4.0, bottom, 1.0));
    shapes.extend(whole_note(X, offset, &ledger_lines(offset), None));
    shapes.push(Shape::Text { x: X + 34.0, y: offset_y(offset) + 3.5, size: 10.0, text: "Đô giữa".into() });
    Drawing { shapes, width: STAFF_WIDTH, height: bottom + 12.0 }
}

/// The notes on the five lines of the staff of `hand`, then those in its four spaces, with their names.
fn lines_and_spaces(hand: Hand) -> Shown {
    let bottom = C - step_offset(hand, C);
    let every_second = |first: i32, count: i32| -> Vec<Pitch> {
        (0..count).map(|i| Pitch::from_diatonic(first + 2 * i, 0)).collect()
    };
    let shown = |notes: Vec<Pitch>| {
        let names: Vec<String> = notes.iter().map(|&p| key_name(p)).collect();
        let named_notes: Vec<(Note, &str)> =
            notes.iter().zip(&names).map(|(p, name)| ((p.diatonic(), 0), name.as_str())).collect();
        (vec![named(hand, &named_notes)], Some(Sound::melody(&notes)))
    };
    then(shown(every_second(bottom, 5)), shown(every_second(bottom + 1, 4)))
}

/// The two halves of a section, shown and played one after the other.
fn then((mut drawings, sound): Shown, (more, other): Shown) -> Shown {
    drawings.extend(more);
    (drawings, sound.zip(other).map(|(a, b)| a.then(b)))
}

/// Without a keyboard among its drawings it gets one with the keys it is heard on.
fn section(title: &'static str, text: &'static str, (mut drawings, sound): Shown) -> Section {
    let sound = sound.expect("a section is heard");
    if !drawings.iter().any(Drawing::is_keyboard) {
        drawings.push(piano(&sound.pitches(), Under::Names));
    }
    Section { title, text, example: Example::new(drawings, sound), comparison: vec![], scale: None }
}

fn right(text: &'static str, notes: &str) -> Passage {
    PianoPassage::new(text, Hand::Right, strikes(notes)).into()
}

fn left(text: &'static str, notes: &str) -> Passage {
    PianoPassage::new(text, Hand::Left, strikes(notes)).into()
}

pub fn all(instrument: Instrument) -> Vec<Lecture> {
    match instrument {
        Instrument::Piano => piano_course(),
        Instrument::Guitar => guitar::course(),
    }
}

fn piano_course() -> Vec<Lecture> {
    vec![
        keys(),
        staves(),
        lengths(),
        rhythm::meters(),
        rhythm::dots(),
        rhythm::sixteenths(),
        rhythm::compound(),
        scale(),
        scales::accidentals(),
        scales::major_keys(),
        scales::minor_scales(),
        scales::fifths(),
        scales::degrees(),
        the_intervals(),
        chord_kinds::qualities(),
        triads(),
        chord_kinds::more_triads(),
        chord_kinds::sevenths(),
        harmony::on_degrees(),
        harmony::functions(),
        harmony::progressions(),
        harmony::beyond(),
        scores::expression(),
        scores::form(),
    ]
}

fn keys() -> Lecture {
    Lecture {
        id: "keys",
        part: READING,
        title: "Phím đàn và tên nốt",
        about: "Tìm nốt Đô và gọi tên các phím trắng",
        summary: [
            "Tìm Đô ở bên trái nhóm hai phím đen.",
            "Đô giữa trên đàn 88 phím thường được ghi là C4.",
            "Ở cả hai tay, ngón cái là 1 và ngón út là 5.",
        ],
        sections: vec![
            section(
                "Bên trái thấp, bên phải cao",
                "Phím càng về bên phải kêu càng cao, càng về bên trái kêu càng thấp. \
                 Bấm Nghe thử để nghe các phím trắng lần lượt từ trái sang phải. \
                 Phím nào đang kêu thì phím đó có màu cam.",
                (vec![piano(&[], Under::Nothing)], Some(Sound::melody(&whites(C - 7, 15)))),
            ),
            section(
                "Nhóm hai và nhóm ba phím đen",
                "Phím đen xếp thành nhóm hai phím rồi nhóm ba phím, lặp lại dọc bàn phím. Riêng đầu trái đàn 88 phím có một phím đen đứng lẻ. \
                 Hình đầu tô màu một nhóm hai, hình sau tô màu một nhóm ba. \
                 Nhìn các nhóm này để biết mình đang ở đâu.",
                {
                    let (two, three) = (pitches(&[(C, 1), (D, 1)]), pitches(&[(F, 1), (G, 1), (A, 1)]));
                    let drawings = [&two, &three].map(|group| piano(group, Under::Nothing));
                    // A beat of rest between the groups.
                    (drawings.into(), Some(Sound::placed(&[0, 1, 3, 4, 5].into_iter().zip([two, three].concat()).collect::<Vec<_>>())))
                },
            ),
            section(
                "Bảy tên nốt",
                "Phím trắng mang bảy tên: Đô, Rê, Mi, Fa, Sol, La, Si, rồi lại đến Đô. \
                 Đô là phím trắng nằm sát bên trái nhóm hai phím đen. \
                 Tìm được Đô là đếm ra mọi phím trắng khác.",
                (vec![piano(&whites(C, 8), Under::Names)], Some(Sound::melody(&whites(C, 8)))),
            ),
            section(
                "Đô giữa",
                "Nốt Đô nằm gần giữa cây đàn nhất gọi là Đô giữa. Người mới học bắt đầu từ đây. \
                 Từ một nốt Đô đến nốt Đô kế tiếp là một quãng 8: hai nốt nghe rất giống nhau, chỉ khác cao thấp.",
                (vec![piano(&whites(C, 1), Under::Names)], Some(Sound::melody(&pitches(&[(C, 0), (C + 7, 0)])))),
            ),
            section(
                "Đàn 88 phím",
                "Đàn piano đầy đủ có 88 phím, đi từ nốt La thấp nhất đến nốt Đô cao nhất, trong đó có tám nốt Đô. \
                 Để khỏi lẫn, người ta đánh số tám nốt ấy từ trái sang phải, C1 đến C8, vì C là tên chữ cái của Đô. \
                 Đô giữa là C4, nốt Đô thứ tư tính từ bên trái. \
                 Đàn ít phím hơn vẫn có Đô giữa, nhưng có thể không còn là nốt Đô thứ tư. \
                 Vài hãng đàn và phần mềm ghi Đô giữa là C3, phím thì vẫn là phím đó.",
                (vec![whole_keyboard()], Some(Sound::melody(&pitches(&[-3, -2, -1, 0, 1, 2, 3, 4].map(|octave| (C + 7 * octave, 0)))))),
            ),
        ],
        guide: vec![
            right(
                "Ngón tay được đánh số từ 1 đến 5: ngón cái là 1, ngón út là 5, tay nào cũng vậy. \
                 Thả lỏng cổ tay, các ngón cong nhẹ. Đặt ngón cái tay phải lên Đô giữa rồi đánh. \
                 Khuông nhạc phía trên sẽ học ở bài giảng sau, bây giờ chỉ cần nhìn phím đàn.",
                "C4=1/4",
            ),
            right(
                "Đặt năm ngón lên năm phím trắng liền nhau, từ Đô đến Sol, mỗi ngón một phím. \
                 Đánh lần lượt từ ngón 1 đến ngón 5.",
                "C4=1 D4=2 E4=3 F4=4 G4=5/4",
            ),
            right("Giữ nguyên bàn tay và đi ngược lại, từ ngón 5 về ngón 1.", "G4=5 F4=4 E4=3 D4=2 C4=1/4"),
            left(
                "Tay trái: ngón út đặt lên nốt Đô thấp hơn Đô giữa một quãng 8, ngón cái rơi vào Sol. \
                 Đi lên thì đánh từ ngón 5 đến ngón 1.",
                "C3=5 D3=4 E3=3 F3=2 G3=1/4",
            ),
        ],
    }
}

fn staves() -> Lecture {
    let line = |notes: &[Note]| Some(Sound::melody(&pitches(notes)));
    Lecture {
        id: "staves",
        part: READING,
        title: "Khuông nhạc và hai khoá",
        about: "Khoá Sol, khoá Fa và Đô giữa",
        summary: [
            "Đếm dòng và khe từ dưới lên.",
            "Khoá Sol đánh dấu dòng 2, khoá Fa đánh dấu dòng 4.",
            "Đô giữa có thể viết trên dòng kẻ phụ của cả hai khuông.",
        ],
        sections: vec![
            section(
                "Năm dòng kẻ, bốn khe",
                "Nốt nhạc nằm trên khuông nhạc gồm năm dòng kẻ và bốn khe, đếm từ dưới lên. \
                 Nốt nằm càng cao thì kêu càng cao. \
                 Từ một dòng lên khe ngay trên nó là sang tên nốt kế tiếp.",
                (
                    vec![named(Hand::Right, &[((E, 0), "Mi"), ((F, 0), "Fa"), ((G, 0), "Sol"), ((A, 0), "La")])],
                    line(&[(E, 0), (F, 0), (G, 0), (A, 0)]),
                ),
            ),
            section(
                "Khoá Sol",
                "Khoá là ký hiệu đứng đầu khuông, cho biết dòng nào mang tên nốt nào. \
                 Khoá Sol dành cho các nốt cao, thường do tay phải đánh. \
                 Vòng xoắn của khoá ôm lấy dòng 2: nốt nằm trên dòng đó là Sol. \
                 Từ Sol đếm lên hoặc đếm xuống là ra các nốt khác.",
                (
                    vec![named(Hand::Right, &[((G, 0), "Sol"), ((F, 0), "Fa"), ((E, 0), "Mi"), ((D, 0), "Rê")])],
                    line(&[(G, 0), (F, 0), (E, 0), (D, 0)]),
                ),
            ),
            section(
                "Mẹo nhớ nốt khoá Sol",
                "Hình đầu là các nốt nằm trên dòng, từ dòng 1 lên dòng 5: Mi, Sol, Si, Rê, Fa. \
                 Hình sau là các nốt nằm trong khe, từ khe 1 lên khe 4: Fa, La, Đô, Mi. \
                 Từ dòng lên dòng, hay từ khe lên khe, luôn bỏ qua đúng một tên. \
                 Chỉ cần nhớ nốt thấp nhất rồi đọc cách một tên là ra cả dãy.",
                lines_and_spaces(Hand::Right),
            ),
            section(
                "Khoá Fa",
                "Khoá Fa dành cho các nốt thấp, thường do tay trái đánh. \
                 Hai dấu chấm của khoá nằm hai bên dòng 4: nốt nằm trên dòng đó là Fa.",
                (
                    vec![named(
                        Hand::Left,
                        &[((F - 7, 0), "Fa"), ((E - 7, 0), "Mi"), ((D - 7, 0), "Rê"), ((C - 7, 0), "Đô")],
                    )],
                    line(&[(F - 7, 0), (E - 7, 0), (D - 7, 0), (C - 7, 0)]),
                ),
            ),
            section(
                "Mẹo nhớ nốt khoá Fa",
                "Các nốt nằm trên dòng, từ dưới lên: Sol, Si, Rê, Fa, La. \
                 Các nốt nằm trong khe: La, Đô, Mi, Sol. \
                 Nếu đã thuộc khoá Sol thì cùng tên nốt ấy ở khoá Fa nằm thấp hơn một dòng hoặc một khe: \
                 Sol từ dòng 2 xuống dòng 1, La từ khe 2 xuống khe 1. \
                 Chỉ phải nhớ thêm hai nốt trên cùng: Sol ở khe 4 và La ở dòng 5.",
                lines_and_spaces(Hand::Left),
            ),
            section(
                "Đô giữa nối hai khuông",
                "Nhạc cho piano viết trên hai khuông: khoá Sol ở trên, khoá Fa ở dưới. \
                 Đô giữa nằm ngay giữa hai khuông, trên một vạch ngắn vẽ thêm gọi là dòng kẻ phụ. \
                 Trong bản nhạc, hai khuông cách xa nhau hơn: tay phải đánh thì nốt này viết sát khuông trên, \
                 tay trái đánh thì viết sát khuông dưới. \
                 Viết ở đâu cũng là cùng một phím đàn.",
                (vec![middle_c(), piano(&whites(C, 1), Under::Names)], line(&[(C, 0)])),
            ),
        ],
        guide: vec![
            right(
                "Nốt đầu tiên nằm trên dòng kẻ phụ dưới khuông: đó là Đô giữa, ngón 1. \
                 Nhìn nốt đi lên rồi quay về, tay làm theo đúng như vậy. \
                 Đuôi nốt và vạch đứng cho biết nhịp, sẽ học ở bài giảng sau.",
                "C4=1 D4=2 E4=3 D4=2 C4=1/4",
            ),
            right(
                "Giữ tay ở vị trí cũ. Nốt trên dòng 2 là Sol, ngón 5; đi xuống lần lượt đến Mi.",
                "G4=5 F4=4 E4=3/2",
            ),
            left(
                "Tay trái, khoá Fa: nốt trên dòng 4 là Fa, ngón 2. Đi xuống lần lượt đến Đô, ngón 5.",
                "F3=2 E3=3 D3=4 C3=5",
            ),
            left(
                "Dời tay trái lên để ngón cái nằm trên Đô giữa. Đi xuống Si, La rồi trở lại: \
                 trên khuông khoá Fa, Đô giữa nằm trên dòng kẻ phụ phía trên.",
                "C4=1 B3=2 A3=3 B3=2 C4=1/4",
            ),
        ],
    }
}

fn lengths() -> Lecture {
    Lecture {
        id: "lengths",
        part: READING,
        title: "Độ dài nốt và phách",
        about: "Nốt tròn, trắng, đen, móc đơn và dấu lặng",
        summary: [
            "Trong nhịp 4/4, một nốt đen dài một phách.",
            "Hai nốt trắng hoặc bốn nốt đen dài bằng một nốt tròn.",
            "Khi gặp dấu lặng, nhấc tay và tiếp tục đếm.",
        ],
        sections: vec![
            section(
                "Phách và ô nhịp",
                "Phách là nhịp đều như bước chân. \
                 Các vạch đứng, gọi là vạch nhịp, chia bản nhạc thành ô nhịp. \
                 Ở đây mỗi ô có bốn phách; hai con số 4 đầu khuông sẽ giải thích ở bài giảng sau. \
                 Đếm đều 1, 2, 3, 4 rồi quay lại 1, phách 1 mạnh nhất.",
                music("R: 1 2 3 4 | 1 2 3 4"),
            ),
            section(
                "Nốt tròn, nốt trắng, nốt đen",
                "Hình của nốt cho biết nó dài bao lâu. Nốt tròn không có đuôi, dài bốn phách. \
                 Nốt trắng rỗng ruột, có đuôi, dài hai phách. Nốt đen tô đặc, có đuôi, dài một phách.",
                music("R: 1 | 1 3 | 1 2 3 4"),
            ),
            section(
                "Móc đơn",
                "Móc đơn giống nốt đen nhưng đuôi có thêm một cái móc, dài nửa phách. \
                 Hai móc đơn vừa một phách, thường nối nhau bằng một gạch ngang thay cho móc. \
                 Đếm “1 và 2 và”: móc đơn đầu rơi vào số, móc đơn sau rơi vào chữ “và”.",
                music("R: 1 & 2 & 3 4 | 1 & 2 & 3"),
            ),
            section(
                "Dấu lặng",
                "Dấu lặng là chỗ im tiếng. Dấu lặng đen dài một phách, bằng nốt đen. \
                 Dấu lặng trắng, hình khối nhỏ nằm trên một dòng kẻ, dài hai phách. \
                 Tay nghỉ nhưng vẫn đếm đều.",
                music("R: 1 2/r 3 4/r | 1 3/r"),
            ),
        ],
        guide: vec![
            right(
                "Đánh bốn nốt đen trên Đô, mỗi nốt một phách. Vừa đánh vừa đếm to 1, 2, 3, 4.",
                "C4=1 C4=1 C4=1 C4=1",
            ),
            right(
                "Nốt trắng: đánh xuống ở phách 1, giữ phím qua phách 2, đến phách 3 mới sang Sol.",
                "C4=1/2 G4=5/2",
            ),
            right(
                "Ghép cả ba loại: bốn nốt đen, hai nốt trắng, rồi một nốt tròn giữ đủ bốn phách. \
                 Đếm đều từ đầu đến cuối.",
                "C4=1 D4=2 E4=3 F4=4 G4=5/2 E4=3/2 C4=1/4",
            ),
            right(
                "Móc đơn và dấu lặng: đếm “1 và 2 và 3 và 4 và”, mỗi tiếng đếm ở hai phách đầu là một nốt. \
                 Phách 3 là một nốt đen Sol. Đến phách 4 thì nhấc tay lên, vẫn đếm.",
                "C4=1/.5 D4=2/.5 E4=3/.5 F4=4/.5 G4=5 r",
            ),
            left(
                "Tay trái đánh lại bốn nốt đen, hai nốt trắng và một nốt tròn, bắt đầu từ ngón 5 ở Đô thấp.",
                "C3=5 D3=4 E3=3 F3=2 G3=1/2 E3=3/2 C3=5/4",
            ),
        ],
    }
}

fn scale() -> Lecture {
    let ascending = right(
        "Đi hết gam: sau khi luồn, các ngón còn lại đi tiếp từ Fa đến Đô trên. \
         Đánh chậm và đều, đừng để nghe ra chỗ luồn ngón.",
        "C4=1 D4=2 E4=3 F4=1 G4=2 A4=3 B4=4 C5=5",
    );
    let half = on_its_own("E4 F4/2", "Nửa cung");
    let whole = on_its_own("C4 D4/2", "Một cung");
    let alone = |(drawings, sound): &Shown| Example::new(drawings.clone(), sound.clone().expect("it is heard"));
    let comparison = vec![
        ("Nửa cung", "Mi và Fa nằm sát nhau.", alone(&half)),
        ("Một cung", "Giữa Đô và Rê có một phím đen.", alone(&whole)),
    ];
    Lecture {
        id: "scale",
        part: SCALES,
        title: "Cung, nửa cung và gam Đô trưởng",
        about: "Nửa cung, dấu thăng, dấu giáng và gam đầu tiên",
        summary: [
            "Nửa cung là khoảng cách giữa hai phím liền nhau.",
            "Một cung bằng hai nửa cung.",
            "Dấu thăng nâng và dấu giáng hạ nốt một nửa cung.",
        ],
        sections: vec![
            Section { comparison, ..section(
                "Nửa cung và một cung",
                "Nửa cung là bước nhỏ nhất, từ một phím đàn sang phím ngay cạnh, tính cả phím đen. \
                 Một cung bằng hai nửa cung. \
                 Giữa các phím trắng, chỉ Mi–Fa và Si–Đô là nửa cung, vì ở đó không có phím đen xen giữa. \
                 Bấm Nghe thử ở từng hình để so sánh hai khoảng cách.",
                then(half, whole),
            ) },
            section(
                "Dấu thăng và dấu giáng",
                "Dấu thăng ♯ nâng nốt lên nửa cung, dấu giáng ♭ hạ nốt xuống nửa cung. \
                 Vì vậy mỗi phím đen có hai tên: phím giữa Fa và Sol là Fa♯, cũng là Sol♭.",
                (
                    vec![
                        named(Hand::Right, &[((F, 0), "Fa"), ((F, 1), "Fa♯"), ((G, 0), "Sol")]),
                        piano(&pitches(&[(F, 1)]), Under::Names),
                    ],
                    Some(Sound::melody(&pitches(&[(F, 0), (F, 1), (G, 0)]))),
                ),
            ),
            Section { scale: Some(ascending.clone()), ..section(
                "Gam Đô trưởng",
                "Chơi tám phím trắng từ Đô đến Đô để nghe gam Đô trưởng. \
                 Nốt mở đầu gọi là nốt chủ, gam mang tên nốt ấy. \
                 Gam trưởng nào cũng đi theo các bước 1, 1, ½, 1, 1, 1, ½ cung. \
                 Lắng nghe hai bước ngắn nhất khi đi lên.",
                (vec![piano(&whites(C, 8), Under::Steps)], Some(ascending.example().sound)),
            ) },
        ],
        guide: vec![
            right(
                "Đi từng nửa cung: Fa bằng ngón 2, phím đen Fa♯ bằng ngón 3, Sol bằng ngón 4. \
                 Ngón 3 dài nhất nên với tới phím đen dễ nhất.",
                "F4=2 F#4=3 G4=4/2",
            ),
            right(
                "Gam có tám nốt mà tay chỉ có năm ngón, nên phải luồn ngón cái. \
                 Đánh Đô, Rê, Mi bằng ngón 1, 2, 3, rồi đưa ngón cái luồn dưới ngón 3 sang Fa.",
                "C4=1 D4=2 E4=3 F4=1",
            ),
            ascending,
            right(
                "Đi xuống với đúng các ngón ấy: đến Fa là ngón 1 thì vắt ngón 3 qua trên ngón cái sang Mi.",
                "C5=5 B4=4 A4=3 G4=2 F4=1 E4=3 D4=2 C4=1",
            ),
            left(
                "Tay trái đi lên bắt đầu từ ngón 5. Đến Sol là ngón 1 thì vắt ngón 3 qua trên ngón cái sang La.",
                "C3=5 D3=4 E3=3 F3=2 G3=1 A3=3 B3=2 C4=1",
            ),
        ],
    }
}

fn the_intervals() -> Lecture {
    let pair = |low: i32, high: i32| [(low, 0), (high, 0)];
    Lecture {
        id: "intervals",
        part: CHORDS,
        title: "Quãng",
        about: "Hai nốt cách nhau bao xa",
        summary: [
            "Đếm cả hai tên nốt đầu và cuối để gọi số quãng.",
            "Đếm số bước nửa cung để so độ rộng.",
            "Đô–Mi và Rê–Fa đều là quãng 3 nhưng rộng khác nhau.",
        ],
        sections: vec![
            section(
                "Đếm tên nốt",
                "Quãng cho biết hai nốt cách nhau bao xa. Đếm tên nốt từ thấp lên cao, tính cả hai đầu: \
                 Đô, Rê, Mi là quãng 3; Đô, Rê, Mi, Fa, Sol là quãng 5.",
                pairs(&[(pair(C, E), "3"), (pair(C, G), "5")]),
            ),
            section(
                "Quãng 3 trưởng và quãng 3 thứ",
                "Cùng là quãng 3 nhưng rộng hẹp khác nhau, đo bằng nửa cung. \
                 Đếm nửa cung là đếm số bước, không tính phím xuất phát: từ Đô qua Đô♯, Rê, Rê♯ đến Mi là 4 bước. \
                 Đô–Mi có 4 nửa cung, là 3 trưởng, nghe sáng. \
                 Rê–Fa có 3 nửa cung, là 3 thứ, nghe tối hơn.",
                pairs(&[(pair(C, E), "3 trưởng"), (pair(D, F), "3 thứ")]),
            ),
            section(
                "Quãng 5 đúng và quãng 8 đúng",
                "Quãng 5 đúng có 7 nửa cung, nghe rộng và vững. \
                 Quãng 8 đúng có 12 nửa cung: hai nốt cùng tên, nghe gần như một.",
                pairs(&[(pair(C, G), "5 đúng"), (pair(C, C + 7), "8 đúng")]),
            ),
        ],
        guide: vec![
            right(
                "Quãng 3: đặt năm ngón từ Đô đến Sol. Đánh Đô bằng ngón 1, Mi bằng ngón 3, bỏ qua phím ở giữa, \
                 rồi đánh cả hai cùng lúc.",
                "C4=1 E4=3 C4+E4=13/2",
            ),
            right(
                "Giữ nguyên bàn tay và đi lên bằng quãng 3: ngón 1 và 3, ngón 2 và 4, ngón 3 và 5. \
                 Đô–Mi là 3 trưởng, nghe sáng; Rê–Fa và Mi–Sol là 3 thứ, nghe tối hơn.",
                "C4+E4=13 D4+F4=24 E4+G4=35/2",
            ),
            right("Quãng 5: hai ngón ngoài cùng, ngón 1 ở Đô và ngón 5 ở Sol.", "C4=1 G4=5 C4+G4=15/2"),
            right(
                "Quãng 8: xoè bàn tay, ngón 1 ở Đô giữa và ngón 5 ở Đô trên. \
                 Tay nhỏ thì đánh từng nốt một, đừng cố với.",
                "C4=1 C5=5 C4+C5=15/2",
            ),
            left(
                "Tay trái đánh quãng 5 bằng ngón 5 và ngón 1. Đây là phần đệm tay trái đơn giản nhất.",
                "C3=5 G3=1 C3+G3=51/2",
            ),
        ],
    }
}

fn triads() -> Lecture {
    let chord = |d, kind| Chord { root: (d, 0), kind, inversion: 0 };
    let shown = |list: &[Chord]| {
        let names: Vec<String> = list.iter().map(|c| c.symbol()).collect();
        let labelled: Vec<(Chord, &str)> = list.iter().copied().zip(names.iter().map(String::as_str)).collect();
        let keyboard = |&(chord, symbol): &(Chord, &str)| chord_keyboard(&chord.pitches(), symbol);
        let staff = chords::draw(Hand::Right, 0, &labelled);
        let drawings = std::iter::once(staff).chain(labelled.iter().map(keyboard)).collect();
        (drawings, Some(Sound::placed(&chords::spread(list.iter().copied()).notes)))
    };
    Lecture {
        id: "triads",
        part: CHORDS,
        title: "Hợp âm trưởng và hợp âm thứ",
        about: "Ba nốt vang lên cùng lúc",
        summary: [
            "Chồng hai quãng 3 để tạo hợp âm ba thể gốc.",
            "Hợp âm trưởng có 4 rồi 3 nửa cung, hợp âm thứ có 3 rồi 4.",
            "Giữ Đô và Sol, hạ Mi nửa cung để chuyển từ C sang Cm.",
        ],
        sections: vec![
            section(
                "Tên nốt bằng chữ cái",
                "Nhiều nước gọi bảy nốt bằng chữ cái: C là Đô, D là Rê, E là Mi, F là Fa, G là Sol, A là La, B là Si. \
                 Dấu thăng và dấu giáng viết ngay sau chữ: F♯ là Fa♯, B♭ là Si♭. \
                 Tên hợp âm dùng các chữ này, nên từ đây trở đi bạn sẽ gặp chúng luôn. \
                 Khuông nhạc ghi chữ cái, phím đàn ghi tên quen thuộc.",
                (vec![written(0, "C4 D4 E4 F4 G4 A4 B4", &["C", "D", "E", "F", "G", "A", "B"])], heard("C4 D4 E4 F4 G4 A4 B4")),
            ),
            section(
                "Chồng hai quãng 3",
                "Hợp âm là từ ba nốt trở lên vang cùng lúc. \
                 Lấy một nốt làm nốt gốc, chồng thêm hai quãng 3 lên trên là có hợp âm ba. \
                 Từ Đô: Đô, Mi, Sol, gọi là hợp âm Đô trưởng, viết tắt là C.",
                shown(&[chord(C, Kind::Major)]),
            ),
            section(
                "Trưởng và thứ",
                "Hợp âm trưởng có quãng 3 trưởng ở dưới, quãng 3 thứ ở trên: 4 + 3 nửa cung, nghe sáng. \
                 Hợp âm thứ thì ngược lại: 3 + 4 nửa cung, nghe tối hơn. \
                 Hai hợp âm cùng nốt gốc chỉ khác nhau nốt giữa: Đô thứ có Mi♭ thay cho Mi. \
                 Chữ cái đứng một mình là hợp âm trưởng, thêm m là hợp âm thứ: C và Cm.",
                shown(&[chord(C, Kind::Major), chord(C, Kind::Minor)]),
            ),
            section(
                "Ba hợp âm hay gặp",
                "Đô trưởng (C), Fa trưởng (F) và Sol trưởng (G) đều nằm trọn trên phím trắng. \
                 Chỉ với ba hợp âm này đã đệm được nhiều bài hát quen thuộc.",
                shown(&[chord(C, Kind::Major), chord(F, Kind::Major), chord(G, Kind::Major)]),
            ),
        ],
        guide: vec![
            right(
                "Hợp âm Đô trưởng: ngón 1, 3, 5 trên Đô, Mi, Sol. \
                 Đánh từng nốt trước, rồi thả cả ba ngón xuống cùng lúc.",
                "C4=1 E4=3 G4=5 C4+E4+G4=135",
            ),
            right(
                "Từ Đô trưởng sang Đô thứ: ngón 1 và 5 ở yên, chỉ ngón 3 lùi sang phím đen Mi♭.",
                "C4+E4+G4=135/2 C4+Eb4+G4=135/2",
            ),
            right(
                "Giữ nguyên hình bàn tay 1, 3, 5 và dời cả tay: Fa trưởng trước, rồi dời thêm một phím sang Sol trưởng.",
                "F4+A4+C5=135/2 G4+B4+D5=135/2",
            ),
            left(
                "Tay trái đánh Đô trưởng bằng ngón 5, 3, 1: ngón út ở nốt gốc.",
                "C3=5 E3=3 G3=1 C3+E3+G3=531",
            ),
        ],
    }
}
