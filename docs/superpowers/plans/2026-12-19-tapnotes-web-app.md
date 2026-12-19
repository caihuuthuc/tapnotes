# TapNotes kế hoạch 3: app web Leptos

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** App web tĩnh: nhập bài `.tapnotes`, tập nhịp hai tay, chấm độ lệch bằng ms, chạy offline.

**Architecture:** `core` thêm module `tap` (ghép lần gõ với nốt, thuần, có test). `web/` thành app Leptos CSR build bằng `trunk`; logic thuần (đổi giờ, chọn độ trễ, thư viện bài, bố trí nốt) tách khỏi component để `cargo test` chạy được trên máy, phần DOM và âm thanh thử bằng tay.

**Tech Stack:** Rust edition 2024, `leptos` 0.8 (`csr`), `trunk` 0.22.2, `web-sys`, `js-sys`, `wasm-bindgen` 0.2, `wasm-bindgen-futures`, `console_error_panic_hook`, `tapnotes-core` (`default-features = false`).

**Spec:** `docs/superpowers/specs/2026-12-18-web-app-leptos-design.md`

## Global Constraints

- Code, tên, comment, commit message bằng tiếng Anh. Chữ trên màn hình bằng tiếng Việt.
- `leptos` **0.8.x**, không dùng 0.9 rc.
- BPM 40–200, số nguyên. `TICKS_PER_QUARTER = 12`. Đếm ngược 3 phách.
- Không server, không tài khoản, không lịch sử điểm, không soạn bài trên web, không Wake Lock. Không đụng `android/`, `ffi/`, `desktop/`.
- Độ lệch âm là sớm, dương là trễ.
- Không bao giờ giấu độ tin cậy của số ms (chuỗi chữ ở Task 5).
- Key `localStorage` có tiền tố `tapnotes.` (GitHub Pages dùng chung origin giữa các project).
- Hosting chưa chốt: mọi đường dẫn tương đối (`public_url = "./"`).
- **Trước Task 1:** `web/`, `server/` đang untracked và cây làm việc có nhiều thay đổi chưa commit. Hỏi người dùng để commit hiện trạng trước; nếu không, việc xoá `server/` và `web/main.js` ở Task 2 không lấy lại được. Mỗi task chỉ `git add` file của nó.

## Chỗ kế hoạch quyết khác hoặc thêm so với spec

1. **Đổi giờ không dùng `getOutputTimestamp`.** `contextTime` của nó đã trừ sẵn độ trễ phát, nên trừ thêm `outputLatency` như spec ghi sẽ trừ hai lần. Thay bằng: lấy trung vị của `currentTime - performance.now()/1000` qua các khung hình, rồi trừ đúng một độ trễ (tay, hoặc tự động, hoặc 0). Cách này chạy giống nhau trên Safari, không cần nhánh dự phòng.
2. `web` là crate **bin** (`src/main.rs`) như mẫu chuẩn của Leptos, không phải `cdylib`.
3. Bấm Chạy phát cả nốt lẫn click, như `web/` hiện tại.
4. Chọn bài thì BPM đặt theo tempo của bài.
5. Các ô nhịp xếp chồng, mỗi ô một hàng ngang, co vừa màn hình, không cuộn.
6. Bấm Dừng, ẩn tab, hoặc mở ngăn điều hướng khi đang chạy thì huỷ lượt đó, không hiện kết quả.
7. Kết quả hiện cả trung bình độ lệch tuyệt đối và xu hướng (trung bình có dấu), vì chỉ trung bình có dấu thì sớm và trễ triệt tiêu nhau.

## Review Focus

