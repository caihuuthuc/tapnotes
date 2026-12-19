//! Lessons on this device: the built-in ones and the imported ones.

use crate::builtins;
use crate::file::{FileError, from_json, to_json, unique_name};
use crate::lesson::Lesson;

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

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str) -> String {
        let mut l = builtins::all()[0].clone();
        l.name = name.into();
        to_json(&l)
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
