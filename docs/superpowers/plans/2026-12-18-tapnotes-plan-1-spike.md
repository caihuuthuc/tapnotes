# TapNotes kế hoạch 1: nền móng và bản thử trên điện thoại

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Dựng repo, lõi đồng hồ và âm thanh bằng Rust, cầu nối UniFFI và một màn hình Android tối thiểu, để đo trên điện thoại thật xem tiếng, hình và lần chạm có khớp nhau không.

**Architecture:** `core` giữ toán thời gian (thuần, có test) và bộ máy âm thanh `cpal` lấy số mẫu đã phát làm đồng hồ. `ffi` bọc `core` thành `Metronome` cho Kotlin. `android` là một Activity Compose: metronome, vòng tròn nháy theo phách, vùng chạm hiện độ lệch.

**Tech Stack:** Rust 1.99 (edition 2024), `cpal` 0.18, `uniffi` 0.33, `cargo-ndk` 4.1; Android Studio, Kotlin, Jetpack Compose, minSdk 26.

**Spec:** `docs/superpowers/specs/2026-12-16-tapnotes-design.md` (mục 9, "Thứ tự làm" bước 1).

Kế hoạch này kết thúc ở **điểm dừng**: bạn xác nhận kết quả đo trên điện thoại. Kế hoạch 2 (bài học, màn hình Tập, chấm điểm, SQLite, soạn bài) được lập sau, dựa trên kết quả đó.

## Global Constraints

- Repo: `D:\GitHub\tapnotes`. Workspace Cargo gồm `core` (package `tapnotes-core`) và `ffi` (package `tapnotes-ffi`). `desktop` chưa làm trong kế hoạch này.
- Code, tên biến, comment, commit message bằng tiếng Anh. Chữ trên màn hình bằng tiếng Việt.
- `TICKS_PER_QUARTER = 12`. Tempo kẹp trong 40–200 BPM, tính theo nốt đen.
- `core` không ghi log và không phụ thuộc `applog`.
- Android: package `io.tapnotes.app`, minSdk 26 (AAudio cần API 26), ABI `arm64-v8a` cho điện thoại; `x86_64` chỉ khi dùng máy ảo.
- Không thêm dependency ngoài danh sách trong từng task.

## Review Focus

1. **App bị đưa xuống nền khi đang chạy** → tiếng phải dừng, không kêu tiếp sau màn hình khóa. Kiểm tra tay ở Task 5, bước 6.
2. **Chạm khi metronome đang dừng** → bỏ qua, không crash. Test `tap_while_stopped_is_nan` ở Task 3.
3. **Đổi tempo khi đang chạy** → vị trí phách không nhảy. Test `set_bpm_keeps_position` ở Task 1.
4. **Bấm Chạy hai lần liền** → chỉ một luồng tiếng, không hai metronome chồng nhau. Test `start_twice_keeps_one_engine` ở Task 3 (bỏ qua khi máy không có thiết bị âm thanh), kiểm tra tay ở Task 5.
5. **Hai ngón chạm cùng lúc** → tính hai lần chạm. Kiểm tra tay ở Task 5, bước 5.

---

### Task 1: Repo, workspace và đồng hồ thuần

**Files:**
- Create: `.gitignore`, `Cargo.toml` (workspace), `core/Cargo.toml`, `core/src/lib.rs`, `core/src/clock.rs`

**Interfaces:**
- Produces, trong `tapnotes_core::clock`:
  - `pub const TICKS_PER_QUARTER: u32 = 12;`
  - `pub const MIN_BPM: f64 = 40.0; pub const MAX_BPM: f64 = 200.0;`
  - `pub struct Transport` (Clone, Debug), với các hàm:
    - `pub fn new(bpm: f64, start_secs: f64) -> Transport`: tick 0 nằm ở `start_secs`, bpm được kẹp.
    - `pub fn bpm(&self) -> f64`
    - `pub fn tick_at(&self, secs: f64) -> f64`
    - `pub fn secs_at(&self, tick: f64) -> f64`
    - `pub fn set_bpm(&mut self, bpm: f64, at_secs: f64)`: giữ nguyên `tick_at(at_secs)`, bpm được kẹp.
  - `pub fn offset_to_grid_ms(tick: f64, grid_ticks: u32, bpm: f64) -> f64`: độ lệch có dấu tới điểm lưới gần nhất, tính bằng ms; âm là sớm.
