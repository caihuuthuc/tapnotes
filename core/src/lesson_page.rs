//! What comes before the first run of a lesson: the page that explains its rhythm, and once a
//! reminder to calibrate.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use crate::lesson::{Element, Hand, Lesson};
use crate::library::Library;
use crate::progress::Progress;
use crate::timeline::count_row;
use crate::view::{Bar, excerpt, excerpt_x};

/// A Count under the notes.
#[derive(Clone, Debug, PartialEq)]
pub struct Count {
    pub x: f64,
    pub label: String,
    /// On a beat.
    pub strong: bool,
}

/// The page that explains a lesson.
#[derive(Clone, Debug, PartialEq)]
pub struct LessonPage {
    /// The notes shown of each hand, as wide as a bar; `None` for a hand that only rests.
    pub left: Option<Bar>,
    pub right: Option<Bar>,
    /// Under the notes of both hands.
    pub counts: Vec<Count>,
    pub text: &'static str,
}

/// The ticks shown of a lesson and what is said about it. `None` for a lesson without a page.
fn about(name: &str) -> Option<(Range<u32>, &'static str)> {
    // A bar of 4/4, and half of one where notes are short.
    const BAR: Range<u32> = 0..48;
    const HALF: Range<u32> = 0..24;
    Some(match name {
        "Nốt đen, tay phải" => (
            BAR,
            "Phách là nhịp đều như bước chân. Nốt đen dài một phách.\n\n\
             Đếm đều 1, 2, 3, 4 và gõ nửa bên phải vào mỗi số.",
        ),
        "Nốt trắng và nốt tròn, tay phải" => (
            0..96,
            "Nốt trắng rỗng ruột, có đuôi, dài hai phách. Nốt tròn không có đuôi, dài bốn phách.\n\n\
             Gõ một lần ở đầu nốt, rồi vẫn đếm đều cho hết nốt.",
        ),
        "Dấu lặng đen, tay trái" => (
            BAR,
            "Dấu lặng là chỗ im tiếng. Dấu lặng đen dài một phách, bằng nốt đen.\n\n\
             Vẫn đếm đều 1, 2, 3, 4 nhưng không gõ vào số có dấu lặng. Bài này gõ nửa bên trái.",
        ),
        "Móc đơn, tay trái" => (
            BAR,
            "Móc đơn dài nửa phách: hai móc đơn vừa một phách và thường nối nhau bằng một gạch ngang.\n\n\
             Đếm “1 và 2 và”: móc đơn đầu rơi vào số, móc đơn sau rơi vào chữ “và”.",
        ),
        "Nốt đen, hai tay cùng lúc" => (
            BAR,
            "Từ bài này gõ bằng hai tay: hàng trên là tay phải, hàng dưới là tay trái. \
             Các nốt thẳng cột thì gõ cùng lúc.\n\n\
             Đếm 1, 2, 3, 4 và gõ cả hai tay vào mỗi số.",
        ),
        "Nốt tròn và nốt trắng" => (
            BAR,
            "Hai tay giữ nốt dài khác nhau: tay trái nốt tròn bốn phách, tay phải nốt trắng hai phách.\n\n\
             Hai tay cùng gõ vào số 1, rồi chỉ tay phải gõ vào số 3.",
        ),
        "Trái nốt trắng, phải nốt đen" => (
            BAR,
            "Tay phải gõ đều từng phách, tay trái cứ hai phách gõ một lần.\n\n\
             Đếm 1, 2, 3, 4: số 1 và 3 gõ cả hai tay, số 2 và 4 chỉ gõ tay phải.",
        ),
        "Dấu lặng đen" => (
            BAR,
            "Tay phải có dấu lặng đen ở phách 2 và 4: im một phách. Tay trái giữ một nốt tròn.\n\n\
             Vẫn đếm thầm số 2 và 4, để số 3 không đến sớm.",
        ),
        "Hai tay luân phiên" => (
            BAR,
            "Hai tay thay nhau: tay này gõ thì tay kia nghỉ một phách.\n\n\
             Tay trái gõ vào số 1 và 3, tay phải gõ vào số 2 và 4. Nghe liền lại như một hàng nốt đen.",
        ),
        "Trái nốt đen, phải móc đơn" => (
            BAR,
            "Móc đơn dài nửa phách: mỗi phách có hai nốt.\n\n\
             Đếm “1 và 2 và 3 và 4 và”. Tay trái gõ vào số, tay phải gõ cả số lẫn chữ “và”.",
        ),
        "Nhịp 3/4: trái phách 1, phải phách 2 và 3" => (
            0..36,
            "Nhịp 3/4 có ba phách trong mỗi ô, phách 1 mạnh nhất, như điệu valse.\n\n\
             Đếm 1, 2, 3 rồi quay lại 1. Tay trái gõ vào số 1, tay phải gõ vào số 2 và 3.",
        ),
        "Đen chấm và móc đơn" => (
            BAR,
            "Dấu chấm làm nốt dài thêm một nửa: đen chấm dài một phách rưỡi. \
             Móc đơn theo sau lấp nửa phách còn lại.\n\n\
             Đếm “1 và 2 và”: đen chấm rơi vào số 1, móc đơn rơi vào chữ “và” sau số 2.",
        ),
        "Móc kép" => (
            HALF,
            "Móc kép có hai gạch ngang và dài một phần tư phách: mỗi phách có bốn nốt.\n\n\
             Đếm “1 e và a”, bốn tiếng cách đều nhau. Tay trái chỉ gõ vào số.",
        ),
        "Đảo phách" => (
            BAR,
            "Đảo phách là nốt bắt đầu giữa phách rồi kéo qua phách sau.\n\n\
             Tay phải gõ vào số 1 và mọi chữ “và”. Tay trái giữ đều từng số làm chỗ dựa.",
        ),
        "Chùm ba" => (
            HALF,
            "Chùm ba chia một phách thành ba nốt bằng nhau, có số 3 ở trên.\n\n\
             Đếm “1 la li 2 la li” thật đều. Tay trái gõ vào số.",
        ),
        "3 chọi 2: trái 2 móc đơn, phải chùm ba" => (
            HALF,
            "Trong một phách, tay phải gõ ba nốt đều còn tay trái gõ hai nốt đều.\n\n\
             Hai tay cùng gõ vào số. Sau đó lần lượt là phải “la”, trái “và”, phải “li”.",
        ),
        "Nhịp 2/4, 8 ô" => (
            BAR,
            "Nhịp 2/4 có hai phách trong mỗi ô: một mạnh, một nhẹ. Vạch đứng ngăn hai ô.\n\n\
             Đếm 1, 2 rồi quay lại 1, như bước đều hai chân.",
        ),
        "Nhịp 6/8, 4 ô" => (
            0..36,
            "Nhịp 6/8 có sáu móc đơn trong mỗi ô, chia thành hai phách, mỗi phách ba móc đơn.\n\n\
             Đếm từ 1 đến 6, nhấn vào số 1 và số 4. Tay trái gõ đúng hai chỗ nhấn đó.",
        ),
        "Lặng đen và lặng móc đơn, 4 ô" => (
            // The first bar with an eighth rest.
            96..144,
            "Dấu lặng móc đơn có một móc nhỏ và im nửa phách.\n\n\
             Ở số 2 tay phải im, rồi gõ vào chữ “và” ngay sau đó. Tay trái vẫn gõ đều từng số.",
        ),
        "Móc đơn chấm và móc kép, 4 ô" => (
            BAR,
            "Móc đơn chấm dài ba phần tư phách, móc kép theo sau lấp phần tư còn lại.\n\n\
             Đếm “1 e và a”: móc đơn chấm rơi vào số, móc kép rơi vào chữ “a”, sát ngay trước số sau.",
        ),
        "Dấu nối qua phách, 4 ô" => (
            BAR,
            "Dấu nối là đường cong nối hai nốt thành một nốt dài: chỉ gõ nốt đầu, nốt sau ngân tiếp.\n\n\
             Tay phải gõ vào chữ “và” sau số 1, giữ qua số 2 mà không gõ lại. Tay trái vẫn gõ vào số 2.",
        ),
        _ => return None,
    })
}

