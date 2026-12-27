//! Mixes lessons, notes and clicks to samples.

use crate::clock::{MAX_BPM, TICKS_PER_QUARTER, Transport};
use crate::lesson::{Hand, Lesson, Meter, Pitch};
use crate::practice::{CALIBRATION_CLICKS, CALIBRATION_GAP_SECS, CALIBRATION_WARMUP};
use crate::schedule::{Event, EventKind, Score};
use crate::synth::{RELEASE_SECS, click, note_sample, pluck};

/// The calibration clicks, evenly spaced, the first at sample 0. The ones to listen to are higher.
pub fn calibration_clicks(sample_rate: u32) -> Vec<f32> {
    let gap = (CALIBRATION_GAP_SECS * sample_rate as f64) as usize;
    let (high, one) = (click(true, sample_rate), click(false, sample_rate));
    let mut out = vec![0.0f32; gap * (CALIBRATION_WARMUP + CALIBRATION_CLICKS)];
    for (i, beat) in out.chunks_mut(gap).enumerate() {
        let sound = if i < CALIBRATION_WARMUP { &high } else { &one };
        beat[..sound.len()].copy_from_slice(sound);
    }
    out
}

/// Mono sound that a player reads a piece at a time.
pub trait Sound: Send {
    fn frames(&self) -> usize;
    /// Fills `out` with what sounds from frame `first`; silence past the end.
    fn read(&self, first: usize, out: &mut [f32]);
}

impl Sound for Vec<f32> {
    fn frames(&self) -> usize {
        self.len()
    }

    fn read(&self, first: usize, out: &mut [f32]) {
        let rest = self.get(first..).unwrap_or(&[]);
        let n = rest.len().min(out.len());
        out[..n].copy_from_slice(&rest[..n]);
        out[n..].fill(0.0);
    }
}

enum Voice {
    Click { accent: bool },
    Note { freq: f64, secs: f64 },
    /// A string of a guitar, all of its samples.
    String { samples: Vec<f32> },
}

/// Seconds from one string to the next when a chord is strummed.
const STRUM_SECS: f64 = 0.014;
/// How loud a string is, alone and in a chord: six together do not clip.
const STRING_ALONE: f32 = 0.3;
const STRING_IN_CHORD: f32 = 0.15;

/// Clicks and notes that are mixed only when read. A lesson may last minutes: making all of its
/// samples first would keep the learner waiting for the count-in.
pub struct Mix {
    /// The frame each starts at.
    voices: Vec<(usize, Voice)>,
    frames: usize,
    sample_rate: u32,
    accent: Vec<f32>,
    normal: Vec<f32>,
}

impl Mix {
    /// `score`, timed by `transport`.
    pub fn score(score: &Score, transport: &Transport, sample_rate: u32) -> Mix {
        let sr = sample_rate as f64;
        let end = transport.secs_at(score.length_ticks as f64) + RELEASE_SECS + 0.1;
        let voice = |e: &Event| {
            let voice = match e.kind {
                EventKind::Click { accent } => Voice::Click { accent },
                EventKind::Note { pitch, ticks } => {
                    Voice::Note { freq: pitch.freq(), secs: transport.secs_at(ticks as f64) - transport.secs_at(0.0) }
                }
            };
            ((transport.secs_at(e.tick as f64) * sr) as usize, voice)
        };
        Mix {
            voices: score.events.iter().map(voice).collect(),
            frames: (end * sr) as usize,
            sample_rate,
            accent: click(true, sample_rate),
            normal: click(false, sample_rate),
        }
    }

    /// `score` with its notes played on a guitar where `plucked`, which has an entry for each of them. More than three of
    /// these at once are strummed in the order they stand in.
    pub fn plucked(score: &Score, plucked: &[bool], transport: &Transport, sample_rate: u32) -> Mix {
        let mut mix = Mix::score(score, transport, sample_rate);
        let is_note = |e: &&Event| matches!(e.kind, EventKind::Note { .. });
        // The ticks of the notes; those of the strings alone tell how many are struck at once.
        let ticks: Vec<u32> = score.events.iter().filter(is_note).map(|e| e.tick).collect();
        let strings = |tick| ticks.iter().zip(plucked).filter(|&(&t, &p)| p && t == tick).count();
        let notes = mix.voices.iter_mut().filter(|v| matches!(v.1, Voice::Note { .. }));
        let mut before = (u32::MAX, 0);
        for (((start, voice), &tick), _) in notes.zip(&ticks).zip(plucked).filter(|n| *n.1) {
            let Voice::Note { freq, secs } = *voice else { unreachable!("only notes") };
            let place = if before.0 == tick { before.1 + 1 } else { 0 };
            before = (tick, place);
            let chord = strings(tick) > 2;
            if strings(tick) > 3 {
                *start += (place as f64 * STRUM_SECS * sample_rate as f64) as usize;
            }
            let gain = if chord { STRING_IN_CHORD } else { STRING_ALONE };
            let samples = pluck(freq, secs, sample_rate).into_iter().map(|s| s * gain).collect();
            *voice = Voice::String { samples };
        }
        mix
    }

