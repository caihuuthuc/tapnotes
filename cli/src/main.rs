//! Lists, shows, previews, checks and adds lessons in the desktop app's database. For people and AI agents.

mod preview;

use std::path::Path;
use std::process::ExitCode;

use tapnotes_core::file::{file_stem, unique_name};
use tapnotes_core::lesson::Lesson;
use tapnotes_core::store::{Store, data_dir};
use tapnotes_core::{builtins, songs, text};

const HELP: &str = "tapnotes-cli list
tapnotes-cli show <tên bài>
tapnotes-cli preview <tên bài> --out <thư mục>
tapnotes-cli preview <file.txt> --out <thư mục> [--beats 2|3|4|6] [--tempo <40..200>]
tapnotes-cli check <file.txt> [--name <tên>] [--beats 2|3|4|6] [--tempo <40..200>]
tapnotes-cli add   <file.txt> [--name <tên>] [--beats 2|3|4|6] [--tempo <40..200>]

preview ghi khuông nhạc (.svg) và âm thanh (.wav) vào thư mục.
Mặc định: --name Untitled, --beats 4, --tempo 80. --beats 6 là nhịp 6/8.
--tempo đếm phách mỗi phút: nốt đen, ở 6/8 là đen chấm.
Định dạng file: docs/score-text-format.md";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args, &data_dir().join("tapnotes.db")) {
        Ok(out) => {
            println!("{}", out.trim_end());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

/// What goes to stdout, or the message for stderr.
fn run(args: &[String], db: &Path) -> Result<String, String> {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["--help" | "-h"] => Ok(HELP.into()),
        ["list"] => list(db),
        ["show", name] => show(db, name),
        ["preview", rest @ ..] => preview(db, rest),
        [command @ ("check" | "add"), rest @ ..] => add(db, rest, *command == "add"),
        _ => Err(HELP.into()),
    }
}

fn open(db: &Path) -> Result<Store, String> {
    if let Some(dir) = db.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    Store::open(db).map_err(|e| e.to_string())
}

/// Every name in use: Built-in lessons, Songs, then the user's own.
fn names(store: &Store) -> Result<Vec<String>, String> {
    let saved = store.list().map_err(|e| e.to_string())?;
    let shipped = builtins::all().into_iter().chain(songs::all()).map(|l| l.name);
    Ok(shipped.chain(saved.into_iter().map(|(_, name)| name)).collect())
}

fn list(db: &Path) -> Result<String, String> {
    let row = |l: Lesson, owner: &str| format!("{}\t{}\t{}\t{}\t{owner}", l.name, l.meter(), l.bars, l.tempo);
    let store = open(db)?;
    let mut rows: Vec<String> = builtins::all().into_iter().map(|l| row(l, "bài luyện nhịp")).collect();
    for (id, name) in store.list().map_err(|e| e.to_string())? {
        // One bad row must not hide the others: this CLI cannot delete it.
        rows.push(store.load(id).map_or_else(|_| format!("{name}\tkhông đọc được"), |l| row(l, "của bạn")));
    }
    Ok(rows.join("\n"))
}

fn show(db: &Path, name: &str) -> Result<String, String> {
    Ok(text::write(&find(db, name)?))
}

/// The lesson or Song called `name`.
fn find(db: &Path, name: &str) -> Result<Lesson, String> {
    let named = |l: &Lesson| l.name == name;
    if let Some(l) = builtins::all().into_iter().find(named) {
        return Ok(l);
    }
    // Before the Songs: the desktop editor lets a lesson take the name of one.
    let store = open(db)?;
    let saved = store.list().map_err(|e| e.to_string())?;
    if let Some((id, _)) = saved.into_iter().find(|(_, n)| n == name) {
        return store.load(id).map_err(|e| format!("{name}: {e}"));
    }
    songs::all().into_iter().find(named).ok_or_else(|| format!("Không có bài \"{name}\""))
}

/// What follows a command.
struct Options<'a> {
    /// A file, or for `preview` also the name of a lesson.
    source: &'a str,
    name: Option<String>,
    beats: Option<u8>,
    tempo: Option<u16>,
    out: Option<&'a str>,
}

fn options<'a>(args: &[&'a str]) -> Result<Options<'a>, String> {
    let (mut source, mut name, mut beats, mut tempo, mut out) = (None, None, None, None, None);
    let mut args = args.iter();
    while let Some(&arg) = args.next() {
        let mut value = || args.next().copied().ok_or_else(|| format!("{arg} thiếu giá trị"));
        match arg {
            "--name" => name = Some(value()?.trim().to_string()),
            "--beats" => beats = Some(value()?.parse().map_err(|_| "--beats phải là 2, 3, 4 hoặc 6")?),
            "--tempo" => tempo = Some(value()?.parse().map_err(|_| "--tempo phải là một số")?),
            "--out" => out = Some(value()?),
            _ if source.is_none() && !arg.starts_with('-') => source = Some(arg),
            _ => return Err(format!("Không hiểu \"{arg}\"\n\n{HELP}")),
        }
    }
    Ok(Options { source: source.ok_or(HELP)?, name, beats, tempo, out })
}

/// The lesson written in `content`, with the defaults for what was not given.
fn parse(content: &str, name: &str, beats: Option<u8>, tempo: Option<u16>) -> Result<Lesson, String> {
    text::parse(content, name, beats.unwrap_or(4), tempo.unwrap_or(80)).map_err(|e| e.to_string())
}

fn read(file: &str) -> Result<String, String> {
    std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))
}

fn preview(db: &Path, args: &[&str]) -> Result<String, String> {
    let Options { source, name: None, beats, tempo, out: Some(out) } = options(args)? else {
        return Err(HELP.into());
    };
    let file = Path::new(source);
    let lesson = if file.is_file() {
        let name = file.file_stem().unwrap_or_default().to_string_lossy();
        parse(&read(source)?, &name, beats, tempo)?
    } else if beats.is_some() || tempo.is_some() {
        return Err("--beats và --tempo chỉ dùng cho file text; bài có tên giữ nhịp và tempo của nó".into());
    } else {
        find(db, source)?
    };
    let dir = Path::new(out);
    std::fs::create_dir_all(dir).map_err(|e| format!("{out}: {e}"))?;
    let stem = file_stem(&lesson.name);
    let mut written = Vec::new();
    for (ending, content) in [("svg", preview::svg(&lesson).into_bytes()), ("wav", preview::wav(&lesson))] {
        let path = dir.join(format!("{stem}.{ending}"));
        std::fs::write(&path, content).map_err(|e| format!("{}: {e}", path.display()))?;
        written.push(path.display().to_string());
    }
    Ok(written.join("\n"))
}

/// `check`, and `add` when `save` is set.
fn add(db: &Path, args: &[&str], save: bool) -> Result<String, String> {
    let Options { source, name, beats, tempo, out: None } = options(args)? else {
        return Err(HELP.into());
    };
    let content = read(source)?;
    let store = open(db)?;
    let taken = names(&store)?;
    let name = match name {
        Some(n) if n.chars().any(char::is_control) => return Err("Tên bài phải nằm trên một dòng, không có tab".into()),
        Some(n) if taken.contains(&n) => return Err(format!("Đã có bài trùng tên \"{n}\"")),
        Some(n) => n,
        None => unique_name("Untitled", &taken),
    };
    let lesson = parse(&content, &name, beats, tempo)?;
    if !save {
        return Ok("Hợp lệ".into());
    }
    store.save(None, &lesson).map_err(|e| e.to_string())?;
    Ok(format!("Đã thêm \"{name}\""))
}

#[cfg(test)]
mod tests;