1. Trình duyệt không báo `outputLatency` hoặc báo `0` → phải ghi "chưa hiệu chỉnh", không được coi là 0 ms đáng tin. (Test ở Task 5.)
2. Gõ theo lúc đếm ngược → không tính là gõ thừa. (Test ở Task 5.)
3. Dữ liệu bài trong `localStorage` hỏng hoặc từ phiên bản mới hơn → app vẫn mở, bản ghi đó không bị xoá; hết hạn mức thì báo lỗi. (Test ở Task 2.)
4. Một tay toàn dấu lặng → không có `NaN`, gõ vào tay đó tính là thừa. (Test ở Task 1.)
5. Hiệu chỉnh mà gõ quá ít → không lưu giá trị nào. (Test ở Task 6.)

---

### Task 1: Ghép lần gõ với nốt (`core::tap`)

**Files:**
- Create: `core/src/tap.rs` (kèm `#[cfg(test)] mod tests`)
- Modify: `core/src/lib.rs` (thêm `pub mod tap;`)

**Interfaces:**
- Produces:
  - `pub fn match_taps(notes_ms: &[f64], taps_ms: &[f64], max_window_ms: f64) -> HandResult` — `notes_ms` tăng dần, không gồm dấu lặng.
  - `pub struct HandResult { pub offsets_ms: Vec<Option<f64>>, pub extra: usize }` — `offsets_ms[i]` là của `notes_ms[i]`; `None` là bỏ.
  - `HandResult::missed(&self) -> usize`, `mean_abs_ms(&self) -> Option<f64>`, `bias_ms(&self) -> Option<f64>`
  - `pub fn median(values: &[f64]) -> Option<f64>`

- [ ] **Step 1: Viết test**

```rust
#[test]
fn early_is_negative_and_late_is_positive() {
    let r = match_taps(&[0.0, 1000.0], &[-30.0, 1040.0], 250.0);
    assert_eq!(r.offsets_ms, vec![Some(-30.0), Some(40.0)]);
    assert_eq!((r.extra, r.missed()), (0, 0));
    assert_eq!(r.mean_abs_ms(), Some(35.0));
    assert_eq!(r.bias_ms(), Some(5.0));
}

#[test]
fn window_is_half_the_gap_to_the_neighbor() {
    // Notes 200 ms apart: a tap 120 ms after the first belongs to the second.
    let r = match_taps(&[0.0, 200.0], &[120.0], 250.0);
    assert_eq!(r.offsets_ms, vec![None, Some(-80.0)]);
}

#[test]
fn nearest_tap_wins_and_the_rest_are_extra() {
    let r = match_taps(&[1000.0], &[900.0, 1010.0, 1400.0], 250.0);
    assert_eq!(r.offsets_ms, vec![Some(10.0)]);
    assert_eq!(r.extra, 2);
}

#[test]
fn hand_with_no_notes() {
    let r = match_taps(&[], &[5.0], 250.0);
    assert_eq!((r.extra, r.mean_abs_ms(), r.bias_ms()), (1, None, None));
}

#[test]
fn medians() {
    assert_eq!(median(&[]), None);
    assert_eq!(median(&[3.0, 1.0, 2.0]), Some(2.0));
    assert_eq!(median(&[4.0, 1.0, 2.0, 3.0]), Some(2.5));
}
```

- [ ] **Step 2:** `cargo test -p tapnotes-core tap` → FAIL (chưa có hàm).
- [ ] **Step 3: Cài đặt.** Cửa sổ của nốt `i` là `[t - before, t + after)`, `before = min((t - prev)/2, max_window_ms)`, `after = min((next - t)/2, max_window_ms)`; đầu và cuối dãy dùng `max_window_ms`. Các cửa sổ không chồng nhau, nên mỗi nốt lấy lần gõ gần nhất trong cửa sổ của nó; `extra = taps - số nốt ghép được`.
- [ ] **Step 4:** `cargo test -p tapnotes-core` → PASS.
- [ ] **Step 5:** `git add core/src/tap.rs core/src/lib.rs && git commit -m "Add tap-to-note matching to core"`

---

### Task 2: Khung app Leptos và thư viện bài