- "secs" luôn là thời gian của luồng âm thanh: số mẫu đã phát chia cho sample rate.

- [ ] **Step 1: Tạo repo**

```powershell
cd D:\GitHub\tapnotes; git init -b main
```
`.gitignore` gồm `/target`, `android/.gradle`, `android/build`, `android/app/build`, `android/local.properties`, `android/app/src/main/jniLibs`, `*.jks`, `*.keystore`. Workspace `Cargo.toml`: `[workspace] resolver = "3"`, `members = ["core"]`. Package `tapnotes-core` dùng edition 2024 và chưa có dependency nào.

- [ ] **Step 2: Viết test hỏng trong `core/src/clock.rs`**

```rust
#[cfg(test)]
mod tests {
    use super::*;
    const E: f64 = 1e-9;

    #[test]
    fn tick_zero_at_start() {
        assert!((Transport::new(120.0, 2.0).tick_at(2.0)).abs() < E);
    }
    #[test]
    fn quarter_is_twelve_ticks() {
        let t = Transport::new(120.0, 0.0);
        assert!((t.tick_at(0.5) - 12.0).abs() < E);
        assert!((t.secs_at(24.0) - 1.0).abs() < E);
    }
    #[test]
    fn set_bpm_keeps_position() {
        let mut t = Transport::new(60.0, 0.0);
        t.set_bpm(120.0, 1.0);
        assert!((t.tick_at(1.0) - 12.0).abs() < E);
        assert!((t.tick_at(1.5) - 24.0).abs() < E);
        assert!((t.secs_at(24.0) - 1.5).abs() < E);
    }
    #[test]
    fn bpm_is_clamped() {
        assert_eq!(Transport::new(300.0, 0.0).bpm(), 200.0);
        let mut t = Transport::new(10.0, 0.0);
        assert_eq!(t.bpm(), 40.0);
        t.set_bpm(500.0, 0.0);
        assert_eq!(t.bpm(), 200.0);
    }
    #[test]
    fn offset_sign_and_size() {
        // 60 BPM: one tick = 1000/12 ms, so 0.6 tick = 50 ms.
        assert!((offset_to_grid_ms(12.6, 12, 60.0) - 50.0).abs() < 1e-6);
        assert!((offset_to_grid_ms(11.4, 12, 60.0) + 50.0).abs() < 1e-6);
        assert!(offset_to_grid_ms(24.0, 12, 60.0).abs() < 1e-6);
    }
}
```

- [ ] **Step 3: Chạy để thấy test hỏng**

Run: `cargo test -p tapnotes-core`
Expected: lỗi biên dịch, `Transport` chưa được định nghĩa.

- [ ] **Step 4: Viết `Transport` và `offset_to_grid_ms`**

Lưu một điểm neo `(anchor_secs, anchor_tick)` cùng bpm. `set_bpm` dời điểm neo về `at_secs` rồi mới đổi bpm. `lib.rs` khai báo `pub mod clock;`.

- [ ] **Step 5: Chạy để thấy test qua**

Run: `cargo test -p tapnotes-core`
Expected: 5 passed.

- [ ] **Step 6: Commit**

```powershell
git add .gitignore Cargo.toml Cargo.lock core docs; git commit -m "Add workspace and transport clock"
```

### Task 2: Lịch phách, tiếng click và bộ máy âm thanh

**Files:**
- Create: `core/src/schedule.rs`, `core/src/synth.rs`, `core/src/audio.rs`, `core/examples/metronome.rs`
- Modify: `core/Cargo.toml` (thêm `cpal = "0.18"`), `core/src/lib.rs`

