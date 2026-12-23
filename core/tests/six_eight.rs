//! 6/8: six eighths in two beats of a dotted quarter. BPM counts the beats.

use tapnotes_core::builtins;
use tapnotes_core::file::{from_json, to_json};
use tapnotes_core::lesson::{Element, Hand, Item, Lesson, LessonError, Meter, validate};
use tapnotes_core::notation::beam_groups;
use tapnotes_core::practice::tempo_label;
use tapnotes_core::render::render;
use tapnotes_core::run::{Run, RunFrame};
use tapnotes_core::schedule::{EventKind, Score};
use tapnotes_core::synth::{RELEASE_SECS, click};
use tapnotes_core::text::{ErrorKind, parse, write};
use tapnotes_core::timeline::{count_row, fill_rests};
use tapnotes_core::view::current_bar;

const SR: u32 = 48_000;

fn six(text: &str) -> Lesson {
    parse(text, "T", 6, 60).unwrap_or_else(|e| panic!("{text}: {e}"))
}

fn lengths(text: &str) -> Vec<u32> {
    six(text).right.iter().map(Item::ticks).collect()
}

fn error(text: &str) -> ErrorKind {
    parse(text, "T", 6, 60).expect_err(text).kind
}

#[test]
fn a_bar_is_full_at_six_eighths_and_takes_the_usual_tempos() {
    let mut l = six("1 4 | 1");
    assert_eq!((l.bar_ticks(), l.meter().to_string()), (36, "6/8".into()));
    for (tempo, ok) in [(39, false), (40, true), (200, true), (201, false)] {
        l.tempo = tempo;
        assert_eq!(validate(&l).is_ok(), ok, "{tempo}");
    }
    l.tempo = 60;
    l.right.pop();
    assert_eq!(validate(&l), Err(LessonError::BarNotFull { hand: Hand::Right, bar: 2 }));
}

#[test]
fn a_triplet_is_rejected_in_vietnamese() {
    let mut l = six("1 3 4");
    l.right[0] = Item::Triplet([Element::Rest; 3]);
    let e = validate(&l).unwrap_err();
    assert_eq!(e, LessonError::TripletInSixEight { hand: Hand::Right, index: 0 });
    assert!(e.to_string().contains("Nhịp 6/8 không dùng chùm ba"), "{e}");
}

#[test]
fn counts_are_eighths_with_and_for_the_sixteenths() {
    assert_eq!(lengths("1 2 3 & 4 6"), [6, 6, 3, 3, 12, 6]);
    assert_eq!(lengths("1 2& 3"), [9, 3, 24]);
    // Held across the middle of the bar.
    assert_eq!(lengths("1 3 5"), [12, 12, 12]);
    assert_eq!(error("1 7"), ErrorKind::CountOutOfRange);
    for sub in ["e", "a", "la", "li", "2e", "2a"] {
        assert_eq!(error(&format!("1 {sub} 4")), ErrorKind::BadToken(sub.into()));
    }
}

#[test]
fn written_text_parses_back() {
    for text in ["1 2 3 & 4 6", "R: 1/E4 2& 3/r 4 5& | 1/t 3 5\nL: 1 4 | 1/r 4 5&"] {
        let l = six(text);
        assert_eq!(parse(&write(&l), "T", 6, 60).unwrap(), l, "{}", write(&l));
    }
    let row: Vec<String> = count_row(&six("1 2 3 & 4 6")).into_iter().map(|(_, s)| s).collect();
    assert_eq!(row, ["1", "2", "3", "&", "4", "6"]);
}

#[test]
fn files_with_six_eight_are_version_3() {
    let l = six("1 4/t");
    assert!(to_json(&l).contains("\"version\": 3"));
    assert_eq!(from_json(&to_json(&l)).unwrap(), l);
}

#[test]
fn beams_join_the_notes_of_a_beat() {
    let groups = |text| {
        let l = six(text);
        beam_groups(&l.right, l.meter())
    };
    assert_eq!(groups("1 2 3 4 5 6"), [vec![0, 1, 2], vec![3, 4, 5]]);
    assert_eq!(groups("1 3 4 5 6"), [vec![2, 3, 4]]);
}

#[test]
fn filled_in_rests_stay_inside_their_beat() {
    let filled = |text: &str, keep: usize| {
        let mut l = six(text);
        l.right.truncate(keep);
        fill_rests(&mut l);
        assert_eq!(validate(&l), Ok(()));
        l.right[keep..].iter().map(Item::ticks).collect::<Vec<_>>()
    };
    assert_eq!(filled("1", 0), [18, 18]);
    assert_eq!(filled("1 2 4", 1), [6, 6, 18]);
    assert_eq!(filled("1 3", 1), [6, 18]);
    assert_eq!(filled("1 & 2 4", 1), [3, 6, 6, 18]);
    assert_eq!(filled("1 5", 1), [6, 6]);
}

