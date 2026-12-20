//! A whole lesson mixed to samples in one go, for players that take a finished buffer.

use crate::clock::{TICKS_PER_QUARTER, Transport};
use crate::lesson::Lesson;
use crate::practice::{CALIBRATION_CLICKS, CALIBRATION_GAP_SECS, CALIBRATION_WARMUP};
use crate::schedule::{EventKind, Score};
use crate::synth::{RELEASE_SECS, click, note_sample};

/// Clicks before the lesson, one per beat: the 3 2 1 count-in.
pub const COUNT_IN_BEATS: u32 = 3;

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

/// Mono samples: `COUNT_IN_BEATS` clicks, then `lesson` with a click on every beat.
pub fn render(lesson: &Lesson, bpm: f64, sample_rate: u32) -> Vec<f32> {
    let score = Score::from_lesson(lesson, true);
    let lead = COUNT_IN_BEATS * TICKS_PER_QUARTER;
    // Tick 0 of the transport is the first count-in click.
    let transport = Transport::new(bpm, 0.0);
    let sr = sample_rate as f64;
    let secs_of = |tick: u32| transport.secs_at(tick as f64);
    let end = secs_of(lead + score.length_ticks) + RELEASE_SECS + 0.1;
    let mut out = vec![0.0f32; (end * sr) as usize];
    let (accent, normal) = (click(true, sample_rate), click(false, sample_rate));

    let mut add = |frame: usize, samples: &mut dyn Iterator<Item = f32>| {
        for (i, s) in samples.enumerate() {
            if let Some(o) = out.get_mut(frame + i) {
                *o += s;
            }
        }
    };
    for beat in 0..COUNT_IN_BEATS {
        let f = (secs_of(beat * TICKS_PER_QUARTER) * sr) as usize;
        add(f, &mut normal.iter().copied());
    }
    for e in &score.events {
        let f = (secs_of(lead + e.tick) * sr) as usize;
        match e.kind {
            EventKind::Click { accent: a } => {
                add(f, &mut if a { accent.iter() } else { normal.iter() }.copied());
            }
            EventKind::Note { freq, ticks } => {
                let dur = ticks as f64 * 60.0 / (bpm * TICKS_PER_QUARTER as f64);
                let n = ((dur + RELEASE_SECS) * sr) as usize;
                add(f, &mut (0..n).map(|i| note_sample(freq, i as f64 / sr, dur)));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builtins;
    use crate::lesson::{Duration, Element, Item, Lesson};

    const SR: u32 = 48_000;

    /// One 4/4 bar of rests: nothing but clicks.
    fn silent() -> Lesson {
        let rest = vec![Item::Single { dur: Duration::Whole, elem: Element::Rest }];
        Lesson { name: "R".into(), beats: 4, bars: 1, tempo: 60, left: rest.clone(), right: rest }
    }

    #[test]
    fn count_in_then_a_click_on_every_beat() {
        // 60 BPM: one beat is one second. Three count-in beats, four lesson beats.
        let out = render(&silent(), 60.0, SR);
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
        let out = render(&silent(), 60.0, SR);
        assert_eq!(out.len(), ((7.0 + RELEASE_SECS + 0.1) * SR as f64) as usize);
    }

    #[test]
    fn notes_start_after_the_count_in() {
        let lesson = &builtins::all()[0]; // quarter notes from the first beat
        let (with, without) = (render(lesson, 60.0, SR), render(&silent(), 60.0, SR));
        let beat = SR as usize;
        assert_eq!(with[..3 * beat], without[..3 * beat]);
        assert_ne!(with[3 * beat..4 * beat], without[3 * beat..4 * beat]);
        assert!(with.iter().all(|s| s.abs() <= 1.4));
    }

    #[test]
    fn follows_the_tempo() {
        // 120 BPM: half a second per beat, for the clicks and for the length of a note.
        let beat = SR as usize / 2;
        let out = render(&silent(), 120.0, SR);
        assert_eq!(&out[3 * beat..][..click(true, SR).len()], &click(true, SR)[..]);

        let mut one_note = silent();
        let note = Element::Note(crate::lesson::Pitch { step: crate::lesson::Step::C, octave: 4, alter: 0 });
        one_note.right = vec![
            Item::Single { dur: Duration::Quarter, elem: note },
            Item::Single { dur: Duration::DottedHalf, elem: Element::Rest },
        ];
        let with = render(&one_note, 120.0, SR);
        let last = (0..out.len()).rfind(|&i| with[i] != out[i]).unwrap();
        let end = 3 * beat + ((0.5 + RELEASE_SECS) * SR as f64) as usize;
        assert!(last < end && last > end - 100, "note ends at {last}, not {end}");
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
