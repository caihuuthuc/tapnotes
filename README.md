# TapNotes

App học nhịp nốt nhạc bằng hai tay: tay phải theo khuông khoá sol, tay trái theo khuông khoá fa.

- **Desktop (Windows)**: soạn bài. Viết nốt, nghe thử, lưu bài, xuất file `.tapnotes` để chia sẻ.
- **Android**: tập luyện, gõ lên màn hình theo bài (đang làm).

## Cấu trúc thư mục

| Thư mục | Nội dung |
|---|---|
| `core/` | Phần Rust dùng chung: mô hình bài, định dạng file, lưu SQLite, âm thanh |
| `desktop/` | App soạn bài (egui), file chạy `tapnotes` |
| `ffi/` | Cầu nối UniFFI giữa `core` và Android |
| `android/` | App Android (Kotlin/Compose) |
| `web/` | App web (HTML/JS + cầu nối WASM) |
| `scripts/` | Script build |

## Cần cài (desktop)

- Windows 10/11.
- Rust 1.88 trở lên (edition 2024): <https://rustup.rs>.
- MSVC C++ build tools (Visual Studio Build Tools, mục "Desktop development with C++"). Toolchain Rust MSVC và SQLite đi kèm cần nó.
- Crate `applog` đặt **cạnh** repo này, hai thư mục ngang hàng:

  ```
  D:\GitHub\tapnotes\
  D:\GitHub\applog-crate\
  ```

  `desktop/Cargo.toml` trỏ tới nó bằng `path = "../../applog-crate"`.

## Build và chạy desktop

Mọi lệnh chạy ở thư mục gốc của repo.

Chạy bản debug (có thêm cửa sổ console):

```powershell
cargo run -p tapnotes-desktop
```

Build và chạy bản release bằng một lệnh (không có console):

```powershell
cargo run -p tapnotes-desktop --release
```

Chỉ build bản release, không chạy:

```powershell
cargo build -p tapnotes-desktop --release
```

File chạy nằm ở `target\release\tapnotes.exe`. Sau khi build, chạy trực tiếp:

```powershell
.\target\release\tapnotes.exe
```

`tapnotes.exe` là một file duy nhất, chép đi đâu cũng chạy được.

Nếu build báo `Access is denied` thì `tapnotes.exe` vẫn đang chạy. Tắt nó trước:

```powershell
taskkill /IM tapnotes.exe /F
```

## Test

```powershell
cargo test --workspace
```

## Dữ liệu của app

Tất cả nằm trong `%APPDATA%\TapNotes`:

- `tapnotes.db`: các bài đã lưu (SQLite).
- `logs\app.<ngày>.log`: log.
- `applog.conf`: tự tạo nếu muốn log chi tiết hơn. Ghi một dòng `level=debug`. Khoảng 1 giây sau là có hiệu lực, không cần mở lại app.

## Android

App Android gọi thư viện Rust (`ffi/`) qua UniFFI. Build gồm hai bước: build thư viện `.so` và sinh code Kotlin, rồi build app bằng Gradle.

### Cần cài (Android)

- Android Studio, kèm Android SDK và **NDK (Side by side)** (SDK Manager → SDK Tools).
- Target Rust cho Android và `cargo-ndk`:

  ```powershell
  rustup target add aarch64-linux-android x86_64-linux-android
  cargo install cargo-ndk
  ```

- Máy thật cần bật USB debugging. Muốn chạy máy ảo thì tạo emulator trong Android Studio.

### Bước 1: build thư viện Rust và sinh Kotlin

Ở thư mục gốc của repo. Script tự tìm NDK trong `%LOCALAPPDATA%\Android\Sdk\ndk` (hoặc dùng `ANDROID_NDK_HOME` nếu đã đặt).

Máy thật (arm64):

```powershell
powershell -ExecutionPolicy Bypass -File scripts/build-android.ps1
```

Máy ảo (thêm x86_64):

```powershell
powershell -ExecutionPolicy Bypass -File scripts/build-android.ps1 -Emulator
```

Kết quả: `android/app/src/main/jniLibs/` (file `libtapnotes_ffi.so`) và `android/app/src/main/java/uniffi/` (code Kotlin). Cả hai bị git bỏ qua nên **phải chạy bước này sau khi clone** và mỗi khi sửa `core/` hoặc `ffi/`.

### Bước 2: build và cài app

Cách dễ nhất: mở thư mục `android/` bằng Android Studio, chọn thiết bị, bấm Run.

Hoặc dùng dòng lệnh (cần `JAVA_HOME`, ví dụ JDK đi kèm Android Studio):

```powershell
$env:JAVA_HOME = "C:\Program Files\Android\Android Studio\jbr"
cd android
.\gradlew.bat installDebug
```

Chỉ build file APK, không cài:

```powershell
.\gradlew.bat assembleDebug
```

APK nằm ở `android\app\build\outputs\apk\debug\app-debug.apk`.

Bản máy thật chỉ có `arm64-v8a`; chạy trên emulator phải build với `-Emulator`.

## Web

App web thay cho app Android: chọn bài, chỉnh nhịp độ, bấm Chạy để đếm ngược 3 2 1 rồi chơi bài. `core/` được build ra WASM (`web/`), giao diện là HTML/JS thuần trong `web/`.

Cần cài một lần:

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130
```

Build và mở tại <http://localhost:8080> (cần Python để chạy server tĩnh):

```powershell
powershell -ExecutionPolicy Bypass -File scripts/build-web.ps1
```

Chỉ build, không chạy server: thêm `-NoServe`. Kết quả nằm ở `web/pkg/` (git bỏ qua). Trình duyệt chỉ phát tiếng sau khi người dùng chạm, nên nút Chạy là lần chạm đầu.