**Interfaces:**
- Consumes: `Transport`, `TICKS_PER_QUARTER` từ Task 1.
- Produces:
  - `tapnotes_core::schedule::click_frames(t: &Transport, sample_rate: u32, first_frame: u64, frame_count: u32) -> Vec<(u64, u64)>`: mỗi cặp là (frame bắt đầu, số thứ tự phách) cho các phách bắt đầu trong `[first_frame, first_frame + frame_count)`. Phách là bội của `TICKS_PER_QUARTER`, chỉ tính tick ≥ 0.
  - `tapnotes_core::synth::click(accent: bool, sample_rate: u32) -> Vec<f32>`: sóng sine tắt dần dài 30 ms; 1500 Hz khi `accent`, 1000 Hz khi không; biên độ đỉnh ≤ 0.8.
  - `tapnotes_core::audio::Engine` với:
    - `pub fn start(bpm: f64) -> Result<Engine, AudioError>`: phách 0 vang sau 0.2 s.
    - `pub fn set_bpm(&self, bpm: f64)`
    - `pub fn bpm(&self) -> f64`
    - `pub fn now_tick(&self) -> f64`: tick đang được nghe lúc này.
    - `pub fn tick_at_host(&self, host: std::time::Instant) -> f64`
    - `pub fn output_latency(&self) -> std::time::Duration`
    - `pub fn failed(&self) -> bool`: true khi luồng tiếng báo lỗi, ví dụ thiết bị bị rút.
  - `pub enum AudioError { NoDevice, Open(String) }` có `Display` và `std::error::Error`.
  - Dừng tiếng bằng cách drop `Engine`.
- Phách 0, 4, 8… (tức phách 1 của ô 4/4) dùng click có `accent`.

- [ ] **Step 1: Viết test hỏng cho `schedule` và `synth`**

```rust
// schedule.rs
#[test]
fn clicks_on_each_beat() {
    let t = Transport::new(120.0, 0.0); // a beat every 0.5 s = 24000 frames at 48 kHz
    assert_eq!(click_frames(&t, 48_000, 0, 48_001), vec![(0, 0), (24_000, 1), (48_000, 2)]);
    assert_eq!(click_frames(&t, 48_000, 23_990, 20), vec![(24_000, 1)]);
    assert!(click_frames(&t, 48_000, 23_990, 10).is_empty()); // end is exclusive
}
#[test]
fn no_clicks_before_start() {
    let t = Transport::new(120.0, 1.0);
    assert!(click_frames(&t, 48_000, 0, 48_000).is_empty());
    assert_eq!(click_frames(&t, 48_000, 48_000, 1), vec![(48_000, 0)]);
}
#[test]
fn follows_tempo_change() {
    let mut t = Transport::new(60.0, 0.0);
    t.set_bpm(120.0, 1.0); // beat 1 at 1.0 s, beat 2 at 1.5 s
    assert_eq!(click_frames(&t, 48_000, 48_000, 24_001), vec![(48_000, 1), (72_000, 2)]);
}

// synth.rs
#[test]
fn click_shape() {
    let c = click(true, 48_000);
    assert_eq!(c.len(), 1_440);
    assert!(c.iter().all(|s| s.abs() <= 0.8));
    assert!(c[c.len() - 1].abs() < 0.01);
}
```

- [ ] **Step 2: Chạy để thấy test hỏng**

Run: `cargo test -p tapnotes-core`
Expected: lỗi biên dịch, `click_frames` và `click` chưa có.

- [ ] **Step 3: Viết `click_frames` và `click`**

`click_frames` đổi hai đầu khoảng frame sang tick bằng `Transport::tick_at`, duyệt các bội của 12 trong khoảng, đổi ngược sang frame bằng `secs_at` và làm tròn. Bỏ các frame nằm ngoài khoảng do làm tròn.

- [ ] **Step 4: Chạy để thấy test qua**

Run: `cargo test -p tapnotes-core`
Expected: 9 passed.

- [ ] **Step 5: Viết `Engine` trong `core/src/audio.rs`**

Mở thiết bị mặc định, định dạng f32, số kênh theo cấu hình mặc định của thiết bị, cùng một tín hiệu cho mọi kênh. Phần dùng chung giữa luồng chính và callback:

```rust
struct Shared {
    transport: Mutex<Transport>,  // locked briefly by both sides
    anchor: Mutex<Option<Anchor>>, // written by the callback
    frames: AtomicU64,             // frames rendered so far
    failed: AtomicBool,
}
struct Anchor { host: Instant, stream_secs: f64, latency: Duration }
```

Mỗi lần callback chạy:
1. Ghi `Anchor { host: Instant::now() + latency, stream_secs: frames / sr, latency }`, trong đó `latency = info.timestamp().playback.duration_since(&info.timestamp().callback)`. Nếu không tính được thì `latency = 0`.
2. Gọi `click_frames` cho khối này, trộn các click vào, kể cả đuôi của click bắt đầu ở khối trước.
3. Cộng số frame vào `frames`.

