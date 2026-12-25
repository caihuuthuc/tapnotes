//! The user's own lessons in SQLite. Never deletes or recreates the file.

use std::fmt;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, ErrorCode, params};

use crate::file::{from_json, to_json};
use crate::lesson::{Lesson, LessonError, validate};

/// `%APPDATA%\TapNotes`: database, `applog.conf` and `logs\`.
pub fn data_dir() -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_else(|| ".".into())).join("TapNotes")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LessonId(pub i64);

#[derive(Debug)]
pub enum StoreError {
    DuplicateName,
    Invalid(LessonError),
    Db(String),
    Corrupt(String),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::DuplicateName => write!(f, "Đã có bài trùng tên"),
            StoreError::Invalid(e) => write!(f, "Bài không hợp lệ: {e}"),
            StoreError::Db(e) => write!(f, "Lỗi dữ liệu: {e}"),
            StoreError::Corrupt(e) => write!(f, "File dữ liệu bị hỏng: {e}"),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<rusqlite::Error> for StoreError {
    fn from(e: rusqlite::Error) -> Self {
        match e.sqlite_error_code() {
            Some(ErrorCode::ConstraintViolation) => StoreError::DuplicateName,
            Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt) => StoreError::Corrupt(e.to_string()),
            _ => StoreError::Db(e.to_string()),
        }
    }
}

pub struct Store {
    conn: Connection,
}

impl Store {
    /// Opens the file, creating it and its table when missing.
    pub fn open(path: &Path) -> Result<Store, StoreError> {
        let conn = Connection::open(path)?;
        // Read-only check first, so a damaged file is reported before anything is written.
        let check: String = conn.query_row("PRAGMA quick_check", [], |r| r.get(0))?;
        if check != "ok" {
            return Err(StoreError::Corrupt(check));
        }
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS lessons (
                 id INTEGER PRIMARY KEY,
                 name TEXT NOT NULL UNIQUE,
                 json TEXT NOT NULL,
                 updated_at INTEGER NOT NULL
             );",
        )?;
        // Mark only a database that has no mark: a newer app's mark must survive.
        let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if version == 0 {
            conn.execute_batch("PRAGMA user_version = 1")?;
        }
        Ok(Store { conn })
    }

    /// Every saved lesson, by name.
    pub fn list(&self) -> Result<Vec<(LessonId, String)>, StoreError> {
        let mut stmt = self.conn.prepare("SELECT id, name FROM lessons ORDER BY name")?;
        let rows = stmt.query_map([], |r| Ok((LessonId(r.get(0)?), r.get(1)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn load(&self, id: LessonId) -> Result<Lesson, StoreError> {
        let json: String =
            self.conn.query_row("SELECT json FROM lessons WHERE id = ?1", [id.0], |r| r.get(0))?;
        from_json(&json).map_err(|e| StoreError::Corrupt(e.to_string()))
    }

    /// Adds the lesson when `id` is `None`, otherwise replaces that one.
    pub fn save(&self, id: Option<LessonId>, lesson: &Lesson) -> Result<LessonId, StoreError> {
        validate(lesson).map_err(StoreError::Invalid)?;
        let json = to_json(lesson);
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
        match id {
            None => {
                self.conn.execute(
                    "INSERT INTO lessons (name, json, updated_at) VALUES (?1, ?2, ?3)",
                    params![lesson.name, json, now],
                )?;
                Ok(LessonId(self.conn.last_insert_rowid()))
            }
            Some(id) => {
                let n = self.conn.execute(
                    "UPDATE lessons SET name = ?1, json = ?2, updated_at = ?3 WHERE id = ?4",
                    params![lesson.name, json, now, id.0],
                )?;
                if n == 0 {
                    return Err(StoreError::Db(format!("không tìm thấy bài {}", id.0)));
                }
                Ok(id)
            }
        }
    }

    pub fn delete(&self, id: LessonId) -> Result<(), StoreError> {
        self.conn.execute("DELETE FROM lessons WHERE id = ?1", [id.0])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn data_dir_is_appdata_tapnotes() {
        let d = super::data_dir();
        assert!(d.ends_with("TapNotes"));
        assert!(d.starts_with(std::env::var("APPDATA").unwrap_or_else(|_| ".".into())));
    }

    use super::*;
    use crate::builtins;

    fn open() -> (tempfile::TempDir, Store) {
        let dir = tempfile::tempdir().unwrap();
        let s = Store::open(&dir.path().join("t.db")).unwrap();
        (dir, s)
    }

    #[test]
    fn a_newer_version_mark_is_kept() {
        let (dir, s) = open();
        s.conn.execute_batch("PRAGMA user_version = 2").unwrap();
        drop(s);
        let s = Store::open(&dir.path().join("t.db")).unwrap();
        let version: i64 = s.conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        assert_eq!(version, 2);
    }

    #[test]
    fn save_load_list_delete() {
        let (_d, s) = open();
        let l = builtins::all()[2].clone();
        let id = s.save(None, &l).unwrap();
        assert_eq!(s.load(id).unwrap(), l);
        assert_eq!(s.list().unwrap(), vec![(id, l.name.clone())]);
        let mut l2 = l.clone();
        l2.tempo = 120;
        assert_eq!(s.save(Some(id), &l2).unwrap(), id);
        assert_eq!(s.load(id).unwrap().tempo, 120);
        s.delete(id).unwrap();
        assert!(s.list().unwrap().is_empty());
    }

    #[test]
    fn duplicate_name_is_rejected() {
        let (_d, s) = open();
        let l = builtins::all()[0].clone();
        s.save(None, &l).unwrap();
        assert!(matches!(s.save(None, &l), Err(StoreError::DuplicateName)));
        let other = s.save(None, &builtins::all()[1]).unwrap();
        assert!(matches!(s.save(Some(other), &l), Err(StoreError::DuplicateName)));
    }

    #[test]
    fn invalid_lesson_is_not_saved() {
        let (_d, s) = open();
        let mut l = builtins::all()[0].clone();
        l.right.pop();
        assert!(matches!(s.save(None, &l), Err(StoreError::Invalid(_))));
        assert!(s.list().unwrap().is_empty());
    }

    #[test]
    fn open_corrupt_file_is_error_and_untouched() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("t.db");
        let junk = b"this is not sqlite, keep me".repeat(200);
        std::fs::write(&p, &junk).unwrap();
        assert!(Store::open(&p).is_err());
        assert_eq!(std::fs::read(&p).unwrap(), junk);
    }

    #[test]
    fn a_damaged_page_is_a_corrupt_file() {
        let (dir, s) = open();
        s.save(None, &builtins::all()[0]).unwrap();
        drop(s);
        let p = dir.path().join("t.db");
        let mut bytes = std::fs::read(&p).unwrap();
        // The list of tables, right after the header.
        bytes[100..200].fill(0xff);
        std::fs::write(&p, bytes).unwrap();
        assert!(matches!(Store::open(&p), Err(StoreError::Corrupt(_))));
    }

    #[test]
    fn reopen_keeps_lessons() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("t.db");
        let id = Store::open(&p).unwrap().save(None, &builtins::all()[3]).unwrap();
        assert_eq!(Store::open(&p).unwrap().load(id).unwrap(), builtins::all()[3]);
    }
}
