//! Lessons on this device: the built-in ones, the Songs and the imported ones.

use std::collections::BTreeMap;

use crate::builtins;
use crate::file::{FileError, from_json, to_json, unique_name};
use crate::lesson::Lesson;
use crate::songs;

#[derive(Clone)]
pub struct Library {
    pub builtins: Vec<Lesson>,
    pub songs: Vec<Lesson>,
    pub imported: Vec<Lesson>,
    /// Imported lessons given another name by `load`, as one that ships with the app has theirs now: old name to new.
    pub renamed: BTreeMap<String, String>,
    /// Every saved file, unreadable ones too, so that saving never drops one.
    stored: Vec<String>,
}

impl Library {
    /// `stored_json` is what `to_stored` returned earlier.
    pub fn load(stored_json: Option<&str>) -> Library {
        let mut stored: Vec<String> = stored_json.map_or_else(Vec::new, |s| {
            // A list that does not parse is kept as one unreadable entry.
            serde_json::from_str(s).unwrap_or_else(|_| vec![s.to_string()])
        });
        let (builtins, songs) = (builtins::all(), songs::all());
        let shipped = || builtins.iter().chain(&songs);
        let mut imported: Vec<Lesson> = stored.iter().filter_map(|f| from_json(f).ok()).collect();
        let mut taken: Vec<String> = shipped().chain(&imported).map(|l| l.name.clone()).collect();
        let mut renamed = BTreeMap::new();
        for lesson in imported.iter_mut().filter(|l| shipped().any(|s| s.name == l.name)) {
            let name = unique_name(&lesson.name, &taken);
            let old = std::mem::replace(&mut lesson.name, name.clone());
            if let Some(file) = stored.iter_mut().find(|f| from_json(f).is_ok_and(|l| l.name == old)) {
                *file = to_json(lesson);
            }
            taken.push(name.clone());
            renamed.insert(old, name);
        }
        Library { builtins, songs, imported, renamed, stored }
    }

    /// The lesson chosen for a learner who never chose one. Before there were lessons for one hand
    /// it was the first of the next group, which a learner who practised then goes on with.
    pub fn first(&self, practised_before: bool) -> &Lesson {
        &self.builtins[if practised_before { builtins::GROUPS[1].1 } else { 0 }]
    }

    /// Adds a `.tapnotes` file and returns the name it was saved under.
    pub fn import(&mut self, file_text: &str) -> Result<String, FileError> {
        let mut lesson = from_json(file_text)?;
        let taken: Vec<String> =
            self.builtins.iter().chain(&self.songs).chain(&self.imported).map(|l| l.name.clone()).collect();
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

    /// A lesson of Rhythm practice.
    pub fn find(&self, name: &str) -> Option<&Lesson> {
        self.builtins.iter().chain(&self.imported).find(|l| l.name == name)
    }

    /// A piece for Sight-reading.
    pub fn piece(&self, name: &str) -> Option<&Lesson> {
        self.pieces().find(|l| l.name == name)
    }

    /// The Songs, then the imported lessons.
    pub fn pieces(&self) -> impl Iterator<Item = &Lesson> {
        self.songs.iter().chain(&self.imported)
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

    /// Lessons that were imported before the app had one of that name.
    #[test]
    fn an_imported_lesson_makes_way_for_a_built_in_one() {
        let name = "Nốt đen, tay phải";
        let mut own = builtins::all()[8].clone();
        own.name = name.into();
        let stored = serde_json::to_string(&["junk".to_string(), to_json(&own), file(&format!("{name} (2)"))]).unwrap();

        let lib = Library::load(Some(&stored));
        let new_name = format!("{name} (3)");
        assert_eq!(lib.renamed, BTreeMap::from([(name.to_string(), new_name.clone())]));
        assert_eq!(lib.find(name), Some(&lib.builtins[0]));
        own.name = new_name.clone();
        assert_eq!(lib.find(&new_name), Some(&own));
        assert_eq!(lib.imported.len(), 2);

        let again = Library::load(Some(&lib.to_stored()));
        assert!(again.renamed.is_empty() && again.find(&new_name).is_some());
        assert!(again.to_stored().contains("junk"));
    }

    /// Pieces that were imported before the app had a Song of that name, and after.
    #[test]
    fn an_imported_piece_makes_way_for_a_song() {
        let name = "Khúc hoan ca";
        let lib = Library::load(Some(&serde_json::to_string(&[file(name)]).unwrap()));
        let new_name = format!("{name} (2)");
        assert_eq!(lib.renamed, BTreeMap::from([(name.to_string(), new_name.clone())]));
        assert!(lib.find(&new_name).is_some());

        let mut lib = Library::load(None);
        assert_eq!(lib.import(&file(name)).unwrap(), new_name);
    }

    /// Rhythm practice has the Built-in lessons and Sight-reading the Songs; both have what was imported.
    #[test]
    fn songs_are_pieces_and_builtins_are_not() {
        let mut lib = Library::load(None);
        lib.import(&file("A")).unwrap();
        let (song, builtin) = (lib.songs[0].name.clone(), lib.builtins[0].name.clone());
        assert!(lib.piece(&song).is_some() && lib.find(&song).is_none());
        assert!(lib.piece(&builtin).is_none() && lib.find(&builtin).is_some());
        assert!(lib.piece("A").is_some() && lib.find("A").is_some());
    }

    #[test]
    fn a_learner_from_before_goes_on_with_the_first_lesson_there_was() {
        let lib = Library::load(None);
        assert_eq!(lib.first(false).name, "Nốt đen, tay phải");
        assert_eq!(lib.first(true).name, "Nốt đen, hai tay cùng lúc");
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
