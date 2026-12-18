# TapNotes kế hoạch 2: lõi bài học và app soạn bài Windows

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** App Windows soạn bài hai tay có cao độ trên hai khuông, lưu SQLite, nghe thử, xuất file `.tapnotes`.

**Architecture:** `core` có thêm mô hình bài học (cao độ, trường độ, chùm ba), luật hợp lệ, 12 bài có sẵn, số đếm, đọc/ghi file JSON, kho SQLite, và bộ máy âm thanh phát được cả nốt lẫn click. `desktop` là app eframe/egui: hình học khuông nhạc và thao tác soạn là hàm thuần có test; phần vẽ và nối chuột kiểm tra bằng tay.

**Tech Stack:** Rust 1.99 (edition 2024), `eframe`/`egui` 0.38, `rusqlite` 0.44 (bundled), `serde` 1 + `serde_json` 1, `rfd` 0.18, `cpal` 0.18, `applog` 0.2 (path `../../applog-crate`), `tempfile` 3 (chỉ test).

**Spec:** `docs/superpowers/specs/2026-12-16-tapnotes-design.md` (mục 6, 7, 8, 9).

Kế hoạch 1 dừng ở Task 5 bước 5–7 (thử trên điện thoại thật). Kế hoạch này không đụng tới phần Android, ngoài việc giữ `ffi` biên dịch và test qua.

## Global Constraints

- Code, tên, comment, commit message bằng tiếng Anh. Chữ trên màn hình bằng tiếng Việt.
- `TICKS_PER_QUARTER = 12`. Tempo 40–200. Nhịp 2/4, 3/4, 4/4. Số ô nhịp 1–8.
- `core` là nơi duy nhất quyết định bài hợp lệ. `core` không phụ thuộc `applog`.
- Cao độ hợp lệ theo bậc (bỏ qua dấu hóa): tay phải A3–C6, tay trái C2–E4 (trong khoảng hai dòng kẻ phụ).
- Bài có sẵn: tay trái Đô3 (C3), tay phải Đô4 (C4).
- File `.tapnotes`: JSON, `"format": "tapnotes"`, `"version": 1`. Không có code chuyển đổi từ dạng cũ.
- Dữ liệu: `%APPDATA%\TapNotes\tapnotes.db`, log ở `%APPDATA%\TapNotes\logs\`. App chuyển thư mục làm việc sang `%APPDATA%\TapNotes` trước `applog::init()`.
- Lỗi SQLite không bao giờ dẫn tới xóa hay tạo lại file dữ liệu.
- Tiếng nốt: bình quân 12, A4 = 440 Hz, tắt dần như đàn.
- Ký hiệu nhạc: đầu nốt, thân nốt, đuôi, gạch nối, dòng kẻ vẽ bằng hình. Khóa Sol/Fa, ♯ ♭ ♮ và dấu lặng dùng glyph của font Segoe UI Symbol (`C:\Windows\Fonts\seguisym.ttf`, có sẵn trên Windows 10/11). Chữ dùng Segoe UI. **[Bạn]** Dùng font trước; nếu khi chạy khóa Sol/Fa lệch so với dòng kẻ hoặc trông không ổn, chuyển sang tự vẽ bằng đường cong Bézier trong cùng hàm vẽ khóa.

## Review Focus

1. **Đóng app khi bài chưa lưu** → phải hỏi trước, không mất bài. Kiểm tra tay ở Task 9, bước 4.
2. **File `.tapnotes` hỏng, viết tay, hoặc version 2** → báo lỗi rõ ràng, không lưu gì. Test `rejects_bad_files` ở Task 3.
3. **Mở app khi `tapnotes.db` bị khóa hoặc hỏng** → báo lỗi, vẫn xem được bài có sẵn, file không bị đụng tới. Test `open_corrupt_file_is_error_and_untouched` ở Task 4.
4. **Giảm số ô nhịp hoặc đổi nhịp khi đã có nốt** → hỏi trước; chọn hủy thì bài giữ nguyên. Test `shrink_needs_confirm` ở Task 8.
5. **Trùng tên khi lưu hoặc khi tạo bản sao** → không ghi đè bài khác. Test `duplicate_name_is_rejected` ở Task 4.

---

### Task 1: Cao độ, trường độ và luật hợp lệ

**Files:**
- Create: `core/src/lesson.rs`
- Modify: `core/src/lib.rs`, `core/Cargo.toml` (thêm `serde = { version = "1", features = ["derive"] }`)

**Interfaces:**
- Produces, trong `tapnotes_core::lesson` (mọi kiểu đều `Clone, Debug, PartialEq, Serialize, Deserialize`; enum có `Copy` và `Eq`):
  - `enum Step { C, D, E, F, G, A, B }`
  - `struct Pitch { step: Step, octave: i8, alter: i8 }`. `alter` nhận -1, 0, 1. Các hàm:
    - `fn diatonic(&self) -> i32`: `octave * 7 + vị trí bậc`, với C = 0.
    - `fn midi(&self) -> i32`: C4 = 60.
    - `fn freq(&self) -> f64`: 440 · 2^((midi − 69) / 12).
    - `fn name_vi(&self) -> String`: ví dụ `"Mi4"`, `"Fa♯4"`, `"Si♭3"`; tên bậc là Đô Rê Mi Fa Sol La Si.
    - `fn from_diatonic(d: i32, alter: i8) -> Pitch`
  - `enum Duration { Whole, DottedHalf, Half, DottedQuarter, Quarter, DottedEighth, Eighth, Sixteenth }`, có `fn ticks(self) -> u32` (48, 36, 24, 18, 12, 9, 6, 3).
  - `enum Element { Note(Pitch), Rest }`
  - `enum Item { Single { dur: Duration, elem: Element }, Triplet([Element; 3]) }`, có `fn ticks(&self) -> u32`; chùm ba là 12.
  - `enum Hand { Left, Right }`, có `fn range(self) -> (i32, i32)`: khoảng diatonic theo Global Constraints.
  - `struct Lesson { name: String, beats: u8, bars: u8, tempo: u16, left: Vec<Item>, right: Vec<Item> }`, có:
    - `fn bar_ticks(&self) -> u32`
    - `fn hand(&self, h: Hand) -> &Vec<Item>` và `fn hand_mut(&mut self, h: Hand) -> &mut Vec<Item>`
  - `enum LessonError { EmptyName, BadBeats, BadBars, BadTempo, BarNotFull { hand: Hand, bar: u8 }, CrossesBar { hand: Hand, index: usize }, TripletOffBeat { hand: Hand, index: usize }, PitchOutOfRange { hand: Hand, index: usize }, BadAlter { hand: Hand, index: usize }, TooLong { hand: Hand } }`, có `Display` bằng tiếng Việt.
  - `fn validate(lesson: &Lesson) -> Result<(), LessonError>`

- [ ] **Step 1: Viết test hỏng**

```rust
fn n(step: Step, octave: i8) -> Element { Element::Note(Pitch { step, octave, alter: 0 }) }
fn q(e: Element) -> Item { Item::Single { dur: Duration::Quarter, elem: e } }
fn ok_lesson() -> Lesson {
    Lesson { name: "A".into(), beats: 4, bars: 1, tempo: 80,
             left: vec![Item::Single { dur: Duration::Whole, elem: n(Step::C, 3) }],
             right: vec![q(n(Step::C, 4)); 4] }
}

