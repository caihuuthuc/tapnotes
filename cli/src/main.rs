//! Lists, shows, checks and adds lessons in the desktop app's database. For people and AI agents.

use std::path::Path;
use std::process::ExitCode;

use tapnotes_core::builtins;
use tapnotes_core::file::unique_name;
use tapnotes_core::lesson::Lesson;
use tapnotes_core::store::{Store, data_dir};
use tapnotes_core::text;

const HELP: &str = "tapnotes-cli list
tapnotes-cli show <tên bài>
tapnotes-cli check <file.txt> [--name <tên>] [--beats 2|3|4|6] [--tempo <40..200>]
tapnotes-cli add   <file.txt> [--name <tên>] [--beats 2|3|4|6] [--tempo <40..200>]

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

/// Every name in use, the built-in ones first.
fn names(store: &Store) -> Result<Vec<String>, String> {
    let saved = store.list().map_err(|e| e.to_string())?;
    Ok(builtins::all().into_iter().map(|l| l.name).chain(saved.into_iter().map(|(_, name)| name)).collect())
}

fn list(db: &Path) -> Result<String, String> {
    let row = |l: Lesson, owner: &str| format!("{}\t{}\t{}\t{}\t{owner}", l.name, l.meter(), l.bars, l.tempo);
    let store = open(db)?;
    let mut rows: Vec<String> = builtins::all().into_iter().map(|l| row(l, "có sẵn")).collect();
    for (id, name) in store.list().map_err(|e| e.to_string())? {
        // One bad row must not hide the others: this CLI cannot delete it.
        rows.push(store.load(id).map_or_else(|_| format!("{name}\tkhông đọc được"), |l| row(l, "của bạn")));
    }
    Ok(rows.join("\n"))
}

fn show(db: &Path, name: &str) -> Result<String, String> {
    if let Some(l) = builtins::all().into_iter().find(|l| l.name == name) {
        return Ok(text::write(&l));
    }
    let store = open(db)?;
    let saved = store.list().map_err(|e| e.to_string())?;
    let (id, _) = saved.into_iter().find(|(_, n)| n == name).ok_or_else(|| format!("Không có bài \"{name}\""))?;
    let lesson = store.load(id).map_err(|e| format!("{name}: {e}"))?;
    Ok(text::write(&lesson))
}

/// `check`, and `add` when `save` is set.
fn add(db: &Path, args: &[&str], save: bool) -> Result<String, String> {
    let (mut file, mut name, mut beats, mut tempo) = (None, None, 4u8, 80u16);
    let mut args = args.iter();
    while let Some(&arg) = args.next() {
        let mut value = || args.next().copied().ok_or_else(|| format!("{arg} thiếu giá trị"));
        match arg {
            "--name" => name = Some(value()?.trim().to_string()),
            "--beats" => beats = value()?.parse().map_err(|_| "--beats phải là 2, 3, 4 hoặc 6")?,
            "--tempo" => tempo = value()?.parse().map_err(|_| "--tempo phải là một số")?,
            _ if file.is_none() && !arg.starts_with('-') => file = Some(arg),
            _ => return Err(format!("Không hiểu \"{arg}\"\n\n{HELP}")),
        }
    }
    let file = file.ok_or(HELP)?;
    let content = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    let store = open(db)?;
    let taken = names(&store)?;
    let name = match name {
        Some(n) if n.chars().any(char::is_control) => return Err("Tên bài phải nằm trên một dòng, không có tab".into()),
        Some(n) if taken.contains(&n) => return Err(format!("Đã có bài trùng tên \"{n}\"")),
        Some(n) => n,
        None => unique_name("Untitled", &taken),
    };
    let lesson = text::parse(&content, &name, beats, tempo).map_err(|e| e.to_string())?;
    if !save {
        return Ok("Hợp lệ".into());
    }
    store.save(None, &lesson).map_err(|e| e.to_string())?;
    Ok(format!("Đã thêm \"{name}\""))
}

#[cfg(test)]
mod tests;
