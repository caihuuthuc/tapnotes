# TapNotes

An app for learning to read rhythm with both hands: the right hand follows the treble staff, the left hand follows the bass staff. The app itself is in Vietnamese.

- **Desktop (Windows)**: write lessons. Enter notes, listen to them, save, and export a `.tapnotes` file to share.
- **Android**: practise by tapping along with a lesson, and train note reading, music theory and the ear.
- **Web**: deprecated; use the Android app.

## Screenshots

### Android

| Home | Rhythm practice |
|---|---|
| ![Home screen with four cards: rhythm, note reading, theory and ear training](docs/images/android-home.png) | ![A 6/8 lesson playing, the left hand on blue and the right hand on pink, the notes due now in blue](docs/images/android-rhythm.png) |
| **Result of a run, note by note** | **Note reading** |
| ![Result of a run: 69%, each note green, early, or missed, with its error in ms](docs/images/android-rhythm-result.png) | ![A note on the treble staff and seven buttons with note names](docs/images/android-reading.png) |
| **Intervals, after a wrong answer** | **Scales and keys, the page of a level** |
| ![Two notes on the bass staff, the right answer in green, and a keyboard with both notes marked](docs/images/android-intervals.png) | ![The B minor scale with its degrees, a keyboard with the steps between the notes, and an explanation](docs/images/android-scales.png) |
| **Chords, after a wrong answer** | **Ear training on chords** |
| ![An E minor chord in first inversion with a keyboard beside it](docs/images/android-chords.png) | ![The chosen chord and the right one side by side, each on its own staff](docs/images/android-ear.png) |
| **The levels of a topic** | |
| ![Seven chord levels, one of them passed with three stars](docs/images/android-levels.png) | |

### Desktop

![The desktop app with a built-in lesson open on two staves, and the list of lessons on the left](docs/images/desktop-app.png)

## Folders

| Folder | Contents |
|---|---|
| `core/` | Shared Rust code: the lesson model, file format, SQLite storage, sound |
| `cli/` | `tapnotes-cli`: show, check and add lessons from text files |
| `desktop/` | The lesson editor (egui); its executable is `tapnotes` |
| `web/` | The web app (Leptos), deprecated |
| `ffi/` | The Rust bridge for the Android app (UniFFI) |
| `android/` | The Android app (Kotlin, Compose) |
| `scripts/` | Build and check scripts |

## Requirements (desktop)

- Windows 10/11.
- Rust 1.88 or later (edition 2024): <https://rustup.rs>.
- MSVC C++ build tools (Visual Studio Build Tools, "Desktop development with C++"). The MSVC Rust toolchain and the bundled SQLite need them.
- The `applog` crate **beside** this repo, the two folders side by side:

  ```
  D:\GitHub\tapnotes\
  D:\GitHub\applog-crate\
  ```

  `desktop/Cargo.toml` points to it with `path = "../../applog-crate"`.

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

## CLI

`tapnotes-cli` lists, shows, checks and adds lessons in the data of the desktop app:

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

Check before pushing (runs the tests and clippy; add `-Android` to build and test the Android app too):

```powershell
powershell -ExecutionPolicy Bypass -File scripts/check.ps1
```

Where tests go, agreed for every change:

- `core`: the rules of the exercises and the sound, called through the `pub` functions of the module. Tests of an exercise may also use `ask_for` to set the question and `choice` to know the answer. They cannot see the screen.
- `ffi`: what exists only in the bridge, called through the objects Kotlin uses.
- `android/app/src/test`: Compose screens with a fake trainer. They catch errors in clocks, timers and navigation; let time pass with `rule.pass(ms)`. They cannot hear real sound.

GitHub runs the check with `-Android` for every PR into `develop`, and once more after the merge.

To have git run the check on every push, turn it on once per clone:

```powershell
git config core.hooksPath scripts/hooks
```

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

## Web (deprecated)

It gets no new features, and `scripts/check.ps1` no longer checks it. The ways to practise and the scoring described below are also those of the Android app.

A static web app (Leptos, runs in the browser): choose a built-in lesson or import a `.tapnotes` file exported from the desktop app, set the BPM, press `Chạy` (Run) and tap along. The left half of the screen is the left hand, the right half is the right hand; on a computer use the `F` and `J` keys. After each run the score is shown with every note coloured: green is right (off by at most 40 ms), orange is early, magenta is late, grey is missed. Notes that were not right have their error in ms underneath (negative is early). Imported lessons are stored on the device in use.

**One hand at a time**: choose `Trái` (Left) or `Phải` (Right) in the drawer; `Hai tay` (Both hands) is the default. Only the chosen hand is scored; the other still sounds but its notes are faded, and taps on that side do not count.

**Passing**: at least 80% of the notes tapped right, where every extra tap counts as one more missed note. The lesson list shows the highest BPM passed, separately for `Trái`, `Phải` and `Hai tay`, with a ✓ when it is at or above the lesson's own BPM. Progress is stored on the device in use.

**Click only**: turn on `Chỉ có click` in the drawer and the notes neither sound nor light up, so you have to read the rhythm yourself. Progress is shared with the normal mode.

**Ties**: a tied note is not tapped again, only counted through. Tapping on it counts as an extra tap. In the desktop app, select a note and press `Dấu nối` (Tie) to tie it to the note just before it.