**Files:**
- Modify: `web/Cargo.toml`, `web/index.html`, `web/style.css`, `Cargo.toml` (bỏ member `server`), `.gitignore` (`/web/pkg` → `/web/dist`), `scripts/build-web.ps1`
- Create: `web/Trunk.toml`, `web/src/main.rs`, `web/src/app.rs`, `web/src/audio.rs`, `web/src/library.rs`
- Delete: `web/src/lib.rs`, `web/main.js`, `web/pkg/`, `server/`

**Interfaces:**
- Produces:
  - `audio::COUNT_IN_BEATS: u32 = 3`, `audio::render(lesson: &Lesson, bpm: f64, sample_rate: u32) -> Vec<f32>` (chuyển nguyên từ `lib.rs`, chỉ đổi tham số `index` thành `lesson`)
  - `library::Library { pub builtins: Vec<Lesson>, pub imported: Vec<Lesson>, stored: Vec<String> }` (`Clone`)
  - `Library::load(stored_json: Option<&str>) -> Library` — `stored_json` là mảng JSON các chuỗi file `.tapnotes`
  - `Library::import(&mut self, file_text: &str) -> Result<String, FileError>` — trả tên đã lưu
  - `Library::remove(&mut self, name: &str)`, `find(&self, name: &str) -> Option<&Lesson>`, `to_stored(&self) -> String`
  - `library::step_bpm(bpm: u32, up: bool) -> u32`, `library::parse_bpm(text: &str) -> Option<u32>`
  - `library::get(key: &str) -> Option<String>`, `library::set(key: &str, value: &str) -> bool` (bọc `localStorage`, `false` khi ghi lỗi)
  - `app::App` component

- [ ] **Step 1: Xác nhận công cụ.** `cargo search leptos --limit 1`, `cargo install trunk --version 0.22.2 --locked`, `trunk --version` → `trunk 0.22.2`.
- [ ] **Step 2: Viết test trong `library.rs`**

```rust
fn file(name: &str) -> String {
    let mut l = builtins::all()[0].clone();
    l.name = name.into();
    to_json(&l)
}

#[test]
fn bpm_steps_to_multiples_of_ten() {
    assert_eq!((step_bpm(85, true), step_bpm(85, false)), (90, 80));
    assert_eq!((step_bpm(40, true), step_bpm(50, false)), (50, 40));
    assert_eq!((step_bpm(200, true), step_bpm(40, false)), (200, 40));
}

#[test]
fn typed_bpm_is_clamped() {
    assert_eq!(parse_bpm("85"), Some(85));
    assert_eq!(parse_bpm(" 10 "), Some(40));
    assert_eq!(parse_bpm("999"), Some(200));
    assert_eq!(parse_bpm("abc"), None);
}

#[test]
fn import_renames_duplicates_and_survives_reload() {
    let mut lib = Library::load(None);
    assert_eq!(lib.import(&file("A")).unwrap(), "A");
    assert_eq!(lib.import(&file("A")).unwrap(), "A (2)");
    let back = Library::load(Some(&lib.to_stored()));
    assert!(back.find("A (2)").is_some());
}

#[test]
fn unreadable_entry_is_hidden_but_kept() {
    let stored = serde_json::to_string(&["junk".to_string(), file("B")]).unwrap();
    let lib = Library::load(Some(&stored));
    assert_eq!(lib.imported.len(), 1);
    assert!(lib.to_stored().contains("junk"));
}

#[test]
fn bad_file_is_rejected() {
    let mut lib = Library::load(None);
    assert!(matches!(lib.import("{}"), Err(FileError::NotTapnotes)));
    assert!(lib.imported.is_empty());
}
```

