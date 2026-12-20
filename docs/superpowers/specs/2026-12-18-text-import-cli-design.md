# `tapnotes-cli`: để AI agent xem, kiểm tra và thêm bài — thiết kế

Ký hiệu: **[Bạn]** là điều bạn đã nói hoặc chọn. **[Đề xuất]** là điều tôi tự quyết, bạn sửa được.

## Mục đích

**[Bạn]** AI agent tự viết bài mới cho TapNotes: xem đang có bài nào, đọc bài làm mẫu, viết file text, kiểm tra, thêm vào app desktop. Bạn chỉ cần nhờ rồi mở app.

## Mục tiêu

- **[Bạn]** CLI đọc file text viết bằng ký hiệu số đếm (`1 2 &`) có cao độ. Tên bài tùy chọn, mặc định `Untitled`.
- **[Bạn]** Nhịp chọn bằng cờ `--beats`, không khai báo trong file.
- **[Bạn]** Bài được ghi thẳng vào dữ liệu của app desktop (`%APPDATA%\TapNotes\tapnotes.db`).
- **[Đề xuất]** Một định dạng chặt, một cách viết cho một ý, để agent viết đúng ngay.
- **[Đề xuất]** Lỗi chỉ rõ dòng, ô nhịp và nguyên nhân, bằng tiếng Việt.

## Không làm

- Không sửa, không xóa bài. CLI chỉ đọc và thêm.
- Không xuất hay nhập file `.tapnotes`.
- Không làm MCP server.
- Không có dấu nối, nốt đôi hay hợp âm. Mô hình bài chưa hỗ trợ.
- Không làm app đang mở tự tải lại danh sách. Mở lại app (hoặc lưu một bài) thì thấy bài mới.

## Các cách làm đã cân nhắc

| Cách | Đánh đổi |
|---|---|
| **A. Ghi vào `tapnotes.db` qua `Store`** — **[Bạn] chọn** | Thấy đúng bài của bạn, không cần bước nhập. App đang mở phải mở lại. |
| B. Ghi file `.tapnotes` vào thư mục | Không đụng dữ liệu, nhưng app desktop không nhập được file. |
| C. MCP server | Agent gọi như tool, nhưng tốn công hơn nhiều. |

CLI là binary riêng vì `tapnotes.exe` bản release có `windows_subsystem = "windows"`, không in được ra console.

## Lệnh

```
tapnotes-cli list
tapnotes-cli show <tên bài>
tapnotes-cli check <file.txt> [--name <tên>] [--beats 2|3|4] [--tempo <40..200>]
tapnotes-cli add   <file.txt> [--name <tên>] [--beats 2|3|4] [--tempo <40..200>]
tapnotes-cli --help
```

Mặc định: `--name Untitled`, `--beats 4`, `--tempo 80`. File đầu vào là UTF-8.

| Lệnh | Việc làm | In ra khi thành công |
|---|---|---|
| `list` | bài có sẵn và bài đã lưu | mỗi bài một dòng, cách nhau bằng tab: tên, nhịp (`2/4`), số ô, tempo, `có sẵn` hoặc `của bạn` |
| `show` | một bài, tìm theo tên đúng | định dạng text, dòng đầu là ghi chú `# <tên>, --beats N --tempo T` |
| `check` | làm mọi bước của `add` trừ ghi | `Hợp lệ` |
| `add` | kiểm tra rồi thêm | `Đã thêm "<tên>"` |

Lỗi: in ra `stderr`, thoát mã 1. Thành công: thoát mã 0.

**[Đề xuất]** Quy tắc tên:
- Có `--name` mà trùng bài đã lưu hoặc bài có sẵn thì báo lỗi.
- Không có `--name` thì dùng `Untitled`, đã có thì `Untitled (2)`… (`file::unique_name`).

**[Đề xuất]** Không dùng `clap`, đọc tham số bằng `std::env::args`. CLI không dùng `applog`.

## Định dạng file text

Chi tiết ở `docs/score-text-format.md`. Luật parse:

- `R:` tay phải, `L:` tay trái, mỗi tay tối đa một dòng. Dòng không tiền tố là tay phải. Dòng trống và dòng bắt đầu bằng `#` bỏ qua.
- `|` ngăn ô. Hai dòng phải cùng số ô (1 đến `MAX_BARS`). Tay thiếu dòng thì toàn dấu lặng (`timeline::fill_rests`).
- Token: `số_đếm` hoặc `số_đếm/cao_độ`. Cao độ `A`–`G`, `#` hoặc `b` tùy chọn, một chữ số quãng tám bắt buộc; `r` là dấu lặng. Không có `/…` thì Đô4 (phải), Đô3 (trái).
- Tick trong ô: số nguyên `b` là `(b-1)*12`; `e` `&` `a` là phách đứng trước `+3` `+6` `+9`, hoặc phách ghi kèm (`2&`) khi phách đó không có nốt đầu phách; `la` `li` là `+4` `+8`.
- Trường độ = khoảng tới token kế, token cuối kéo tới hết ô. Phải là một giá trị của `Duration::ticks`.
- Mỗi ô bắt đầu ở `1`. Số đếm tăng dần, số nguyên không vượt `beats`.
- Chùm ba đủ `b la li`, phách đó không có `e` `&` `a`; sau `li` là phách kế tiếp hoặc hết ô. Tạo `Item::Triplet`.
- Phần còn lại (khuông, tempo, tên) do `validate` kiểm tra.

`show` làm chiều ngược lại và luôn viết đủ cao độ. Mọi bài qua được `validate` đều viết ra được.

## Đơn vị mã

- `core/src/text.rs`: `parse(text, name, beats, tempo) -> Result<Lesson, TextError>` và `write(&Lesson) -> String`.
- `core/src/store.rs`: thêm `data_dir()`, chuyển từ `desktop/src/main.rs` (kèm test), để app và CLI dùng chung một đường dẫn.
- `cli/`: thành viên mới của workspace, binary `tapnotes-cli`, dùng `Store`, `builtins::all`, `text`. Tạo thư mục dữ liệu nếu chưa có.
- `AGENTS.md` ở gốc repo trỏ tới tài liệu định dạng; `CLAUDE.md` chứa `@AGENTS.md`.
- `README.md`: thêm mục CLI.

## Kiểm thử

- `parse`: ví dụ trong tài liệu định dạng, mỗi luật một ca lỗi (đúng số dòng, số ô), nhịp 2/4 và 3/4, chùm ba, hai tay lệch số ô.
- Round trip: `parse(write(bài))` bằng bài gốc với mọi bài có sẵn.
- CLI: hàm `run(args, db_path)` chạy trên database tạm (`tempfile`): `add` rồi `list` và `show`; trùng tên bị từ chối; `check` không thêm bài. Test không đụng dữ liệu thật.

## Việc để người xây quyết

- Câu chữ của từng lỗi, miễn nêu được dòng, ô và nguyên nhân.
