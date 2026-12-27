//! Click and note sounds generated in code.

use std::f64::consts::TAU;

/// Seconds a note takes to fade out after its length ends.
pub const RELEASE_SECS: f64 = 0.030;

/// A 30 ms decaying sine: 1500 Hz when `accent`, else 1000 Hz. Peak at most 0.6.
pub fn click(accent: bool, sample_rate: u32) -> Vec<f32> {
    let sr = sample_rate as f32;
    let freq = if accent { 1500.0 } else { 1000.0 };
    let len = (sr * 0.030).round() as usize;
    (0..len)
        .map(|i| {
            let t = i as f32 / sr;
            0.6 * (-t / 0.005).exp() * (std::f32::consts::TAU * freq * t).sin()
        })
        .collect()
}

/// A piano-like tone `t` seconds into a note `dur` seconds long: three harmonics, 5 ms attack,
/// exponential decay, then a 30 ms release. Peak at most 0.3, so that a lesson with both hands and
/// its clicks does not clip.
pub fn note_sample(freq: f64, t: f64, dur: f64) -> f32 {
    if t <= 0.0 || t >= dur + RELEASE_SECS {
        return 0.0;
    }
    let attack = (t / 0.005).min(1.0);
    let release = if t > dur { 1.0 - (t - dur) / RELEASE_SECS } else { 1.0 };
    let tone = (TAU * freq * t).sin() + 0.5 * (TAU * 2.0 * freq * t).sin()
        + 0.25 * (TAU * 3.0 * freq * t).sin();
    (0.3 / 1.75 * attack * (-t / 0.5).exp() * release * tone) as f32
}

/// A plucked string (Karplus-Strong): noise that goes round a delay line as long as one period and loses its high
/// overtones first. It rings for `secs` and is then damped as `note_sample` is. Peak at most 1.
pub fn pluck(freq: f64, secs: f64, sample_rate: u32) -> Vec<f32> {
    /// Seconds until a string is a thousandth as loud.
    const RINGS_SECS: f64 = 5.0;
    /// Where it is plucked, as a part of its length.
    const PLUCKED_AT: f64 = 0.2;
    let sr = sample_rate as f64;
    let period = sr / freq;
    // The mean of two samples delays by half a sample, and the all-pass filter by the rest that is not whole.
    let len = (period - 0.6) as usize;
    let rest = period - 0.5 - len as f64;
    let all_pass = (1.0 - rest) / (1.0 + rest);
    let loss = 0.001f64.powf(period / (sr * RINGS_SECS));

    let mut seed = 0x2545_f491_u32;
    let mut soft = 0.0;
    let noise: Vec<f64> = (0..len).map(|_| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        // A finger is softer than a pick.
        soft += 0.45 * (seed as f64 / u32::MAX as f64 * 2.0 - 1.0 - soft);
        soft
    }).collect();
    let back = (len as f64 * PLUCKED_AT) as usize;
    let mut string: Vec<f64> = (0..len).map(|i| noise[i] - noise[(i + len - back) % len]).collect();

    let (mut before, mut filtered_in, mut filtered_out) = (0.0, 0.0, 0.0);
    let mut out: Vec<f32> = (0..((secs + RELEASE_SECS) * sr) as usize).map(|i| {
        let now = string[i % len];
        let mean = loss * 0.5 * (now + before);
        before = now;
        filtered_out = all_pass * (mean - filtered_out) + filtered_in;
        filtered_in = mean;
        string[i % len] = filtered_out;
        now as f32
    }).collect();
    let peak = out.iter().fold(1e-9f32, |peak, s| peak.max(s.abs()));
    let damped = (secs * sr) as usize;
    for (i, sample) in out.iter_mut().enumerate() {
        let release = if i > damped { 1.0 - (i - damped) as f64 / (RELEASE_SECS * sr) } else { 1.0 };
        let attack = (i as f64 / (0.001 * sr)).min(1.0);
        *sample *= (attack * release) as f32 / peak;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn click_shape() {
        let c = click(true, 48_000);
        assert_eq!(c.len(), 1_440);
        assert!(c.iter().all(|s| s.abs() <= 0.6));
        assert!(c[c.len() - 1].abs() < 0.01);
    }

    /// How much of `freq` is in `samples`.
    fn strength(samples: &[f32], freq: f64, sample_rate: f64) -> f64 {
        let (mut re, mut im) = (0.0, 0.0);
        for (i, &s) in samples.iter().enumerate() {
            let turn = TAU * freq * i as f64 / sample_rate;
            re += s as f64 * turn.cos();
            im += s as f64 * turn.sin();
        }
        re.hypot(im)
    }

    #[test]
    fn a_plucked_string_is_in_tune_and_fades() {
        for sample_rate in [44_100, 48_000] {
            // The lowest string, the highest one, and its twelfth fret.
            for freq in [82.41, 329.63, 659.26] {
                let samples = pluck(freq, 1.5, sample_rate);
                assert!(samples.iter().all(|s| s.abs() <= 1.0));
                let cents = |c: f64| strength(&samples, freq * 2f64.powf(c / 1200.0), sample_rate as f64);
                let best = (-60..=60).map(|c| c as f64 / 2.0).max_by(|&a, &b| cents(a).total_cmp(&cents(b))).unwrap();
                assert!(best.abs() <= 3.0, "{freq} Hz is {best} cents off");
                let loud = |range: std::ops::Range<usize>| samples[range].iter().map(|s| s * s).sum::<f32>();
                let tenth = sample_rate as usize / 10;
                assert!(loud(0..tenth) > 2.0 * loud(tenth * 13..tenth * 14), "{freq} Hz does not fade");
                assert!(samples.last().unwrap().abs() < 0.01);
            }
        }
    }

    #[test]
    fn note_envelope() {
        assert_eq!(note_sample(440.0, 0.0, 0.5), 0.0);
        let peak = (0..24_000)
            .map(|i| note_sample(440.0, i as f64 / 48_000.0, 0.5).abs())
            .fold(0.0, f32::max);
        assert!(peak > 0.1 && peak <= 0.3, "{peak}");
        assert_eq!(note_sample(440.0, 0.5 + 0.031, 0.5), 0.0);
        assert_eq!(note_sample(440.0, -0.001, 0.5), 0.0);
    }
}