#[test] fn pitch_math() {
    let a4 = Pitch { step: Step::A, octave: 4, alter: 0 };
    assert_eq!(a4.midi(), 69);
    assert!((a4.freq() - 440.0).abs() < 1e-9);
    assert_eq!(Pitch { step: Step::C, octave: 4, alter: 0 }.midi(), 60);
    assert_eq!(Pitch { step: Step::F, octave: 4, alter: 1 }.name_vi(), "Fa♯4");
    assert_eq!(Pitch { step: Step::B, octave: 3, alter: -1 }.name_vi(), "Si♭3");
    let e4 = Pitch { step: Step::E, octave: 4, alter: 0 };
    assert_eq!(Pitch::from_diatonic(e4.diatonic(), 0), e4);
}
#[test] fn valid_lesson_passes() { assert_eq!(validate(&ok_lesson()), Ok(())); }
#[test] fn bar_must_be_full() {
    let mut l = ok_lesson(); l.right.pop();
    assert_eq!(validate(&l), Err(LessonError::BarNotFull { hand: Hand::Right, bar: 1 }));
}
#[test] fn note_cannot_cross_bar() {
    let mut l = ok_lesson(); l.bars = 2;
    l.left = vec![Item::Single { dur: Duration::DottedHalf, elem: Element::Rest },
                  Item::Single { dur: Duration::Half, elem: Element::Rest },
                  Item::Single { dur: Duration::DottedHalf, elem: Element::Rest }];
    l.right = [l.right.clone(), l.right.clone()].concat();
    assert_eq!(validate(&l), Err(LessonError::CrossesBar { hand: Hand::Left, index: 1 }));
}
#[test] fn triplet_must_start_on_beat() {
    let mut l = ok_lesson();
    l.right = vec![Item::Single { dur: Duration::Eighth, elem: Element::Rest },
                   Item::Triplet([Element::Rest; 3]),
                   Item::Single { dur: Duration::DottedQuarter, elem: Element::Rest },
                   q(Element::Rest)];
    assert_eq!(validate(&l), Err(LessonError::TripletOffBeat { hand: Hand::Right, index: 1 }));
}
#[test] fn pitch_range_per_hand() {
    let mut l = ok_lesson();
    l.right[0] = q(n(Step::G, 3)); // below A3
    assert_eq!(validate(&l), Err(LessonError::PitchOutOfRange { hand: Hand::Right, index: 0 }));
    let mut l = ok_lesson();
    l.left[0] = Item::Single { dur: Duration::Whole, elem: n(Step::F, 4) }; // above E4
    assert_eq!(validate(&l), Err(LessonError::PitchOutOfRange { hand: Hand::Left, index: 0 }));
}
#[test] fn header_limits() {
    for (f, e) in [
        (Box::new(|l: &mut Lesson| l.name = "  ".into()) as Box<dyn Fn(&mut Lesson)>, LessonError::EmptyName),
        (Box::new(|l: &mut Lesson| l.beats = 5), LessonError::BadBeats),
        (Box::new(|l: &mut Lesson| l.bars = 9), LessonError::BadBars),
        (Box::new(|l: &mut Lesson| l.tempo = 39), LessonError::BadTempo),
    ] { let mut l = ok_lesson(); f(&mut l); assert_eq!(validate(&l), Err(e)); }
}
```

- [ ] **Step 2: Chạy để thấy test hỏng**

Run: `cargo test -p tapnotes-core lesson`
Expected: lỗi biên dịch, `Step` chưa có.

- [ ] **Step 3: Viết `lesson.rs`**

`validate` kiểm tra theo thứ tự: phần đầu bài (tên, nhịp, số ô, tempo), rồi tay trái, rồi tay phải. Với mỗi tay, đi qua các item và cộng dồn tick. Item vượt vạch nhịp → `CrossesBar`. Chùm ba bắt đầu ở tick không chia hết cho 12 → `TripletOffBeat`. Cao độ ngoài `range` → `PitchOutOfRange`. `alter` ngoài -1..=1 → `BadAlter`. Tổng tick lớn hơn `bars * bar_ticks` → `TooLong`. Ô nhịp chưa đầy, kể cả ô trống ở cuối → `BarNotFull` với `bar` đếm từ 1.

- [ ] **Step 4: Chạy để thấy test qua**

Run: `cargo test -p tapnotes-core`
Expected: tất cả qua (9 test cũ + 6 test mới).

- [ ] **Step 5: Commit** — `git commit -m "Add lesson model with pitch and validation"`

### Task 2: Bài có sẵn, tự điền dấu lặng, số đếm

**Files:**
- Create: `core/src/builtins.rs`, `core/src/timeline.rs`
- Modify: `core/src/lib.rs`

**Interfaces:**
- Consumes: kiểu trong `lesson` (Task 1).
- Produces:
  - `builtins::all() -> Vec<Lesson>`: 12 bài theo đúng thứ tự và tên trong mục 6 của đặc tả, ví dụ `"Nốt đen, hai tay cùng lúc"`; cao độ C3 / C4.
  - `timeline::onsets(items: &[Item]) -> Vec<(u32, Option<Pitch>, u32)>`: (tick bắt đầu, cao độ hoặc `None` cho dấu lặng, số tick).
  - `timeline::remaining_in_bar(lesson: &Lesson, hand: Hand) -> Option<u32>`: số tick còn trống trong ô đang soạn; `None` khi đã đầy toàn bài.
  - `timeline::fill_rests(lesson: &mut Lesson)`: điền dấu lặng vào phần trống của cả hai tay, dùng trường độ không chấm lớn nhất vừa chỗ trống.
  - `timeline::count_label(tick_in_bar: u32, in_triplet: bool) -> String`: tick tính trong ô nhịp. Đầu phách là số phách (đếm từ 1); `e` ở +3; `&` ở +6; `a` ở +9; trong chùm ba thì `la` ở +4 và `li` ở +8.
  - `timeline::count_row(lesson: &Lesson) -> Vec<(u32, String)>`: nhãn cho mọi tick có nốt hoặc dấu lặng bắt đầu ở một trong hai tay, không trùng tick, xếp tăng dần.

- [ ] **Step 1: Viết test hỏng**

```rust
#[test] fn builtins_are_valid_and_twelve() {
    let all = builtins::all();
    assert_eq!(all.len(), 12);
    for l in &all { assert_eq!(validate(l), Ok(()), "{}", l.name); }
    assert_eq!(all[0].name, "Nốt đen, hai tay cùng lúc");
    assert_eq!(all[11].name, "3 chọi 2: trái 2 móc đơn, phải chùm ba");
}
#[test] fn builtin_pitches_are_c3_c4() {
    for l in builtins::all() {
        for (h, want) in [(Hand::Left, 3), (Hand::Right, 4)] {
            for (_, p, _) in timeline::onsets(l.hand(h)) {
                if let Some(p) = p { assert_eq!((p.step, p.octave, p.alter), (Step::C, want, 0)); }
            }
        }
    }
}
#[test] fn fill_rests_completes_bars() {
    let mut l = /* 4/4, 2 bars, right = [Quarter C4], left = [] */;
    timeline::fill_rests(&mut l);
    assert_eq!(validate(&l), Ok(()));
    assert_eq!(timeline::onsets(&l.right).len(), 1 + 2 + 1); // quarter + half + quarter rest, then whole rest
}
#[test] fn remaining_ticks() {
    let mut l = /* 3/4, 2 bars, right = [Half C4] */;
    assert_eq!(timeline::remaining_in_bar(&l, Hand::Right), Some(12));
    assert_eq!(timeline::remaining_in_bar(&l, Hand::Left), Some(36));
    l.right.push(/* Quarter */); l.right.push(/* DottedHalf */);
    assert_eq!(timeline::remaining_in_bar(&l, Hand::Right), None);
}
#[test] fn count_labels() {
    assert_eq!(timeline::count_label(0, false), "1");
    assert_eq!(timeline::count_label(18, false), "&");
    assert_eq!(timeline::count_label(15, false), "e");
    assert_eq!(timeline::count_label(21, false), "a");
    assert_eq!(timeline::count_label(28, true), "la");
    assert_eq!(timeline::count_label(32, true), "li");
}
```
Phần `/* … */` là các bài nhỏ dựng bằng helper `n`/`q` như ở Task 1.

- [ ] **Step 2: Chạy để thấy hỏng.** Run: `cargo test -p tapnotes-core` → lỗi biên dịch.
- [ ] **Step 3: Viết `builtins.rs` và `timeline.rs`.** Nội dung từng bài có sẵn do người viết code quyết, miễn đúng tên, đúng nội dung tên bài nói tới, và hợp lệ. `count_row` gọi `count_label(tick % bar_ticks, …)`.
- [ ] **Step 4: Chạy để thấy qua.** Run: `cargo test -p tapnotes-core` → tất cả qua.
- [ ] **Step 5: Commit** — `git commit -m "Add built-in lessons, rest filling and counts"`

### Task 3: File `.tapnotes`

**Files:**
- Create: `core/src/file.rs`
- Modify: `core/Cargo.toml` (thêm `serde_json = "1"`), `core/src/lib.rs`

**Interfaces:**
- Produces:
  - `file::to_json(lesson: &Lesson) -> String`: in đẹp, dạng `{"format":"tapnotes","version":1,"lesson":{...}}`.
  - `file::from_json(text: &str) -> Result<Lesson, FileError>`: kiểm tra `format`, kiểm tra `version == 1`, rồi gọi `validate`.
  - `enum FileError { NotTapnotes, NewerVersion(u32), Invalid(LessonError), Json(String) }`, có `Display` bằng tiếng Việt.
  - `file::unique_name(name: &str, taken: &[String]) -> String`: trả `name` nếu chưa ai dùng, nếu không thì `"name (2)"`, `"name (3)"`…

- [ ] **Step 1: Viết test hỏng**

```rust
#[test] fn round_trip_keeps_pitch() {
    let mut l = builtins::all()[0].clone();
    if let Item::Single { elem, .. } = &mut l.right[0] {
        *elem = Element::Note(Pitch { step: Step::F, octave: 4, alter: 1 });
    }
    assert_eq!(file::from_json(&file::to_json(&l)).unwrap(), l);
}
#[test] fn rejects_bad_files() {
    assert!(matches!(file::from_json("not json"), Err(FileError::Json(_))));
    assert!(matches!(file::from_json(r#"{"format":"x","version":1}"#), Err(FileError::NotTapnotes)));
    let v2 = file::to_json(&builtins::all()[0]).replace("\"version\": 1", "\"version\": 2");
    assert!(matches!(file::from_json(&v2), Err(FileError::NewerVersion(2))));
    let no_pitch = file::to_json(&builtins::all()[0]).replacen("\"octave\": 4", "\"octave\": 9", 1);
    assert!(matches!(file::from_json(&no_pitch), Err(FileError::Invalid(_))));
    let missing = file::to_json(&builtins::all()[0]).replacen("\"step\": \"C\",", "", 1);
    assert!(matches!(file::from_json(&missing), Err(FileError::Json(_))));
}
#[test] fn unique_names() {
    let taken = vec!["A".to_string(), "A (2)".to_string()];
    assert_eq!(file::unique_name("B", &taken), "B");
    assert_eq!(file::unique_name("A", &taken), "A (3)");
}
```

- [ ] **Step 2–4:** chạy thấy hỏng, viết `file.rs`, chạy thấy qua (`cargo test -p tapnotes-core`).
- [ ] **Step 5: Commit** — `git commit -m "Add tapnotes file format v1"`

### Task 4: Kho SQLite

**Files:**
- Create: `core/src/store.rs`
- Modify: `core/Cargo.toml` (thêm `rusqlite = { version = "0.44", features = ["bundled"] }`; `[dev-dependencies] tempfile = "3"`), `core/src/lib.rs`

**Interfaces:**
- Produces:
  - `struct Store`, `struct LessonId(pub i64)` (Copy, Eq, Debug).
  - `Store::open(path: &Path) -> Result<Store, StoreError>`: tạo file và bảng nếu chưa có. Bảng `lessons(id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE, json TEXT NOT NULL, updated_at INTEGER NOT NULL)`; `PRAGMA user_version = 1`.
  - `fn list(&self) -> Result<Vec<(LessonId, String)>, StoreError>`: theo tên.
  - `fn load(&self, id: LessonId) -> Result<Lesson, StoreError>`: đọc qua `file::from_json`.
  - `fn save(&self, id: Option<LessonId>, lesson: &Lesson) -> Result<LessonId, StoreError>`: `None` thì thêm mới. Gọi `validate` trước khi ghi.
  - `fn delete(&self, id: LessonId) -> Result<(), StoreError>`
  - `enum StoreError { DuplicateName, Invalid(LessonError), Db(String), Corrupt(String) }`, có `Display` bằng tiếng Việt.

- [ ] **Step 1: Viết test hỏng**

```rust
#[test] fn save_load_list_delete() {
    let dir = tempfile::tempdir().unwrap();
    let s = Store::open(&dir.path().join("t.db")).unwrap();
    let l = builtins::all()[2].clone();
    let id = s.save(None, &l).unwrap();
    assert_eq!(s.load(id).unwrap(), l);
    assert_eq!(s.list().unwrap(), vec![(id, l.name.clone())]);
    let mut l2 = l.clone(); l2.tempo = 120;
    assert_eq!(s.save(Some(id), &l2).unwrap(), id);
    assert_eq!(s.load(id).unwrap().tempo, 120);
    s.delete(id).unwrap();
    assert!(s.list().unwrap().is_empty());
}
#[test] fn duplicate_name_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let s = Store::open(&dir.path().join("t.db")).unwrap();
    let l = builtins::all()[0].clone();
    s.save(None, &l).unwrap();
    assert!(matches!(s.save(None, &l), Err(StoreError::DuplicateName)));
}
#[test] fn invalid_lesson_is_not_saved() {
    let dir = tempfile::tempdir().unwrap();
    let s = Store::open(&dir.path().join("t.db")).unwrap();
    let mut l = builtins::all()[0].clone(); l.right.pop();
    assert!(matches!(s.save(None, &l), Err(StoreError::Invalid(_))));
    assert!(s.list().unwrap().is_empty());
}
#[test] fn open_corrupt_file_is_error_and_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("t.db");
    std::fs::write(&p, b"this is not sqlite, keep me").unwrap();
    assert!(Store::open(&p).is_err());
    assert_eq!(std::fs::read(&p).unwrap(), b"this is not sqlite, keep me");
}
```

- [ ] **Step 2–4:** chạy thấy hỏng, viết `store.rs`, chạy thấy qua. Lỗi `UNIQUE constraint` đổi thành `DuplicateName`. `Store::open` chạy `PRAGMA quick_check` trước khi tạo bảng; nếu lỗi thì trả `Corrupt`.
- [ ] **Step 5: Commit** — `git commit -m "Add SQLite lesson store"`

### Task 5: Âm thanh: phát nốt có cao độ

**Files:**
- Modify: `core/src/schedule.rs`, `core/src/synth.rs`, `core/src/audio.rs`, `core/examples/metronome.rs`, `ffi/src/lib.rs`

**Interfaces:**
- Consumes: `Lesson`, `timeline::onsets`.
- Produces:
  - `schedule::Event { tick: u32, kind: EventKind }`, với `EventKind::Click { accent: bool }` và `EventKind::Note { freq: f64, ticks: u32 }`.
  - `schedule::Score { events: Vec<Event>, length_ticks: u32, looped: bool }`. `events` xếp theo tick. Hai hàm dựng:
    - `Score::metronome(beats_per_bar: u32) -> Score`: một ô nhịp click, lặp lại.
    - `Score::from_lesson(lesson: &Lesson, metronome: bool) -> Score`: nốt của cả hai tay, kèm click nếu `metronome`, không lặp.
  - `schedule::events_in_block(score: &Score, t: &Transport, sample_rate: u32, first_frame: u64, frame_count: u32) -> Vec<(u64, EventKind)>`. Hàm này thay `click_frames`; với bài lặp thì tick quy về modulo `length_ticks`.
  - `synth::note_sample(freq: f64, t: f64, dur: f64) -> f32`: tại `t` giây kể từ đầu nốt dài `dur` giây. Gồm ba họa âm (biên độ 1, 0.5, 0.25), attack 5 ms, tắt dần mũ với τ = 0.5 s, nhả 30 ms sau `dur`. Đỉnh ≤ 0.3, để hai tay cộng với click vẫn không vượt 1.
  - `Engine::start(score: Score, bpm: f64) -> Result<Engine, AudioError>`; thêm `fn finished(&self) -> bool`, đúng khi bài không lặp đã phát hết kể cả tiếng nhả.
  - `ffi::Metronome::start` gọi `Engine::start(Score::metronome(4), bpm)`. API Kotlin giữ nguyên.
  - Nghe một nốt khi đặt nốt: `Engine::start(Score { events: vec![note at 0], length_ticks: ticks, looped: false }, 60.0)` với lead-in 0.05 s. Ghi chú: `LEAD_IN_SECS` thành tham số `lead_in: f64` của `start`, và Metronome dùng 0.2.

- [ ] **Step 1: Viết test hỏng**

```rust
// schedule.rs: plan 1's clicks_on_each_beat, no_clicks_before_start and follows_tempo_change
// are rewritten against events_in_block(&Score::metronome(4), ...) with the same expected frames,
// now returning (frame, EventKind::Click { accent: beat % 4 == 0 }).
#[test] fn lesson_score_plays_both_hands_at_once() {
    let l = builtins::all()[0].clone(); // quarters, both hands together
    let s = Score::from_lesson(&l, false);
    let t = Transport::new(120.0, 0.0);
    let ev = events_in_block(&s, &t, 48_000, 0, 1);
    assert_eq!(ev.len(), 2);
    assert!(ev.iter().all(|(f, k)| *f == 0 && matches!(k, EventKind::Note { .. })));
}
#[test] fn rests_make_no_events() {
    let mut l = builtins::all()[0].clone();
    l.left = vec![Item::Single { dur: Duration::Whole, elem: Element::Rest }];
    let s = Score::from_lesson(&l, false);
    assert_eq!(s.events.len(), l.right.len()); // only right-hand notes
}
#[test] fn non_looped_score_ends() {
    let l = builtins::all()[0].clone();
    let s = Score::from_lesson(&l, false);
    let t = Transport::new(120.0, 0.0);
    let after = (t.secs_at(s.length_ticks as f64) * 48_000.0) as u64 + 10;
    assert!(events_in_block(&s, &t, 48_000, after, 48_000).is_empty());
}
// synth.rs
#[test] fn note_envelope() {
    assert_eq!(note_sample(440.0, 0.0, 0.5), 0.0);
    let peak = (0..24_000).map(|i| note_sample(440.0, i as f64 / 48_000.0, 0.5).abs()).fold(0.0, f32::max);
    assert!(peak > 0.1 && peak <= 0.3);
    assert_eq!(note_sample(440.0, 0.5 + 0.031, 0.5), 0.0);
}
```

- [ ] **Step 2–4:** chạy thấy hỏng, viết code, rồi chạy `cargo test --workspace` thấy qua (ffi vẫn 2 test qua). Callback trộn "giọng" đang vang: mỗi giọng giữ `(freq, frame bắt đầu, số frame của nốt)` và lấy mẫu bằng `note_sample`; click giữ cách cũ. `stop` vẫn là drop `Engine`, nên mọi tiếng tắt theo.
- [ ] **Step 5: Nghe thử bằng ví dụ.** `core/examples/metronome.rs` chạy thêm `Score::from_lesson(&builtins::all()[4], true)` ở 90 BPM. Run: `cargo run -p tapnotes-core --example metronome`. Expected: không panic, in ra tick; tiếng do người dùng nghe xác nhận.
- [ ] **Step 6: Commit** — `git commit -m "Play pitched notes from a score"`

### Task 6: Khung app desktop

**Files:**
- Create: `desktop/Cargo.toml`, `desktop/src/main.rs`, `desktop/src/app.rs`
- Modify: workspace `Cargo.toml` (`members = ["core", "ffi", "desktop"]`)

**Interfaces:**
- Consumes: `Store`, `builtins::all`, `file::unique_name`.
- Produces: `app::TapNotesApp` (impl `eframe::App`), giữ:
  - `store: Result<Store, String>`
  - `saved: Vec<(LessonId, String)>`
  - `open: OpenLesson { id: Option<LessonId>, builtin: bool, lesson: Lesson, dirty: bool }`
  - `editor: edit::Editor` (Task 8)
- Dependencies: `eframe = "0.38"`, `rfd = "0.18"`, `applog = { path = "../../applog-crate" }`, `tapnotes-core = { path = "../core" }`.

Bố cục, mở rộng từ hình `windows-pitched-editor.png`:
```
┌ TapNotes | Soạn bài ───────────────────────────────────────────────┐
│ [Tên bài ✎] [4/4 ▾] [4 ô ▾] [80 BPM ▾] [▶ Nghe thử]  [Lưu] [Xuất bài] │
├──────────────┬─────────────────────────────────────────────────────┤
│ Bài có sẵn   │ [o 𝅗𝅥 ♩ ♪ 𝅘𝅥𝅯 ·] [Dấu lặng] [♯ ♭ ♮] [chùm ba] [Xóa nốt cuối] │
│  Nốt đen…    │                                                     │
│ Bài của tôi  │        hai khuông (Task 7)                         │
│  Giai điệu…  │                                                     │
│ [+ Bài mới]  │                                                     │
│ [Sao chép][Xóa]│                                                   │
├──────────────┴─────────────────────────────────────────────────────┤
│ Tay phải · Ô 1 · Phách 3 · Sol4                                     │
└────────────────────────────────────────────────────────────────────┘
```
**[Bạn]** Danh sách bài ở cột trái. Ô chọn số ô nhịp (1–8), bài mới mặc định 4 ô; bấm chuột phải lên khuông có mục "Thêm ô nhịp" (mờ khi đã đủ 8). Nút chấm dôi `·` nằm ngay trong nhóm chọn trường độ, bấm để bật/tắt.

- [ ] **Step 1: Viết test hỏng** `desktop/src/main.rs`: `#[test] fn log_ids_unique() { applog::assert_unique_ids("src"); }` cùng một test cho hàm `data_dir() -> PathBuf`, trả `%APPDATA%\TapNotes` (`std::env::var("APPDATA")`) và kết thúc bằng `TapNotes`.
- [ ] **Step 2: Chạy thấy hỏng.** Run: `cargo test -p tapnotes-desktop`.
- [ ] **Step 3: Viết `main`.** `create_dir_all(data_dir())`, `set_current_dir`, `applog::init()`, `applog!(info, APP, 1, "started")`. Nạp font Segoe UI (chữ) và Segoe UI Symbol (thêm làm font dự phòng cho family Proportional) bằng `std::fs::read`; thiếu font thì ghi `applog!(warn, APP, 2, ...)` và dùng font mặc định. Mở `Store` tại `data_dir()/tapnotes.db`; lỗi thì `applog!(error, DB, 1, ...)`, hiện dải báo lỗi đỏ, và vẫn cho xem bài có sẵn. Cửa sổ 1280×800, tiêu đề "TapNotes".
- [ ] **Step 4: Viết `app.rs`.**
  - Danh sách bài: bài có sẵn và bài của tôi. Chọn một bài thì mở nó; nếu bài đang mở chưa lưu thì hỏi trước.
  - "Bài mới": bài trống tên `unique_name("Bài mới", …)`, nhịp 4/4, 4 ô, 80 BPM.
  - "Sao chép": dùng cho cả bài có sẵn ("Sao chép để sửa") và bài của mình. Bản sao lấy tên `unique_name`, lưu ngay.
  - "Xóa": hỏi trước; bài có sẵn thì nút mờ.
  - Bài có sẵn mở ở chế độ chỉ xem, thanh công cụ mờ.
  - Mỗi lần lưu, xóa, sao chép đều ghi log; lỗi ghi ở mức `error`.
