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
| `web/` | App web (Leptos) |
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

App web tĩnh (Leptos, chạy trong trình duyệt), thay cho app Android: chọn bài có sẵn hoặc nhập file `.tapnotes` xuất từ app desktop, chỉnh BPM, bấm Chạy rồi gõ theo. Nửa trái màn hình là tay trái, nửa phải là tay phải; trên máy tính dùng phím `F` và `J`. Mỗi lượt xong hiện độ lệch từng nốt, tính bằng ms (âm là sớm). Bài nhập lưu trên máy đang dùng.

Dòng độ trễ trong kết quả cho biết số ms đáng tin đến đâu:

- `Độ trễ ước lượng`: lấy từ trình duyệt, không tính độ trễ chạm và có thể sai với tai nghe Bluetooth.
- `Độ trễ đã hiệu chỉnh`: đo bằng nút `Hiệu chỉnh tay` trong ngăn điều hướng.
- `Chưa hiệu chỉnh`: trình duyệt không báo gì; nên hiệu chỉnh tay.

Cần cài một lần:

```powershell
rustup target add wasm32-unknown-unknown
```

```powershell
cargo install trunk --version 0.22.2 --locked
```

Chạy thử tại <http://localhost:8080>:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/build-web.ps1
```

Chỉ build bản phát hành: thêm `-NoServe`. Kết quả nằm ở `web/dist/` (git bỏ qua), đặt lên máy chủ file tĩnh nào cũng được. Cài như app và chạy offline cần HTTPS.