    /// The count-in, then `lesson` with a click on every whole count.
    /// `clicks_only` leaves its notes out, to be read rather than echoed.
    pub fn lesson(lesson: &Lesson, bpm: f64, sample_rate: u32, clicks_only: bool) -> Mix {
        Mix::hands(lesson, bpm, sample_rate, if clicks_only { &[] } else { &[Hand::Left, Hand::Right] })
    }

    /// As `lesson`, with the notes of `hands` alone; only clicks when there are none.
    pub fn hands(lesson: &Lesson, bpm: f64, sample_rate: u32, hands: &[Hand]) -> Mix {
        let meter = lesson.meter;
        let score = Score::of_hands(lesson, true, hands);
        Mix::score(&score, &meter.transport(bpm, meter.count_in_secs(bpm)), sample_rate).with_count_in(meter, bpm)
    }

    /// With the clicks before a lesson, for which `self` left room.
    pub(crate) fn with_count_in(mut self, meter: Meter, bpm: f64) -> Mix {
        let sample_rate = self.sample_rate as f64;
        self.voices.extend((0..meter.count_in()).map(|i| {
            // In 6/8 it sounds like a bar of the lesson; the 3 2 1 of the others has no accent.
            let accent = meter.is_compound() && meter.strong_count(meter.count_in() - i);
            let at = (i as f64 * meter.click_secs(bpm) * sample_rate) as usize;
            (at, Voice::Click { accent })
        }));
        self
    }

    /// All of it at once.
    pub fn samples(&self) -> Vec<f32> {
        let mut out = vec![0.0; self.frames];
        self.read(0, &mut out);
        out
    }
}

impl Sound for Mix {
    fn frames(&self) -> usize {
        self.frames
    }

    /// Allocates nothing: the audio callback calls it.
    fn read(&self, first: usize, out: &mut [f32]) {
        out.fill(0.0);
        let sr = self.sample_rate as f64;
        let end = self.frames.min(first + out.len());
        for (start, voice) in &self.voices {
            let len = match voice {
                Voice::Click { .. } => self.normal.len(),
                Voice::Note { secs, .. } => ((secs + RELEASE_SECS) * sr) as usize,
                Voice::String { samples } => samples.len(),
            };
            for frame in first.max(*start)..end.min(start + len) {
                let i = frame - start;
                out[frame - first] += match voice {
                    Voice::Click { accent } => if *accent { self.accent[i] } else { self.normal[i] },
                    Voice::Note { freq, secs } => note_sample(*freq, i as f64 / sr, *secs),
                    Voice::String { samples } => samples[i],
                };
            }
        }
    }
}

/// Mono samples of [`Mix::lesson`], for players that take a finished buffer.
pub fn render(lesson: &Lesson, bpm: f64, sample_rate: u32, clicks_only: bool) -> Vec<f32> {
    Mix::lesson(lesson, bpm, sample_rate, clicks_only).samples()
}

/// Notes of `secs`, each with the place it starts at, counted in such notes. Two in the same place
/// sound together. The last one comes last. `secs` is at least 0.3: `Transport` plays no faster.
pub fn render_notes(notes: &[(u32, Pitch)], secs: f64, sample_rate: u32) -> Vec<f32> {
    let (score, transport) = one_by_one(notes, secs);
    Mix::score(&score, &transport, sample_rate).samples()
}

/// The same on a guitar.
pub fn pluck_notes(notes: &[(u32, Pitch)], secs: f64, sample_rate: u32) -> Vec<f32> {
    let (score, transport) = one_by_one(notes, secs);
    Mix::plucked(&score, &vec![true; notes.len()], &transport, sample_rate).samples()
}