- [ ] **Step 3:** Dựng crate. `web/Cargo.toml`: bỏ `[lib]`, thêm các dependency ở Tech Stack, `serde_json = "1"`; `web-sys` bật dần các feature khi trình biên dịch đòi. `main.rs`: `console_error_panic_hook::set_once(); leptos::mount::mount_to_body(app::App)`. `Trunk.toml`: `[build] public_url = "./"`, `dist = "dist"`. `index.html`: giữ `<head>` hiện tại, thêm `<link data-trunk rel="rust">` và `<link data-trunk rel="css" href="style.css">`, `<body>` rỗng.
- [ ] **Step 4:** `cargo test -p tapnotes-web` → FAIL ở các hàm chưa có. Cài đặt `library.rs` (dùng `from_json`, `to_json`, `unique_name`, `builtins::all`; `taken` gồm cả tên bài có sẵn). `parse_bpm` trim, parse số nguyên, kẹp 40–200. Chạy lại → PASS. Ghi `// shortcut: localStorage (~5 MB); move to IndexedDB if lessons outgrow it` tại `set`.
- [ ] **Step 5:** `app.rs` tạm hiện tên các bài. Xoá file cũ và `server/`. `build-web.ps1`: giữ comment đầu (cập nhật nội dung), giữ `-NoServe`; chạy `trunk build --release --config web/Trunk.toml` khi `-NoServe`, ngược lại `trunk serve --config web/Trunk.toml --port 8080`.
- [ ] **Step 6:** `cargo test --workspace` → PASS. `powershell -ExecutionPolicy Bypass -File scripts/build-web.ps1 -NoServe` → có `web/dist/index.html`. Mở bằng `trunk serve`, thấy 12 tên bài, console không lỗi.
- [ ] **Step 7:** Commit `"Rebuild the web app as a Leptos CSR crate"`.

---

### Task 3: Màn chính và ngăn điều hướng

**Files:**
- Create: `web/src/notes.rs`, `web/src/drawer.rs`
- Modify: `web/src/app.rs`, `web/style.css`, `web/src/main.rs`

**Interfaces:**
- Consumes: `library::*`, `timeline::onsets`
- Produces:
  - `notes::Glyph { pub start: u32, pub ticks: u32, pub rest: bool, pub bar: u32, pub x: f64 }`, `notes::layout(lesson: &Lesson, hand: Hand) -> Vec<Glyph>` (`x` trong hệ rộng 300)
  - `#[component] NotesView(lesson: Memo<Lesson>, hand: Hand, #[prop(into)] tick: Signal<Option<f64>>) -> impl IntoView`
  - Trong `App`: signal `lesson_name: RwSignal<String>`, `bpm: RwSignal<u32>`, `library: RwSignal<Library>`, `drawer_open: RwSignal<bool>`, lưu vào `tapnotes.lesson`, `tapnotes.bpm`, `tapnotes.lessons`

- [ ] **Step 1: Test `layout`**

```rust
#[test]
fn layout_places_notes_by_time_within_each_bar() {
    let lesson = &builtins::all()[0];
    let g = layout(lesson, Hand::Right);
    assert_eq!(g.len(), onsets(&lesson.right).len());
    let second_bar = g.iter().find(|n| n.bar == 1).unwrap();
    assert_eq!(second_bar.x, g[0].x);
    assert!(g.windows(2).all(|w| w[0].bar < w[1].bar || w[0].x < w[1].x));
}
```