- [ ] **Step 5: Chạy và kiểm tra.** Run: `cargo test -p tapnotes-desktop` (qua) và `cargo run -p tapnotes-desktop`. Expected: cửa sổ mở, chữ tiếng Việt đủ dấu, có 12 bài có sẵn, Bài mới và Sao chép tạo bài trong "Bài của tôi"; có file `%APPDATA%\TapNotes\logs\app.<ngày>.log`.
- [ ] **Step 6: Commit** — `git commit -m "Add desktop app shell with lesson list"`

### Task 7: Vẽ hai khuông

**Files:**
- Create: `desktop/src/staff.rs` (hình học thuần, có test), `desktop/src/draw.rs` (vẽ)

**Interfaces:**
- Consumes: `Lesson`, `timeline::{onsets, count_row}`.
- Produces, trong `staff`:
  - `const LINE_GAP: f32 = 10.0`; mỗi nửa khoảng cách dòng là một bậc.
  - `fn bottom_line(hand: Hand) -> i32`: diatonic của dòng dưới cùng; tay phải E4, tay trái G2.
  - `fn step_offset(hand: Hand, diatonic: i32) -> i32`: số bậc tính từ dòng dưới cùng.
  - `fn diatonic_at(hand: Hand, offset: i32) -> i32` và `fn clamp_to_range(hand: Hand, diatonic: i32) -> i32`
  - `fn ledger_lines(offset: i32) -> Vec<i32>`: các bậc cần dòng kẻ phụ (dưới 0 hoặc trên 8, chỉ bậc chẵn).
  - `fn stem_up(offset: i32) -> bool`: thân lên khi `offset < 4`.
  - `struct Layout { bars_per_row: u8, bar_width: f32, left_margin: f32 }` với `fn x_of(&self, tick: u32, bar_ticks: u32) -> (row: u8, x: f32)`. Mỗi ô rộng như nhau; trong ô, vị trí x tỉ lệ với tick.
  - `fn shown_accidentals(items: &[Item], bar_ticks: u32) -> Vec<Option<i8>>`: với mỗi phần tử theo thứ tự (chùm ba tính 3), trả dấu hóa cần vẽ. Trạng thái của mỗi (bậc, quãng tám) đặt lại ở đầu ô, ban đầu là tự nhiên. Chỉ vẽ khi giá trị khác trạng thái; trở về 0 thì vẽ ♮.
  - `fn beam_groups(items: &[Item], bar_ticks: u32) -> Vec<Vec<usize>>`: các nốt (không phải dấu lặng) ngắn hơn nốt đen, liên tiếp, cùng một phách, từ 2 nốt trở lên thì nối gạch; chùm ba luôn là một nhóm, thêm số 3.

