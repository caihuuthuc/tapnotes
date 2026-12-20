# TapNotes Android (Compose) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A native Kotlin Android app that looks and behaves like the current web app.

**Architecture:** Rules, scoring, lesson library, note geometry and audio live in `tapnotes-core`. A new `ffi` crate (UniFFI) exposes them as a lesson shelf and a practice session. Kotlin/Compose only draws, takes touches and stores strings.

**Tech Stack:** Rust 2024, cpal 0.18 (AAudio), UniFFI 0.33, cargo-ndk, Kotlin + Compose (AGP 9.5.3, versions from `1867e02~1:android/gradle/libs.versions.toml`).

**Spec:** `docs/superpowers/specs/2026-12-19-android-compose-design.md`

## Global Constraints

- Branch `tapnotes-android`. Commit per task, do not push.
- `minSdk` 26; ABIs `arm64-v8a` (always) and `x86_64` (emulator); debug APK, sideloaded.
- `applicationId` `io.tapnotes.app`.
- The web app behaves as before: its tests move with the code, `trunk build --release --config web/Trunk.toml` succeeds.
- `web` keeps `default-features = false` on core; nothing new in core without a feature gate may need native code.
- On-screen text Vietnamese, identical to the web strings. Code, comments, commits in English.
- Colors: `#FFFFFF` bg, `#F1F2F4` bar, `#111111` text, `#5F6368` muted, `#1677FF` blue, `#0A64E0` sounding, `#7C3AED` sounding downbeat, `#E3EFFF` left, `#FFE5EF` right, `#D93A3A` danger, `#C62828` error.
- Storage keys: `tapnotes.lesson`, `tapnotes.bpm`, `tapnotes.latency_ms`, `tapnotes.lessons`.

## Review Focus

1. Both hands touch in the same frame, or a second finger lands while one is held: every finger-down is one tap. (Task 6)
2. Back or app switch during the count-in or calibration: sound stops, no result appears. (Task 6)
3. No audio output, or headphones pulled mid-lesson: stops with "Không phát được âm thanh", no crash. (Tasks 3, 4, 6)
4. A broken or huge file picked in "Thêm bài": error text, saved lessons untouched. (Tasks 4, 7)
5. The saved lesson name no longer exists, or saved BPM is junk: first built-in, lesson tempo. (Tasks 4, 7)

---

### Task 1: Move scoring, library and report texts into core

**Files:** Create `core/src/practice.rs`, `core/src/library.rs`; modify `core/src/lib.rs`, `web/src/timing.rs`, `web/src/library.rs`, `web/src/results.rs`, `web/src/drawer.rs`.

**Interfaces (produces):**
- `practice`: `CALIBRATION_CLICKS`, `CALIBRATION_GAP_SECS`, `Source`, `Latency`, `choose_latency`, `note_times_ms`, `score`, `calibrate` (moved unchanged), `step_bpm`, `parse_bpm` (moved from web library).
- `practice::offset_text(Option<f64>) -> String`, `latency_text(Latency) -> String` (moved from results), `latency_label(Option<f64>) -> String` (drawer: `"{ms} ms (hiệu chỉnh tay)"`, else `"chưa hiệu chỉnh"`).
- `practice::hand_lines(&HandResult) -> Vec<String>`: the paragraphs of one results column, in the web's order; `["Không có nốt", "Thừa N"]` when there are no notes.
- `library::Library` (moved unchanged, `builtins`, `imported` public).
- Web keeps `ClockSync`, `get`, `set`, and `pub use`s the rest so `app.rs` is untouched. Web drawer keeps its own auto-estimate branch.

- [ ] **Step 1: Write failing test** in `core/src/practice.rs`:

```rust
#[test]
fn hand_lines_are_the_web_result_column() {
    let r = HandResult { offsets_ms: vec![Some(12.0), None], extra: 1 };
    assert_eq!(hand_lines(&r), ["Lệch trung bình 12 ms", "Xu hướng: trễ 12 ms", "Bỏ 1 · Thừa 1"]);
    let none = HandResult { offsets_ms: vec![], extra: 2 };
    assert_eq!(hand_lines(&none), ["Không có nốt", "Thừa 2"]);
    assert_eq!(latency_label(Some(80.0)), "80 ms (hiệu chỉnh tay)");
    assert_eq!(latency_label(None), "chưa hiệu chỉnh");
}
```