**Note reading**: choose `Đọc nốt` on the home page, then one of eight levels: the first five notes, the whole staff (treble, bass), ledger lines, sharps and flats, key signatures of up to four signs. Every level is open from the start. Each time a note is shown, press its name; the app plays the note and says at once whether you were right. From level 6, choose `♭ Giáng` (flat), `Thường` (natural) or `♯ Thăng` (sharp) before pressing the name. A right answer gives a point, a wrong one takes a point, and 20 points pass the level. A mean under 3 seconds per note earns two stars, under 1.5 seconds three stars. Notes you just got wrong come up more often. On a computer: keys `1` to `7` for Đô to Si (C to B), and the up and down arrows to change the sign.

**Theory**: choose `Nhạc lý` on the home page, then a topic; the web version only has `Quãng` (Intervals). Each question shows two notes side by side, the lower one first; press the name of the interval. Seven levels: counting up to 5 in the treble clef, counting up to 8 in both clefs, seconds and thirds, fourths and fifths, sixths and sevenths, all of them with natural notes, all of them with ♯ and ♭. Each level has a page that explains it, which opens by itself the first time and again with the `?` button (the clock stops while it is open). After an answer the two notes are played one after the other; after a wrong answer a keyboard with both notes marked is shown too. Points work as in note reading. Two stars need a mean under 5 seconds per question at levels 1–2 and under 8 seconds from level 3; three stars need under 2.5 and 4 seconds. On a computer: number keys press the answers in order, except at the two levels with 14 answers.

**Repeat**: turn on `Lặp bài` in the drawer and the lesson starts again until you stop it. The count-in shows the result of the previous run; when you stop, the result of the last complete run is shown.

The latency line in the result tells how far the ms can be trusted:

- `Độ trễ ước lượng` (estimated latency): taken from the browser. It leaves out touch latency and may be wrong with Bluetooth headphones.
- `Độ trễ đã hiệu chỉnh` (calibrated latency): measured with the `Hiệu chỉnh tay` (Calibrate by hand) button in the drawer.
- `Chưa hiệu chỉnh` (not calibrated): the browser reports nothing; calibrating by hand is advised.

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

A native app with the same features and look as the web version, plus ear training, scales and keys, and chords. It runs in landscape. Running a lesson is different: while it is stopped, touch the middle of the screen (the ▶ sign) to run it; stop it with the button or the Back gesture.

**Ear training**: choose `Luyện tai` on the home page, then a level. Each question plays two notes or a chord by itself; press its name. `Nghe lại` (Listen again) replays it as often as you like without losing points. After an answer the staff is shown, and a chord is played note by note and then together. After a wrong answer you hear your answer and then the right one; touch either staff to hear it again. The explanation pages and the points work as in Intervals. The clock starts when the first playing ends: a mean under 5 seconds earns two stars, under 2.5 seconds three stars. If the device cannot play sound, the app says so and takes no points. The ten levels:

1. whether the second note is higher, lower or the same
2. major third, perfect fifth and octave
3. thirds
4. seconds
5. fourths and fifths; the augmented fourth and the diminished fifth sound the same, so they share one answer
6. sixths and sevenths
7. every interval, rising, falling or together
8. major or minor chords
9. diminished and augmented chords added
10. a triad or a dominant seventh

**Scales and keys**: choose `Nhạc lý` on the home page, then `Gam và giọng`. Every level asks in both the treble and the bass clef. Keys are written with their international symbols, such as Mi♭ trưởng (E♭) and Đô thứ (Cm). After an answer you hear the two notes, or the whole scale of the key. The explanation page has a keyboard that marks `1` (whole step) and `½` (half step) between the notes of the scale. Points work as in Intervals. Two stars need a mean under 5 seconds per question at levels 1–4, 8 seconds at levels 5–6 and 10 seconds at level 7; three stars need half that time. The seven levels:

1. whether two neighbouring notes are a half or a whole step apart
2. the degree, I to VII, of a note in a major key
3. which major key a signature of 0–2 signs is
4. the same with 3–4 signs
5. the relative minor of a major key
6. which minor key a signature of 0–4 signs is
7. major, natural minor or harmonic minor scale

**Chords**: choose `Nhạc lý` on the home page, then `Hợp âm`. Every level asks in both the treble and the bass clef. In a minor key the chord on V is major, with its middle note raised a half step. Chord names come with their symbols, such as La thứ (Am), Si giảm (B°), Đô tăng (C+) and Sol bảy (G7). After an answer you hear the notes one by one and then the whole chord; after a wrong answer a keyboard with the number of half steps between the notes is shown too. Points work as in Intervals. Two stars need a mean under 8 seconds per question at levels 1–4, 5 seconds at level 5 and 10 seconds at levels 6–7; three stars need half that time. The seven levels:

1. major or minor
2. diminished and augmented added
3. the names of the seven chords without signs
4. root position, first or second inversion
5. a triad or a dominant seventh
6. degree I, IV or V in a major key
7. degree I, IV or V in a minor key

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

The first time, the command creates a signing key at `%USERPROFILE%\tapnotes-release.jks` and asks for a password; after that it only asks for the password to sign. To avoid typing it, put `TAPNOTES_KEY_PASSWORD=<password>` in a `.env` file in the root folder (git ignores this file; the password is stored on the machine as plain text). Back up the key file and the password: without them an installed app cannot be updated. To use a key stored elsewhere, add `-Keystore <path>`.

The APK is `android/app/build/outputs/apk/release/tapnotes.apk`. Before each new version, raise `versionCode` in `android/app/build.gradle.kts`. If the device has a debug build, uninstall it first, because it is signed with a different key.
