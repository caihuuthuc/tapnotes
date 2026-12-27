# TapNotes

An app for learning to read rhythm with both hands: the right hand follows the treble staff, the left hand follows the bass staff. The app itself is in Vietnamese.

- **Desktop (Windows)**: write lessons. Enter notes, listen to them, save, and export a `.tapnotes` file to share.
- **Android**: practise by tapping along with a lesson, train note reading, music theory and the ear, with one path for beginners through all of them, and sight-read familiar songs. For the guitar: notes on the neck, chord shapes and strumming, with a path of their own.
- **Cheatsheet (Windows)**: a small window above the others to look up music theory while another app has the focus.
- **Web**: Lectures on music theory for a beginner at a computer, each with a guide to playing it on a piano, and a course for the guitar.

How each exercise works, its scoring and its levels: [docs/exercises.md](docs/exercises.md).

## Screenshots

### Android

| Home | Rhythm practice |
|---|---|
| ![Home screen with a button for the next step to learn and two cards: practice and music theory](docs/images/android-home.png) | ![A 6/8 lesson playing, the left hand on blue and the right hand on pink, the notes due now in violet](docs/images/android-rhythm.png) |
| **Result of a run, note by note** | **Note reading** |
| ![Result of a run: 65%, each note green, early, or missed, with its error in ms](docs/images/android-rhythm-result.png) | ![A note on the treble staff and seven buttons with note names](docs/images/android-reading.png) |
| **Intervals, after a wrong answer** | **Scales and keys, the page of a level** |
| ![Two notes on the treble staff, the right answer in green, and a keyboard with both notes marked](docs/images/android-intervals.png) | ![The B minor scale with its degrees, a keyboard with the steps between the notes, and an explanation](docs/images/android-scales.png) |
| **Chords, after a wrong answer** | **Ear training on chords** |
| ![A B♭ augmented chord in first inversion with a keyboard beside it](docs/images/android-chords.png) | ![The chosen chord and the right one side by side, each on its own staff](docs/images/android-ear.png) |
| **The levels of a topic** | **Sight-reading** |
| ![Seven chord levels: three passed, the others faded with what to learn first](docs/images/android-levels.png) | ![A song on the treble and bass staves, with buttons for the hands and the names of the notes](docs/images/android-sheet.png) |

### Desktop

![The desktop editor with a lesson on two staves, the note tools above it and the list of lessons on the left](docs/images/desktop-app.png)

### Cheatsheet

![The Cheatsheet with A minor in its first inversion: the choices, the notes on a staff with their names, and their keys on a piano](docs/images/cheatsheet.png)

## Folders

| Folder | Contents |
|---|---|
| `core/` | Shared Rust code: the lesson model, file format, SQLite storage, sound |
| `cheatsheet/` | The Cheatsheet (egui); its executable is `tapnotes-cheatsheet` |
| `cli/` | `tapnotes-cli`: show, preview, check and add lessons from text files |
| `desktop/` | The lesson editor (egui); its executable is `tapnotes` |
| `fonts/` | Loads Windows fonts for the two egui apps |
| `web/` | The web app (Leptos) |
| `ffi/` | The Rust bridge for the Android app (UniFFI) |
| `android/` | The Android app (Kotlin, Compose) |
| `scripts/` | Build and check scripts |

## Requirements (desktop and Cheatsheet)

- Windows 10/11.
- Rust 1.95 or later (edition 2024): <https://rustup.rs>.
- MSVC C++ build tools (Visual Studio Build Tools, "Desktop development with C++"). The MSVC Rust toolchain and the bundled SQLite need them.
- The `applog` crate **beside** this repo, the two folders side by side:

  ```
  D:\GitHub\tapnotes\
  D:\GitHub\applog-crate\
  ```

  `desktop/Cargo.toml` and `cheatsheet/Cargo.toml` point to it with `path = "../../applog-crate"`.

## Build and run the desktop app

Run every command from the root of the repo.

Run the debug build (it also opens a console window):

```powershell
cargo run -p tapnotes-desktop
```

Build and run the release build with one command (no console):

```powershell
cargo run -p tapnotes-desktop --release
```

Only build the release, without running it:

```powershell
cargo build -p tapnotes-desktop --release
```

The executable is `target\release\tapnotes.exe`. Once built, run it directly:

```powershell
.\target\release\tapnotes.exe
```

