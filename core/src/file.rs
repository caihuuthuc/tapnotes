//! The `.tapnotes` file: one lesson as JSON. Version 2 has ties and version 3 is in 6/8; a lesson
//! is written as the lowest version it fits, which older apps read.

use std::fmt;

use serde::Serialize;
use serde_json::Value;

use crate::lesson::{Element, Hand, Lesson, LessonError, validate};

const FORMAT: &str = "tapnotes";
const VERSION: u64 = 3;

#[derive(Debug)]
pub enum FileError {
    NotTapnotes,
    NewerVersion(u64),
    Invalid(LessonError),
    Json(String),
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FileError::NotTapnotes => write!(f, "Đây không phải file bài TapNotes"),
            FileError::NewerVersion(v) => {
                write!(f, "File dùng phiên bản {v}, mới hơn app này. Hãy cập nhật app")
            }
            FileError::Invalid(e) => write!(f, "Bài trong file không hợp lệ: {e}"),
            FileError::Json(e) => write!(f, "File bị hỏng: {e}"),
        }
    }
}

impl std::error::Error for FileError {}

pub fn to_json(lesson: &Lesson) -> String {
    // A struct, not `json!`, so the keys keep this order in the file.
    #[derive(Serialize)]
    struct Doc<'a> {
        format: &'a str,
        version: u64,
        lesson: &'a Lesson,
    }
    let has_tie = [Hand::Left, Hand::Right]
        .into_iter()
        .flat_map(|h| lesson.hand(h))
        .any(|item| item.elements().contains(&Element::Tie));
    let version = if lesson.meter().is_six_eight() {
        3
    } else if has_tie {
        2
    } else {
        1
    };
    let doc = Doc { format: FORMAT, version, lesson };
    serde_json::to_string_pretty(&doc).expect("a lesson always serializes")
}

pub fn from_json(text: &str) -> Result<Lesson, FileError> {
    let doc: Value = serde_json::from_str(text).map_err(|e| FileError::Json(e.to_string()))?;
    if doc.get("format").and_then(Value::as_str) != Some(FORMAT) {
        return Err(FileError::NotTapnotes);
    }
    match doc.get("version").and_then(Value::as_u64) {
        Some(1..=VERSION) => {}
        Some(v) if v > VERSION => return Err(FileError::NewerVersion(v)),
        _ => return Err(FileError::NotTapnotes),
    }
    let lesson = doc.get("lesson").cloned().unwrap_or(Value::Null);
    let lesson: Lesson = serde_json::from_value(lesson).map_err(|e| FileError::Json(e.to_string()))?;
    validate(&lesson).map_err(FileError::Invalid)?;
    Ok(lesson)
}

/// `name` if nobody uses it, otherwise `name (2)`, `name (3)`…
pub fn unique_name(name: &str, taken: &[String]) -> String {
    let free = |n: &String| !taken.contains(n);
    std::iter::once(name.to_string())
        .chain((2..).map(|i| format!("{name} ({i})")))
        .find(free)
        .expect("the sequence is endless")
}

/// The name of a lesson as a file name, without what Windows forbids in one.
pub fn file_stem(name: &str) -> String {
    name.replace(|c: char| c.is_control() || r#"\/:*?"<>|"#.contains(c), "-")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builtins;
    use crate::lesson::{Element, Item, Pitch, Step};

    #[test]
    fn a_file_stem_has_nothing_windows_forbids() {
        assert_eq!(file_stem("Nhịp 3/4: trái phách 1"), "Nhịp 3-4- trái phách 1");
        assert_eq!(file_stem("a\\b*c?d\"e<f>g|h\ti"), "a-b-c-d-e-f-g-h-i");
    }

    #[test]
    fn round_trip_keeps_pitch() {
        let mut l = builtins::all()[0].clone();
        if let Item::Single { elem, .. } = &mut l.right[0] {
            *elem = Element::Note(Pitch { step: Step::F, octave: 4, alter: 1 });
        }
        assert_eq!(from_json(&to_json(&l)).unwrap(), l);
    }

    #[test]
    fn only_a_lesson_with_ties_needs_the_newer_version() {
        let mut l = builtins::all()[0].clone();
        assert!(to_json(&l).contains("\"version\": 1"));
        if let Item::Single { elem, .. } = &mut l.right[1] {
            *elem = Element::Tie;
        }
        assert!(to_json(&l).contains("\"version\": 2"));
        assert_eq!(from_json(&to_json(&l)).unwrap(), l);
    }

    #[test]
    fn rejects_bad_files() {
        let good = to_json(&builtins::all()[0]);
        assert!(matches!(from_json("not json"), Err(FileError::Json(_))));
        assert!(matches!(from_json(r#"{"format":"x","version":1}"#), Err(FileError::NotTapnotes)));
        let v4 = good.replace("\"version\": 1", "\"version\": 4");
        assert!(matches!(from_json(&v4), Err(FileError::NewerVersion(4))));
        let bad_pitch = good.replacen("\"octave\": 4", "\"octave\": 9", 1);
        assert!(matches!(from_json(&bad_pitch), Err(FileError::Invalid(_))));
        let missing = good.replacen("\"step\": \"C\",", "", 1);
        assert!(matches!(from_json(&missing), Err(FileError::Json(_))));
    }

    #[test]
    fn unique_names() {
        let taken = vec!["A".to_string(), "A (2)".to_string()];
        assert_eq!(unique_name("B", &taken), "B");
        assert_eq!(unique_name("A", &taken), "A (3)");
    }
}
