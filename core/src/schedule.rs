//! Which beats start inside a block of audio frames.

use crate::clock::{TICKS_PER_QUARTER, Transport};

/// `(frame, beat index)` for every beat starting in `[first_frame, first_frame + frame_count)`.
/// Only beats at tick >= 0 count.
pub fn click_frames(
    t: &Transport,
    sample_rate: u32,
    first_frame: u64,
    frame_count: u32,
) -> Vec<(u64, u64)> {
    let sr = sample_rate as f64;
    let end_frame = first_frame + frame_count as u64;
    let beat = TICKS_PER_QUARTER as f64;
    let lo = (t.tick_at(first_frame as f64 / sr) / beat).floor().max(0.0) as u64;
    let hi = (t.tick_at(end_frame as f64 / sr) / beat).ceil();
    if hi < 0.0 {
        return Vec::new();
    }
    (lo..=hi as u64)
        .filter_map(|k| {
            let frame = (t.secs_at(k as f64 * beat) * sr).round();
            let frame = (frame >= 0.0).then_some(frame as u64)?;
            (first_frame..end_frame).contains(&frame).then_some((frame, k))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::Transport;

    #[test]
    fn clicks_on_each_beat() {
        let t = Transport::new(120.0, 0.0); // a beat every 0.5 s = 24000 frames at 48 kHz
        assert_eq!(click_frames(&t, 48_000, 0, 48_001), vec![(0, 0), (24_000, 1), (48_000, 2)]);
        assert_eq!(click_frames(&t, 48_000, 23_990, 20), vec![(24_000, 1)]);
        assert!(click_frames(&t, 48_000, 23_990, 10).is_empty()); // end is exclusive
    }

    #[test]
    fn no_clicks_before_start() {
        let t = Transport::new(120.0, 1.0);
        assert!(click_frames(&t, 48_000, 0, 48_000).is_empty());
        assert_eq!(click_frames(&t, 48_000, 48_000, 1), vec![(48_000, 0)]);
    }

    #[test]
    fn follows_tempo_change() {
        let mut t = Transport::new(60.0, 0.0);
        t.set_bpm(120.0, 1.0); // beat 1 at 1.0 s, beat 2 at 1.5 s
        assert_eq!(click_frames(&t, 48_000, 48_000, 24_001), vec![(48_000, 1), (72_000, 2)]);
    }
}
