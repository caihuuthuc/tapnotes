//! A picture that can be heard.

use std::collections::BTreeSet;

use super::{Held, Sound};
use crate::view::{Drawing, Spot, Shape};

/// Where a string is pressed; fret 0 is the open string.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StringPlace {
    pub string: u8,
    pub fret: u8,
    pub spot: Spot,
}

/// Music on a staff and on the instrument that plays it. An app draws the drawings, plays the samples and shows what
/// is lit; which instrument it is, only `core` knows.
#[derive(Clone, Debug, PartialEq)]
pub struct Example {
    pub(super) drawings: Vec<Drawing>,
    pub(super) sound: Sound,
    /// The fret of a guitar a capo is put at, 0 for none: what is tapped sounds so much higher, and frets are counted from there.
    pub(super) capo: u8,
    /// The index of the drawing of a piano that stands beside a guitar to compare them: all that is heard lights there too.
    pub(super) compared: Option<usize>,
}

impl Example {
    pub(super) fn new(drawings: Vec<Drawing>, sound: Sound) -> Example {
        Example { drawings, sound, capo: 0, compared: None }
    }

    pub fn drawings(&self) -> &[Drawing] {
        &self.drawings
    }

    /// The places of the neck when the example is about nothing but the six open strings, which can then be shown
    /// close up with the head of the guitar.
    pub fn open_strings(&self) -> Option<Vec<StringPlace>> {
        let [drawing] = &self.drawings[..] else { return None };
        if drawing.is_diagram() {
            return None;
        }
        let mut places = Vec::new();
        for shape in &drawing.shapes {
            if let Shape::Fret { at, on, .. } = *shape {
                if on != (at.fret == 0) {
                    return None;
                }
                places.push(StringPlace { string: at.string, fret: at.fret, spot: shape.spot()? });
            }
        }
        (!places.is_empty()).then_some(places)
    }

    /// `speed` is 1 for the tempo it is written for.
    pub fn play(&self, speed: f64) -> Playback {
        Playback { example: self.clone(), speed, tapped: None }
    }

    /// `spot`, tapped on the drawing with the index `drawing`, on its own.
    pub fn tap(&self, drawing: usize, spot: Spot, speed: f64) -> Playback {
        let example = Example { sound: Sound::spot(spot, self.capo), ..self.clone() };
        Playback { example, speed, tapped: Some(drawing) }
    }
}

/// An `Example`, or one tapped spot of it, as it is heard.
#[derive(Clone, Debug)]
pub struct Playback {
    example: Example,
    speed: f64,
    tapped: Option<usize>,
}

impl Playback {
    /// Mono samples.
    pub fn samples(&self, sample_rate: u32) -> Vec<f32> {
        self.example.sound.samples_at_speed(sample_rate, self.speed)
    }

    /// The spots that are down `secs` after the start, each with the index of the drawing it is played on.
    pub fn lit(&self, secs: f64) -> Vec<(usize, Spot)> {
        let held = self.example.sound.held_at_speed(secs, self.speed);
        // What was tapped is down where it was tapped; what is played, on the instrument that fits it.
        let Some(at) = self.tapped.or_else(|| instrument_of(&self.example.drawings, &held)) else { return Vec::new() };
        let mut lit: Vec<(usize, Spot)> = held.keys.into_iter().map(|key| (at, key)).collect();
        if let Some(piano) = self.example.compared.filter(|_| self.tapped.is_none()) {
            lit.extend(self.example.sound.on_the_piano().held_at_speed(secs, self.speed).keys.into_iter().map(|key| (piano, key)));
        }
        lit
    }

    pub(super) fn is_tapped(&self) -> bool {
        self.tapped.is_some()
    }

    pub(super) fn set_speed(&mut self, speed: f64) {
        self.speed = speed;
    }
}

/// Which of `drawings` shows `held` being played: the instrument that marks the most keys of its chord, and the
/// fewest others.
pub(super) fn instrument_of(drawings: &[Drawing], held: &Held) -> Option<usize> {
    let fit = |d: &Drawing| {
        let marked: BTreeSet<Spot> = d.shapes.iter().filter_map(Shape::marked).collect();
        d.is_instrument().then(|| (held.chord.difference(&marked).count(), marked.len()))
    };
    let fits = drawings.iter().enumerate().filter_map(|(i, d)| Some((fit(d)?, i)));
    fits.min().map(|(_, i)| i)
}
