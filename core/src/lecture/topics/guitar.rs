//! The Lectures of the guitar course, in the order they are learned in.

use super::super::guitar::{GuitarPassage, Music, Strummed, Written};
use super::super::{Example, Lecture, Line, Part, Passage, Section};

mod accompaniment;
mod reading;
mod solo;

/// The parts of the course.
const READING: Part = Part { number: 1, name: "Đọc nốt ở thế một" };
const ACCOMPANIMENT: Part = Part { number: 2, name: "Đệm hát" };
const SOLO: Part = Part { number: 3, name: "Lên cao và độc tấu" };

pub fn course() -> Vec<Lecture> {
    vec![
        reading::strings(),
        reading::frets(),
        reading::first_string(),
        reading::high_strings(),
        reading::low_strings(),
        reading::first_position(),
        reading::signs(),
        accompaniment::diagrams(),
        accompaniment::changes(),
        accompaniment::strumming(),
        accompaniment::picking(),
        accompaniment::capo(),
        accompaniment::barre(),
        accompaniment::song(),
        solo::tab(),
        solo::fifth_position(),
        solo::twelfth_fret(),
        solo::fingerstyle(),
        solo::solo(),
    ]
}

fn section(title: &'static str, text: &'static str, example: Example) -> Section {
    Section { title, text, example, comparison: Vec::new(), scale: None }
}

/// Notes with their names under the staff and on the neck.
fn named(notes: &str) -> Written {
    Written::new(notes).named()
}

/// Notes to read and play.
fn read(text: &'static str, notes: Written) -> Passage {
    Passage(Line::Guitar(GuitarPassage { text, music: Music::Written(notes) }))
}

/// `read` in C major and 4/4.
fn plain(text: &'static str, notes: &str) -> Passage {
    read(text, Written::new(notes))
}

fn strum(text: &'static str, music: Strummed) -> Passage {
    Passage(Line::Guitar(GuitarPassage { text, music: Music::Strummed(music) }))
}
