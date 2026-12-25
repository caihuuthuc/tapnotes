//! The count-notation text format, see `docs/score-text-format.md`.

use tapnotes_core::builtins;
use tapnotes_core::file::{from_json, to_json};
use tapnotes_core::lesson::{Duration, Element, Item, Lesson, LessonError, Pitch, Step, validate};
use tapnotes_core::text::{ErrorKind, parse, write};

fn note(step: Step, octave: i8, alter: i8) -> Element {
    Element::Note(Pitch { step, octave, alter })
}

fn single(dur: Duration, elem: Element) -> Item {
    Item::Single { dur, elem }
}

fn ok(text: &str, beats: u8) -> Lesson {
    let lesson = parse(text, "T", beats, 80).unwrap_or_else(|e| panic!("{text}: {e}"));
    assert_eq!(validate(&lesson), Ok(()));
    lesson
}

/// (line, bar, kind) of the error `text` gives in 4/4 unless `beats` says otherwise.
fn err(text: &str, beats: u8) -> (usize, usize, ErrorKind) {
    let e = parse(text, "T", beats, 80).expect_err(text);
    (e.line, e.bar, e.kind)
}

/// Durations of the right hand, in ticks.
fn lengths(bar: &str, beats: u8) -> Vec<u32> {
    ok(bar, beats).right.iter().map(Item::ticks).collect()
}

#[test]
fn two_four_example_from_the_doc() {
    use Duration::{Eighth, Half, Quarter};
    let l = ok(
        "# chú thích\n\
         R: 1/C4 2/E4 | 1/G4 &/A4 2/G4 | 1/C5 2/r\n\
         \n\
         L: 1/C3      | 1/G2 2/G2      | 1/C3\n",
        2,
    );
    assert_eq!((l.name.as_str(), l.meter.0, l.bars, l.tempo), ("T", 2, 3, 80));
    assert_eq!(
        l.right,
        vec![
            single(Quarter, note(Step::C, 4, 0)),
            single(Quarter, note(Step::E, 4, 0)),
            single(Eighth, note(Step::G, 4, 0)),
            single(Eighth, note(Step::A, 4, 0)),
            single(Quarter, note(Step::G, 4, 0)),
            single(Quarter, note(Step::C, 5, 0)),
            single(Quarter, Element::Rest),
        ]
    );
    assert_eq!(
        l.left,
        vec![
            single(Half, note(Step::C, 3, 0)),
            single(Quarter, note(Step::G, 2, 0)),
            single(Quarter, note(Step::G, 2, 0)),
            single(Half, note(Step::C, 3, 0)),
        ]
    );
}

/// Windows editors often save UTF-8 with a byte order mark.
#[test]
fn byte_order_mark_is_ignored() {
    assert_eq!(lengths("\u{feff}R: 1 2", 2), [12, 12]);
}

#[test]
fn length_is_the_gap_to_the_next_count() {
    assert_eq!(lengths("1 2 3 4", 4), [12; 4]);
    assert_eq!(lengths("1 3", 4), [24, 24]);
    assert_eq!(lengths("1", 4), [48]);
    assert_eq!(lengths("1 2", 4), [12, 36]);
    assert_eq!(lengths("1 & 2 3 4", 4), [6, 6, 12, 12, 12]);
    assert_eq!(lengths("1 e & a 2", 2), [3, 3, 3, 3, 12]);
    assert_eq!(lengths("1 a 2", 2), [9, 3, 12]);
    assert_eq!(lengths("1 2 &", 2), [12, 6, 6]);
    assert_eq!(lengths("1", 3), [36]);
}

#[test]
fn a_beat_with_no_note_on_it_is_named_with_the_count() {
    assert_eq!(lengths("1 2& 3 4", 4), [18, 6, 12, 12]);
    assert_eq!(lengths("1 & 2e 2a", 2), [6, 9, 6, 3]);
}

#[test]
fn triplet_is_three_notes_on_one_beat() {
    let l = ok("1/C4 la/r li/G4 2", 2);
    assert_eq!(l.right[0], Item::Triplet([note(Step::C, 4, 0), Element::Rest, note(Step::G, 4, 0)]));
    assert_eq!(l.right.len(), 2);
    assert_eq!(ok("1 2 la li", 2).right.len(), 2);
}

#[test]
fn sharp_flat_and_default_pitch_per_hand() {
    let l = ok("R: 1/F#4 2/Bb3\nL: 1 2", 2);
    assert_eq!(l.right[0], single(Duration::Quarter, note(Step::F, 4, 1)));
    assert_eq!(l.right[1], single(Duration::Quarter, note(Step::B, 3, -1)));
    assert_eq!(l.left[0], single(Duration::Quarter, note(Step::C, 3, 0)));
    assert_eq!(ok("1", 2).right[0], single(Duration::Half, note(Step::C, 4, 0)));
}

