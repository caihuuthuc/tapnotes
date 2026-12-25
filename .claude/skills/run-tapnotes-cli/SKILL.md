---
name: run-tapnotes-cli
description: Viết, kiểm tra và thêm bài nhạc TapNotes bằng tapnotes-cli; xem (list), đọc (show), vẽ khuông nhạc và nghe (preview) bài hay Song. Use when asked to write, add, list, show, check, see or hear a TapNotes lesson or Song, "thêm bài nhạc", "viết bài tập nhịp", or to run tapnotes-cli.
---

# tapnotes-cli

CLI đọc và thêm bài vào app desktop TapNotes. Chạy mọi lệnh ở gốc repo (Windows, PowerShell). Lần đầu `cargo` phải build nên lâu hơn.

**Đọc `docs/score-text-format.md` trước khi viết bài.** Đó là đặc tả đầy đủ của file text.

## Thêm một bài

1. Xem bài đang có, lấy một bài làm mẫu:

```powershell
cargo run -q -p tapnotes-cli -- list
```

```powershell
cargo run -q -p tapnotes-cli -- show "Chùm ba"
```

2. Viết bài vào một file tạm, không để trong repo:

```powershell
Set-Content -Encoding utf8 "$env:TEMP\bai.txt" "R: 1/E4 2& 3 4 | 1 la li 2/r 3 4`nL: 1/C3 3/G2 | 1"
```

3. Kiểm tra, sửa tới khi in `Hợp lệ`:

```powershell
cargo run -q -p tapnotes-cli -- check "$env:TEMP\bai.txt" --beats 4 --name "Đảo phách thử"
```

4. Thêm, rồi báo người dùng tên bài và nhắc mở lại app:

```powershell
cargo run -q -p tapnotes-cli -- add "$env:TEMP\bai.txt" --beats 4 --tempo 80 --name "Đảo phách thử"
```

**Trong app Claude (desktop), chạy `add` và `list` bằng công cụ `run_in_terminal`, và để file bài trong Documents.** Bash và PowerShell của agent ghi vào một bản `%APPDATA%` riêng: `list` ở đó vẫn thấy bài, nhưng app của người dùng thì không. Xong khi `list` trong terminal in ra tên bài mới.

`add` ghi vào dữ liệu thật (`%APPDATA%\TapNotes\tapnotes.db`) và CLI **không sửa, không xóa được**. Chỉ `add` khi người dùng muốn có bài đó.

## Xem và nghe một bài

`preview` nhận tên bài, tên Song trong Thị tấu, hoặc một file text. Nó ghi `<tên>.svg` (khuông nhạc hai tay kèm tên nốt) và `<tên>.wav` (đếm vào, tiếng click và nốt). Muốn người dùng duyệt giai điệu thì gửi họ hai file này:

```powershell
cargo run -q -p tapnotes-cli -- preview "Khúc hoan ca" --out target/preview
```

Agent muốn tự nhìn thì đổi SVG sang PNG bằng Edge; tên file không dấu, đường dẫn đầy đủ. Lệnh trả về trước khi ảnh ghi xong, nên chờ vài giây:

```powershell
& "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe" --headless --user-data-dir="$env:TEMP\tapnotes-edge" --window-size=740,1000 --screenshot="$env:TEMP\bai.png" "file:///$env:TEMP/bai.svg"
```

## Thêm một Song

Song nằm trong `core/src/songs.rs`, không thêm bằng `add`. Repo công khai: chỉ lấy dân ca và giai điệu hết bản quyền. Ghi cạnh mỗi Song nguồn của giai điệu và điều cho thấy được dùng tự do; nguồn ghi tên tác giả còn bản quyền thì tìm bản khác hoặc hỏi người dùng.

Nơi đã tìm được bản nhạc có khuông:

- Dân ca: `hopamviet.vn/sheet`, `truongca.com`, `sheetnhachay.com`, `vnguitar.net`, sách giáo khoa Âm nhạc (ảnh trang sách, video bài giảng).
- Giai điệu nước ngoài: bài Wikipedia về bản nhạc, Wikimedia Commons.
- MuseScore chặn bot: dùng nguồn khác.

Dân ca có nhiều dị bản: so hai nguồn, ghi chỗ khác nhau, rồi gửi file `preview` để người dùng nghe duyệt.

## Thử mà không đụng dữ liệu thật

Đổi `APPDATA` cho riêng cửa sổ này, rồi chạy các lệnh trên:

```powershell
$env:APPDATA = "$env:TEMP\tapnotes-try"
```

## Gotchas

- `--beats` không nằm trong file. Quên cờ thì nhịp là 4/4.
- `--beats 6` là nhịp 6/8: số đếm `1`..`6` là móc đơn, `&` là móc kép ở giữa, không có `e`, `a`, `la`, `li`. `--tempo` ở 6/8 đếm nốt đen chấm.
- Ở 4/4, `1 2 &` bị lỗi: `&` kéo dài 30 tick. Viết `1 2 & 3`.
- Nốt rơi vào giữa phách mà phách đó không có nốt đầu: viết `2&`, không viết `&`.
- Sai thì thoát mã 1, lỗi ở `stderr`, có số dòng và số ô.

## Test

```powershell
cargo test -p tapnotes-cli
```

```powershell
cargo test -p tapnotes-core
```

Chạy nhiều package trong một lệnh đôi khi gặp `Access is denied (os error 5)` ở file test vừa build. Chạy riêng package đó.
