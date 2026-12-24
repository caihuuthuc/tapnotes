//! Practice rules shared by every front end: scoring, calibration, tempo and result texts.

use crate::clock::{MAX_BPM, MIN_BPM};
use crate::lesson::{Hand, Lesson, Meter};
use crate::tap::{HandResult, match_taps, median};
use crate::timeline::onsets;

const MAX_WINDOW_MS: f64 = 250.0;
/// A tap this close to its note, early or late, is on time.
const GOOD_MS: f64 = 40.0;
/// An average further than this to one side is worth telling the learner about.
const TREND_MS: f64 = 20.0;
/// A run is passed from this share of notes on time.
pub const PASS_PERCENT: u32 = 80;

pub const CALIBRATION_CLICKS: usize = 8;
pub const CALIBRATION_GAP_SECS: f64 = 0.75;
/// Clicks to listen to first, so the tempo is known before the first one that is tapped.
pub const CALIBRATION_WARMUP: usize = 4;
/// When the first click to tap sounds. [`calibrate`] counts from here.
pub const CALIBRATION_LEAD_SECS: f64 = CALIBRATION_WARMUP as f64 * CALIBRATION_GAP_SECS;
/// Too few matched taps say nothing about the device.
const CALIBRATION_MIN_TAPS: usize = 4;
/// How far ahead of its click a tap still counts. The rest of the gap is for late ones, so
/// that a large delay is not read as an early tap on the next click.
const CALIBRATION_EARLY_MS: f64 = 150.0;
/// A device cannot be this far ahead: it is a delay past the window, seen on a later click.
const CALIBRATION_LOWEST_MS: f64 = -100.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Manual,
    Auto,
    Unknown,
}

#[derive(Clone, Copy, Debug)]
pub struct Latency {
    pub ms: f64,
    pub source: Source,
}

/// The delay to take off a tap: the calibrated one, else what the browser reports, else none.
pub fn choose_latency(
    manual_ms: Option<f64>,
    output_secs: Option<f64>,
    base_secs: Option<f64>,
) -> Latency {
    if let Some(ms) = manual_ms {
        return Latency { ms, source: Source::Manual };
    }
    // Without an output latency the browser has told us nothing worth showing as a number.
    match output_secs.filter(|o| o.is_finite() && *o > 0.0) {
        Some(out) => Latency { ms: (out + base_secs.unwrap_or(0.0)) * 1000.0, source: Source::Auto },
        None => Latency { ms: 0.0, source: Source::Unknown },
    }
}

/// When each note of `hand` is due, in ms from the start of the lesson.
pub fn note_times_ms(lesson: &Lesson, hand: Hand, bpm: f64) -> Vec<f64> {
    let transport = lesson.meter().transport(bpm, 0.0);
    onsets(lesson.hand(hand))
        .into_iter()
        .filter(|(_, pitch, _)| pitch.is_some())
        .map(|(tick, _, _)| transport.secs_at(tick as f64) * 1000.0)
        .collect()
}

/// Scores one hand. Taps before the lesson belong to the count-in and are ignored: nearer
/// to its last click (`click_ms` early) than to the first beat, or more than a window early.
pub fn score(notes_ms: &[f64], taps_ms: &[f64], click_ms: f64) -> HandResult {
    let from = -MAX_WINDOW_MS.min(click_ms / 2.0);
    let taps: Vec<f64> = taps_ms.iter().copied().filter(|t| *t >= from).collect();
    match_taps(notes_ms, &taps, MAX_WINDOW_MS)
}

/// The device delay: the median offset of taps against the clicks. `taps_ms` counts from
/// the first click, with no delay taken off.
pub fn calibrate(taps_ms: &[f64]) -> Option<f64> {
    let gap_ms = CALIBRATION_GAP_SECS * 1000.0;
    // Matching windows are centred, so match against the middle of each click's window.
    let shift = gap_ms / 2.0 - CALIBRATION_EARLY_MS;
    let middles: Vec<f64> =
        (0..CALIBRATION_CLICKS).map(|i| i as f64 * gap_ms + shift).collect();
    let matched = match_taps(&middles, taps_ms, gap_ms / 2.0);
    let first_missed = matched.offsets_ms[0].is_none();
    let offsets: Vec<f64> = matched.offsets_ms.into_iter().flatten().map(|o| o + shift).collect();
    // No tap for the first click but one past the last click's window: every tap is a whole
    // click or more behind, and the offsets above are measured against the wrong clicks.
    let past_the_end = CALIBRATION_CLICKS as f64 * gap_ms - CALIBRATION_EARLY_MS;
    let shifted = first_missed && taps_ms.iter().any(|t| *t >= past_the_end);
    if offsets.len() < CALIBRATION_MIN_TAPS || shifted {
        return None;
    }
    median(&offsets).filter(|ms| *ms >= CALIBRATION_LOWEST_MS)
}

