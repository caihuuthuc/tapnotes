//! What sounds on a page of a Lecture: one example or one tapped key at a time.

use super::Sound;

/// Which `Nghe` of a page a sound belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Section(usize),
    Passage(usize),
    Example(usize),
}

#[derive(Clone, Debug)]
struct Playing {
    place: Place,
    /// The drawing whose key was tapped, when this is the sound of a key.
    tapped: Option<usize>,
    sound: Sound,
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

    /// The sound to be heard, its speed, and whether it repeats. A tapped key never does.
    pub fn playing(&self) -> Option<(&Sound, f64, bool)> {
        self.now.as_ref().map(|n| (&n.sound, self.speed, self.repeat && n.tapped.is_none()))
    }

    /// The place of the example or key that sounds.
    pub fn place(&self) -> Option<Place> {
        self.now.as_ref().map(|n| n.place)
    }

    /// The drawing of `place` whose key sounds because it was tapped.
    pub fn tapped(&self, place: Place) -> Option<usize> {
        self.now.as_ref().filter(|n| n.place == place)?.tapped
    }

    /// The example of `place` sounds, not just a key of it.
    pub fn plays(&self, place: Place) -> bool {
        self.place() == Some(place) && self.tapped(place).is_none()
    }

    /// `Nghe`, or `Dừng` while the example sounds.
    pub fn press(&mut self, place: Place, sound: &Sound) -> bool {
        self.now = (!self.plays(place)).then(|| Playing { place, tapped: None, sound: sound.clone() });
        true
    }

    pub fn tap(&mut self, place: Place, drawing: usize, midi: i32) -> bool {
        self.now = Some(Playing { place, tapped: Some(drawing), sound: Sound::key(midi) });
        true
    }

    /// Whichever example sounds starts again; a tapped key rings on.
    pub fn set_speed(&mut self, speed: f64) -> bool {
        self.speed = speed;
        self.restarts()
    }

    /// As `set_speed`.
    pub fn toggle_repeat(&mut self) -> bool {
        self.repeat = !self.repeat;
        self.restarts()
    }

    fn restarts(&self) -> bool {
        self.now.as_ref().is_some_and(|n| n.tapped.is_none())
    }

    pub fn stop(&mut self) -> bool {
        self.now.take().is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: Place = Place::Example(0);
    const B: Place = Place::Example(1);

    #[test]
    fn the_button_plays_its_example_and_stops_it() {
        let mut p = Player::default();
        assert!(p.press(A, &Sound::key(60)));
        assert!(p.plays(A) && !p.plays(B));
        p.press(B, &Sound::key(62));
        assert!(p.plays(B) && !p.plays(A));
        p.press(B, &Sound::key(62));
        assert!(p.playing().is_none());
        assert!(!p.stop());
    }

    #[test]
    fn a_tapped_key_is_not_the_example_of_its_place() {
        let mut p = Player::default();
        p.toggle_repeat();
        p.tap(A, 2, 60);
        assert_eq!((p.plays(A), p.tapped(A), p.tapped(B)), (false, Some(2), None));
        assert!(!p.playing().unwrap().2, "a key does not repeat");
        assert!(!p.set_speed(0.75) && !p.toggle_repeat(), "it rings on");
        p.press(A, &Sound::key(64));
        assert!(p.plays(A) && p.tapped(A).is_none());
    }

    #[test]
    fn speed_and_repeat_restart_whichever_example_sounds() {
        let mut p = Player::default();
        assert!(!p.set_speed(1.25), "nothing sounds");
        p.press(A, &Sound::key(60));
        assert!(p.set_speed(0.75) && p.toggle_repeat());
        assert!(p.plays(A));
        let (_, speed, repeat) = p.playing().unwrap();
        assert_eq!((speed, repeat), (0.75, true));
    }
}