#[test]
fn every_eighth_clicks_with_an_accent_on_1_and_4() {
    let clicks: Vec<_> = Score::from_lesson(&six("1"), true)
        .events
        .into_iter()
        .filter_map(|e| match e.kind {
            EventKind::Click { accent } => Some((e.tick, accent)),
            _ => None,
        })
        .collect();
    assert_eq!(clicks, [(0, true), (6, false), (12, false), (18, true), (24, false), (30, false)]);
}

#[test]
fn a_bar_lasts_two_beats_of_sound_after_a_count_in_like_it() {
    // Seconds of one bar: 120 / BPM.
    for (bpm, bar) in [(60.0, 2.0), (200.0, 0.6)] {
        let out = render(&six("1/r"), bpm, SR, false);
        let len = (2.0 * bar + RELEASE_SECS + 0.1) * SR as f64;
        assert!((out.len() as f64 - len).abs() <= 1.0, "{bpm}: {} not {len}", out.len());
        for i in 0..12 {
            // The clicks may fall a sample apart.
            let at = (i as f64 * bar / 6.0 * SR as f64).round() as usize;
            let heard = &out[at.saturating_sub(1)..][..200];
            let sound = click(i % 3 == 0, SR);
            let found = (0..3).any(|d| (0..100).all(|k| (heard[k + d] - sound[k]).abs() < 1e-3));
            assert!(found, "{bpm} BPM, click {i}");
        }
    }
}

#[test]
fn counts_in_from_six_and_highlights_in_time() {
    for (bpm, bar) in [(60.0, 2.0), (200.0, 0.6)] {
        let r = Run::new(six("1 4 | 1"), None, bpm, 60.0);
        let counts: Vec<_> = (0..6)
            .map(|i| match r.frame((i as f64 + 0.5) * bar / 6.0, 0.0) {
                RunFrame::Playing { count, .. } => count.unwrap(),
                RunFrame::Over => panic!("over"),
            })
            .collect();
        assert_eq!(counts, [6, 5, 4, 3, 2, 1]);
        let RunFrame::Playing { count: None, tick: Some(tick) } = r.frame(bar * 1.5, 0.0) else { panic!("{bpm}") };
        assert!((tick - 18.0).abs() < 1e-6, "{tick}");
    }
    assert_eq!([6, 5, 4, 3, 2, 1].map(|n| Meter(6).strong_count(n)), [true, false, false, true, false, false]);
    assert_eq!([3, 2, 1].map(|n| Meter(4).strong_count(n)), [true; 3]);
}

#[test]
fn scoring_keeps_time_and_drops_only_count_in_taps() {
    // 60 BPM: the last count-in click is a third of a second before the first note, at 2 s.
    let mut r = Run::new(six("1 4 | 1"), Some(Hand::Right), 60.0, 60.0);
    for secs in [1.0 + 2.0 / 3.0 + 0.1, 1.9, 3.0, 4.0] {
        r.tap(Hand::Right, secs);
    }
    let [None, Some(hand)] = r.finish(0.0) else { panic!("only the right hand is scored") };
    assert_eq!(hand.extra, 0);
    let offsets: Vec<i64> = hand.offsets_ms.iter().map(|o| o.unwrap().round() as i64).collect();
    assert_eq!(offsets, [-100, 0, 0]);
}

#[test]
fn the_next_bar_moves_in_a_quarter_second_early() {
    // 120 BPM: 36 ticks a second, so 0.25 s is 9 ticks.
    assert_eq!(current_bar(Some(26.9), 120.0, Meter(6), 2), 0);
    assert_eq!(current_bar(Some(27.0), 120.0, Meter(6), 2), 1);
}

#[test]
fn the_tempo_names_its_beat() {
    assert_eq!(tempo_label(Meter(6)), "Nhịp độ, số nốt đen chấm mỗi phút");
    assert_eq!(tempo_label(Meter(3)), "Nhịp độ, số nốt đen mỗi phút");
}

#[test]
fn two_built_in_lessons_follow_the_three_four_one() {
    let all = builtins::all();
    let at = all.iter().position(|l| l.name == "Nhịp 3/4, 8 ô").unwrap();
    let starts = |items: &[Item]| {
        let mut tick = 0;
        let mut bars = vec![Vec::new(); 4];
        for item in items {
            bars[(tick / 36) as usize].push(tick % 36 / 6 + 1);
            tick += item.ticks();
        }
        bars
    };
    let expected: [(&str, [&[u32]; 4]); 2] = [
        ("Nhịp 6/8, 4 ô", [&[1, 2, 3, 4, 5, 6], &[1, 4, 5, 6], &[1, 2, 3, 4], &[1]]),
        ("Nhịp 6/8, đen và móc đơn, 4 ô", [&[1, 3, 4, 6], &[1, 3, 4], &[1, 2, 3, 4, 6], &[1]]),
    ];
    for (l, (name, right)) in all[at + 1..].iter().zip(expected) {
        assert_eq!((l.name.as_str(), l.beats, l.bars, l.tempo), (name, 6, 4, 60));
        assert_eq!(starts(&l.right), right);
        assert_eq!(starts(&l.left), [[1, 4]; 4]);
    }
}
