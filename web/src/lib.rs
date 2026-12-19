//! Browser bridge: built-in lessons as JSON, and a whole lesson rendered to samples.

use serde::Serialize;
use tapnotes_core::builtins;
use tapnotes_core::clock::{TICKS_PER_QUARTER, Transport};
use tapnotes_core::lesson::Hand;
use tapnotes_core::schedule::{EventKind, Score};
use tapnotes_core::synth::{RELEASE_SECS, click, note_sample};
use tapnotes_core::timeline::onsets;
use wasm_bindgen::prelude::*;

/// Clicks before the lesson, one per beat: the 3 2 1 count-in.
pub const COUNT_IN_BEATS: u32 = 3;

#[derive(Serialize)]
struct Note {
    start: u32,
    ticks: u32,
    rest: bool,
    /// Staff position, one per letter (C0 = 0); 0 for a rest.
    diatonic: i32,
    /// -1 flat, 0 natural, 1 sharp.
    alter: i8,
}

#[derive(Serialize)]
struct Lesson {
    name: String,
    beats: u32,
    bars: u32,
    bar_ticks: u32,
    left: Vec<Note>,
    right: Vec<Note>,
}

/// All built-in lessons as a JSON array.
#[wasm_bindgen]
pub fn lessons() -> String {
    let list: Vec<Lesson> = builtins::all()
        .iter()
        .map(|l| {
            let hand = |h| {
                onsets(l.hand(h))
                    .into_iter()
                    .map(|(start, p, ticks)| Note {
                        start,
                        ticks,
                        rest: p.is_none(),
                        diatonic: p.map_or(0, |p| p.diatonic()),
                        alter: p.map_or(0, |p| p.alter),
                    })
                    .collect()
            };
            Lesson {
                name: l.name.clone(),
                beats: l.beats as u32,
                bars: l.bars as u32,
                bar_ticks: l.bar_ticks(),
                left: hand(Hand::Left),
                right: hand(Hand::Right),
            }
        })
        .collect();
    serde_json::to_string(&list).unwrap()
}

/// Mono samples: `COUNT_IN_BEATS` clicks, then lesson `index` with a click on every beat.
/// Empty if `index` is out of range.
#[wasm_bindgen]
pub fn render(index: u32, bpm: f64, sample_rate: u32) -> Vec<f32> {
    let all = builtins::all();
    let Some(lesson) = all.get(index as usize) else { return Vec::new() };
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