- [ ] **Step 2:** `cargo test -p tapnotes-web layout` → FAIL; cài đặt (`x = 14 + (start % bar_ticks) / bar_ticks * 272`) → PASS.
- [ ] **Step 3: `NotesView`.** Một SVG `viewBox="0 0 300 {bars*60}"`, `preserveAspectRatio="xMidYMid meet"`; mỗi ô nhịp một hàng cao 60, đường đầu nốt ở `y = hàng*60 + 45`, thân luôn hướng lên dài 35. Port hình từ `main.js` cũ (xem `git show` của commit trước Task 2), quy toạ độ theo tâm `cy` thay cho `top + 20`. Đầu rỗng khi `ticks >= 24`; không thân khi `ticks >= 48`; đuôi: 3 tick → 2, 6 và 9 → 1; chấm khi 36, 18, 9. Lặng móc kép (3) vẽ thêm một chấm móc để khác lặng móc đơn. Chùm ba (`ticks == 4`): gạch nối từ vị trí nốt đầu đến nốt cuối của phách và số `3`, kể cả khi trong đó có dấu lặng. Không khuông, không khoá, không dấu hoá, không số chỉ nhịp. Nốt (không phải lặng) có class `on` khi `tick` nằm trong `[start, start+ticks)`, thêm `down` khi là đầu ô nhịp.
- [ ] **Step 4: Bố cục.** Toàn màn là hai nửa `div.zone.left` và `div.zone.right`, ngăn bằng đường dọc đen 3px; mỗi nửa chứa `NotesView`. Góc trên trái: nút `≡` và cạnh nó nút `▶ Chạy` (chưa gắn hành động). CSS: `.zone { touch-action: none; user-select: none; -webkit-touch-callout: none; }`, `height: 100dvh`, giữ token màu và padding `safe-area-inset`. Đường phân cách đen trên nền `#1C1D22` phải nhìn thấy được: cho hai nửa nền `var(--bar)`.
- [ ] **Step 5: `drawer.rs`.** Trượt từ trái, đóng bằng chạm ra ngoài. Gồm:
  - BPM: `−`, ô `input inputmode="numeric"`, `+` (`step_bpm`, `parse_bpm` khi `change`; nhập sai thì trả về giá trị cũ).
  - Danh sách bài (có sẵn, rồi đã nhập); bài đã nhập có nút `Xoá` (dùng `window.confirm`). Xoá bài đang chọn thì chọn bài đầu tiên. Chọn bài đặt `bpm = tempo` và đóng ngăn.
  - `Thêm bài`: `input type="file" accept=".tapnotes"`, đọc bằng `JsFuture::from(file.text())`, gọi `import`; lỗi hiện `FileError::to_string()` trong ngăn. Reset `input.value` để chọn lại cùng file được.
  - `set` trả `false` → hiện "Không lưu được bài trên máy này".
- [ ] **Step 6: Thử tay** (`trunk serve`, khung 812×375 và desktop): 12 bài vẽ vừa màn không cuộn (xem kỹ "Móc kép", "Chùm ba"); nhập file xuất từ desktop; nhập file rác → đúng thông điệp tiếng Việt; tải lại trang vẫn còn bài, BPM, lựa chọn.
- [ ] **Step 7:** Commit `"Add the main screen and drawer"`.

---

### Task 4: Chạy, đếm ngược, sáng nốt

**Files:**
- Modify: `web/src/audio.rs`, `web/src/app.rs`, `web/style.css`

**Interfaces:**
- Consumes: `audio::render`
- Produces:
  - `audio::Player::start(lesson: &Lesson, bpm: f64) -> Result<Player, JsValue>`
  - `Player::now(&self) -> f64` (`currentTime`), `start_at(&self) -> f64` (giờ audio của click đếm đầu tiên), `duration(&self) -> f64`, `stop(&self)`
  - `Player::reported_latency(&self) -> (Option<f64>, Option<f64>)` — `(outputLatency, baseLatency)` theo giây, đọc bằng `js_sys::Reflect`
  - Trong `App`: `tick: RwSignal<Option<f64>>` (tick tính từ đầu bài, âm khi đếm ngược)

