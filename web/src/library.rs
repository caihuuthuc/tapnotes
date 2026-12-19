//! Lessons on this device: the built-in ones, the imported ones, and `localStorage`.

use tapnotes_core::builtins;
use tapnotes_core::clock::{MAX_BPM, MIN_BPM};
use tapnotes_core::file::{FileError, from_json, to_json, unique_name};
use tapnotes_core::lesson::Lesson;

#[derive(Clone)]
pub struct Library {
    pub builtins: Vec<Lesson>,
    pub imported: Vec<Lesson>,
    /// Every saved file, unreadable ones too, so that saving never drops one.
    stored: Vec<String>,
}

impl Library {
    /// `stored_json` is what `to_stored` returned earlier.
    pub fn load(stored_json: Option<&str>) -> Library {
        let stored: Vec<String> = stored_json.map_or_else(Vec::new, |s| {
            // A list that does not parse is kept as one unreadable entry.
            serde_json::from_str(s).unwrap_or_else(|_| vec![s.to_string()])
        });
        let imported = stored.iter().filter_map(|f| from_json(f).ok()).collect();
        Library { builtins: builtins::all(), imported, stored }
    }

    /// Adds a `.tapnotes` file and returns the name it was saved under.
    pub fn import(&mut self, file_text: &str) -> Result<String, FileError> {
        let mut lesson = from_json(file_text)?;
        let taken: Vec<String> =
            self.builtins.iter().chain(&self.imported).map(|l| l.name.clone()).collect();
        lesson.name = unique_name(&lesson.name, &taken);
        self.stored.push(to_json(&lesson));
        let name = lesson.name.clone();
        self.imported.push(lesson);
        Ok(name)
    }

    pub fn remove(&mut self, name: &str) {
        self.imported.retain(|l| l.name != name);
        self.stored.retain(|f| !from_json(f).is_ok_and(|l| l.name == name));
    }

    pub fn find(&self, name: &str) -> Option<&Lesson> {
        self.builtins.iter().chain(&self.imported).find(|l| l.name == name)
    }

    pub fn to_stored(&self) -> String {
        serde_json::to_string(&self.stored).expect("strings always serialize")
    }
}

/// The next multiple of ten above or below `bpm`, kept within the tempo range.
pub fn step_bpm(bpm: u32, up: bool) -> u32 {
    let next = if up { bpm / 10 * 10 + 10 } else { bpm.saturating_sub(1) / 10 * 10 };
    next.clamp(MIN_BPM as u32, MAX_BPM as u32)
}

/// A typed tempo, clamped into range; `None` if it is not a whole number.
pub fn parse_bpm(text: &str) -> Option<u32> {
    let n: u32 = text.trim().parse().ok()?;
    Some(n.clamp(MIN_BPM as u32, MAX_BPM as u32))
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

pub fn get(key: &str) -> Option<String> {
    storage()?.get_item(key).ok()?
}

/// `false` when the browser refused to store it (no storage, or quota exceeded).
// shortcut: localStorage (~5 MB); move to IndexedDB if lessons outgrow it
pub fn set(key: &str, value: &str) -> bool {
    storage().is_some_and(|s| s.set_item(key, value).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str) -> String {
        let mut l = builtins::all()[0].clone();
        l.name = name.into();
        to_json(&l)
    }

    #[test]
    fn bpm_steps_to_multiples_of_ten() {
        assert_eq!((step_bpm(85, true), step_bpm(85, false)), (90, 80));
        assert_eq!((step_bpm(40, true), step_bpm(50, false)), (50, 40));
        assert_eq!((step_bpm(200, true), step_bpm(40, false)), (200, 40));
    }

    #[test]
    fn typed_bpm_is_clamped() {
        assert_eq!(parse_bpm("85"), Some(85));
        assert_eq!(parse_bpm(" 10 "), Some(40));
        assert_eq!(parse_bpm("999"), Some(200));
        assert_eq!(parse_bpm("abc"), None);
    }

    #[test]
    fn import_renames_duplicates_and_survives_reload() {
        let mut lib = Library::load(None);
        assert_eq!(lib.import(&file("A")).unwrap(), "A");
        assert_eq!(lib.import(&file("A")).unwrap(), "A (2)");
        let back = Library::load(Some(&lib.to_stored()));
        assert!(back.find("A (2)").is_some());
    }

    #[test]
    fn unreadable_entry_is_hidden_but_kept() {
        let stored = serde_json::to_string(&["junk".to_string(), file("B")]).unwrap();
        let lib = Library::load(Some(&stored));
        assert_eq!(lib.imported.len(), 1);
        assert!(lib.to_stored().contains("junk"));
    }

    #[test]
    fn bad_file_is_rejected() {
        let mut lib = Library::load(None);
        assert!(matches!(lib.import("{}"), Err(FileError::NotTapnotes)));
        assert!(lib.imported.is_empty());
    }

    #[test]
    fn remove_drops_the_imported_lesson_only() {
        let mut lib = Library::load(None);
        lib.import(&file("A")).unwrap();
        let builtin = lib.builtins[0].name.clone();
        lib.remove("A");
        lib.remove(&builtin);
        assert!(lib.find("A").is_none() && lib.find(&builtin).is_some());
        assert_eq!(lib.to_stored(), "[]");
    }
}