fn one_by_one(notes: &[(u32, Pitch)], secs: f64) -> (Score, Transport) {
    debug_assert!(secs >= 60.0 / MAX_BPM, "notes of {secs} s would sound slower than asked");
    let kind = |pitch: Pitch| EventKind::Note { pitch, ticks: TICKS_PER_QUARTER };
    let events = notes.iter().map(|&(at, p)| Event { tick: at * TICKS_PER_QUARTER, kind: kind(p) }).collect();
    let length_ticks = notes.last().map_or(0, |n| (n.0 + 1) * TICKS_PER_QUARTER);
    (Score { events, length_ticks }, Transport::new(60.0 / secs, TICKS_PER_QUARTER, 0.05))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{builtins, songs};
    use crate::lesson::{Duration, Element, Item, Lesson, Meter, Step};

    const SR: u32 = 48_000;

    /// One 4/4 bar of rests: nothing but clicks.
    fn silent() -> Lesson {
        let rest = vec![Item::Single { dur: Duration::Whole, elem: Element::Rest }];
        Lesson { name: "R".into(), meter: Meter(4), bars: 1, tempo: 60, left: rest.clone(), right: rest }
    }

    #[test]
    fn a_pair_sounds_one_note_after_the_other_then_a_rest() {
        let [c, e] = [Step::C, Step::E].map(|step| Pitch { step, octave: 4, alter: 0 });
        let sound = crate::keys::Sound::pairs([[c, e], [e, c]]);
        let out = render_notes(&sound.notes, sound.secs, SR);
        // The first starts after 0.05 s; every place is 0.4 s long.
        let place = |i: usize| &out[(0.05 * SR as f64) as usize + i * 2 * SR as usize / 5..][..SR as usize / 5];
        let alone = |p| render_notes(&[(0, p)], 0.4, SR)[(0.05 * SR as f64) as usize..][..SR as usize / 5].to_vec();
        let near = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum::<f32>() < 0.05 * b.iter().map(|b| b * b).sum::<f32>();
        assert!(near(place(0), &alone(c)) && near(place(1), &alone(e)));
        assert!(place(2)[SR as usize / 10..].iter().all(|s| *s == 0.0));
        assert!(near(place(3), &alone(e)) && near(place(4), &alone(c)));
    }

    #[test]
    #[should_panic(expected = "slower than asked")]
    fn notes_too_short_for_the_transport_are_refused() {
        render_notes(&[(0, Pitch { step: Step::C, octave: 4, alter: 0 })], 0.25, SR);
    }

    #[test]
    fn two_notes_sound_together_without_clipping() {
        let [c, e] = [Step::C, Step::E].map(|step| Pitch { step, octave: 4, alter: 0 });
        let one = |p| render_notes(&[(0, p)], 0.6, SR);
        let both = render_notes(&[(0, c), (0, e)], 0.6, SR);
        assert_eq!(both, one(c).iter().zip(one(e)).map(|(a, b)| a + b).collect::<Vec<_>>());
        let peak = both.iter().fold(0f32, |m, s| m.max(s.abs()));
        assert!(peak > 0.3 && peak < 1.0, "{peak}");
    }

    #[test]
    fn four_notes_together_stay_below_clipping_after_they_sounded_alone() {
        for root in 36..=76 {
            let chord = [0, 4, 7, 10].map(|semitones| pitch_at(root + semitones));
            let spread: Vec<_> = (0..4).zip(chord).chain(chord.map(|p| (4, p))).collect();
            let peak = render_notes(&spread, 0.5, SR).iter().fold(0f32, |m, s| m.max(s.abs()));
            assert!(peak > 0.3 && peak < 1.0, "{root}: {peak}");
        }
    }

    fn pitch_at(midi: i32) -> Pitch {
        let all = (0..60).flat_map(|d| [0, 1].map(|sign| Pitch::from_diatonic(d, sign)));
        all.into_iter().find(|p| p.midi() == midi).unwrap()
    }

    #[test]
    fn count_in_then_a_click_on_every_beat() {
        // 60 BPM: one beat is one second. Three count-in beats, four lesson beats.
        let out = render(&silent(), 60.0, SR, false);
        let at = |beat: usize| &out[beat * SR as usize..][..click(false, SR).len()];
        for beat in 0..3 {
            assert_eq!(at(beat), &click(false, SR)[..], "count-in beat {beat}");
        }
        assert_eq!(at(3), &click(true, SR)[..], "the lesson's first beat is accented");
        for beat in 4..7 {
            assert_eq!(at(beat), &click(false, SR)[..], "beat {beat}");
        }
    }

    #[test]
    fn runs_to_just_past_the_last_beat() {
        let out = render(&silent(), 60.0, SR, false);
        assert_eq!(out.len(), ((7.0 + RELEASE_SECS + 0.1) * SR as f64) as usize);
    }

    #[test]
    fn notes_start_after_the_count_in() {
        let lesson = &builtins::all()[4]; // quarter notes from the first beat
        let (with, without) = (render(lesson, 60.0, SR, false), render(&silent(), 60.0, SR, false));
        let beat = SR as usize;
        assert_eq!(with[..3 * beat], without[..3 * beat]);
        assert_ne!(with[3 * beat..4 * beat], without[3 * beat..4 * beat]);
    }

    #[test]
    fn clicks_only_leaves_the_notes_out() {
        let mut lesson = builtins::all()[4].clone();
        let clicks = render(&lesson, 60.0, SR, true);
        assert_ne!(clicks, render(&lesson, 60.0, SR, false));
        // The same two bars, with nothing written in them.
        let rest = Item::Single { dur: Duration::Whole, elem: Element::Rest };
        (lesson.left, lesson.right) = (vec![rest.clone(); 2], vec![rest; 2]);
        assert_eq!(clicks, render(&lesson, 60.0, SR, false));
    }

    #[test]
    fn only_the_hands_asked_for_sound() {
        let lesson = &songs::all()[2];
        let of = |hands: &[Hand]| Mix::hands(lesson, 120.0, SR, hands).samples();
        // The same piece with nothing written for the other hand.
        let alone = |silent: Hand| {
            let mut one = lesson.clone();
            *one.hand_mut(silent) = vec![Item::Single { dur: Duration::Whole, elem: Element::Rest }; lesson.bars as usize];
            render(&one, 120.0, SR, false)
        };
        assert!(of(&[Hand::Right]) == alone(Hand::Left));
        assert!(of(&[Hand::Left]) == alone(Hand::Right));
        assert!(of(&[Hand::Left, Hand::Right]) == render(lesson, 120.0, SR, false));
        assert!(of(&[]) == render(lesson, 120.0, SR, true));
    }

    #[test]
    fn follows_the_tempo() {
        // 120 BPM: half a second per beat, for the clicks and for the length of a note.
        let beat = SR as usize / 2;
        let out = render(&silent(), 120.0, SR, false);
        assert_eq!(&out[3 * beat..][..click(true, SR).len()], &click(true, SR)[..]);

        let mut one_note = silent();
        let note = Element::Note(crate::lesson::Pitch { step: crate::lesson::Step::C, octave: 4, alter: 0 });
        one_note.right = vec![
            Item::Single { dur: Duration::Quarter, elem: note },
            Item::Single { dur: Duration::DottedHalf, elem: Element::Rest },
        ];
        let with = render(&one_note, 120.0, SR, false);
        let last = (0..out.len()).rfind(|&i| with[i] != out[i]).unwrap();
        let end = 3 * beat + ((0.5 + RELEASE_SECS) * SR as f64) as usize;
        assert!(last < end && last > end - 100, "note ends at {last}, not {end}");
    }

    #[test]
    fn a_score_alone_has_no_count_in() {
        let score = Score::from_lesson(&silent(), true);
        let out = Mix::score(&score, &silent().meter.transport(60.0, 0.2), SR).samples();
        let lead = (0.2 * SR as f64) as usize;
        assert!(out[..lead].iter().all(|s| *s == 0.0));
        assert_eq!(&out[lead..][..click(true, SR).len()], &click(true, SR)[..]);
        assert_eq!(out.len(), ((0.2 + 4.0 + RELEASE_SECS + 0.1) * SR as f64) as usize);
    }

    #[test]
    fn a_piece_at_a_time_sounds_like_the_whole() {
        let lesson = &builtins::all()[4];
        let whole = render(lesson, 120.0, SR, false);
        let mix = Mix::lesson(lesson, 120.0, SR, false);
        assert_eq!(mix.frames(), whole.len());
        // Past the end too, as a player reads on until it is stopped.
        let mut padded = whole.clone();
        padded.resize(whole.len() + 5_000, 0.0);
        for sound in [&mix as &dyn Sound, &whole] {
            let mut pieces = vec![9.0; padded.len()];
            let mut first = 0;
            for piece in pieces.chunks_mut(441) {
                sound.read(first, piece);
                first += piece.len();
            }
            assert_eq!(pieces, padded);
        }
    }

    #[test]
    fn calibration_starts_with_clicks_to_listen_to() {
        let sr = 48_000;
        let out = calibration_clicks(sr);
        let gap = (CALIBRATION_GAP_SECS * sr as f64) as usize;
        assert_eq!(out.len(), gap * (CALIBRATION_WARMUP + CALIBRATION_CLICKS));
        let at = |i: usize| &out[i * gap..i * gap + 100];
        assert_eq!(at(0), &click(true, sr)[..100]);
        assert_eq!(at(CALIBRATION_WARMUP), &click(false, sr)[..100]);
    }

    #[test]
    fn a_lesson_with_its_clicks_does_not_clip() {
        for lesson in builtins::all().iter().chain(&songs::all()) {
            let peak = render(lesson, MAX_BPM, SR / 2, false).iter().fold(0f32, |m, s| m.max(s.abs()));
            assert!(peak < 1.0, "{}: {peak}", lesson.name);
        }
    }
}