- [ ] **Step 1: Viết test hỏng**

```rust
#[test] fn staff_positions() {
    let e4 = Pitch { step: Step::E, octave: 4, alter: 0 }.diatonic();
    assert_eq!(step_offset(Hand::Right, e4), 0);
    let g4 = Pitch { step: Step::G, octave: 4, alter: 0 }.diatonic();
    assert_eq!(step_offset(Hand::Right, g4), 2); // second line: the mockup's purple note
    let g2 = Pitch { step: Step::G, octave: 2, alter: 0 }.diatonic();
    assert_eq!(step_offset(Hand::Left, g2), 0);
    assert_eq!(ledger_lines(-2), vec![-2]);   // C4 under treble
    assert_eq!(ledger_lines(-4), vec![-2, -4]);
    assert_eq!(ledger_lines(5), Vec::<i32>::new());
}
#[test] fn accidentals_within_bar() {
    // bar 1: F#4, F4, F#4, quarter rest | bar 2: F#4 whole  (4/4, right hand)
    let shown = shown_accidentals(&items, 48);
    assert_eq!(shown, vec![Some(1), Some(0), Some(1), None, Some(1)]);
}
#[test] fn beams_by_beat() {
    // eighth, eighth, quarter, eighth, eighth rest, quarter
    assert_eq!(beam_groups(&items, 48), vec![vec![0, 1]]);
}
#[test] fn x_layout_proportional() {
    let lay = Layout { bars_per_row: 2, bar_width: 400.0, left_margin: 80.0 };
    assert_eq!(lay.x_of(0, 48), (0, 80.0 + 20.0));    // 20 px padding inside the bar
    assert_eq!(lay.x_of(48, 48).0, 0);
    assert_eq!(lay.x_of(96, 48).0, 1);                 // third bar wraps
}
```
`items` dựng bằng các helper `n`/`q`. `None` ở vị trí 4 là dấu lặng; dấu ♯ ở ô 2 hiện lại vì trạng thái đặt lại ở đầu ô.