Các hàm đọc:
- `tick_at_host(h) = transport.tick_at(anchor.stream_secs + (h - anchor.host))`, chấp nhận khoảng chênh âm.
- `now_tick() = tick_at_host(Instant::now())`.

Error callback đặt `failed`. `start` tạo `Transport::new(bpm, 0.2)`.

- [ ] **Step 6: Viết ví dụ và nghe thử trên Windows**

`core/examples/metronome.rs`: chạy 100 BPM trong 4 giây, mỗi 500 ms in `now_tick` và `output_latency`; sau đó đổi sang 140 BPM và chạy thêm 4 giây.

Run: `cargo run -p tapnotes-core --example metronome`
Expected: nghe click đều, phách 1 cao hơn; tiếng nhanh lên khi đổi tempo mà không bị hẫng; `now_tick` tăng khoảng 10 tick mỗi 500 ms ở 100 BPM và 14 tick ở 140 BPM.

- [ ] **Step 7: Commit**

```powershell
git add core; git commit -m "Add click schedule, synth and cpal engine"
```

### Task 3: Cầu nối UniFFI

**Files:**
- Create: `ffi/Cargo.toml`, `ffi/src/lib.rs`, `ffi/src/bin/uniffi-bindgen.rs`
- Modify: workspace `Cargo.toml` (`members = ["core", "ffi"]`)

**Interfaces:**
- Consumes: `Engine`, `AudioError`, `offset_to_grid_ms`, `TICKS_PER_QUARTER`.
- Produces: lớp Kotlin `uniffi.tapnotes_ffi.Metronome`:
  - `#[uniffi::constructor] pub fn new() -> Arc<Metronome>`
  - `pub fn start(&self, bpm: f64) -> Result<(), FfiError>`: drop engine cũ trước khi mở cái mới.
  - `pub fn stop(&self)`
  - `pub fn set_bpm(&self, bpm: f64)`
  - `pub fn now_tick(&self) -> f64`: trả `-1.0` khi đang dừng.
  - `pub fn tap_offset_ms(&self, age_ms: i64) -> f64`: lần chạm xảy ra trước lúc gọi `age_ms` ms; trả độ lệch có dấu tới phách gần nhất, và `NaN` khi đang dừng.
  - `pub fn output_latency_ms(&self) -> f64`
  - `pub fn failed(&self) -> bool`
  - `#[derive(Debug, uniffi::Error)] pub enum FfiError { Audio { message: String } }`, kèm `Display` và `std::error::Error` viết tay.
- Thời điểm chạm (**quyết định của kế hoạch**): Kotlin không gửi timestamp tuyệt đối, mà gửi "tuổi" của lần chạm, tức `SystemClock.uptimeMillis() - change.uptimeMillis`. `core` lấy `Instant::now() - age` rồi gọi `tick_at_host`. Như vậy không cần giả định hai đồng hồ Kotlin và Rust có cùng gốc, và vẫn bỏ được độ trễ xử lý. Độ phân giải 1 ms, quá đủ so với ngưỡng 40 ms.
- `ffi/Cargo.toml`: `[lib] crate-type = ["cdylib", "lib"]`, `name = "tapnotes_ffi"`; `uniffi = { version = "0.33", features = ["cli"] }`; `tapnotes-core = { path = "../core" }`. File `uniffi-bindgen.rs` chỉ gọi `uniffi::uniffi_bindgen_main()`.

- [ ] **Step 1: Viết test hỏng trong `ffi/src/lib.rs`**

```rust
#[test]
fn tap_while_stopped_is_nan() {
    let m = Metronome::new();
    assert!(m.tap_offset_ms(0).is_nan());
    assert_eq!(m.now_tick(), -1.0);
    m.stop(); // stopping twice is fine
}
#[test]
fn start_twice_keeps_one_engine() {
    let m = Metronome::new();
    if m.start(100.0).is_err() { return; } // no audio device on this machine
    m.start(120.0).unwrap();
    assert!(m.now_tick() > -1.0);
    m.stop();
    assert_eq!(m.now_tick(), -1.0);
}
```

- [ ] **Step 2: Chạy để thấy test hỏng**

Run: `cargo test -p tapnotes-ffi`
Expected: lỗi biên dịch, `Metronome` chưa có.