#[test]
fn missing_hand_is_all_rests() {
    let l = ok("R: 1 | 1", 4);
    assert_eq!(l.left, vec![single(Duration::Whole, Element::Rest); 2]);
    let l = ok("L: 1", 4);
    assert_eq!(l.right, vec![single(Duration::Whole, Element::Rest)]);
}

#[test]
fn errors_name_line_and_bar() {
    use ErrorKind::*;
    for bad in ["1 2 3 x", "1/E", "1/H4", "1/C44", "1/"] {
        assert!(matches!(err(bad, 4), (1, 1, BadToken(_))), "{bad}");
    }
    assert_eq!(err("R: 1 | 2", 4), (1, 2, NotStartingAtOne));
    assert_eq!(err("# x\nR: 1 | ", 4), (2, 2, NotStartingAtOne));
    assert_eq!(err("1 3 2", 4), (1, 1, NotIncreasing));
    assert_eq!(err("1 2 2", 4), (1, 1, NotIncreasing));
    assert_eq!(err("1 2 3", 2), (1, 1, CountOutOfRange));
    // `&` of beat 2 lasts to the end of a 4/4 bar: 30 ticks, no such note.
    assert_eq!(err("1 2 &", 4), (1, 1, BadDuration));
    assert_eq!(err("R: 1\nL: 1 | 1", 4).2, BarCountMismatch);
    assert_eq!(err("R: 1\nR: 1", 4), (2, 0, DuplicateHand));
    assert_eq!(err("R: 1 | 1\nL: 1 | 1/r 2/t", 2), (2, 2, LooseTie));
    assert_eq!(err("1/t", 4), (1, 1, LooseTie));
}

#[test]
fn broken_triplets_are_rejected() {
    // Missing one, mixed with sixteenths, or a gap after it that no token covers.
    for bad in ["1 la 2", "1 li 2", "1 2 li","1 la li & 2", "1 & la li 2", "1 la li"] {
        assert_eq!(err(bad, 2).2, ErrorKind::BadTriplet, "{bad}");
    }
}

#[test]
fn lesson_rules_still_apply() {
    let invalid = |text, beats| match err(text, beats).2 {
        ErrorKind::Invalid(e) => e,
        other => panic!("{other:?}"),
    };
    assert_eq!(invalid("1", 5), LessonError::BadBeats);
    assert_eq!(invalid("", 4), LessonError::BadBars);
    assert_eq!(invalid(&["1"; 33].join("|"), 4), LessonError::BadBars);
    let e = parse("1", " ", 4, 80).unwrap_err();
    assert_eq!(e.kind, ErrorKind::Invalid(LessonError::EmptyName));
}

#[test]
fn out_of_range_error_quotes_the_note() {
    use ErrorKind::PitchOutOfRange;
    assert_eq!(err("1 2 3/G3", 4), (1, 1, PitchOutOfRange("3/G3".into())));
    assert_eq!(err("L: 1 | 1 2 la/C7 li", 2), (1, 2, PitchOutOfRange("la/C7".into())));
}

#[test]
fn written_text_parses_back_to_the_same_lesson() {
    let tricky = ok("R: 1/F#4 & 2/r a | 1/Bb3 la/r li/A5 2/C6\nL: 1/r 2 | 1/E4 e &", 2);
    for l in builtins::all().into_iter().chain([tricky]) {
        let text = write(&l);
        let back = parse(&text, &l.name, l.meter.0, l.tempo).unwrap_or_else(|e| panic!("{}: {e}\n{text}", l.name));
        assert_eq!(back, l, "{text}");
    }
}

#[test]
fn written_text_starts_with_a_header_and_spells_every_pitch() {
    let text = write(&ok("1 2", 2));
    assert_eq!(text, "# T, --beats 2 --tempo 80\nR: 1/C4 2/C4\nL: 1/r\n");
}

/// Read from text, then written to a file and read again.
#[test]
fn a_lesson_has_room_for_a_whole_song() {
    let lesson = ok(&["1"; 32].join("|"), 4);
    assert_eq!(lesson.bars, 32);
    assert_eq!(from_json(&to_json(&lesson)).unwrap(), lesson);
}

#[test]
fn one_bar_too_many_is_refused_with_the_limit() {
    let text = ["1"; 33].join("|");
    let from_text = parse(&text, "T", 4, 80).unwrap_err().to_string();
    assert!(from_text.contains("Số ô nhịp phải từ 1 đến 32"), "{from_text}");

    let mut lesson = ok(&["1"; 32].join("|"), 4);
    lesson.bars = 33;
    lesson.left.push(lesson.left[0].clone());
    lesson.right.push(lesson.right[0].clone());
    let from_file = from_json(&to_json(&lesson)).unwrap_err().to_string();
    assert!(from_file.contains("Số ô nhịp phải từ 1 đến 32"), "{from_file}");
}
