//! What the Cheatsheet remembers from one start to the next, in a small file of its own.

use std::path::Path;

use serde::{Deserialize, Serialize};
use tapnotes_core::lookup::{Chords, Guitar, Intervals, Keys, Lang, Notes, Scales};

use crate::app::Tab;

/// A rectangle in pixels of all screens together.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// Missing entries get their default, so an older file still works.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// The top left corner of the window in pixels; `None` before it was ever moved.
    pub position: Option<(i32, i32)>,
    /// Of what is inside the window, in points.
    pub size: (f32, f32),
    /// Whether it stays above other windows.
    pub pinned: bool,
    pub lang: Lang,
    pub tab: Tab,
    pub notes: Notes,
    pub intervals: Intervals,
    pub scales: Scales,
    pub keys: Keys,
    pub chords: Chords,
    pub guitar: Guitar,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            position: None,
            size: (480.0, 760.0),
            pinned: true,
            lang: Lang::Vi,
            tab: Tab::Notes,
            notes: Notes::default(),
            intervals: Intervals::default(),
            scales: Scales::default(),
            keys: Keys::default(),
            chords: Chords::default(),
            guitar: Guitar::default(),
        }
    }
}

impl Settings {
    /// The defaults when the file is missing or damaged.
    pub fn load(file: &Path) -> Settings {
        let mut read: Settings =
            std::fs::read(file).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default();
        let (w, h) = read.size;
        if !(MIN_SIZE.0..=10_000.0).contains(&w) || !(MIN_SIZE.1..=10_000.0).contains(&h) {
            // A larger window would stick out of the screen where a smaller one was.
            (read.size, read.position) = (Settings::default().size, None);
        }
        read.intervals = read.intervals.checked();
        read.scales = read.scales.checked();
        read.keys = read.keys.checked();
        read.chords = read.chords.checked();
        read.guitar = read.guitar.checked();
        read
    }

    pub fn save(&self, file: &Path) -> std::io::Result<()> {
        // First beside it: a file cut short would lose everything.
        let new = file.with_extension("new");
        std::fs::write(&new, serde_json::to_vec_pretty(self)?)?;
        std::fs::rename(new, file)
    }
}

pub const MIN_SIZE: (f32, f32) = (480.0, 420.0);

/// Where to open the window, so wide in pixels: where it was, if its title bar can still be reached
/// on one of `screens`, else at the right of the main one, which comes first.
pub fn opening_position(saved: Option<(i32, i32)>, width: i32, screens: &[Area]) -> Option<(i32, i32)> {
    const MARGIN: i32 = 24;
    const TITLE: i32 = 30;
    const GRIP: i32 = 100;
    let reachable = |&(x, y): &(i32, i32)| {
        screens.iter().any(|s| {
            let seen = (x + width).min(s.x + s.w) - x.max(s.x);
            seen >= GRIP && y >= s.y - TITLE / 2 && y + TITLE <= s.y + s.h
        })
    };
    let main = screens.first().map(|s| ((s.x + s.w - width - MARGIN).max(s.x), s.y + MARGIN));
    saved.filter(reachable).or(main)
}

#[cfg(test)]
mod tests {
    use tapnotes_core::lesson::Hand;

    use super::*;

    const MAIN: Area = Area { x: 0, y: 0, w: 1920, h: 1040 };
    const LEFT: Area = Area { x: -2560, y: -200, w: 2560, h: 1400 };

    #[test]
    fn a_missing_or_damaged_file_gives_the_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("cheatsheet.json");
        assert_eq!(Settings::load(&file), Settings::default());
        for damaged in ["", "{\"pinned\":", "[1]", "{\"size\":\"wide\"}"] {
            std::fs::write(&file, damaged).unwrap();
            assert_eq!(Settings::load(&file), Settings::default(), "{damaged}");
        }
        std::fs::write(&file, "{\"size\":[1,1],\"position\":[1476,24],\"pinned\":false}").unwrap();
        assert_eq!(Settings::load(&file), Settings { pinned: false, ..Default::default() });
        std::fs::write(&file, "{\"intervals\":{\"name\":7},\"scales\":{\"kind\":3},\"keys\":{\"signature\":5},\"chords\":{\"kind\":5},\"guitar\":{\"kind\":6}}").unwrap();
        assert_eq!(Settings::load(&file), Settings::default());
    }

    #[test]
    fn what_was_saved_is_there_again() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("cheatsheet.json");
        let mut settings = Settings {
            position: Some((-1200, 40)),
            size: (500.0, 700.5),
            pinned: false,
            lang: Lang::En,
            tab: Tab::Scales,
            notes: Notes { note: Some(33), names: true },
            ..Default::default()
        };
        settings.intervals.choose_name(2);
        settings.scales.choose_staff(Hand::Left);
        settings.keys.choose_signature(8);
        settings.chords.choose_inversion(2);
        settings.guitar.choose_kind(2);
        settings.save(&file).unwrap();
        settings.save(&file).unwrap();
        assert_eq!(Settings::load(&file), settings);
        // As earlier versions wrote it.
        std::fs::write(&file, "{\"scales\":{\"name\":0,\"sign\":0,\"kind\":0,\"bass\":true}}").unwrap();
        assert_eq!(Settings::load(&file).scales.hand(), Hand::Left);
    }

    #[test]
    fn a_position_on_a_screen_that_is_gone_opens_on_the_main_one() {
        let main = Some((1920 - 420 - 24, 24));
        assert_eq!(opening_position(None, 420, &[MAIN, LEFT]), main);
        assert_eq!(opening_position(Some((-1200, 40)), 420, &[MAIN, LEFT]), Some((-1200, 40)));
        assert_eq!(opening_position(Some((-1200, 40)), 420, &[MAIN]), main);
        // Only a sliver, or the title bar below the taskbar.
        assert_eq!(opening_position(Some((1900, 40)), 420, &[MAIN]), main);
        assert_eq!(opening_position(Some((300, 1030)), 420, &[MAIN]), main);
        assert_eq!(opening_position(Some((-8, 0)), 420, &[MAIN]), Some((-8, 0)));
        assert_eq!(opening_position(Some((5, 5)), 420, &[]), None);
    }
}