- [ ] **Step 3: Viết `Metronome`**

Giữ engine trong `Mutex<Option<Engine>>`. Gọi `uniffi::setup_scaffolding!();`.

- [ ] **Step 4: Chạy để thấy test qua và sinh code Kotlin thử**

Run: `cargo test -p tapnotes-ffi`
Expected: 2 passed.

Run: `cargo build -p tapnotes-ffi; cargo run -p tapnotes-ffi --bin uniffi-bindgen -- generate --library target/debug/tapnotes_ffi.dll --language kotlin --out-dir target/kotlin-check`
Expected: có file `target/kotlin-check/uniffi/tapnotes_ffi/tapnotes_ffi.kt`, trong đó có `class Metronome`.

- [ ] **Step 5: Commit**

```powershell
git add Cargo.toml Cargo.lock ffi; git commit -m "Add UniFFI wrapper for the metronome"
```

### Task 4: Công cụ Android, dự án Android và script build

**Files:**
- Create: `android/` (từ mẫu của Android Studio), `scripts/build-android.ps1`
- Modify: `android/app/build.gradle.kts`, `android/app/src/main/AndroidManifest.xml`

**Interfaces:**
- Consumes: crate `tapnotes-ffi` và binary `uniffi-bindgen` từ Task 3.
- Produces:
  - `scripts/build-android.ps1`: build `libtapnotes_ffi.so` vào `android/app/src/main/jniLibs/arm64-v8a/`, sinh Kotlin vào `android/app/src/main/java/`. Tham số `-Emulator` thêm ABI `x86_64`.
  - Code Kotlin dùng `uniffi.tapnotes_ffi.Metronome`.

- [ ] **Step 1 (bạn làm trong Android Studio): cài NDK**

Mở Settings → Languages & Frameworks → Android SDK → tab SDK Tools. Chọn **NDK (Side by side)** và **Android SDK Command-line Tools (latest)**, rồi bấm Apply.

- [ ] **Step 2: Cài Rust target và `cargo-ndk`**

```powershell
rustup target add aarch64-linux-android x86_64-linux-android; cargo install cargo-ndk --version ^4
```
Đặt `ANDROID_NDK_HOME` trỏ tới thư mục NDK vừa cài, cho phiên shell hiện tại và cho script.

Expected: `cargo ndk --version` in ra phiên bản 4.x.

- [ ] **Step 3 (bạn làm trong Android Studio): tạo dự án**

New Project → **Empty Activity** (Compose). Điền:
- Name: `TapNotes`
- Package: `io.tapnotes.app`
- Save location: `D:\GitHub\tapnotes\android`
- Language: Kotlin
- Minimum SDK: API 26
- Build configuration language: Kotlin DSL

- [ ] **Step 4: Nối thư viện Rust vào dự án**

- `app/build.gradle.kts`: thêm `implementation("net.java.dev.jna:jna:<bản 5.x mới nhất trên Maven Central>@aar")`. Trong `defaultConfig`, thêm `ndk { abiFilters += listOf("arm64-v8a", "x86_64") }`.
- Manifest, trong activity: `android:screenOrientation="sensorLandscape"`.
- `scripts/build-android.ps1` chạy hai lệnh:
  - `cargo ndk -t arm64-v8a [-t x86_64] -o android/app/src/main/jniLibs build -p tapnotes-ffi --release`
  - `cargo run -p tapnotes-ffi --bin uniffi-bindgen -- generate --library target/aarch64-linux-android/release/libtapnotes_ffi.so --language kotlin --out-dir android/app/src/main/java`

  Dừng ngay khi một lệnh lỗi.

- [ ] **Step 5: Build thử**

Run: `powershell -ExecutionPolicy Bypass -File scripts/build-android.ps1; cd android; .\gradlew.bat assembleDebug`
Expected: `BUILD SUCCESSFUL`, và file `app/build/outputs/apk/debug/app-debug.apk` có chứa `lib/arm64-v8a/libtapnotes_ffi.so` (kiểm tra bằng `unzip -l`).

Nếu build Rust cho Android lỗi (ví dụ link `aaudio`): dừng lại, báo nguyên văn dòng lỗi đầu tiên cho người dùng, không đoán cách sửa. Cách sửa được chọn thì ghi vào cuối kế hoạch này.

