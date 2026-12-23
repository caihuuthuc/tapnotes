# TapNotes

App học nhịp nốt nhạc bằng hai tay: tay phải theo khuông khoá sol, tay trái theo khuông khoá fa.

- **Desktop (Windows)**: soạn bài. Viết nốt, nghe thử, lưu bài, xuất file `.tapnotes` để chia sẻ.
- **Android**: tập luyện, gõ theo bài.
- **Web**: ngừng phát triển (deprecated), dùng bản Android.

## Cấu trúc thư mục

| Thư mục | Nội dung |
|---|---|
| `core/` | Phần Rust dùng chung: mô hình bài, định dạng file, lưu SQLite, âm thanh |
| `cli/` | `tapnotes-cli`: xem, kiểm tra và thêm bài từ file text |
| `desktop/` | App soạn bài (egui), file chạy `tapnotes` |
| `web/` | App web (Leptos), ngừng phát triển |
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
cargo test --workspace --exclude tapnotes-web
```

Chạy riêng một lớp test Kotlin khi đang sửa màn hình (bỏ `-Only` để chạy hết):

```powershell
powershell -ExecutionPolicy Bypass -File scripts/test-kotlin.ps1 -Only TheoryScreenTest
```

Kiểm tra trước khi push (chạy test và clippy; thêm `-Android` để build và test cả app Android):

```powershell
powershell -ExecutionPolicy Bypass -File scripts/check.ps1
```

Chỗ đặt test, đã thống nhất cho mọi thay đổi:

- `core`: luật của bài tập và âm thanh, gọi qua hàm `pub` của module. Test của bài tập được dùng thêm `ask_for` để đặt sẵn câu hỏi và `choice` để biết đáp án. Không thấy được màn hình.
- `ffi`: những gì chỉ có ở cầu nối, gọi qua các object mà Kotlin dùng.
- `android/app/src/test`: màn hình Compose với trainer giả. Bắt lỗi về đồng hồ, bộ hẹn giờ và chuyển trang; cho thời gian trôi bằng `rule.pass(ms)`. Không nghe được âm thanh thật.

GitHub chạy lệnh này với `-Android` cho mỗi PR vào `develop`, và lại một lần sau khi merge.

Để git tự chạy lệnh trên mỗi lần push, bật một lần cho mỗi bản clone:

```powershell
git config core.hooksPath scripts/hooks
```

Git worktree trong `.claude/worktrees/` cần một junction tới `applog-crate`, vì `desktop/Cargo.toml` trỏ bằng đường dẫn tương đối. Tạo một lần:

```powershell
New-Item -ItemType Junction -Path .claude\worktrees\applog-crate -Target ..\applog-crate
```

Junction trỏ vào mã nguồn thật: đừng xoá đệ quy `.claude\worktrees` hay chạy `git clean -X` khi nó còn đó. Gỡ riêng junction bằng `cmd /c rmdir .claude\worktrees\applog-crate`.

## Nhịp và tốc độ

Bài viết ở nhịp 2/4, 3/4, 4/4 hoặc 6/8. BPM đếm số phách mỗi phút: nốt đen, còn ở 6/8 là nốt đen chấm, nên 60 BPM ở 6/8 là hai giây mỗi ô. Nhịp 6/8 đếm sáu móc đơn, click cả sáu và nhấn ở 1 và 4, đếm vào từ 6 về 1; nhịp này không dùng chùm ba. File `.tapnotes` của bài 6/8 cần bản app có nhịp 6/8.

## Dữ liệu của app

Tất cả nằm trong `%APPDATA%\TapNotes`:

- `tapnotes.db`: các bài đã lưu (SQLite).
- `logs\app.<ngày>.log`: log.
- `applog.conf`: tự tạo nếu muốn log chi tiết hơn. Ghi một dòng `level=debug`. Khoảng 1 giây sau là có hiệu lực, không cần mở lại app.

## Web (ngừng phát triển)

Không thêm tính năng, và `scripts/check.ps1` không còn kiểm tra bản này. Cách tập và cách chấm dưới đây cũng là của bản Android.

App web tĩnh (Leptos, chạy trong trình duyệt): chọn bài có sẵn hoặc nhập file `.tapnotes` xuất từ app desktop, chỉnh BPM, bấm Chạy rồi gõ theo. Nửa trái màn hình là tay trái, nửa phải là tay phải; trên máy tính dùng phím `F` và `J`. Mỗi lượt xong hiện lại bản nhạc, tô màu từng nốt: xanh lá là đúng (lệch tối đa 40 ms), cam là sớm, đỏ tía là trễ, xám là bỏ. Nốt không đúng có số ms lệch ở dưới (âm là sớm). Bài nhập lưu trên máy đang dùng.

Tập riêng từng tay: chọn `Trái` hoặc `Phải` trong ngăn điều hướng (`Hai tay` là mặc định). Chỉ tay được chọn bị chấm; tay kia vẫn phát tiếng nhưng nốt mờ đi, và gõ bên đó không tính.

Mức đạt: từ 80% số nốt gõ đúng, mỗi lần gõ thừa tính như thêm một nốt bỏ. Danh sách bài ghi BPM cao nhất đã đạt, riêng cho `Trái`, `Phải` và `Hai tay`; có dấu ✓ khi bằng hoặc hơn BPM gốc của bài. Tiến độ lưu trên máy đang dùng.

Chỉ có click: bật `Chỉ có click` trong ngăn điều hướng thì nốt không phát tiếng và không sáng lên, phải tự đọc nhịp. Tiến độ ghi chung với chế độ thường.

Dấu nối: nốt được nối không gõ lại, chỉ đếm qua. Gõ vào đó tính là gõ thừa. Trong app desktop, chọn nốt rồi bấm `Dấu nối` để nối nó với nốt liền trước.

Đọc nốt: chọn `Đọc nốt` ở trang chủ, rồi chọn một trong tám cấp: năm nốt đầu, cả khuông (khoá Sol, khoá Fa), dòng kẻ phụ, dấu thăng và giáng, hoá biểu tới bốn dấu. Cấp nào cũng vào được ngay. Mỗi lần hiện một nốt, bấm tên của nó; app phát âm nốt đó và báo đúng hay sai ngay. Từ cấp 6, chọn `♭ Giáng`, `Thường` hoặc `♯ Thăng` trước khi bấm tên. Đúng thêm một điểm, sai bớt một điểm, đủ 20 điểm là qua cấp. Trung bình dưới 3 giây mỗi nốt được hai sao, dưới 1,5 giây được ba sao. Nốt vừa sai hiện lại nhiều hơn. Trên máy tính: phím `1` đến `7` cho Đô đến Si, mũi tên lên và xuống để đổi dấu.

Nhạc lý: chọn `Nhạc lý` ở trang chủ, rồi chọn chủ đề; bản web chỉ có `Quãng`. Mỗi câu hiện hai nốt cạnh nhau, nốt thấp trước, bấm tên quãng. Bảy cấp: đếm tới 5 ở khoá Sol, đếm tới 8 ở hai khoá, quãng 2 và 3, quãng 4 và 5, quãng 6 và 7, tất cả với nốt không dấu, tất cả với ♯ và ♭. Mỗi cấp có một trang giải thích, tự mở lần đầu, xem lại bằng nút `?` (đồng hồ dừng trong lúc xem). Trả lời xong, hai nốt phát lần lượt; trả lời sai thì hiện thêm bàn phím đàn đánh dấu hai nốt. Điểm tính như Đọc nốt. Hai sao cần trung bình dưới 5 giây mỗi câu ở cấp 1–2 và dưới 8 giây từ cấp 3; ba sao cần dưới 2,5 và 4 giây. Trên máy tính: phím số bấm đáp án theo thứ tự, trừ hai cấp có 14 đáp án.

Lặp bài: bật `Lặp bài` trong ngăn điều hướng, bài tự chạy lại tới khi dừng. Lúc đếm vào hiện kết quả lần trước; khi dừng hiện kết quả của lần trọn vẹn gần nhất.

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

App native, cùng chức năng và giao diện với bản web và có thêm Luyện tai, Gam và giọng và Hợp âm, chạy ở màn hình ngang. Khác ở cách chạy: khi đang dừng, chạm vào giữa màn hình (dấu ▶) để chạy; dừng bằng nút hoặc cử chỉ Quay lại.

Luyện tai: chọn `Luyện tai` ở trang chủ, rồi chọn cấp. Mỗi câu tự phát hai nốt hoặc một hợp âm, bấm tên của nó; `Nghe lại` phát lại bao nhiêu lần cũng được, không mất điểm. Mười cấp: nốt sau cao hơn, thấp hơn hay bằng; 3 trưởng, 5 đúng và 8 đúng; quãng 3; quãng 2; quãng 4 và 5; quãng 6 và 7; mọi quãng, đi lên, đi xuống hoặc vang cùng lúc; hợp âm trưởng hay thứ; thêm giảm và tăng; hợp âm ba nốt hay bảy át. 4 tăng và 5 giảm nghe giống nhau nên chung một đáp án. Trả lời xong mới hiện khuông nhạc; hợp âm thì nghe thêm từng nốt rồi cả hợp âm; trả lời sai thì nghe đáp án đã chọn rồi tới đáp án đúng, chạm vào từng khuông để nghe lại. Trang giải thích và điểm như Quãng. Đồng hồ chạy từ lúc phát xong lần đầu: trung bình dưới 5 giây được hai sao, dưới 2,5 giây được ba sao. Máy không phát được tiếng thì app báo và không trừ điểm.

Gam và giọng: chọn `Nhạc lý` ở trang chủ, rồi `Gam và giọng`. Bảy cấp, cấp nào cũng hỏi ở cả khoá Sol và khoá Fa: hai nốt liền nhau cách nhau nửa cung hay một cung; bậc I đến VII của một nốt trong giọng trưởng; hoá biểu 0–2 dấu là giọng trưởng nào; hoá biểu 3–4 dấu; giọng thứ song song của một giọng trưởng; hoá biểu 0–4 dấu là giọng thứ nào; gam trưởng, thứ tự nhiên hay thứ hoà thanh. Giọng ghi kèm ký hiệu quốc tế, như Mi♭ trưởng (E♭) và Đô thứ (Cm). Trả lời xong thì nghe hai nốt đó, hoặc cả gam của giọng. Trang giải thích có bàn phím ghi `1` cung và `½` cung giữa các nốt của gam. Điểm tính như Quãng. Hai sao cần trung bình dưới 5 giây mỗi câu ở cấp 1–4, 8 giây ở cấp 5–6 và 10 giây ở cấp 7; ba sao cần nửa thời gian đó.

Hợp âm: chọn `Nhạc lý` ở trang chủ, rồi `Hợp âm`. Bảy cấp, cấp nào cũng hỏi ở cả khoá Sol và khoá Fa: hợp âm trưởng hay thứ; thêm giảm và tăng; tên của bảy hợp âm không có dấu; thể gốc, đảo 1 hay đảo 2; hợp âm ba nốt hay bảy át; bậc I, IV hay V trong giọng trưởng; bậc I, IV hay V trong giọng thứ. Ở giọng thứ, hợp âm bậc V là trưởng, có nốt giữa nâng nửa cung. Tên hợp âm ghi kèm ký hiệu, như La thứ (Am), Si giảm (B°), Đô tăng (C+) và Sol bảy (G7). Trả lời xong thì nghe từng nốt rồi cả hợp âm; trả lời sai thì hiện thêm bàn phím ghi số nửa cung giữa các nốt. Điểm tính như Quãng. Hai sao cần trung bình dưới 8 giây mỗi câu ở cấp 1–4, 5 giây ở cấp 5 và 10 giây ở cấp 6–7; ba sao cần nửa thời gian đó.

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