- [ ] **Step 1:** `Player`: dùng lại một `AudioContext`, gọi `resume()` **đồng bộ trong handler bấm nút** (iOS đòi), `start_at = currentTime + 0.1`.
- [ ] **Step 2:** Vòng `request_animation_frame`: `tick = (now - outputLatency - start_at) * bpm/60*12 - 36`. `tick < 0` → lớp phủ đếm ngược `ceil(-tick/12)` (`pointer-events: none`). Kết thúc khi `now - start_at > duration + 0.5` (chừa chỗ cho lần gõ trễ của nốt cuối). Nút đổi thành `■ Dừng`.
- [ ] **Step 3:** Huỷ lượt chạy khi bấm Dừng, mở ngăn, hoặc `visibilitychange` sang ẩn. Vòng khung hình cũ không được chạy tiếp sau khi huỷ (so số thứ tự lượt chạy).
- [ ] **Step 4: Thử tay:** đếm 3-2-1 khớp tiếng click, nốt sáng khớp tiếng, Dừng rồi Chạy lại không chồng tiếng, chuyển tab thì dừng.
- [ ] **Step 5:** Commit `"Play lessons with count-in and note highlighting"`.

---

### Task 5: Gõ, chấm điểm, kết quả

**Files:**
- Create: `web/src/timing.rs`, `web/src/results.rs`
- Modify: `web/src/app.rs`, `web/src/main.rs`, `web/style.css`

**Interfaces:**
- Consumes: `tap::{match_taps, median, HandResult}`, `Player`
- Produces:
  - `timing::ClockSync` (`Default`): `add(&mut self, ctx_secs: f64, perf_ms: f64)`, `audio_secs(&self, perf_ms: f64) -> Option<f64>`
  - `timing::Source { Manual, Auto, Unknown }`, `timing::Latency { pub ms: f64, pub source: Source }`
  - `timing::choose_latency(manual_ms: Option<f64>, output_secs: Option<f64>, base_secs: Option<f64>) -> Latency`
  - `timing::note_times_ms(lesson: &Lesson, hand: Hand, bpm: f64) -> Vec<f64>` (ms từ đầu bài, bỏ dấu lặng)
  - `timing::score(notes_ms: &[f64], taps_ms: &[f64]) -> HandResult` (bỏ lần gõ sớm hơn `nốt đầu - 250` hoặc `-250` nếu tay không có nốt, rồi `match_taps(.., 250.0)`)

- [ ] **Step 1: Test**

```rust
#[test]
fn clock_sync_uses_the_median_and_ignores_a_stalled_clock() {
    let mut c = ClockSync::default();
    assert_eq!(c.audio_secs(0.0), None);
    c.add(0.0, 500.0); // context not running yet
    c.add(0.0, 516.0);
    c.add(1.0, 2000.0);
    c.add(1.5, 2500.0);
    assert!((c.audio_secs(3000.0).unwrap() - 2.0).abs() < 1e-9);
}

#[test]
fn manual_latency_replaces_the_reported_one() {
    let l = choose_latency(Some(120.0), Some(0.04), Some(0.01));
    assert_eq!((l.ms, l.source), (120.0, Source::Manual));
    let l = choose_latency(None, Some(0.04), Some(0.01));
    assert!((l.ms - 50.0).abs() < 1e-9 && l.source == Source::Auto);
}

#[test]
fn missing_or_zero_output_latency_is_unknown() {
    for output in [None, Some(0.0), Some(f64::NAN)] {
        let l = choose_latency(None, output, Some(0.01));
        assert_eq!((l.ms, l.source), (0.0, Source::Unknown));
    }
}

#[test]
fn count_in_taps_are_not_extra() {
    let r = score(&[0.0, 1000.0], &[-2000.0, -1000.0, 5.0, 995.0]);
    assert_eq!((r.extra, r.missed()), (0, 0));
}
```