- [ ] **Step 2:** `cargo test -p tapnotes-core practice` fails to compile.
- [ ] **Step 3:** Move code and its tests; make `results.rs` render from `hand_lines`.
- [ ] **Step 4:** `cargo test --workspace` passes; web build succeeds.
- [ ] **Step 5:** Commit `Move scoring and the lesson library into core`.

### Task 2: Move note geometry into core as drawing primitives

**Files:** Create `core/src/view.rs`; modify `core/src/lib.rs`, `web/src/notes.rs`.

**Interfaces (produces):**

```rust
pub const WIDTH: f64 = 300.0; pub const ROW: f64 = 60.0;
pub const VIEW_TOP: f64 = -106.0; pub const VIEW: f64 = 268.0;
pub enum Shape {
    Fill { d: String, x: f64, y: f64 },           // SVG path, even-odd
    Stroke { d: String, x: f64, y: f64, width: f64 }, // round cap and join
    Line { x1: f64, y1: f64, x2: f64, y2: f64, width: f64 },
    Rect { x: f64, y: f64, w: f64, h: f64 },
    Dot { cx: f64, cy: f64, r: f64 },
    Text { x: f64, y: f64, text: String },        // size 14, centred on x, baseline y
}
pub struct Note { pub start: u32, pub end: u32, pub rest: bool, pub downbeat: bool, pub shapes: Vec<Shape> }
pub struct Bar { pub notes: Vec<Note>, pub beams: Vec<Shape> }
pub fn bars(lesson: &Lesson, hand: Hand) -> Vec<Bar>;
pub fn current_bar(tick: Option<f64>, bpm: f64, bar_ticks: u32, bars: u32) -> u32;
pub struct Look { pub y: f64, pub opacity: f64 }
pub fn look(place: i64) -> Look;
```

`web/src/notes.rs` keeps only `NotesView` and one `fn element(&Shape) -> AnyView`.

- [ ] **Step 1: Write failing test**; also move the existing tests of `notes.rs` to `view.rs`.

```rust
#[test]
fn bars_split_notes_and_beams_by_bar() {
    let lesson = &crate::builtins::all()[0];
    let out = bars(lesson, Hand::Right);
    assert_eq!(out.len(), lesson.bars as usize);
    let first = &out[0].notes[0];
    assert!(first.downbeat && !first.rest && !first.shapes.is_empty());
    let count: usize = out.iter().map(|b| b.notes.len()).sum();
    assert_eq!(count, crate::notation::elements(&lesson.right).len());
}
```

- [ ] **Step 2:** `cargo test -p tapnotes-core view` fails to compile.
- [ ] **Step 3:** Move; `draw` becomes `bars`.
- [ ] **Step 4:** `cargo test --workspace` passes; web build succeeds; web screenshot at 844x390 unchanged (notes, beams, rests, triplet "3").
- [ ] **Step 5:** Commit `Move note geometry into core`.

### Task 3: Play a finished buffer through cpal

**Files:** Modify `core/src/audio.rs` (`Engine` untouched).

**Interfaces (produces):**

```rust
pub struct Playback { /* stream, shared anchor, failed */ }
impl Playback {
    /// `make` gets the device's sample rate and returns mono samples.
    pub fn start(make: impl FnOnce(u32) -> Vec<f32>) -> Result<Playback, AudioError>;
    /// Seconds of the buffer heard at `now - age`; 0 before the first callback.
    pub fn heard_secs(&self, age: std::time::Duration) -> f64;
    pub fn duration_secs(&self) -> f64;
    pub fn failed(&self) -> bool;
}
fn fill(samples: &[f32], first: usize, out: &mut [f32], channels: usize); // silence past the end
```

The anchor is taken from `info.timestamp()` as in `Engine`, so output latency is already counted.

- [ ] **Step 1: Write failing test**

```rust
#[test]
fn fill_copies_to_every_channel_and_pads_with_silence() {
    let mut out = [9.0f32; 6];
    fill(&[0.1, 0.2], 1, &mut out, 2);
    assert_eq!(out, [0.2, 0.2, 0.0, 0.0, 0.0, 0.0]);
}
```

- [ ] **Step 2:** `cargo test -p tapnotes-core fill_copies` fails.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** `cargo test --workspace` passes.
- [ ] **Step 5:** Commit `Play a rendered buffer through cpal`.

### Task 4: The `ffi` crate