/// The page of `lesson`, if it has one. Imported lessons have none: no two lessons share a name.
pub fn page(lesson: &Lesson) -> Option<LessonPage> {
    let (ticks, text) = about(&lesson.name)?;
    let sounds = |hand| lesson.hand(hand).iter().any(|i| i.elements().iter().any(|e| *e != Element::Rest));
    let notes = |hand| sounds(hand).then(|| excerpt(lesson, hand, ticks.clone()));
    let meter = lesson.meter;
    // Every whole count, also while a note is held, and what notes start on between them.
    let whole = ticks.clone().step_by(meter.count_ticks() as usize);
    let mut labels: BTreeMap<u32, String> =
        whole.map(|t| (t, (t % lesson.bar_ticks() / meter.count_ticks() + 1).to_string())).collect();
    for (tick, label) in count_row(lesson).into_iter().filter(|(t, _)| ticks.contains(t)) {
        labels.entry(tick).or_insert(if label == "&" { "và".into() } else { label });
    }
    let count = |(tick, label)| Count {
        x: excerpt_x(&ticks, tick),
        label,
        strong: tick % meter.beat_ticks() == 0,
    };
    let counts = labels.into_iter().map(count).collect();
    Some(LessonPage { left: notes(Hand::Left), right: notes(Hand::Right), counts, text })
}