/// The next multiple of ten above or below `bpm`, kept within the tempo range.
pub fn step_bpm(bpm: u32, up: bool) -> u32 {
    let next = if up { bpm / 10 * 10 + 10 } else { bpm.saturating_sub(1) / 10 * 10 };
    next.clamp(MIN_BPM as u32, MAX_BPM as u32)
}

/// A typed tempo, clamped into range; `None` if it is not a whole number.
pub fn parse_bpm(text: &str) -> Option<u32> {
    let n: u32 = text.trim().parse().ok()?;
    Some(n.clamp(MIN_BPM as u32, MAX_BPM as u32))
}

/// What the BPM control is called for a screen reader.
pub fn tempo_label(meter: Meter) -> String {
    let beat = if meter.is_six_eight() { "nốt đen chấm" } else { "nốt đen" };
    format!("Nhịp độ, số {beat} mỗi phút")
}

/// What to tell the learner before a run that cannot be scored: the lesson has notes, but none
/// for `only`, the hand practised.
pub fn no_notes_for(lesson: &Lesson, only: Option<Hand>) -> Option<String> {
    let (name, other, choice) = match only? {
        Hand::Left => ("trái", Hand::Right, "Phải"),
        Hand::Right => ("phải", Hand::Left, "Trái"),
    };
    let plays = |hand| onsets(lesson.hand(hand)).iter().any(|(_, pitch, _)| pitch.is_some());
    (!plays(only?) && plays(other)).then(|| {
        format!("Bài này không có nốt cho tay {name} nên không chấm được. Chọn {choice} hoặc Hai tay trong Menu.")
    })
}

/// How a note was played.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grade {
    Good,
    Early,
    Late,
    Missed,
}

pub fn grade(offset: Option<f64>) -> Grade {
    // Rounded as it is shown, so that the colour never disagrees with the number.
    match offset.map(f64::round) {
        None => Grade::Missed,
        Some(ms) if ms < -GOOD_MS => Grade::Early,
        Some(ms) if ms > GOOD_MS => Grade::Late,
        Some(_) => Grade::Good,
    }
}

/// The share of notes on time over the hands practised, each extra tap counting as one more
/// note missed; `None` when there was nothing to play.
pub fn percent(hands: &[Option<HandResult>; 2]) -> Option<u32> {
    let offsets = || hands.iter().flatten().flat_map(|h| &h.offsets_ms);
    let (notes, good) = (offsets().count(), offsets().filter(|&&o| grade(o) == Grade::Good).count());
    let extra: usize = hands.iter().flatten().map(|h| h.extra).sum();
    // Rounded down, so that what is shown never reaches the mark before the score does.
    (notes > 0).then(|| (good * 100 / (notes + extra)) as u32)
}

pub fn verdict(percent: u32) -> String {
    if percent >= PASS_PERCENT {
        format!("Đạt {percent}%")
    } else {
        format!("Chưa đạt {percent}%, cần {PASS_PERCENT}%")
    }
}

/// What is written under a note.
pub fn offset_text(offset: Option<f64>) -> String {
    match offset.map(|o| o.round() as i64) {
        None => "bỏ".to_string(),
        Some(ms) if ms > 0 => format!("+{ms}"),
        Some(ms) if ms < 0 => format!("−{}", -ms),
        Some(_) => "0".to_string(),
    }
}

/// The line under the results.
pub fn latency_text(latency: Latency) -> String {
    let ms = latency.ms.round();
    match latency.source {
        Source::Auto => format!("Độ trễ ước lượng: {ms} ms (tự động). Hiệu chỉnh tay để màu nốt đúng hơn"),
        Source::Manual => format!("Độ trễ đã hiệu chỉnh: {ms} ms"),
        Source::Unknown => "Chưa hiệu chỉnh, màu nốt có thể sai. Hãy bấm Hiệu chỉnh tay trong menu".to_string(),
    }
}

