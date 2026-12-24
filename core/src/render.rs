//! A whole lesson mixed to samples in one go, for players that take a finished buffer.

use crate::clock::{MAX_BPM, TICKS_PER_QUARTER, Transport};
use crate::lesson::{Lesson, Pitch};
use crate::practice::{CALIBRATION_CLICKS, CALIBRATION_GAP_SECS, CALIBRATION_WARMUP};
use crate::schedule::{Event, EventKind, Score};
use crate::synth::{RELEASE_SECS, click, note_sample};

/// The calibration clicks, evenly spaced, the first at sample 0. The ones to listen to are higher.
pub fn calibration_clicks(sample_rate: u32) -> Vec<f32> {
    let gap = (CALIBRATION_GAP_SECS * sample_rate as f64) as usize;
    let (high, one) = (click(true, sample_rate), click(false, sample_rate));
    let mut out = vec![0.0f32; gap * (CALIBRATION_WARMUP + CALIBRATION_CLICKS)];
    for (i, beat) in out.chunks_mut(gap).enumerate() {
        let sound = if i < CALIBRATION_WARMUP { &high } else { &one };
        beat[..sound.len()].copy_from_slice(sound);
    }
    out
}

/// Mono samples: the count-in, then `lesson` with a click on every whole count.
/// `clicks_only` leaves its notes out, to be read rather than echoed.
pub fn render(lesson: &Lesson, bpm: f64, sample_rate: u32, clicks_only: bool) -> Vec<f32> {
    let meter = lesson.meter();
    let mut score = Score::from_lesson(lesson, true);
    if clicks_only {
        score.events.retain(|e| matches!(e.kind, EventKind::Click { .. }));
    }
    let mut out = render_score(&score, &meter.transport(bpm, meter.count_in_secs(bpm)), sample_rate);
    for i in 0..meter.count_in() {
        // In 6/8 it sounds like a bar of the lesson; the 3 2 1 of the others has no accent.
        let accent = meter.is_six_eight() && meter.strong_count(meter.count_in() - i);
        let at = (i as f64 * meter.click_secs(bpm) * sample_rate as f64) as usize;
        add(&mut out, at, click(accent, sample_rate).into_iter());
    }
    out
}

/// Mono samples of one note, 0.4 s long.
pub fn render_note(pitch: Pitch, sample_rate: u32) -> Vec<f32> {
    render_notes(&[(0, pitch)], 0.4, sample_rate)
}

/// Each pair one note after the other, 0.4 s each, and as long a rest before the next pair.
pub fn render_pairs(pairs: &[[Pitch; 2]], sample_rate: u32) -> Vec<f32> {
    let at = |i: usize, [low, high]: [Pitch; 2]| [(3 * i as u32, low), (3 * i as u32 + 1, high)];
    let notes: Vec<_> = pairs.iter().enumerate().flat_map(|(i, &pair)| at(i, pair)).collect();
    render_notes(&notes, 0.4, sample_rate)
}

/// Notes of `secs`, each with the place it starts at, counted in such notes. Two in the same place
/// sound together. The last one comes last. `secs` is at least 0.3: `Transport` plays no faster.
pub fn render_notes(notes: &[(u32, Pitch)], secs: f64, sample_rate: u32) -> Vec<f32> {
    debug_assert!(secs >= 60.0 / MAX_BPM, "notes of {secs} s would sound slower than asked");
    let kind = |pitch: Pitch| EventKind::Note { freq: pitch.freq(), ticks: TICKS_PER_QUARTER };
    let events = notes.iter().map(|&(at, p)| Event { tick: at * TICKS_PER_QUARTER, kind: kind(p) }).collect();
    let length_ticks = notes.last().map_or(0, |n| (n.0 + 1) * TICKS_PER_QUARTER);
    render_score(&Score { events, length_ticks }, &Transport::new(60.0 / secs, TICKS_PER_QUARTER, 0.05), sample_rate)
}

