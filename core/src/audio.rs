//! Score output through cpal. Frames played are the master clock.

use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cpal::ErrorKind;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

use crate::clock::Transport;
use crate::clock::TICKS_PER_QUARTER;
use crate::schedule::{EventKind, Score, events_in_block};
use crate::synth::{RELEASE_SECS, click, note_sample};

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
    /// The score has played to its end, release included.
    finished: AtomicBool,
}

enum Voice {
    /// Sample index into the click sound.
    Click { pos: usize, accent: bool },
    /// Frames since the note started, and its length in seconds.
    Note { pos: u64, freq: f64, dur: f64 },
}

/// A running score. Dropping it stops the sound.
pub struct Engine {
    shared: Arc<Shared>,
    transport: Transport,
    _stream: cpal::Stream,
}

impl Engine {
    /// Plays `score` at `bpm`; tick 0 sounds `lead_in` seconds after the stream starts.
    pub fn start(score: Score, bpm: f64, lead_in: f64) -> Result<Engine, AudioError> {
        let device = cpal::default_host()
            .default_output_device()
            .ok_or(AudioError::NoDevice)?;
        let supported = device
            .default_output_config()
            .map_err(|e| AudioError::Open(e.to_string()))?;
        let config = supported.config();
        let sample_rate = config.sample_rate;
        let channels = config.channels as usize;

        let shared = Arc::new(Shared {
            anchor: Mutex::new(None),
            failed: AtomicBool::new(false),
            finished: AtomicBool::new(false),
        });
        let transport = Transport::new(bpm, lead_in);
        let cb_transport = transport.clone();
        // Frames handed to the device so far.
        let mut first = 0u64;

        let accent = click(true, sample_rate);
        let normal = click(false, sample_rate);
        let sr = sample_rate as f64;
        let mut playing: Vec<Voice> = Vec::new();

        let cb_shared = Arc::clone(&shared);
        let data = move |out: &mut [f32], info: &cpal::OutputCallbackInfo| {
            let block = (out.len() / channels) as u32;
            let ts = info.timestamp();
            let latency = ts.playback.duration_since(ts.callback);
            let starts = events_in_block(&score, &cb_transport, sample_rate, first, block);
            let end_tick = cb_transport.tick_at((first + block as u64) as f64 / sr);
            let past_end = end_tick >= score.length_ticks as f64;
            let bpm = cb_transport.bpm();
            *cb_shared.anchor.lock().unwrap() = Some(Anchor {
                host: Instant::now() + latency,
                stream_secs: first as f64 / sample_rate as f64,
            });

            let mut next = starts.iter().peekable();
            for (i, frame) in out.chunks_mut(channels).enumerate() {
                let at = first + i as u64;
                while let Some(&&(start, kind)) = next.peek() {
                    if start != at {
                        break;
                    }
                    playing.push(match kind {
                        EventKind::Click { accent } => Voice::Click { pos: 0, accent },
                        EventKind::Note { freq, ticks } => Voice::Note {
                            pos: 0,
                            freq,
                            dur: ticks as f64 * 60.0 / (bpm * TICKS_PER_QUARTER as f64),
                        },
                    });
                    next.next();
                }
                let mut sample = 0.0;
                for voice in playing.iter_mut() {
                    match voice {
                        Voice::Click { pos, accent: a } => {
                            sample += if *a { accent[*pos] } else { normal[*pos] };
                            *pos += 1;
                        }
                        Voice::Note { pos, freq, dur } => {
                            sample += note_sample(*freq, *pos as f64 / sr, *dur);
                            *pos += 1;
                        }
                    }
                }
                playing.retain(|voice| match voice {
                    Voice::Click { pos, accent: a } => *pos < if *a { accent.len() } else { normal.len() },
                    Voice::Note { pos, dur, .. } => (*pos as f64 / sr) < dur + RELEASE_SECS,
                });
                frame.fill(sample);
            }
            first += block as u64;
            if past_end && playing.is_empty() {
                cb_shared.finished.store(true, Ordering::Relaxed);
            }
        };

        let err_shared = Arc::clone(&shared);
        let error = move |_e: cpal::Error| err_shared.failed.store(true, Ordering::Relaxed);

        let stream = device
            .build_output_stream::<f32, _, _>(config, data, error, None)
            .map_err(|e| AudioError::Open(e.to_string()))?;
        stream.play().map_err(|e| AudioError::Open(e.to_string()))?;

        Ok(Engine {
            shared,
            transport,
            _stream: stream,
        })
    }

    /// The tick being heard right now.
    pub fn now_tick(&self) -> f64 {
        self.transport.tick_at(self.stream_secs_now())
    }

    pub fn failed(&self) -> bool {
        self.shared.failed.load(Ordering::Relaxed)
    }

    /// True once the score has played to its end, release included.
    pub fn finished(&self) -> bool {
        self.shared.finished.load(Ordering::Relaxed)
    }

    /// Stream time heard now. Before the first callback, nothing has played yet.
    fn stream_secs_now(&self) -> f64 {
        let Some(a) = *self.shared.anchor.lock().unwrap() else {
            return 0.0;
        };
        let now = Instant::now();
        let delta = if now >= a.host {
            (now - a.host).as_secs_f64()
        } else {
            -(a.host - now).as_secs_f64()
        };
        a.stream_secs + delta
    }
}

/// Whether the stream is dead. An underrun or a change of output leaves it playing.
fn ends_stream(kind: ErrorKind) -> bool {
    !matches!(kind, ErrorKind::Xrun | ErrorKind::RealtimeDenied | ErrorKind::DeviceChanged)
}

/// Copies `samples`, from frame `first`, to every channel of `out`; silence past the end.
fn fill(samples: &[f32], first: usize, out: &mut [f32], channels: usize) {
    for (i, frame) in out.chunks_mut(channels).enumerate() {
        frame.fill(samples.get(first + i).copied().unwrap_or(0.0));
    }
}

/// A finished buffer being played. Dropping it stops the sound.
pub struct Playback {
    shared: Arc<Shared>,
    duration_secs: f64,
    _stream: cpal::Stream,
}

impl Playback {
    /// `make` gets the device's sample rate and returns mono samples.
    pub fn start(make: impl FnOnce(u32) -> Vec<f32>) -> Result<Playback, AudioError> {
        let device = cpal::default_host()
            .default_output_device()
            .ok_or(AudioError::NoDevice)?;
        let config = device
            .default_output_config()
            .map_err(|e| AudioError::Open(e.to_string()))?
            .config();
        let sample_rate = config.sample_rate;
        let channels = config.channels as usize;
        let samples = make(sample_rate);
        let duration_secs = samples.len() as f64 / sample_rate as f64;

        let shared = Arc::new(Shared {
            anchor: Mutex::new(None),
            failed: AtomicBool::new(false),
            finished: AtomicBool::new(false),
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
            fill(&samples, first, out, channels);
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

    /// Seconds of the buffer that were being heard `age` ago; 0 before the first callback.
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
        fill(&[0.1, 0.2], 1, &mut out, 2);
        assert_eq!(out, [0.2, 0.2, 0.0, 0.0, 0.0, 0.0]);
    }
}
