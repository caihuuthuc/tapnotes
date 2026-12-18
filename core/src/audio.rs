//! Score output through cpal. Frames played are the master clock.

use std::fmt;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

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
    latency: Duration,
}

struct Shared {
    transport: Mutex<Transport>,
    anchor: Mutex<Option<Anchor>>,
    failed: AtomicBool,
    /// A score that does not loop has played to its end, release included.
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
    sample_rate: u32,
    frames: Arc<AtomicU64>,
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
            transport: Mutex::new(Transport::new(bpm, lead_in)),
            anchor: Mutex::new(None),
            failed: AtomicBool::new(false),
            finished: AtomicBool::new(false),
        });
        let frames = Arc::new(AtomicU64::new(0));

        let accent = click(true, sample_rate);
        let normal = click(false, sample_rate);
        let sr = sample_rate as f64;
        let mut playing: Vec<Voice> = Vec::new();

        let cb_shared = Arc::clone(&shared);
        let cb_frames = Arc::clone(&frames);
        let data = move |out: &mut [f32], info: &cpal::OutputCallbackInfo| {
            let block = (out.len() / channels) as u32;
            let first = cb_frames.load(Ordering::Relaxed);
            let ts = info.timestamp();
            let latency = ts.playback.duration_since(ts.callback);
            let (starts, bpm, past_end) = {
                let transport = cb_shared.transport.lock().unwrap();
                let end_tick = transport.tick_at((first + block as u64) as f64 / sr);
                (
                    events_in_block(&score, &transport, sample_rate, first, block),
                    transport.bpm(),
                    !score.looped && end_tick >= score.length_ticks as f64,
                )
            };
            *cb_shared.anchor.lock().unwrap() = Some(Anchor {
                host: Instant::now() + latency,
                stream_secs: first as f64 / sample_rate as f64,
                latency,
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
            cb_frames.store(first + block as u64, Ordering::Relaxed);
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
            sample_rate,
            frames,
            _stream: stream,
        })
    }

    pub fn set_bpm(&self, bpm: f64) {
        let at = self.stream_secs_now();
        self.shared.transport.lock().unwrap().set_bpm(bpm, at);
    }

    pub fn bpm(&self) -> f64 {
        self.shared.transport.lock().unwrap().bpm()
    }

    /// The tick being heard right now.
    pub fn now_tick(&self) -> f64 {
        self.tick_at_host(Instant::now())
    }

    /// The tick heard at `host`, which may be in the past.
    pub fn tick_at_host(&self, host: Instant) -> f64 {
        let secs = self.stream_secs_at(host);
        self.shared.transport.lock().unwrap().tick_at(secs)
    }

    pub fn output_latency(&self) -> Duration {
        self.anchor().map(|a| a.latency).unwrap_or_default()
    }

    pub fn failed(&self) -> bool {
        self.shared.failed.load(Ordering::Relaxed)
    }

    /// True once a score that does not loop has played to its end, release included.
    pub fn finished(&self) -> bool {
        self.shared.finished.load(Ordering::Relaxed)
    }

    fn anchor(&self) -> Option<Anchor> {
        *self.shared.anchor.lock().unwrap()
    }

    /// Stream time heard at `host`. Before the first callback, nothing has played yet.
    fn stream_secs_at(&self, host: Instant) -> f64 {
        match self.anchor() {
            Some(a) => {
                let delta = if host >= a.host {
                    (host - a.host).as_secs_f64()
                } else {
                    -(a.host - host).as_secs_f64()
                };
                a.stream_secs + delta
            }
            None => 0.0,
        }
    }

    /// Stream time a tempo change takes effect: what is heard now, but never before the
    /// frames already handed to the device, so a rendered click is not moved.
    fn stream_secs_now(&self) -> f64 {
        let rendered = self.frames.load(Ordering::Relaxed) as f64 / self.sample_rate as f64;
        self.stream_secs_at(Instant::now()).max(rendered)
    }
}
