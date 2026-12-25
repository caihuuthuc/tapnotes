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