/// The drawer's line when the platform has no estimate of its own.
pub fn latency_label(manual_ms: Option<f64>) -> String {
    match manual_ms {
        Some(ms) => format!("{ms} ms (hiệu chỉnh tay)"),
        None => "chưa hiệu chỉnh".to_string(),
    }
}

/// The paragraphs of one hand's results column, the summary first.
pub fn hand_lines(hand: &HandResult) -> Vec<String> {
    let mut out = Vec::new();
    if hand.offsets_ms.is_empty() {
        out.push("Không có nốt".to_string());
    } else {
        let good = hand.offsets_ms.iter().filter(|&&o| grade(o) == Grade::Good).count();
        let total = hand.offsets_ms.len();
        let trend = match hand.bias_ms() {
            Some(ms) if ms < -TREND_MS => " · Hay gõ sớm",
            Some(ms) if ms > TREND_MS => " · Hay gõ trễ",
            _ if good == total => " · Đều",
            _ => "",
        };
        out.push(format!("Đúng {good}/{total}{trend}"));
    }
    if let Some(m) = hand.mean_abs_ms() {
        out.push(format!("Lệch trung bình {} ms", m.round()));
    }
    if hand.extra > 0 {
        out.push(format!("Gõ thừa {}", hand.extra));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hand_lines_sum_up_the_hand() {
        let lines = |offsets_ms, extra| hand_lines(&HandResult { offsets_ms, extra });
        assert_eq!(lines(vec![Some(12.0), None], 1), ["Đúng 1/2", "Lệch trung bình 12 ms", "Gõ thừa 1"]);
        assert_eq!(lines(vec![Some(12.0), Some(-12.0)], 0)[0], "Đúng 2/2 · Đều");
        assert_eq!(lines(vec![Some(-62.0), Some(-10.0)], 0)[0], "Đúng 1/2 · Hay gõ sớm");
        assert_eq!(lines(vec![Some(62.0), Some(10.0)], 0)[0], "Đúng 1/2 · Hay gõ trễ");
        assert_eq!(lines(vec![None], 0), ["Đúng 0/1"]);
        let none = HandResult { offsets_ms: vec![], extra: 2 };
        assert_eq!(hand_lines(&none), ["Không có nốt", "Gõ thừa 2"]);
        assert_eq!(latency_label(Some(80.0)), "80 ms (hiệu chỉnh tay)");
        assert_eq!(latency_label(None), "chưa hiệu chỉnh");
    }

    #[test]
    fn bpm_steps_to_multiples_of_ten() {
        assert_eq!((step_bpm(85, true), step_bpm(85, false)), (90, 80));
        assert_eq!((step_bpm(40, true), step_bpm(50, false)), (50, 40));
        assert_eq!((step_bpm(200, true), step_bpm(40, false)), (200, 40));
    }

    #[test]
    fn typed_bpm_is_clamped() {
        assert_eq!(parse_bpm("85"), Some(85));
        assert_eq!(parse_bpm(" 10 "), Some(40));
        assert_eq!(parse_bpm("999"), Some(200));
        assert_eq!(parse_bpm("abc"), None);
    }

    #[test]
    fn a_note_is_good_up_to_forty_milliseconds_either_way() {
        use Grade::*;
        let grades = [Some(40.4), Some(-40.4), Some(41.0), Some(-41.0), None].map(grade);
        assert_eq!(grades, [Good, Good, Late, Early, Missed]);
    }

    #[test]
    fn a_lesson_without_notes_for_the_hand_chosen_says_so() {
        let all = crate::builtins::all();
        let for_the_right = all.iter().find(|l| l.name == "Nốt đen, tay phải").unwrap();
        assert_eq!(
            no_notes_for(for_the_right, Some(Hand::Left)).as_deref(),
            Some("Bài này không có nốt cho tay trái nên không chấm được. Chọn Phải hoặc Hai tay trong Menu.")
        );
        assert_eq!(no_notes_for(for_the_right, Some(Hand::Right)), None);
        assert_eq!(no_notes_for(for_the_right, None), None);

        let for_the_left = all.iter().find(|l| l.name == "Móc đơn, tay trái").unwrap();
        let told = no_notes_for(for_the_left, Some(Hand::Right)).unwrap();
        assert!(told.contains("tay phải") && told.contains("Chọn Trái"));

        let for_both = all.iter().find(|l| l.name == "Chùm ba").unwrap();
        assert_eq!(no_notes_for(for_both, Some(Hand::Left)), None);
    }

    #[test]
    fn a_run_is_passed_at_eighty_percent_and_extra_taps_count_against_it() {
        let hand = |good, missed, extra| {
            Some(HandResult { offsets_ms: [vec![Some(0.0); good], vec![None; missed]].concat(), extra })
        };
        assert_eq!(percent(&[hand(8, 2, 0), None]), Some(80));
        assert_eq!(percent(&[hand(4, 1, 0), hand(4, 1, 1)]), Some(72));
        assert_eq!(percent(&[hand(0, 0, 3), None]), None);
        assert_eq!(verdict(80), "Đạt 80%");
        assert_eq!(verdict(79), "Chưa đạt 79%, cần 80%");
    }

    #[test]
    fn offsets_are_signed_whole_milliseconds() {
        assert_eq!(offset_text(Some(12.4)), "+12");
        assert_eq!(offset_text(Some(-8.4)), "−8");
        assert_eq!(offset_text(Some(-0.2)), "0");
        assert_eq!(offset_text(None), "bỏ");
    }

    #[test]
    fn manual_latency_replaces_the_reported_one() {
        let l = choose_latency(Some(120.0), Some(0.04), Some(0.01));
        assert_eq!((l.ms, l.source), (120.0, Source::Manual));
        let l = choose_latency(None, Some(0.04), Some(0.01));
        assert!((l.ms - 50.0).abs() < 1e-9 && l.source == Source::Auto);
    }

    #[test]
    fn missing_or_zero_output_latency_is_unknown() {
        for output in [None, Some(0.0), Some(f64::NAN)] {
            let l = choose_latency(None, output, Some(0.01));
            assert_eq!((l.ms, l.source), (0.0, Source::Unknown));
        }
    }

    #[test]
    fn count_in_taps_are_not_extra() {
        let r = score(&[0.0, 1000.0], &[-2000.0, -1000.0, 5.0, 995.0], 1000.0);
        assert_eq!((r.extra, r.missed()), (0, 0));
    }

    #[test]
    fn note_times_skip_rests() {
        let lesson = &crate::builtins::all()[7]; // quarter, quarter rest, ...
        let t = note_times_ms(lesson, Hand::Right, 60.0);
        assert_eq!(&t[..2], &[0.0, 2000.0]);
    }

    #[test]
    fn calibration_is_the_median_offset() {
        let taps: Vec<f64> =
            (0..8).map(|i| i as f64 * 750.0 + if i == 0 { 300.0 } else { 80.0 }).collect();
        assert_eq!(calibrate(&taps), Some(80.0));
    }

    #[test]
    fn too_few_taps_give_no_value() {
        assert_eq!(calibrate(&[80.0, 830.0, 1580.0]), None);
        assert_eq!(calibrate(&[]), None);
    }

    #[test]
    fn late_count_in_taps_are_not_extra_at_a_fast_tempo() {
        // 200 BPM: the last count-in click is at -300 ms.
        let r = score(&[0.0, 300.0], &[-200.0, 0.0, 300.0], 300.0);
        assert_eq!((r.extra, r.offsets_ms), (0, vec![Some(0.0), Some(0.0)]));
    }

    #[test]
    fn taps_during_leading_rests_are_extra() {
        let r = score(&[2000.0], &[0.0, 2000.0], 1000.0);
        assert_eq!(r.extra, 1);
    }

    #[test]
    fn calibration_measures_a_large_delay_as_positive() {
        let taps: Vec<f64> = (0..8).map(|i| i as f64 * 750.0 + 450.0).collect();
        assert_eq!(calibrate(&taps), Some(450.0));
    }

    #[test]
    fn a_delay_too_large_to_measure_is_not_read_as_an_early_tap() {
        let taps: Vec<f64> = (0..8).map(|i| i as f64 * 750.0 + 623.0).collect();
        assert_eq!(calibrate(&taps), None);
    }

    #[test]
    fn a_delay_of_more_than_one_click_is_refused() {
        for delay in [680.0, 800.0, 950.0] {
            // Recording stops half a second after the last click's gap.
            let taps: Vec<f64> =
                (0..8).map(|i| i as f64 * 750.0 + delay).filter(|t| *t < 6500.0).collect();
            assert_eq!(calibrate(&taps), None, "delay {delay}");
        }
    }

    #[test]
    fn missing_the_first_click_still_measures() {
        let taps: Vec<f64> = (1..8).map(|i| i as f64 * 750.0 + 80.0).collect();
        assert_eq!(calibrate(&taps), Some(80.0));
    }
}
