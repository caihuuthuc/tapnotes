---
name: run-tapnotes-cli
description: Write, check and add TapNotes lessons with tapnotes-cli; list them, read one (show), draw its staves and hear it (preview), lessons and Songs alike. Use when asked to write, add, list, show, check, see or hear a TapNotes lesson or Song, "thêm bài nhạc", "viết bài tập nhịp", or to run tapnotes-cli.
---

# tapnotes-cli

The CLI reads and adds lessons of the TapNotes desktop app. Run every command from the repo root (Windows, PowerShell). The first run is slower, because `cargo` has to build.

**Read `docs/score-text-format.md` before writing a lesson.** It is the full specification of the text file.

## Add a lesson

1. List the lessons there are, and take one as a model:

```powershell
cargo run -q -p tapnotes-cli -- list
```

```powershell
cargo run -q -p tapnotes-cli -- show "Chùm ba"
```

2. Write the lesson into a temporary file, outside the repo:

```powershell
Set-Content -Encoding utf8 "$env:TEMP\bai.txt" "R: 1/E4 2& 3 4 | 1 la li 2/r 3 4`nL: 1/C3 3/G2 | 1"
```

3. Check it, and correct it until it prints `Hợp lệ`:

```powershell
cargo run -q -p tapnotes-cli -- check "$env:TEMP\bai.txt" --beats 4 --name "Đảo phách thử"
```

4. Add it, then tell the user its name and to open the app again:

```powershell
cargo run -q -p tapnotes-cli -- add "$env:TEMP\bai.txt" --beats 4 --tempo 80 --name "Đảo phách thử"
```

**In the Claude desktop app, run `add` and `list` with the `run_in_terminal` tool, and keep the lesson file in Documents.** The agent's Bash and PowerShell write to a private copy of `%APPDATA%`: `list` there still shows the lesson, but the user's app does not. Done when `list` in the terminal prints the name of the new lesson.

`add` writes to the real data (`%APPDATA%\TapNotes\tapnotes.db`), and the CLI **can neither change nor delete it**. Only `add` a lesson the user wants to have.

## See and hear a lesson

`preview` takes the name of a lesson, the name of a Song in Thị tấu, or a text file. It writes `<name>.svg` (the staves of both hands with the names of the notes) and `<name>.wav` (count-in, clicks and notes). Send the user both files when they are to approve a melody:

```powershell
cargo run -q -p tapnotes-cli -- preview "Khúc hoan ca" --out target/preview
```

To look at it yourself, turn the SVG into a PNG with Edge; use a file name without diacritics and the full path. The command returns before the picture is written, so wait a few seconds:

```powershell
& "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe" --headless --user-data-dir="$env:TEMP\tapnotes-edge" --window-size=740,1000 --screenshot="$env:TEMP\bai.png" "file:///$env:TEMP/bai.svg"
```

## Add a Song

Songs are in `core/src/songs.rs`; `add` does not add them. The repo is public: take only folk songs and melodies whose copyright has expired. Beside each Song, note the source of the melody and what shows that it is free to use; when the source names an author still in copyright, find another version or ask the user.

Where scores with staves have been found:

- Vietnamese folk songs: `hopamviet.vn/sheet`, `truongca.com`, `sheetnhachay.com`, `vnguitar.net`, school music books (photos of the pages, videos of lessons).
- Foreign melodies: the Wikipedia article on the piece, Wikimedia Commons.
- MuseScore blocks bots: use another source.

Folk songs have many variants: compare two sources, note where they differ, then send the `preview` files for the user to approve by ear.

## Try without touching the real data

Change `APPDATA` for this window only, then run the commands above:

```powershell
$env:APPDATA = "$env:TEMP\tapnotes-try"
```

## Gotchas

- `--beats` is not in the file. Without the flag the meter is 4/4.
- `--beats 6` is 6/8: the counts `1`..`6` are eighths, `&` is the sixteenth between them, and there is no `e`, `a`, `la`, `li`. In 6/8 `--tempo` counts dotted quarters.
- In 4/4, `1 2 &` is an error: `&` lasts 30 ticks. Write `1 2 & 3`.
- A note inside a beat that has no note at its start: write `2&`, not `&`.
- On an error it exits with code 1, with the line and the bar on `stderr`.

## Test

```powershell
cargo test -p tapnotes-cli
```

```powershell
cargo test -p tapnotes-core
```

Several packages in one command sometimes hit `Access is denied (os error 5)` on a test file that was just built. Run that package on its own.
