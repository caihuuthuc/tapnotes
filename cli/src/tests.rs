//! `run(args, db)` gives what goes to stdout, or the message for stderr.
//! Every test uses its own database, never the user's.

use std::path::PathBuf;

use tapnotes_core::store::Store;
use tapnotes_core::text;
use tempfile::TempDir;

use crate::run;

struct Sandbox {
    dir: TempDir,
}

impl Sandbox {
    fn new() -> Sandbox {
        Sandbox { dir: tempfile::tempdir().unwrap() }
    }

    fn db(&self) -> PathBuf {
        self.dir.path().join("tapnotes.db")
    }

    fn file(&self, text: &str) -> String {
        let path = self.dir.path().join("bai.txt");
        std::fs::write(&path, text).unwrap();
        path.to_str().unwrap().to_string()
    }

    fn run(&self, args: &[&str]) -> Result<String, String> {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        run(&args, &self.db())
    }

    /// Lines of `list` for the user's own lessons.
    fn mine(&self) -> Vec<String> {
        let out = self.run(&["list"]).unwrap();
        out.lines().filter(|l| l.ends_with("\tcủa bạn")).map(String::from).collect()
    }
}

#[test]
fn list_shows_builtins() {
    let out = Sandbox::new().run(&["list"]).unwrap();
    assert_eq!(out.lines().count(), 32);
    assert!(out.lines().any(|l| l == "Chùm ba\t4/4\t2\t60\tbài luyện nhịp"), "{out}");
}

#[test]
fn add_then_list_and_show() {
    let s = Sandbox::new();
    let file = s.file("R: 1/E4 2\nL: 1");
    let out = s.run(&["add", &file, "--beats", "2", "--tempo", "90", "--name", "Bài mới"]).unwrap();
    assert_eq!(out, "Đã thêm \"Bài mới\"");
    assert_eq!(s.mine(), ["Bài mới\t2/4\t1\t90\tcủa bạn"]);
    assert_eq!(
        s.run(&["show", "Bài mới"]).unwrap(),
        "# Bài mới, --beats 2 --tempo 90\nR: 1/E4 2/C4\nL: 1/C3\n"
    );
}

#[test]
fn beats_6_is_six_eight() {
    let s = Sandbox::new();
    let file = s.file("1 2 3 & 4 6");
    s.run(&["add", &file, "--beats", "6", "--tempo", "60", "--name", "Đu đưa"]).unwrap();
    assert_eq!(s.mine(), ["Đu đưa\t6/8\t1\t60\tcủa bạn"]);
    assert!(s.run(&["show", "Đu đưa"]).unwrap().starts_with("# Đu đưa, --beats 6 --tempo 60\n"));
    assert!(s.run(&["check", &file, "--beats", "5"]).is_err());
}

#[test]
fn a_whole_song_fits() {
    let s = Sandbox::new();
    let bars = |n| vec!["1/E4"; n].join(" | ");
    let file = s.file(&bars(32));
    assert_eq!(s.run(&["check", &file]).unwrap(), "Hợp lệ");
    s.run(&["add", &file, "--name", "Dài"]).unwrap();
    assert_eq!(s.mine(), ["Dài\t4/4\t32\t80\tcủa bạn"]);
    assert!(s.run(&["show", "Dài"]).unwrap().contains(&format!("R: {}\n", bars(32))));
    let e = s.run(&["check", &s.file(&bars(33))]).unwrap_err();
    assert!(e.contains("từ 1 đến 32"), "{e}");
}

#[test]
fn defaults_are_untitled_four_four_80() {
    let s = Sandbox::new();
    let file = s.file("1");
    assert_eq!(s.run(&["add", &file]).unwrap(), "Đã thêm \"Untitled\"");
    assert_eq!(s.run(&["add", &file]).unwrap(), "Đã thêm \"Untitled (2)\"");
    assert_eq!(s.mine()[0], "Untitled\t4/4\t1\t80\tcủa bạn");
}

#[test]
fn a_taken_name_is_rejected() {
    let s = Sandbox::new();
    let file = s.file("1");
    s.run(&["add", &file, "--name", "A"]).unwrap();
    for name in ["A", " A ", "Chùm ba", "Jingle Bells"] {
        for command in ["add", "check"] {
            let e = s.run(&[command, &file, "--name", name]).unwrap_err();
            assert!(e.contains("trùng tên"), "{command} {name}: {e}");
        }
    }
    assert_eq!(s.mine().len(), 1);
}

/// The desktop editor takes the name of a Song.
#[test]
fn a_lesson_named_like_a_song_is_the_one_found() {
    let s = Sandbox::new();
    let lesson = text::parse("1/F#4", "Jingle Bells", 4, 80).unwrap();
    Store::open(&s.db()).unwrap().save(None, &lesson).unwrap();
    assert_eq!(s.run(&["show", "Jingle Bells"]).unwrap(), text::write(&lesson));
}

