//! Matches taps to note onsets and measures how early or late each one was.

#[derive(Clone, Debug, PartialEq)]
pub struct HandResult {
    /// One per note, in order: tap time minus note time, or `None` if the note was missed.
    pub offsets_ms: Vec<Option<f64>>,
    /// Taps that matched no note.
    pub extra: usize,
}

impl HandResult {
    pub fn missed(&self) -> usize {
        self.offsets_ms.iter().filter(|o| o.is_none()).count()
    }

    /// Average distance from the beat, early and late alike.
    pub fn mean_abs_ms(&self) -> Option<f64> {
        mean(self.offsets_ms.iter().flatten().map(|o| o.abs()))
    }

    /// Signed average: negative means mostly early.
    pub fn bias_ms(&self) -> Option<f64> {
        mean(self.offsets_ms.iter().flatten().copied())
    }
}

fn mean(values: impl Iterator<Item = f64>) -> Option<f64> {
    let (n, sum) = values.fold((0, 0.0), |(n, sum), v| (n + 1, sum + v));
    (n > 0).then(|| sum / n as f64)
}

/// Each note takes the nearest tap in its window, which reaches half way to each neighbor
/// but no further than `max_window_ms`. `notes_ms` is ascending and holds no rests.
pub fn match_taps(notes_ms: &[f64], taps_ms: &[f64], max_window_ms: f64) -> HandResult {
    let offsets_ms: Vec<Option<f64>> = notes_ms
        .iter()
        .enumerate()
        .map(|(i, &t)| {
            let half_gap = |other: Option<&f64>| {
                other.map_or(max_window_ms, |o| ((t - o).abs() / 2.0).min(max_window_ms))
            };
            let before = half_gap(i.checked_sub(1).map(|p| &notes_ms[p]));
            let after = half_gap(notes_ms.get(i + 1));
            taps_ms
                .iter()
                .map(|tap| tap - t)
                .filter(|off| *off >= -before && *off < after)
                .min_by(|a, b| a.abs().total_cmp(&b.abs()))
        })
        .collect();
    let extra = taps_ms.len() - offsets_ms.iter().flatten().count();
    HandResult { offsets_ms, extra }
}

pub fn median(values: &[f64]) -> Option<f64> {
    let mut v = values.to_vec();
    v.sort_by(f64::total_cmp);
    let mid = v.len() / 2;
    match v.len() {
        0 => None,
        n if n % 2 == 1 => Some(v[mid]),
        _ => Some((v[mid - 1] + v[mid]) / 2.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn early_is_negative_and_late_is_positive() {
        let r = match_taps(&[0.0, 1000.0], &[-30.0, 1040.0], 250.0);
        assert_eq!(r.offsets_ms, vec![Some(-30.0), Some(40.0)]);
        assert_eq!((r.extra, r.missed()), (0, 0));
        assert_eq!(r.mean_abs_ms(), Some(35.0));
        assert_eq!(r.bias_ms(), Some(5.0));
    }

    #[test]
    fn window_is_half_the_gap_to_the_neighbor() {
        // Notes 200 ms apart: a tap 120 ms after the first belongs to the second.
        let r = match_taps(&[0.0, 200.0], &[120.0], 250.0);
        assert_eq!(r.offsets_ms, vec![None, Some(-80.0)]);
    }

    #[test]
    fn nearest_tap_wins_and_the_rest_are_extra() {
        let r = match_taps(&[1000.0], &[900.0, 1010.0, 1400.0], 250.0);
        assert_eq!(r.offsets_ms, vec![Some(10.0)]);
        assert_eq!(r.extra, 2);
    }

    #[test]
    fn hand_with_no_notes() {
        let r = match_taps(&[], &[5.0], 250.0);
        assert_eq!((r.extra, r.mean_abs_ms(), r.bias_ms()), (1, None, None));
    }

    #[test]
    fn medians() {
        assert_eq!(median(&[]), None);
        assert_eq!(median(&[3.0, 1.0, 2.0]), Some(2.0));
        assert_eq!(median(&[4.0, 1.0, 2.0, 3.0]), Some(2.5));
    }
}