- [ ] **Step 2–4:** chạy thấy hỏng, viết `staff.rs`, chạy thấy qua.
- [ ] **Step 5: Viết `draw.rs`.**
  - Mỗi hàng là một hệ hai khuông: khuông tay phải ở trên, cách khuông tay trái 8 khoảng dòng. Ngoặc nối ở đầu hàng, khóa 𝄞 và 𝄢, ký hiệu nhịp, nhãn "Tay phải" / "Tay trái".
  - Vạch nhịp xuyên cả hai khuông; vạch đôi kết bài.
  - Nốt: đầu nốt là ellipse (trắng rỗng hay đặc tùy trường độ), thân dài 3.5 khoảng dòng, đuôi hoặc gạch nối, chấm dôi, dấu hóa, dòng kẻ phụ.
  - Dấu lặng: dùng glyph U+1D13B…U+1D13F.
  - Hàng số đếm dưới hệ, theo `count_row`.
  - Tham số `highlight: Option<(Hand, usize)>`: tô tím phần tử được chọn hoặc đang vang.
  - `bars_per_row` = phần nguyên của (chiều rộng vùng vẽ − lề) / 360, tối thiểu 1.
- [ ] **Step 6: Kiểm tra bằng mắt.** Mở bài có sẵn số 8 (đen chấm và móc đơn) và số 11 (chùm ba). Expected: nốt hai tay cùng tick thẳng hàng dọc; vạch nhịp chung; chùm ba có số 3. Chụp màn hình lưu vào `.superpowers/sdd/<plan>/task-7.png`.
- [ ] **Step 7: Commit** — `git commit -m "Draw grand staff with notes, rests and counts"`

