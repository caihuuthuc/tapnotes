//! Click sounds generated in code.

/// A 30 ms decaying sine: 1500 Hz when `accent`, else 1000 Hz. Peak at most 0.8.
pub fn click(accent: bool, sample_rate: u32) -> Vec<f32> {
    let sr = sample_rate as f32;
    let freq = if accent { 1500.0 } else { 1000.0 };
    let len = (sr * 0.030).round() as usize;
    (0..len)
        .map(|i| {
            let t = i as f32 / sr;
            0.8 * (-t / 0.005).exp() * (std::f32::consts::TAU * freq * t).sin()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn click_shape() {
        let c = click(true, 48_000);
        assert_eq!(c.len(), 1_440);
        assert!(c.iter().all(|s| s.abs() <= 0.8));
        assert!(c[c.len() - 1].abs() < 0.01);
    }
}