/// The lessons whose page was opened, by name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SeenPages(BTreeSet<String>);

impl SeenPages {
    /// `stored` is what `to_stored` returned earlier; anything else is no page.
    pub fn load(stored: Option<&str>) -> SeenPages {
        SeenPages(stored.and_then(|s| serde_json::from_str(s).ok()).unwrap_or_default())
    }

    pub fn to_stored(&self) -> String {
        serde_json::to_string(&self.0).expect("names always serialize")
    }

    /// `true` the first time a lesson with a page is opened: its page comes first.
    pub fn open(&mut self, lesson: &Lesson) -> bool {
        about(&lesson.name).is_some() && self.0.insert(lesson.name.clone())
    }
}

/// Whether to remind of calibrating before `lesson` opens. `reminded` is whether that was done.
pub fn reminds(library: &Library, lesson: &Lesson, progress: &Progress, calibrated: bool, reminded: bool) -> bool {
    lesson.name == library.first(false).name && reminds_to_calibrate(progress, calibrated, reminded)
}

/// The same where nothing comes before another, as with strumming patterns.
pub fn reminds_to_calibrate(progress: &Progress, calibrated: bool, reminded: bool) -> bool {
    !calibrated && !reminded && !progress.any()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lesson::Meter;
    use crate::builtins::{self, GROUPS};
    use crate::lesson::Item;
    use crate::timeline::onsets;
    use crate::view::Shape;

    fn named(name: &str) -> Lesson {
        builtins::all().into_iter().find(|l| l.name == name).expect(name)
    }

    #[test]
    fn lessons_that_bring_something_new_have_a_page() {
        let all = builtins::all();
        let with_page: Vec<usize> = (0..all.len()).filter(|&i| page(&all[i]).is_some()).collect();
        let first = |found: &dyn Fn(&Lesson) -> bool| all.iter().position(found).unwrap();
        let has = |l: &Lesson, ticks: Option<u32>, wanted: &dyn Fn(&Element) -> bool| {
            let single = |i: &Item| ticks.is_none_or(|t| t == i.ticks()) && i.elements().iter().any(wanted);
            l.left.iter().chain(&l.right).any(single)
        };
        let mut firsts = vec![
            first(&|l| l.meter == Meter(2)),
            first(&|l| l.meter == Meter(6)),
            first(&|l| has(l, Some(6), &|e| *e == Element::Rest)),
            first(&|l| has(l, Some(9), &|e| *e != Element::Rest)),
            first(&|l| has(l, None, &|e| *e == Element::Tie)),
        ];
        firsts.sort();
        assert_eq!(with_page, (0..GROUPS[2].1).chain(firsts).collect::<Vec<_>>());
    }

    #[test]
    fn counts_stand_under_the_notes() {
        let counts = |name: &str| {
            let counts = page(&named(name)).unwrap().counts;
            let text = |c: &Count| if c.strong { format!("{}*", c.label) } else { c.label.clone() };
            counts.iter().map(text).collect::<Vec<_>>().join(" ")
        };
        assert_eq!(counts("Nốt đen, tay phải"), "1* 2* 3* 4*");
        // Also while a long note is held.
        assert_eq!(counts("Nốt trắng và nốt tròn, tay phải"), "1* 2* 3* 4* 1* 2* 3* 4*");
        assert_eq!(counts("Trái nốt đen, phải móc đơn"), "1* và 2* và 3* và 4* và");
        assert_eq!(counts("Đen chấm và móc đơn"), "1* 2* và 3* 4* và");
        assert_eq!(counts("Móc kép"), "1* e và a 2* e và a");
        assert_eq!(counts("3 chọi 2: trái 2 móc đơn, phải chùm ba"), "1* la và li 2* la và li");
        assert_eq!(counts("Nhịp 2/4, 8 ô"), "1* 2* 1* và 2*");
        assert_eq!(counts("Nhịp 6/8, 4 ô"), "1* 2 3 4* 5 6");
        assert_eq!(counts("Lặng đen và lặng móc đơn, 4 ô"), "1* và 2* và 3* 4*");
        assert_eq!(counts("Móc đơn chấm và móc kép, 4 ô"), "1* a 2* 3* a 4*");
    }

    #[test]
    fn every_page_is_drawn_apart_and_explained_in_a_few_sentences() {
        for lesson in builtins::all() {
            let Some(page) = page(&lesson) else { continue };
            let name = &lesson.name;
            let sentences = page.text.split(['.', '\n']).filter(|s| !s.trim().is_empty()).count();
            assert!((2..=5).contains(&sentences), "{name}: {sentences}");
            assert!(page.counts.windows(2).all(|c| c[1].x - c[0].x >= 16.0), "{name}");
            for (hand, notes) in [(Hand::Left, &page.left), (Hand::Right, &page.right)] {
                let silent = onsets(lesson.hand(hand)).iter().all(|n| n.1.is_none());
                assert_eq!(notes.is_none(), silent, "{name}");
                for note in notes.iter().flat_map(|b| &b.notes).filter(|n| !n.rest) {
                    let Shape::Fill { x, .. } = note.shapes[0] else { panic!("{name}: no head") };
                    assert!(page.counts.iter().any(|c| c.x == x), "{name}: no count at {x}");
                }
            }
        }
    }

    #[test]
    fn only_what_is_shown_is_drawn() {
        let notes = |name: &str| page(&named(name)).unwrap().right.unwrap();
        // Two half notes, the barline and a whole note.
        let long = notes("Nốt trắng và nốt tròn, tay phải");
        assert_eq!((long.notes.len(), long.beams.len()), (3, 1));
        // Half a bar: two groups of four, each with a long beam and three pieces of the second one.
        let short = notes("Móc kép");
        assert_eq!((short.notes.len(), short.beams.len()), (8, 8));
        let rest = notes("Lặng đen và lặng móc đơn, 4 ô");
        assert_eq!(rest.notes.iter().map(|n| n.rest).collect::<Vec<_>>(), [false, false, true, false, false, false]);
        let tied = notes("Dấu nối qua phách, 4 ô");
        assert!(tied.beams.iter().any(|s| matches!(s, Shape::Stroke { .. })));
    }

    #[test]
    fn a_page_opens_by_itself_once() {
        let first = named("Nốt đen, tay phải");
        let mut seen = SeenPages::load(Some("junk"));
        assert!(seen.open(&first));
        let mut seen = SeenPages::load(Some(&seen.to_stored()));
        assert!(!seen.open(&first) && seen.open(&named("Chùm ba")));
        let mut own = first.clone();
        own.name = "Bài của tôi".into();
        assert!(!seen.open(&own) && page(&own).is_none());
        assert!(!seen.open(&named("Đảo phách, 4 ô")));
    }

    #[test]
    fn the_reminder_is_for_the_first_lesson_of_who_has_not_calibrated_or_passed() {
        let library = Library::load(None);
        let (first, other) = (&library.builtins[0], &library.builtins[4]);
        let none = Progress::default();
        assert!(reminds(&library, first, &none, false, false));
        assert!(!reminds(&library, other, &none, false, false));
        assert!(!reminds(&library, first, &none, true, false));
        assert!(!reminds(&library, first, &none, false, true));
        let mut passed = Progress::default();
        passed.pass("Bài của tôi", Some(Hand::Left), 40);
        assert!(!reminds(&library, first, &passed, false, false));
    }
}