- [ ] **Step 2:** `cargo test -p tapnotes-web` → FAIL, cài đặt, → PASS. `add` chỉ nhận mẫu khi `ctx_secs` lớn hơn mẫu trước và lớn hơn 0; offset = `ctx_secs - perf_ms/1000`. `note_times_ms` dùng `Transport::new(bpm, 0.0).secs_at`.
- [ ] **Step 3: Gõ.** Mỗi `.zone` có `on:pointerdown` riêng: `prevent_default`, ghi `ev.time_stamp()` cho tay đó, chỉ khi đang chạy. `keydown` trên window: `f` trái, `j` phải, bỏ `repeat` và khi focus ở `input`. Nút trên góc nằm ngoài `.zone`. Trong vòng khung hình gọi `ClockSync::add(player.now(), performance.now())`.
- [ ] **Step 4: Kết thúc lượt.** `lesson_start = start_at + 36 tick theo bpm`; `tap_ms = (audio_secs(stamp) - lesson_start)*1000 - latency.ms`; `score` từng tay. Đọc `reported_latency` lúc này (Chrome báo 0 trước khi chạy). Đường sáng nốt ở Task 4 đổi sang dùng `latency.ms` này.
- [ ] **Step 5: `results.rs`.** Lớp phủ đè màn chính, mỗi tay một cột: `Lệch trung bình N ms`, `Xu hướng: trễ N ms` / `sớm N ms`, `Bỏ N`, `Thừa N`, danh sách từng nốt (`+12`, `−8`, `bỏ`). Tay không có nốt ghi `Không có nốt`. Số làm tròn tới ms. Dòng độ trễ, đúng chữ:
  - `Auto`: `Độ trễ ước lượng: N ms (tự động)`
  - `Manual`: `Độ trễ đã hiệu chỉnh: N ms`
  - `Unknown`: `Chưa hiệu chỉnh, số ms có thể lệch cả chục ms`

  Nút `Đóng`; bỏ qua lần bấm trong 500 ms đầu để tay đang gõ không đóng nhầm.
- [ ] **Step 6: Thử tay:** gõ `F`/`J` đúng nhịp; hai ngón chạm cùng lúc trên điện thoại thật ghi đủ hai tay; cố ý trễ → số dương; không gõ → toàn `bỏ`.
- [ ] **Step 7:** Commit `"Score taps and show results"`.

---

### Task 6: Hiệu chỉnh tay

**Files:**
- Modify: `web/src/timing.rs`, `web/src/audio.rs`, `web/src/app.rs`, `web/src/drawer.rs`

**Interfaces:**
- Consumes: `ClockSync`, `match_taps`, `median`, `choose_latency`
- Produces:
  - `timing::CALIBRATION_CLICKS: usize = 8`, `timing::CALIBRATION_GAP_SECS: f64 = 0.75`
  - `timing::calibrate(taps_ms: &[f64]) -> Option<f64>` — `taps_ms` tính từ click đầu
  - `Player::start_clicks() -> Result<Player, JsValue>`
  - Lưu `tapnotes.latency_ms`

- [ ] **Step 1: Test**

```rust
#[test]
fn calibration_is_the_median_offset() {
    let taps: Vec<f64> = (0..8).map(|i| i as f64 * 750.0 + if i == 0 { 300.0 } else { 80.0 }).collect();
    assert_eq!(calibrate(&taps), Some(80.0));
}

#[test]
fn too_few_taps_give_no_value() {
    assert_eq!(calibrate(&[80.0, 830.0, 1580.0]), None);
    assert_eq!(calibrate(&[]), None);
}
```

- [ ] **Step 2:** `cargo test -p tapnotes-web calibrat` → FAIL, cài đặt, → PASS: `match_taps(click_times, taps, 375.0)`, `None` khi ghép được dưới 4, ngược lại `median`. Kết quả **không** trừ độ trễ nào trước khi đo.
- [ ] **Step 3: Giao diện.** Trong ngăn: giá trị đang dùng (`tự động (ước lượng)`, giá trị tay, hoặc `chưa hiệu chỉnh`), nút `Đặt lại` (xoá key), nút `Hiệu chỉnh tay`. Bấm: đóng ngăn, lớp phủ `Gõ theo tiếng click` (`pointer-events: none` trừ nút `Huỷ`), gõ nửa nào cũng được. Phát 8 click bằng `synth::click`. Xong: `Độ trễ: X ms` với `Lưu`/`Huỷ`; `None` → `Chưa đủ lần gõ, thử lại` với `Thử lại`/`Huỷ`. Ẩn tab thì huỷ.
- [ ] **Step 4: Thử tay:** hiệu chỉnh, lưu, chạy một bài gõ đúng nhịp → xu hướng gần 0; thử lại với tai nghe Bluetooth.
- [ ] **Step 5:** Commit `"Add manual latency calibration"`.