### Task 8: Thao tác soạn

**Files:**
- Create: `desktop/src/edit.rs` (thuần, có test)
- Modify: `desktop/src/app.rs`, `desktop/src/draw.rs`

**Interfaces:**
- Consumes: `timeline::remaining_in_bar`, `staff::*`.
- Produces: `edit::Editor { tool: Tool, dotted: bool, rest_mode: bool, selected: Option<(Hand, usize)> }`, với `enum Tool { Whole, Half, Quarter, Eighth, Sixteenth, Triplet }`. Các hàm:
  - `fn duration(&self) -> Option<Duration>`: kết hợp `tool` và `dotted`. Trả `None` khi chọn chùm ba, hoặc khi chấm không áp dụng (Sixteenth chấm, Whole chấm).
  - `fn can_add(&self, l: &Lesson, hand: Hand) -> bool`: còn chỗ trong ô và trường độ vừa chỗ trống. Chùm ba cần chỗ trống bắt đầu ở đầu phách và còn ≥ 12 tick.
  - `fn add(&mut self, l: &mut Lesson, hand: Hand, diatonic: i32) -> Option<Pitch>`: thêm vào cuối tay đó (dấu lặng nếu `rest_mode`). Chùm ba thêm 3 nốt cùng cao độ; người dùng đổi từng nốt sau. Trả cao độ để app phát thử.
  - `fn set_pitch(l: &mut Lesson, at: (Hand, usize), diatonic: i32)`: giữ `alter`; nếu là dấu lặng thì đổi thành nốt.
  - `fn set_alter(l: &mut Lesson, at: (Hand, usize), alter: i8)`
  - `fn toggle_rest(l: &mut Lesson, at: (Hand, usize))`: nốt thành lặng thì mất cao độ; lặng thành nốt thì dùng C4 hoặc C3 theo tay.
  - `fn delete_last(l: &mut Lesson, hand: Hand)`: xóa cả nhóm nếu là chùm ba.
  - `fn add_bar(l: &mut Lesson) -> bool`: tăng `bars` thêm 1; trả `false` và giữ nguyên khi đã là 8.
  - `fn resize(l: &Lesson, beats: u8, bars: u8) -> Resize`, với `enum Resize { Same(Lesson), NeedsConfirm(Lesson) }`. Bỏ các ô nhịp thừa; nếu đổi nhịp thì xóa nốt của cả hai tay. `NeedsConfirm` khi có nốt bị mất.
  - Chỉ số `(Hand, usize)` đánh theo phần tử: chùm ba chiếm 3 chỉ số, giống `shown_accidentals`.