**Files:** Create `ffi/Cargo.toml`, `ffi/src/{lib.rs,session.rs,android.rs}`, `ffi/src/bin/uniffi-bindgen.rs`; modify `Cargo.toml` members. Start from `git show 1867e02~1:ffi/...` for the manifest, bindgen and `android_init` (keep the JNI name `Java_io_tapnotes_app_MainActivity_initAndroid`).

**Interfaces (produces):**

```rust
// session.rs, no audio device needed
struct Take { lesson: Option<Lesson>, bpm: f64, taps: [Vec<f64>; 2] } // lesson None = calibrating; taps are heard seconds
impl Take {
    fn frame(&self, heard_secs: f64, duration_secs: f64) -> Frame;   // Playing until heard > duration + 0.5
    fn finish(&self, manual_ms: Option<f64>) -> Frame;               // Done or Calibrated
}
// exported
enum Frame { Idle, Playing { count: Option<u32>, tick: Option<f64> }, Done { report: Report },
             Calibrated { ms: Option<f64> }, Failed }
struct Report { left: Column, right: Column, latency: String }
struct Column { lines: Vec<String>, offsets: Vec<String> }
object Shelf { new(stored: Option<String>); rows() -> Vec<Row{name,tempo,deletable}>;
    import(text) -> Result<String, FfiError>; remove(name); stored() -> String;
    bars(name, hand: u32) -> Vec<Bar>; meta(name) -> Meta{name, tempo, bar_ticks, bars} /* unknown name: first built-in */ }
object Session { new(); start(shelf, name, bpm: u32) -> bool; calibrate() -> bool; stop();
    tap(hand: u32, age_ms: i64); frame(manual_ms: Option<f64>) -> Frame }
fn current_bar(tick: Option<f64>, bpm: u32, bar_ticks: u32, bars: u32) -> u32;
fn look(place: i64) -> Look;
fn step_bpm(bpm: u32, up: bool) -> u32; fn parse_bpm(text: String) -> Option<u32>;
fn latency_label(manual_ms: Option<f64>) -> String;
```

Rules: lesson audio is `render()`; calibration audio is the same clicks buffer as `web/src/audio.rs::start_clicks` (move that builder to `core::render::calibration_clicks(sample_rate)` and use it from both). `tick` = `(heard - COUNT_IN_BEATS beats) * bpm / 60 * 12`, with **no** latency subtracted (cpal already counts output latency). Taps are stored as `heard_secs(age)`; latency = `manual_ms` or 0 with `Source::Unknown`, subtracted from taps only. `frame` returns `Done`/`Calibrated` once, then `Idle`; `Failed` stops the playback. `age_ms < 0` counts as 0; hand other than 0/1 is ignored.

- [ ] **Step 1: Write failing tests** in `session.rs` and `lib.rs`:

```rust
#[test]
fn counts_in_then_plays_then_ends() {
    let take = Take::new(Some(builtins::all()[0].clone()), 60.0);
    assert!(matches!(take.frame(0.5, 9.0), Frame::Playing { count: Some(3), tick: None }));
    assert!(matches!(take.frame(2.5, 9.0), Frame::Playing { count: Some(1), tick: None }));
    assert!(matches!(take.frame(3.0, 9.0), Frame::Playing { count: None, tick: Some(t) } if t == 0.0));
}

#[test]
fn manual_latency_is_taken_off_taps() {
    let mut take = Take::new(Some(builtins::all()[0].clone()), 60.0);
    take.tap(1, 3.080);
    let Frame::Done { report } = take.finish(Some(80.0)) else { panic!() };
    assert_eq!(report.right.offsets[0], "0");
}

#[test]
fn shelf_survives_junk() {
    let shelf = Shelf::new(Some("not json".into()));
    assert!(shelf.import("{".into()).is_err());
    assert_eq!(shelf.meta("gone".into()).name, shelf.rows()[0].name);
    assert!(shelf.stored().contains("not json"));
}

#[test]
fn idle_session_ignores_taps_and_stop() {
    let s = Session::new();
    s.tap(0, -5);
    s.tap(7, 0);
    s.stop();
    assert!(matches!(s.frame(None), Frame::Idle));
}
```

- [ ] **Step 2:** `cargo test -p tapnotes-ffi` fails.
- [ ] **Step 3:** Implement. `Shelf` and `Session` hold their state behind a `Mutex`.
- [ ] **Step 4:** `cargo test --workspace` passes; web build succeeds.
- [ ] **Step 5:** Commit `Add the ffi crate for the Android app`.

### Task 5: Android project that draws the two halves

