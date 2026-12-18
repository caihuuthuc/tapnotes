//! A lesson exported by the desktop editor reads back with its pitches.

use tapnotes_core::file::from_json;
use tapnotes_core::lesson::{Pitch, Step};
use tapnotes_core::timeline::onsets;

#[test]
fn exported_file_reimports() {
    let text = include_str!("data/giai-dieu.tapnotes");
    let lesson = from_json(text).expect("exported file is valid");
    assert_eq!(lesson.name, "Giai điệu đầu tiên");
    let notes: Vec<Pitch> = onsets(&lesson.right).into_iter().filter_map(|(_, p, _)| p).collect();
    assert_eq!(notes.len(), 8);
    assert_eq!(notes[2], Pitch { step: Step::A, octave: 4, alter: 1 });
}
