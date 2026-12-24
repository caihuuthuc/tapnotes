//! Plays a sound through cpal. Frames played are the master clock.

use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cpal::ErrorKind;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

use crate::render::Sound;

#[derive(Debug)]
pub enum AudioError {
    NoDevice,
    Open(String),
}

impl fmt::Display for AudioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AudioError::NoDevice => write!(f, "no audio output device"),
            AudioError::Open(message) => write!(f, "cannot open audio output: {message}"),
        }
    }
}

impl std::error::Error for AudioError {}

/// Where the stream was at a host instant, as last reported by the audio callback.
#[derive(Clone, Copy)]
struct Anchor {
    /// When the first frame of the last block reaches the speaker.
    host: Instant,
    stream_secs: f64,
}

struct Shared {
    anchor: Mutex<Option<Anchor>>,
    failed: AtomicBool,
}

/// Whether the stream is dead. An underrun or a change of output leaves it playing.
fn ends_stream(kind: ErrorKind) -> bool {
    !matches!(kind, ErrorKind::Xrun | ErrorKind::RealtimeDenied | ErrorKind::DeviceChanged)
}

/// Writes `sound`, from frame `first`, to every channel of `out`; silence past the end.
fn fill(sound: &impl Sound, first: usize, out: &mut [f32], channels: usize) {
    let frames = out.len() / channels;
    sound.read(first, &mut out[..frames]);
    // Spread from the last frame on, so that none is overwritten before it is read.
    for i in (0..frames).rev() {
        let sample = out[i];
        out[i * channels..][..channels].fill(sample);
    }
}

/// A sound being played. Dropping it stops the sound.
pub struct Playback {
    shared: Arc<Shared>,
    duration_secs: f64,
    _stream: cpal::Stream,
}

impl Playback {
    /// `make` gets the device's sample rate and returns the sound.
    pub fn start<S: Sound + 'static>(make: impl FnOnce(u32) -> S) -> Result<Playback, AudioError> {
        let device = cpal::default_host()
            .default_output_device()
            .ok_or(AudioError::NoDevice)?;
        let config = device
            .default_output_config()
            .map_err(|e| AudioError::Open(e.to_string()))?
            .config();
        let sample_rate = config.sample_rate;
        let channels = config.channels as usize;
        let sound = make(sample_rate);
        let duration_secs = sound.frames() as f64 / sample_rate as f64;

        let shared = Arc::new(Shared {
            anchor: Mutex::new(None),
            failed: AtomicBool::new(false),
        });
        let cb_shared = Arc::clone(&shared);
        let mut first = 0usize;
        let data = move |out: &mut [f32], info: &cpal::OutputCallbackInfo| {
            let ts = info.timestamp();
            let latency = ts.playback.duration_since(ts.callback);
            *cb_shared.anchor.lock().unwrap() = Some(Anchor {
                host: Instant::now() + latency,
                stream_secs: first as f64 / sample_rate as f64,
            });
            fill(&sound, first, out, channels);
            first += out.len() / channels;
        };
        let err_shared = Arc::clone(&shared);
        let error = move |e: cpal::Error| {
            if ends_stream(e.kind()) {
                err_shared.failed.store(true, Ordering::Relaxed);
            }
        };

        let stream = device
            .build_output_stream::<f32, _, _>(config, data, error, None)
            .map_err(|e| AudioError::Open(e.to_string()))?;
        stream.play().map_err(|e| AudioError::Open(e.to_string()))?;

        Ok(Playback { shared, duration_secs, _stream: stream })
    }

    /// Seconds of the sound that were being heard `age` ago; 0 before the first callback.
    pub fn heard_secs(&self, age: Duration) -> f64 {
        let Some(a) = *self.shared.anchor.lock().unwrap() else {
            return 0.0;
        };
        let now = Instant::now();
        let at = now.checked_sub(age).unwrap_or(now);
        let delta = if at >= a.host {
            (at - a.host).as_secs_f64()
        } else {
            -(a.host - at).as_secs_f64()
        };
        a.stream_secs + delta
    }

    pub fn duration_secs(&self) -> f64 {
        self.duration_secs
    }

    pub fn failed(&self) -> bool {
        self.shared.failed.load(Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_underrun_or_a_reroute_does_not_end_the_playback() {
        for kind in [ErrorKind::Xrun, ErrorKind::RealtimeDenied, ErrorKind::DeviceChanged] {
            assert!(!ends_stream(kind), "{kind:?}");
        }
        assert!(ends_stream(ErrorKind::DeviceNotAvailable));
        assert!(ends_stream(ErrorKind::StreamInvalidated));
    }

    #[test]
    fn fill_copies_to_every_channel_and_pads_with_silence() {
        let mut out = [9.0f32; 6];
        fill(&vec![0.1, 0.2, 0.3], 1, &mut out, 2);
        assert_eq!(out, [0.2, 0.2, 0.3, 0.3, 0.0, 0.0]);
    }
}