`tapnotes.exe` is a single file that runs from wherever you copy it.

If the build reports `Access is denied`, `tapnotes.exe` is still running. Stop it first:

```powershell
taskkill /IM tapnotes.exe /F
```

## Build and run the Cheatsheet

To use it without building it, download `tapnotes-cheatsheet.exe` from [Releases](https://github.com/caihuuthuc/tapnotes/releases) and open it. It is not signed, so Windows may warn the first time: `More info`, then `Run anyway`.

```powershell
cargo run -p tapnotes-cheatsheet --release
```

The executable is `target\release\tapnotes-cheatsheet.exe`, a single file that runs from wherever you copy it. It does not start with Windows by itself.

- The tabs `Nốt`, `Quãng`, `Gam`, `Giọng`, `Hợp âm` and `Guitar` open with a click or the keys 1 to 6. What a tab needs is chosen with its buttons; the answer is on a staff, on a piano and in words. `Guitar` shows every place of a note on the neck, or ways to hold a chord. The small piano has all 88 keys and shows where the large keys below it are. `Mẹo nhớ` unfolds what helps to work it out without the Cheatsheet.
- `Nghe` in `Quãng`, `Gam`, `Hợp âm` and `Guitar` plays what is shown. Another choice, another tab or hiding the window stops it.
- `Ctrl+Alt+N` shows it and hides it again, from any app. `Esc` hides it while it has the focus.
- It has no title bar: drag any empty place to move it, an edge or a corner to resize it.
- X hides it too. It stays in the system tray: click the icon to show it, right-click for `Hiện`, `Trợ giúp`, `Giới thiệu` and `Thoát`. Only `Thoát` ends it.
- The menu at the top opens `Trợ giúp` (help) and `Giới thiệu` (about, with the version), and changes the language: Vietnamese at first, or English, where the notes are C D E instead of Đô Rê Mi.
- The pin keeps it above other windows, or lets it go behind them.
- Starting it a second time shows the one that is there.
- Position, size, pin, language and what was chosen in each tab are remembered in `%APPDATA%\TapNotes\cheatsheet\cheatsheet.json`. Delete the file to start afresh.

## CLI

`tapnotes-cli` lists, shows, previews, checks and adds lessons in the data of the desktop app:

```powershell
cargo run -q -p tapnotes-cli -- --help
```

Text file format: [docs/score-text-format.md](docs/score-text-format.md) (in Vietnamese).

## Tests

```powershell
cargo test --workspace --exclude tapnotes-web
```

Run a single Kotlin test class while working on a screen (leave out `-Only` to run them all):

```powershell
powershell -ExecutionPolicy Bypass -File scripts/test-kotlin.ps1 -Only TheoryScreenTest
```

Check before pushing (runs the tests, clippy, also on the web app, and a test of the release script; it needs `rustup target add wasm32-unknown-unknown`; add `-Android` to build and test the Android app too):

```powershell
powershell -ExecutionPolicy Bypass -File scripts/check.ps1
```

Where tests go, agreed for every change:

- `core`: the rules of the exercises, the Lectures and the sound, called through the `pub` functions of the module. Tests of an exercise may also use `ask_for` to set the question and `choice` to know the answer, and those of the Lectures the strikes and the score of a passage. They cannot see the screen.
- `ffi`: what exists only in the bridge, called through the objects Kotlin uses.
- `android/app/src/test`: Compose screens with a fake trainer. They catch errors in clocks, timers and navigation; let time pass with `rule.pass(ms)`. They cannot hear real sound.

Try every page of a release build of the web app in a browser, as GitHub does (needs Trunk, Python, Node 22 and Chrome or Edge):

```powershell
powershell -ExecutionPolicy Bypass -File scripts/test-web.ps1
```

GitHub runs the check with `-Android` and the web test for every PR into `develop`, and once more after the merge.

To have git run the check on every push, and with `-Android` on every merge into `learning-path`, where GitHub does not run it, turn it on once per clone. The second line is needed because git runs no hook for a fast-forward:

```powershell
git config core.hooksPath scripts/hooks
git config branch.learning-path.mergeoptions --no-ff
```

The push check refuses a branch that is not the commit checked out. With uncommitted changes it checks the commit without them, in a temporary checkout beside the repo.

Git does not check a merge with conflicts, nor one that you finish with `git commit` or `git merge --continue` after the check failed. Run the check with `-Android` before you commit the first; undo the second with `git merge --abort`, fix the branch and merge again.

Git worktrees in `.claude/worktrees/` need a junction to `applog-crate`, because `desktop/Cargo.toml` points to it with a relative path. Create it once:

```powershell
New-Item -ItemType Junction -Path .claude\worktrees\applog-crate -Target ..\applog-crate
```

The junction points to the real source code: do not delete `.claude\worktrees` recursively or run `git clean -X` while it is there. Remove only the junction with `cmd /c rmdir .claude\worktrees\applog-crate`.

## Meter and tempo

Lessons are written in 2/4, 3/4, 4/4 or 6/8. BPM counts beats per minute: a quarter note, or a dotted quarter in 6/8, so 60 BPM in 6/8 is two seconds per bar. 6/8 counts six eighth notes, clicks on all six with an accent on 1 and 4, and counts in from 6 down to 1; it has no triplets. The `.tapnotes` file of a 6/8 lesson needs a version of the app that supports 6/8.

## App data

Everything is in `%APPDATA%\TapNotes`:

- `tapnotes.db`: the saved lessons (SQLite).
- `logs\app.<date>.log`: the log.
- `applog.conf`: create it yourself for a more detailed log. Write one line, `level=debug`. It takes effect about a second later, without restarting the app.

The Cheatsheet has its own `logs\` and `applog.conf` in `%APPDATA%\TapNotes\cheatsheet`.

## Web

<https://caihuuthuc.github.io/tapnotes/>, put there by `.github/workflows/pages.yml`: a static web app (Leptos, runs in the browser) with two courses. The one for the piano has twenty-four Lectures in five parts, from the names of the keys and rhythm to scales, keys, chords, harmony and what a real score says. The one for the guitar has nineteen in three parts: reading in the first position, accompaniment, then tab, higher positions and fingerstyle. Each Lecture explains one topic with music to see and hear, has a Piano guide or a Guitar guide (which keys or frets, which fingers, in what order) and ends with a summary. It has no exercises; those are in the Android app ([why](docs/adr/0002-web-teaches-android-trains.md)). The browser remembers the chosen instrument and which Lectures are finished. Their texts and music are in `core/src/lecture/topics.rs` and its folder.

Install once:

```powershell
rustup target add wasm32-unknown-unknown
```

```powershell
cargo install trunk --version 0.22.2 --locked
```

Try it at <http://localhost:8080>:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/build-web.ps1
```

To only build the release, add `-NoServe`. The result is in `web/dist/` (ignored by git) and can go on any static file server. Installing it as an app and running it offline need HTTPS.

## Android

A native app that runs in landscape: rhythm practice, note reading, sight-reading, theory (intervals, scales and keys, chords) and ear training, and for the guitar notes on the neck, chord shapes and strumming. How each one works and is scored: [docs/exercises.md](docs/exercises.md).

You need Android Studio (SDK, NDK). Install once:

```powershell
rustup target add aarch64-linux-android x86_64-linux-android
```

```powershell
cargo install cargo-ndk
```

Build the Rust library (add `-Emulator` to run on an emulator):

```powershell
powershell -ExecutionPolicy Bypass -File scripts/build-android.ps1
```

Then build the APK, or open the `android` folder in Android Studio and press Run:

```powershell
$env:JAVA_HOME = 'C:\Program Files\Android\Android Studio\jbr'; .\android\gradlew.bat -p android assembleDebug
```

The APK is `android/app/build/outputs/apk/debug/app-debug.apk`.

### Release build (signed)

One command builds and signs the APK for a real device (arm64):

```powershell
powershell -ExecutionPolicy Bypass -File scripts/release-android.ps1
```

The first time, the command creates a signing key at `%USERPROFILE%\tapnotes-release.jks` and asks for a password; after that it only asks for the password to sign. To avoid typing it, put `TAPNOTES_KEY_PASSWORD=<password>` in a `.env` file in the root folder (git ignores this file; the password is stored on the machine as plain text). Back up the key file and the password: without them an installed app cannot be updated. To use a key stored elsewhere, add `-Keystore <path>`; the file must exist.

The APK is `android/app/build/outputs/apk/release/tapnotes.apk`. Its `versionCode` is the number of commits, so with uncommitted changes the script builds the last commit without them, in a temporary checkout beside the repo; that takes longer. If the device has a debug build, uninstall it first, because it is signed with a different key.