/// Mono samples of `score`, timed by `transport`.
pub fn render_score(score: &Score, transport: &Transport, sample_rate: u32) -> Vec<f32> {
    let sr = sample_rate as f64;
    let end = transport.secs_at(score.length_ticks as f64) + RELEASE_SECS + 0.1;
    let mut out = vec![0.0f32; (end * sr) as usize];
    let (accent, normal) = (click(true, sample_rate), click(false, sample_rate));
    for e in &score.events {
        let f = (transport.secs_at(e.tick as f64) * sr) as usize;
        match e.kind {
            EventKind::Click { accent: a } => {
                add(&mut out, f, if a { &accent } else { &normal }.iter().copied());
            }
            EventKind::Note { freq, ticks } => {
                let dur = transport.secs_at(ticks as f64) - transport.secs_at(0.0);
                let n = ((dur + RELEASE_SECS) * sr) as usize;
                add(&mut out, f, (0..n).map(|i| note_sample(freq, i as f64 / sr, dur)));
            }
        }
    }
    out
}

/// Mixes `samples` into `out` from `frame`; what runs past the end is dropped.
fn add(out: &mut [f32], frame: usize, samples: impl Iterator<Item = f32>) {
    for (o, s) in out.iter_mut().skip(frame).zip(samples) {
        *o += s;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builtins;
    use crate::lesson::{Duration, Element, Item, Lesson, Step};

    const SR: u32 = 48_000;

    /// One 4/4 bar of rests: nothing but clicks.
    fn silent() -> Lesson {
        let rest = vec![Item::Single { dur: Duration::Whole, elem: Element::Rest }];
        Lesson { name: "R".into(), beats: 4, bars: 1, tempo: 60, left: rest.clone(), right: rest }
    }

    #[test]
    fn a_pair_sounds_one_note_after_the_other_then_a_rest() {
        let [c, e] = [Step::C, Step::E].map(|step| Pitch { step, octave: 4, alter: 0 });
        let out = render_pairs(&[[c, e], [e, c]], SR);
        // The first starts after 0.05 s; every place is 0.4 s long.
        let place = |i: usize| &out[(0.05 * SR as f64) as usize + i * 2 * SR as usize / 5..][..SR as usize / 5];
        let alone = |p| render_note(p, SR)[(0.05 * SR as f64) as usize..][..SR as usize / 5].to_vec();
        let near = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum::<f32>() < 0.05 * b.iter().map(|b| b * b).sum::<f32>();
        assert!(near(place(0), &alone(c)) && near(place(1), &alone(e)));
        assert!(place(2)[SR as usize / 10..].iter().all(|s| *s == 0.0));
        assert!(near(place(3), &alone(e)) && near(place(4), &alone(c)));
    }

    #[test]
    #[should_panic(expected = "slower than asked")]
    fn notes_too_short_for_the_transport_are_refused() {
        render_notes(&[(0, Pitch { step: Step::C, octave: 4, alter: 0 })], 0.25, SR);
    }

    #[test]
    fn two_notes_sound_together_without_clipping() {
        let [c, e] = [Step::C, Step::E].map(|step| Pitch { step, octave: 4, alter: 0 });
        let one = |p| render_notes(&[(0, p)], 0.6, SR);
        let both = render_notes(&[(0, c), (0, e)], 0.6, SR);
        assert_eq!(both, one(c).iter().zip(one(e)).map(|(a, b)| a + b).collect::<Vec<_>>());
        let peak = both.iter().fold(0f32, |m, s| m.max(s.abs()));
        assert!(peak > 0.3 && peak < 1.0, "{peak}");
    }

    #[test]
    fn four_notes_together_stay_below_clipping_after_they_sounded_alone() {
        for root in 36..=76 {
            let chord = [0, 4, 7, 10].map(|semitones| pitch_at(root + semitones));
            let spread: Vec<_> = (0..4).zip(chord).chain(chord.map(|p| (4, p))).collect();
            let peak = render_notes(&spread, 0.5, SR).iter().fold(0f32, |m, s| m.max(s.abs()));
            assert!(peak > 0.3 && peak < 1.0, "{root}: {peak}");
        }
    }

    fn pitch_at(midi: i32) -> Pitch {
        let all = (0..60).flat_map(|d| [0, 1].map(|sign| Pitch::from_diatonic(d, sign)));
        all.into_iter().find(|p| p.midi() == midi).unwrap()
    }

    #[test]
    fn count_in_then_a_click_on_every_beat() {
        // 60 BPM: one beat is one second. Three count-in beats, four lesson beats.
        let out = render(&silent(), 60.0, SR, false);
        let at = |beat: usize| &out[beat * SR as usize..][..click(false, SR).len()];
        for beat in 0..3 {
            assert_eq!(at(beat), &click(false, SR)[..], "count-in beat {beat}");
        }
        assert_eq!(at(3), &click(true, SR)[..], "the lesson's first beat is accented");
        for beat in 4..7 {
            assert_eq!(at(beat), &click(false, SR)[..], "beat {beat}");
        }
    }

    #[test]
    fn runs_to_just_past_the_last_beat() {
        let out = render(&silent(), 60.0, SR, false);
        assert_eq!(out.len(), ((7.0 + RELEASE_SECS + 0.1) * SR as f64) as usize);
    }

    #[test]
    fn notes_start_after_the_count_in() {
        let lesson = &builtins::all()[4]; // quarter notes from the first beat
        let (with, without) = (render(lesson, 60.0, SR, false), render(&silent(), 60.0, SR, false));
        let beat = SR as usize;
        assert_eq!(with[..3 * beat], without[..3 * beat]);
        assert_ne!(with[3 * beat..4 * beat], without[3 * beat..4 * beat]);
        assert!(with.iter().all(|s| s.abs() <= 1.4));
    }

    #[test]
    fn clicks_only_leaves_the_notes_out() {
        let mut lesson = builtins::all()[4].clone();
        let clicks = render(&lesson, 60.0, SR, true);
        assert_ne!(clicks, render(&lesson, 60.0, SR, false));
        // The same two bars, with nothing written in them.
        let rest = Item::Single { dur: Duration::Whole, elem: Element::Rest };
        (lesson.left, lesson.right) = (vec![rest.clone(); 2], vec![rest; 2]);
        assert_eq!(clicks, render(&lesson, 60.0, SR, false));
    }

    #[test]
    fn follows_the_tempo() {
        // 120 BPM: half a second per beat, for the clicks and for the length of a note.
        let beat = SR as usize / 2;
        let out = render(&silent(), 120.0, SR, false);
        assert_eq!(&out[3 * beat..][..click(true, SR).len()], &click(true, SR)[..]);

        let mut one_note = silent();
        let note = Element::Note(crate::lesson::Pitch { step: crate::lesson::Step::C, octave: 4, alter: 0 });
        one_note.right = vec![
            Item::Single { dur: Duration::Quarter, elem: note },
            Item::Single { dur: Duration::DottedHalf, elem: Element::Rest },
        ];
        let with = render(&one_note, 120.0, SR, false);
        let last = (0..out.len()).rfind(|&i| with[i] != out[i]).unwrap();
        let end = 3 * beat + ((0.5 + RELEASE_SECS) * SR as f64) as usize;
        assert!(last < end && last > end - 100, "note ends at {last}, not {end}");
    }

    #[test]
    fn a_score_alone_has_no_count_in() {
        let score = Score::from_lesson(&silent(), true);
        let out = render_score(&score, &silent().meter().transport(60.0, 0.2), SR);
        let lead = (0.2 * SR as f64) as usize;
        assert!(out[..lead].iter().all(|s| *s == 0.0));
        assert_eq!(&out[lead..][..click(true, SR).len()], &click(true, SR)[..]);
        assert_eq!(out.len(), ((0.2 + 4.0 + RELEASE_SECS + 0.1) * SR as f64) as usize);
    }

    #[test]
    fn calibration_starts_with_clicks_to_listen_to() {
        let sr = 48_000;
        let out = calibration_clicks(sr);
        let gap = (CALIBRATION_GAP_SECS * sr as f64) as usize;
        assert_eq!(out.len(), gap * (CALIBRATION_WARMUP + CALIBRATION_CLICKS));
        let at = |i: usize| &out[i * gap..i * gap + 100];
        assert_eq!(at(0), &click(true, sr)[..100]);
        assert_eq!(at(CALIBRATION_WARMUP), &click(false, sr)[..100]);
    }
}