---

### Task 7: PWA, README, thử trên điện thoại

**Files:**
- Create: `web/manifest.webmanifest`, `web/sw.js`, `web/icons/icon-192.png`, `web/icons/icon-512.png`
- Modify: `web/index.html`, `README.md`

- [ ] **Step 1: Icon.** Thu `docs/images/tapnotes-octopus.png` (1254×1254, icon app desktop đang dùng) về 192 và 512 bằng `System.Drawing`.
- [ ] **Step 2: Manifest.** `name`/`short_name` `TapNotes`, `lang` `vi`, `start_url` và `scope` `"./"`, `display` `standalone`, `orientation` `landscape`, `background_color`/`theme_color` `#1C1D22`, hai icon. `index.html`: `rel="copy-file"` cho manifest và `sw.js`, `rel="copy-dir"` cho `icons`, `<link rel="manifest">`, `apple-touch-icon`, đăng ký `navigator.serviceWorker?.register("./sw.js")`.
- [ ] **Step 3: `sw.js`.** Tên file build có hash, và lần mở đầu chúng được tải trước khi service worker nắm trang, nên phải đọc `index.html` để cache trước:

```js
const CACHE = "tapnotes";

async function refresh(page) {
  const cache = await caches.open(CACHE);
  const html = await page.clone().text();
  const assets = [...html.matchAll(/["'](\.\/[^"']+\.(?:js|wasm|css|png|webmanifest))["']/g)].map((m) => m[1]);
  await cache.addAll(assets); // all or nothing: a failed download keeps the old page
  await cache.put("./", page);
  const keep = new Set(["./", ...assets].map((a) => new URL(a, self.registration.scope).href));
  for (const req of await cache.keys()) if (!keep.has(req.url)) await cache.delete(req);
}

self.addEventListener("install", (e) => {
  self.skipWaiting();
  e.waitUntil(fetch("./", { cache: "no-cache" }).then(refresh));
});

self.addEventListener("fetch", (e) => {
  if (e.request.mode === "navigate") {
    // Network first, so a new build shows up; cached page when offline.
    const net = fetch(e.request);
    e.waitUntil(net.then((r) => r.ok && refresh(r.clone())).catch(() => {}));
    e.respondWith(net.then((r) => r.clone()).catch(() => caches.match("./")));
  } else {
    e.respondWith(caches.match(e.request).then((hit) => hit ?? fetch(e.request)));
  }
});
```

- [ ] **Step 4: Kiểm.** `trunk build --release --config web/Trunk.toml`, mở `web/dist/index.html` xem mọi asset trong đó khớp regex ở trên. Phục vụ `web/dist` bằng server tĩnh, mở **một lần**, tắt server, tải lại → app vẫn chạy được một bài.
- [ ] **Step 5: README.** Sửa bảng thư mục và mục app web: `cargo install trunk --version 0.22.2 --locked`, lệnh chạy và build, kết quả ở `web/dist/`, cách nhập file, ý nghĩa dòng độ trễ.
- [ ] **Step 6: Điện thoại thật** (cần HTTPS cho service worker; nếu chưa có host thì ghi là chưa thử phần cài đặt). Android Chrome, và iPhone Safari nếu có: có tiếng (nhớ công tắc im lặng), gõ hai ngón, dòng "chưa hiệu chỉnh" hiện đúng trên Safari khi không có `outputLatency`, khoá màn hình giữa lượt thì lượt bị huỷ.
- [ ] **Step 7:** `cargo test --workspace` → PASS. Commit `"Make the web app installable and offline"`.