- [ ] **Step 6: Commit**

Code Kotlin sinh tự động và `jniLibs` không đưa vào git: thêm `android/app/src/main/java/uniffi/` vào `.gitignore`.
```powershell
git add .gitignore android scripts; git commit -m "Add Android project and Rust build script"
```

### Task 5: Màn hình thử trên Android và điểm dừng

**Files:**
- Modify: `android/app/src/main/java/io/tapnotes/app/MainActivity.kt`

**Interfaces:**
- Consumes: `Metronome` (Task 3).

Màn hình, nằm ngang:
```
 Tempo [–] 80 [+]   [▶ Chạy]        Trễ ra loa: 23 ms
 ┌────────────────────────────────────────────────────┐
 │                       ●  (nháy theo phách)         │
 │  Lần cuối: +12 ms   Trung bình 16 lần: +9 ms        │
 │  Độ lệch chuẩn: 7 ms   Số lần chạm: 37              │
 │            (chạm bất kỳ đâu trong khung này)        │
 └────────────────────────────────────────────────────┘
```

- [ ] **Step 1: Điều khiển**

Tempo: nút −/+, bước 5, trong khoảng 40–200, mặc định 80; đang chạy mà đổi thì gọi `setBpm`. Nút Chạy/Dừng gọi `start`/`stop`. Nếu `start` ném `FfiException`, hiện nội dung lỗi. Khi đang chạy, giữ màn hình sáng bằng `FLAG_KEEP_SCREEN_ON`.

- [ ] **Step 2: Vòng tròn nháy**

Trong `LaunchedEffect(running)`, lặp `withFrameNanos`. Mỗi khung hình đọc `nowTick()`. Vòng tròn sáng trong 100 ms đầu của mỗi phách, tức khi `tick >= 0 && tick % 12 < bpm * 0.02`. Phách 1 của ô 4/4 (`(tick / 12).toInt() % 4 == 0`) sáng màu khác. Nếu `failed()` trả true thì dừng và hiện "Mất thiết bị âm thanh".

- [ ] **Step 3: Vùng chạm**

Dùng `pointerInput` với `awaitPointerEventScope`. Với mỗi `change` có `pressed && !previousPressed`:
- `age = SystemClock.uptimeMillis() - change.uptimeMillis`
- `off = tapOffsetMs(age)`
- Nếu `off` không phải NaN thì thêm vào danh sách 16 giá trị gần nhất.

Hiện lần cuối, trung bình, độ lệch chuẩn, tổng số lần chạm. Gọi `change.consume()` để màn hình không cuộn.

- [ ] **Step 4: Dừng khi xuống nền**

Khi Lifecycle tới `ON_STOP`, gọi `stop()` và đặt `running = false`.

- [ ] **Step 5: Chạy trên điện thoại và tự kiểm tra**

Bật "Gỡ lỗi USB" trên điện thoại rồi cắm cáp.

Run: `adb devices` rồi `powershell -ExecutionPolicy Bypass -File scripts/build-android.ps1; cd android; .\gradlew.bat installDebug`
Expected: app mở được, có tiếng, vòng tròn nháy. Chạm hai ngón cùng lúc thì số lần chạm tăng 2.

- [ ] **Step 6: Kiểm tra xuống nền**

Bấm Chạy, rồi bấm nút Home. Expected: tiếng tắt ngay. Mở lại app thì trạng thái là Dừng.

- [ ] **Step 7: Điểm dừng, bạn xác nhận**

Ở 80 BPM, chạm theo tiếng click 32 lần, rồi báo lại ba con số và một nhận xét:

| Đo | Đạt khi |
|---|---|
| Độ lệch chuẩn | ≤ 15 ms (chạm đều thì số đo cũng đều) |
| Trung bình | Bất kỳ giá trị nào ổn định giữa các lần thử; đây chính là độ trễ sẽ bù ở kế hoạch 2 |
| Trễ ra loa | Ghi lại để so |
| Vòng tròn so với tiếng | Mắt thấy nháy cùng lúc với tiếng |

Đạt thì commit và lập kế hoạch 2. Không đạt thì quay lại brainstorm với số liệu đo được, trước khi viết thêm code.

```powershell
git add android/app/src/main/java/io/tapnotes/app; git commit -m "Add Android timing spike screen"
```
