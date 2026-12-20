# TapNotes

App học nhịp nốt nhạc bằng hai tay: tay phải theo khuông khoá sol, tay trái theo khuông khoá fa.

- **Desktop (Windows)**: soạn bài. Viết nốt, nghe thử, lưu bài, xuất file `.tapnotes` để chia sẻ.
- **Web** (điện thoại và máy tính): tập luyện, gõ theo bài.
- **Android**: như bản web, viết bằng Kotlin.

## Cấu trúc thư mục

| Thư mục | Nội dung |
|---|---|
| `core/` | Phần Rust dùng chung: mô hình bài, định dạng file, lưu SQLite, âm thanh |
| `cli/` | `tapnotes-cli`: xem, kiểm tra và thêm bài từ file text |
| `desktop/` | App soạn bài (egui), file chạy `tapnotes` |
| `web/` | App web (Leptos) |
| `ffi/` | Cầu nối Rust cho app Android (UniFFI) |
| `android/` | App Android (Kotlin, Compose) |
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

## CLI

`tapnotes-cli` xem, đọc, kiểm tra và thêm bài vào dữ liệu của app desktop:

```powershell
cargo run -q -p tapnotes-cli -- --help
```

Định dạng file text: [docs/score-text-format.md](docs/score-text-format.md).

## Test

```powershell
cargo test --workspace
```

## Dữ liệu của app

Tất cả nằm trong `%APPDATA%\TapNotes`:

- `tapnotes.db`: các bài đã lưu (SQLite).
- `logs\app.<ngày>.log`: log.
- `applog.conf`: tự tạo nếu muốn log chi tiết hơn. Ghi một dòng `level=debug`. Khoảng 1 giây sau là có hiệu lực, không cần mở lại app.

## Web

App web tĩnh (Leptos, chạy trong trình duyệt): chọn bài có sẵn hoặc nhập file `.tapnotes` xuất từ app desktop, chỉnh BPM, bấm Chạy rồi gõ theo. Nửa trái màn hình là tay trái, nửa phải là tay phải; trên máy tính dùng phím `F` và `J`. Mỗi lượt xong hiện độ lệch từng nốt, tính bằng ms (âm là sớm). Bài nhập lưu trên máy đang dùng.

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

## Android

App native, cùng chức năng và giao diện với bản web, chạy ở màn hình ngang. Khác ở cách chạy: khi đang dừng, chạm vào giữa màn hình (dấu ▶) để chạy; dừng bằng nút hoặc cử chỉ Quay lại.

Cần Android Studio (SDK, NDK) và cài một lần:

```powershell
rustup target add aarch64-linux-android x86_64-linux-android
```

```powershell
cargo install cargo-ndk
```

Build thư viện Rust (thêm `-Emulator` nếu chạy trên máy ảo):

```powershell
powershell -ExecutionPolicy Bypass -File scripts/build-android.ps1
```

Rồi build APK, hoặc mở thư mục `android` bằng Android Studio và bấm Run:

```powershell
$env:JAVA_HOME = 'C:\Program Files\Android\Android Studio\jbr'; .\android\gradlew.bat -p android assembleDebug
```

APK nằm ở `android/app/build/outputs/apk/debug/app-debug.apk`.

### Bản phát hành (đã ký)

Một lệnh build và ký APK cho máy thật (arm64):

```powershell
powershell -ExecutionPolicy Bypass -File scripts/release-android.ps1
```

Lần đầu, lệnh tạo khoá ký ở `%USERPROFILE%\tapnotes-release.jks` và hỏi mật khẩu; các lần sau chỉ hỏi mật khẩu để ký. Để khỏi gõ, ghi `TAPNOTES_KEY_PASSWORD=<mật khẩu>` vào file `.env` ở thư mục gốc (git bỏ qua file này; mật khẩu nằm dạng chữ thường trên máy). Sao lưu file này cùng mật khẩu: mất thì không cập nhật được app đã cài. Dùng khoá ở chỗ khác bằng `-Keystore <đường dẫn>`.

APK ra ở `android/app/build/outputs/apk/release/tapnotes.apk`. Trước mỗi bản mới, tăng `versionCode` trong `android/app/build.gradle.kts`. Nếu máy đang cài bản debug thì gỡ ra trước, vì khác khoá ký.

