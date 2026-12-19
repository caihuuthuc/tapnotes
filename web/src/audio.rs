//! A whole lesson rendered to samples.

use tapnotes_core::clock::{TICKS_PER_QUARTER, Transport};
use tapnotes_core::lesson::Lesson;
use tapnotes_core::schedule::{EventKind, Score};
use tapnotes_core::synth::{RELEASE_SECS, click, note_sample};

/// Clicks before the lesson, one per beat: the 3 2 1 count-in.
pub const COUNT_IN_BEATS: u32 = 3;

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