**Files:** Restore from `1867e02~1`: `android/` Gradle wrapper, settings, `libs.versions.toml`, `app/build.gradle.kts`, `res/`, keep rules; `scripts/build-android.ps1`; the Android lines of `.gitignore`. Not restored: `MainActivity.kt`, `TapStats*`, old tests. Create `app/src/main/java/io/tapnotes/app/{MainActivity.kt,AppState.kt,Zones.kt}`.

**Interfaces:**
- `AppState(context)`: Compose state `lesson`, `bpm`, `manualMs`, holding `Shelf`; reads and writes `SharedPreferences` under the storage keys.
- `@Composable Zones(state, tick: Double?, onTap: (hand: Int, eventTimeMs: Long) -> Unit)`.

Decisions: two equal halves with the zone colors, edge to edge; note canvas keeps the `WIDTH` x `VIEW` aspect (`xMidYMid meet`); paths via `PathParser`, even-odd; each bar is offset `look(n - current).y - ROW/2` with that opacity, animated by `animateFloatAsState(tween(500))`, which follows the system animator scale. Manifest: no `screenOrientation`; `android:configChanges="orientation|screenSize|screenLayout|smallestScreenSize|keyboardHidden|density|uiMode"`. Light theme only.

- [ ] **Step 1:** Restore and write the files.
- [ ] **Step 2:** `powershell -ExecutionPolicy Bypass -File scripts/build-android.ps1 -Emulator`, then `android/gradlew.bat -p android assembleDebug`. Expected: `BUILD SUCCESSFUL`. If Java is missing, set `JAVA_HOME` to Android Studio's `jbr` for that call.
- [ ] **Step 3:** Install on an emulator, screenshot landscape and portrait. Expected: matches the web at the same sizes (colors, note shapes, row spacing).
- [ ] **Step 4:** Commit `Draw the lesson in a Compose app`.

### Task 6: Play, tap, stop, results, calibration

**Files:** Create `Screens.kt` (start hint, count, results, calibration overlays); modify `MainActivity.kt`, `AppState.kt`, `Zones.kt`.

Decisions:
- Idle: a faint ▶ in a 128 dp circle at the screen centre; tapping it starts. No run button.
- Running: no centre target; zones take the whole screen.
- Touch: `pointerInput` + `awaitPointerEventScope`, every pointer with `changedToDown()` calls `tap(hand, SystemClock.uptimeMillis() - change.uptimeMillis)`.
- One `withFrameNanos` loop while running polls `session.frame(manualMs)`.
- `BackHandler`: running or calibrating → stop; results or calibration dialog → close; otherwise system default.
- `ON_STOP` of the lifecycle → stop.
- `Frame.Failed` or `start() == false` → "Không phát được âm thanh".
- Results and calibration texts and buttons as in `web/src/app.rs` and `results.rs`; "Đóng" ignores presses in the first 500 ms.
- Highlight: a note with `start <= tick < end` and not a rest is `#0A64E0`, or `#7C3AED` when `downbeat`.

- [ ] **Step 1:** Implement.
- [ ] **Step 2:** Build as in Task 5; on the emulator: tap centre, see 3-2-1, bars scroll, results appear; Back during count-in stops with no result; switch app during play stops; calibration with no taps shows "Chưa đo được, hãy gõ đúng theo từng tiếng click".
- [ ] **Step 3:** Commit `Play and score a lesson on Android`.

### Task 7: Menu

**Files:** Create `Drawer.kt`; modify `MainActivity.kt`, `AppState.kt`, `README.md` (how to build and install), `docs/design-system.md` (replace the deleted Android screen notes).

Decisions: same content, order and strings as `web/src/drawer.rs`. Menu button top left; opening stops a run; Back and scrim close it. Delete asks `Xoá bài "{name}"?`. "Thêm bài" uses `OpenDocument` with `*/*`; files over 1 MB and unreadable ones show "Không đọc được file"; import errors show the `FfiError` message. A failed preference commit shows "Không lưu được bài trên máy này". Changing lesson or BPM clears results.

- [ ] **Step 1:** Implement.
- [ ] **Step 2:** Build; on the emulator: change BPM, pick a lesson, import a valid and a broken `.tapnotes`, delete, kill and reopen the app. Expected: choices and imported lesson survive; broken file only shows an error.
- [ ] **Step 3:** `cargo test --workspace` and the web build pass.
- [ ] **Step 4:** Commit `Add the menu to the Android app`.

## Not verifiable here

Real phone: two-hand tapping, measured latency, sound, headphone unplug.