- [ ] **Step 1: Viết test hỏng**

```rust
#[test] fn add_until_bar_full() {
    let mut l = empty(4, 1); let mut e = Editor::default(); // Quarter
    for _ in 0..4 { assert!(e.can_add(&l, Hand::Right)); e.add(&mut l, Hand::Right, c4()); }
    assert!(!e.can_add(&l, Hand::Right));
}
#[test] fn too_long_duration_disabled() {
    let mut l = empty(3, 1); let mut e = Editor::default();
    e.tool = Tool::Half; e.add(&mut l, Hand::Left, c3());
    assert!(!e.can_add(&l, Hand::Left)); // 12 ticks left, half needs 24
    e.tool = Tool::Quarter; assert!(e.can_add(&l, Hand::Left));
}
#[test] fn triplet_only_on_beat() {
    let mut l = empty(4, 1); let mut e = Editor::default();
    e.tool = Tool::Eighth; e.add(&mut l, Hand::Right, c4());
    e.tool = Tool::Triplet; assert!(!e.can_add(&l, Hand::Right));
}
#[test] fn pitch_edit_keeps_time() {
    let mut l = empty(4, 1); let mut e = Editor::default();
    e.add(&mut l, Hand::Right, c4());
    set_pitch(&mut l, (Hand::Right, 0), g4());
    set_alter(&mut l, (Hand::Right, 0), 1);
    assert_eq!(l.right[0], Item::Single { dur: Duration::Quarter,
        elem: Element::Note(Pitch { step: Step::G, octave: 4, alter: 1 }) });
}
#[test] fn delete_last_removes_whole_triplet() {
    let mut l = empty(4, 1); let mut e = Editor::default();
    e.tool = Tool::Triplet; e.add(&mut l, Hand::Right, c4());
    delete_last(&mut l, Hand::Right);
    assert!(l.right.is_empty());
}
#[test] fn add_bar_stops_at_eight() {
    let mut l = empty(4, 7);
    assert!(add_bar(&mut l)); assert_eq!(l.bars, 8);
    assert!(!add_bar(&mut l)); assert_eq!(l.bars, 8);
}
#[test] fn shrink_needs_confirm() {
    let mut l = empty(4, 2); let mut e = Editor::default();
    e.tool = Tool::Whole; e.add(&mut l, Hand::Right, c4()); e.add(&mut l, Hand::Right, c4());
    assert!(matches!(resize(&l, 4, 1), Resize::NeedsConfirm(_)));
    assert!(matches!(resize(&empty(4, 2), 4, 1), Resize::Same(_)));
    assert!(matches!(resize(&l, 3, 2), Resize::NeedsConfirm(_)));
}
```