#[test]
fn check_adds_nothing() {
    let s = Sandbox::new();
    let file = s.file("1");
    assert_eq!(s.run(&["check", &file]).unwrap(), "Hợp lệ");
    assert!(s.mine().is_empty());
}

#[test]
fn a_bad_file_is_reported_and_not_added() {
    let s = Sandbox::new();
    let file = s.file("R: 1 | 2");
    let e = s.run(&["add", &file]).unwrap_err();
    assert!(e.contains("dòng 1") && e.contains("ô 2"), "{e}");
    assert!(s.mine().is_empty());
}

#[test]
fn an_unreadable_lesson_blocks_only_itself() {
    let s = Sandbox::new();
    let file = s.file("1");
    s.run(&["add", &file, "--name", "Tốt"]).unwrap();
    let db = rusqlite::Connection::open(s.db()).unwrap();
    db.execute("INSERT INTO lessons (name, json, updated_at) VALUES ('Hỏng', '{}', 0)", []).unwrap();
    let out = s.run(&["list"]).unwrap();
    assert!(out.lines().any(|l| l == "Hỏng\tkhông đọc được"), "{out}");
    assert_eq!(s.mine(), ["Tốt\t4/4\t1\t80\tcủa bạn"]);
    s.run(&["show", "Chùm ba"]).unwrap();
    s.run(&["show", "Tốt"]).unwrap();
    assert!(s.run(&["show", "Hỏng"]).unwrap_err().contains("Hỏng"));
    s.run(&["add", &file, "--name", "Mới"]).unwrap();
    assert!(s.run(&["add", &file, "--name", "Hỏng"]).unwrap_err().contains("trùng tên"));
}

#[test]
fn a_name_must_fit_on_one_line() {
    let s = Sandbox::new();
    let file = s.file("1");
    for name in ["a\nb", "a\tb"] {
        assert!(s.run(&["add", &file, "--name", name]).is_err(), "{name:?}");
    }
    assert!(s.mine().is_empty());
}

#[test]
fn preview_writes_what_is_seen_and_heard() {
    let s = Sandbox::new();
    let out = s.dir.path().join("out");
    let file = s.file("R: 1/F#4 2/r 3/G4\nL: 1/C3");
    s.run(&["add", &file, "--name", "Hỏi: 3/4?"]).unwrap();
    let cases = [
        ("Khúc hoan ca", "Khúc hoan ca", "Sol"),
        ("Hỏi: 3/4?", "Hỏi- 3-4-", "Fa♯"),
        (file.as_str(), "bai", "Fa♯"),
    ];
    for (source, name, note) in cases {
        let printed = s.run(&["preview", source, "--out", out.to_str().unwrap()]).unwrap();
        let (svg, wav) = (out.join(format!("{name}.svg")), out.join(format!("{name}.wav")));
        assert_eq!(printed, format!("{}\n{}", svg.display(), wav.display()));
        let svg = std::fs::read_to_string(svg).unwrap();
        assert!(svg.contains(&format!(">{note}</text>")), "{svg}");
        let wav = std::fs::read(wav).unwrap();
        let number = |at: usize| u32::from_le_bytes(wav[at..at + 4].try_into().unwrap()) as usize;
        assert_eq!((&wav[..4], &wav[8..16], &wav[36..40]), (&b"RIFF"[..], &b"WAVEfmt "[..], &b"data"[..]));
        assert_eq!((number(4), number(40)), (wav.len() - 8, wav.len() - 44));
        assert!(wav[44..].iter().any(|&b| b != 0));
    }
}

#[test]
fn bad_arguments_are_errors() {
    let s = Sandbox::new();
    let file = s.file("1");
    let out = s.dir.path().join("out").to_str().unwrap().to_string();
    let cases: [&[&str]; 15] = [
        &[],
        &["delete", "A"],
        &["add"],
        &["add", "no-such-file.txt"],
        &["add", &file, "--beats"],
        &["add", &file, "--beats", "x"],
        &["add", &file, "--tempo", "300"],
        &["add", &file, "--force"],
        &["add", &file, "--out", "x"],
        &["show", "no such lesson"],
        &["preview", "Chùm ba"],
        &["preview", "Chùm ba", "--name", "A", "--out", &out],
        &["preview", "Chùm ba", "--tempo", "60", "--out", &out],
        &["preview", "Khúc hoan ca", "--beats", "4", "--out", &out],
        &["preview", "no such lesson", "--out", &out],
    ];
    for args in cases {
        assert!(s.run(args).is_err(), "{args:?}");
    }
    assert!(s.mine().is_empty());
}

#[test]
fn help_names_every_command() {
    let out = Sandbox::new().run(&["--help"]).unwrap();
    for command in ["list", "show", "preview", "check", "add", "docs/score-text-format.md"] {
        assert!(out.contains(command), "{out}");
    }
}
