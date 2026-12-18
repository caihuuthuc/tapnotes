//! Metronome output through cpal. Frames played are the master clock.

use std::fmt;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

use crate::clock::Transport;
use crate::schedule::click_frames;
use crate::synth::click;

/// Seconds of stream time before beat 0 sounds.
const LEAD_IN_SECS: f64 = 0.2;
const BEATS_PER_BAR: u64 = 4;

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
}

/// A running metronome. Dropping it stops the sound.
pub struct Engine {
    shared: Arc<Shared>,
    sample_rate: u32,
    frames: Arc<AtomicU64>,
    _stream: cpal::Stream,
}

impl Engine {
    pub fn start(bpm: f64) -> Result<Engine, AudioError> {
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
            transport: Mutex::new(Transport::new(bpm, LEAD_IN_SECS)),
            anchor: Mutex::new(None),
            failed: AtomicBool::new(false),
        });
        let frames = Arc::new(AtomicU64::new(0));

        let accent = click(true, sample_rate);
        let normal = click(false, sample_rate);
        // Clicks still sounding: (sample index into the click, accent).
        let mut playing: Vec<(usize, bool)> = Vec::new();

        let cb_shared = Arc::clone(&shared);
        let cb_frames = Arc::clone(&frames);
        let data = move |out: &mut [f32], info: &cpal::OutputCallbackInfo| {
            let block = (out.len() / channels) as u32;
            let first = cb_frames.load(Ordering::Relaxed);
            let ts = info.timestamp();
            let latency = ts.playback.duration_since(ts.callback);
            let starts = {
                let transport = cb_shared.transport.lock().unwrap();
                click_frames(&transport, sample_rate, first, block)
            };
            *cb_shared.anchor.lock().unwrap() = Some(Anchor {
                host: Instant::now() + latency,
                stream_secs: first as f64 / sample_rate as f64,
                latency,
            });

            let mut next = starts.iter().peekable();
            for (i, frame) in out.chunks_mut(channels).enumerate() {
                let at = first + i as u64;
                while let Some(&&(start, beat)) = next.peek() {
                    if start != at {
                        break;
                    }
                    playing.push((0, beat % BEATS_PER_BAR == 0));
                    next.next();
                }
                let mut sample = 0.0;
                for (pos, is_accent) in playing.iter_mut() {
                    let sound = if *is_accent { &accent } else { &normal };
                    sample += sound[*pos];
                    *pos += 1;
                }
                playing.retain(|(pos, is_accent)| {
                    *pos < if *is_accent { accent.len() } else { normal.len() }
                });
                frame.fill(sample);
            }
            cb_frames.store(first + block as u64, Ordering::Relaxed);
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