- [ ] **Step 2–4:** chạy thấy hỏng, viết `edit.rs`, chạy thấy qua.
- [ ] **Step 5: Nối chuột vào khuông trong `app.rs` và `draw.rs`.**
  - Rê chuột trên khuông của một tay: hiện nốt xem trước mờ ở tick kế tiếp của tay đó, tại bậc gần con trỏ nhất (đã kẹp vào khoảng cho phép). Thanh trạng thái hiện `Tay · Ô · Phách · TênNốt`.
  - Bấm: `add`, phát thử nốt 0.4 s, đánh dấu chưa lưu.
  - Bấm vào đầu nốt có sẵn (trong 8 px): chọn nốt đó. Kéo dọc: `set_pitch` theo từng bậc, phát thử khi nhả chuột.
  - Thanh công cụ:
    - Nút trường độ nào không `can_add` thì mờ.
    - ♯ ♭ ♮ áp cho nốt đang chọn.
    - "Dấu lặng" bật `rest_mode`; nếu đang chọn một phần tử thì `toggle_rest`.
    - "Xóa nốt cuối" chạy cho tay đang hover hoặc tay của nốt đang chọn.
  - Chuột phải lên khuông: menu ngữ cảnh có "Thêm ô nhịp" (`add_bar`, mờ khi đủ 8 ô).
  - Đổi nhịp hoặc số ô: gọi `resize`. Nếu `NeedsConfirm` thì hiện hộp "Một số nốt sẽ bị xóa. Tiếp tục?"; chọn Hủy thì giữ nguyên.
- [ ] **Step 6: Kiểm tra bằng tay.** Soạn lại bài trong hình: tay phải `C4 E4 G4 A4 | G4 E4 D4 C4` (nốt đen), tay trái `G2 B2 | G2 B2` (nốt trắng). Chọn nốt thứ 3, kéo lên một bậc, bấm ♯. Expected: hình giống mockup; thanh trạng thái hiện "Tay phải · Ô 1 · Phách 3 · La♯4" (hoặc tên đúng theo vị trí); dấu ♯ hiện trước nốt.
- [ ] **Step 7: Commit** — `git commit -m "Add pitch editing on the grand staff"`

### Task 9: Lưu, xuất, nghe thử và kiểm tra toàn bộ

**Files:**
- Modify: `desktop/src/app.rs`

**Interfaces:**
- Consumes: `Store::save`, `file::to_json`, `timeline::fill_rests`, `Engine`, `Score::from_lesson`.

- [ ] **Step 1: Lưu.**
  - Bấm "Lưu" (hoặc Ctrl+S): làm trên bản sao của bài; `fill_rests`, kiểm tra tên rồi `store.save`.
  - Thành công: thay bài đang mở bằng bản đã điền lặng, bỏ đánh dấu chưa lưu, làm mới danh sách.
  - `DuplicateName` hoặc tên trống: hiện lỗi cạnh ô tên, không lưu.
  - Mọi kết quả đều ghi log.
- [ ] **Step 2: Xuất bài.** Nếu có thay đổi chưa lưu thì lưu trước. Mở hộp lưu file của `rfd`, đặt sẵn tên `<tên bài>.tapnotes` và lọc đuôi `.tapnotes`, rồi ghi `to_json`. Lỗi ghi file thì hiện thông báo và ghi log `error`.
- [ ] **Step 3: Nghe thử.**
  - `Engine::start(Score::from_lesson(&filled, metronome = true), tempo, lead_in 0.2)`, với `filled` là bản sao đã `fill_rests`.
  - Mỗi khung hình tô sáng phần tử đang vang ở mỗi tay, theo `now_tick` so với `onsets`.
  - Nút đổi thành "■ Dừng". Khi `finished()` hoặc bấm Dừng thì drop engine.
  - Không mở được âm thanh, hoặc `failed()`: hiện lỗi và ghi log.
- [ ] **Step 4: Đóng app.** Nếu chưa lưu thì hỏi "Lưu / Không lưu / Hủy", dùng `ViewportCommand::CancelClose` để chặn việc đóng khi chọn Hủy. Chuyển sang bài khác khi chưa lưu cũng hỏi như vậy.
- [ ] **Step 5: Kiểm tra toàn bộ bằng tay.** Expected cho mỗi bước:
  - Soạn bài trong hình rồi lưu, tắt app, mở lại: bài còn nguyên, gồm tên nốt, quãng tám và dấu hóa.
  - Xuất ra file `Giai điệu đầu tiên.tapnotes`, chép vào `core/tests/data/giai-dieu.tapnotes`. Thêm test `exported_file_reimports` trong `core/tests/file_data.rs`: `from_json` đọc được, tên là "Giai điệu đầu tiên", tay phải có 8 nốt, nốt thứ 3 mang đúng cao độ đã soạn.
  - Nghe thử: nốt sáng theo tiếng, hai tay vang cùng lúc.
  - Sửa mà không lưu rồi đóng: app hỏi.
  - Cho ô tên trùng với bài khác: không lưu được.
- [ ] **Step 6: Chạy toàn bộ test.** Run: `cargo test --workspace`. Expected: tất cả qua.
- [ ] **Step 7: Commit** — `git commit -m "Add save, export and preview playback"`
