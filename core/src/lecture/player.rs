//! What sounds on a page of a Lecture: one example or one tapped key at a time.

use super::{Example, Playback};
use crate::view::Spot;

/// What the button of an example says. The texts of the Lectures call it by this name.
pub const LISTEN: &str = "Nghe thử";
/// What it says while the example sounds.
pub const STOP: &str = "Dừng";
/// The speeds to choose from, each as it is shown. The texts recommend some of them.
pub const SPEEDS: [(f64, &str); 4] = [(0.5, "0,5×"), (0.75, "0,75×"), (1.0, "1×"), (1.25, "1,25×")];

/// Which button of a page a sound belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Section(usize),
    Passage(usize),
    Example(usize),
}

#[derive(Clone, Debug)]
struct Playing {
    place: Place,
    playback: Playback,
}

/// Decides what sounds; the app makes it heard. A method that changes this tells so:
/// the app then ends its sound and starts what `playing` gives.
#[derive(Clone, Debug)]
pub struct Player {
    speed: f64,
    repeat: bool,
    now: Option<Playing>,
}

impl Default for Player {
    fn default() -> Player {
        Player { speed: 1.0, repeat: false, now: None }
    }
}

impl Player {
    pub fn speed(&self) -> f64 {
        self.speed
    }

    pub fn repeat(&self) -> bool {
        self.repeat
    }

    /// What is to be heard, and whether it repeats. A tapped key never does.
    pub fn playing(&self) -> Option<(&Playback, bool)> {
        self.now.as_ref().map(|n| (&n.playback, self.repeat && !n.playback.is_tapped()))
    }

    /// The place of the example or key that sounds.
    pub fn place(&self) -> Option<Place> {
        self.now.as_ref().map(|n| n.place)
    }

    /// The example of `place` sounds, not just a key of it.
    pub fn plays(&self, place: Place) -> bool {
        self.now.as_ref().is_some_and(|n| n.place == place && !n.playback.is_tapped())
    }

    /// The button of the example was pressed: it plays it, or stops it while it sounds.
    pub fn press(&mut self, place: Place, example: &Example) -> bool {
        self.now = (!self.plays(place)).then(|| Playing { place, playback: example.play(self.speed) });
        true
    }

    /// `key` was tapped on the drawing of `example` with the index `drawing`.
    pub fn tap(&mut self, place: Place, example: &Example, drawing: usize, key: Spot) -> bool {
        self.now = Some(Playing { place, playback: example.tap(drawing, key, self.speed) });
        true
    }

    /// Whichever example sounds starts again; a tapped key rings on.
    pub fn set_speed(&mut self, speed: f64) -> bool {
        self.speed = speed;
        let restarts = self.restarts();
        if let Some(now) = self.now.as_mut().filter(|_| restarts) {
            now.playback.set_speed(speed);
        }
        restarts
    }

    /// As `set_speed`.
    pub fn toggle_repeat(&mut self) -> bool {
        self.repeat = !self.repeat;
        self.restarts()
    }

    fn restarts(&self) -> bool {
        self.now.as_ref().is_some_and(|n| !n.playback.is_tapped())
    }

    pub fn stop(&mut self) -> bool {
        self.now.take().is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lecture::Sound;
    use crate::view::SpotKind;

    const A: Place = Place::Example(0);
    const B: Place = Place::Example(1);

    fn key(midi: i32) -> Spot {
        Spot(SpotKind::Piano(midi))
    }

    fn example(midi: i32) -> Example {
        Example::new(Vec::new(), Sound::spot(key(midi), 0))
    }

    #[test]
    fn the_button_plays_its_example_and_stops_it() {
        let mut p = Player::default();
        assert!(p.press(A, &example(60)));
        assert!(p.plays(A) && !p.plays(B));
        p.press(B, &example(62));
        assert!(p.plays(B) && !p.plays(A));
        p.press(B, &example(62));
        assert!(p.playing().is_none());
        assert!(!p.stop());
    }

    #[test]
    fn a_tapped_key_is_not_the_example_of_its_place() {
        let mut p = Player::default();
        p.toggle_repeat();
        p.tap(A, &example(64), 2, key(60));
        assert_eq!((p.plays(A), p.place()), (false, Some(A)));
        let (playback, repeat) = p.playing().unwrap();
        assert_eq!(playback.lit(0.1), [(2, key(60))]);
        assert!(!repeat, "a key does not repeat");
        assert!(!p.set_speed(0.75) && !p.toggle_repeat(), "it rings on");
        p.press(A, &example(64));
        assert!(p.plays(A));
    }

    #[test]
    fn speed_and_repeat_restart_whichever_example_sounds() {
        let mut p = Player::default();
        assert!(!p.set_speed(1.25), "nothing sounds");
        p.press(A, &example(60));
        assert!(p.set_speed(0.75) && p.toggle_repeat());
        assert!(p.plays(A));
        let (playback, repeat) = p.playing().unwrap();
        assert!(repeat);
        assert_eq!(playback.samples(1000), example(60).play(0.75).samples(1000));
    }
}
