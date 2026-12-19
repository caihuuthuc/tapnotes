# CLI đổi file text thành bài `.tapnotes` — thiết kế

Ký hiệu: **[Bạn]** là điều bạn đã nói hoặc chọn. **[Đề xuất]** là điều tôi tự quyết, bạn sửa được.

## Mục đích

**[Bạn]** Soạn bài bằng file text rồi đổi thành bài TapNotes, nhanh hơn kéo chuột trong app. Người soạn có thể là chính bạn hoặc một AI sinh file text theo tài liệu định dạng (`docs/score-text-format.md`).

## Mục tiêu

- **[Bạn]** Một lệnh CLI. Tham số bắt buộc: đường dẫn file text. Tham số tùy chọn: tên bài, mặc định `Untitled`.
- **[Bạn]** File text dùng chính ký hiệu số đếm của app (`1 2 &`), có thêm cao độ.
- **[Bạn]** Nhịp 2/4, 3/4, 4/4 chọn bằng cờ `--beats`. Không khai báo trong file.
- **[Đề xuất]** Một định dạng chặt, một cách viết cho một ý, để AI sinh ra file đúng ngay lần đầu.
- **[Đề xuất]** Lỗi chỉ rõ dòng, ô nhịp và nguyên nhân, bằng tiếng Việt như các lỗi khác của app.

## Không làm

- Không ghi thẳng vào `%APPDATA%\TapNotes\tapnotes.db`. Người dùng nhập file `.tapnotes` bằng chức năng có sẵn của app.
- Không đổi ngược bài thành text.
- Không có dấu nối, nốt đôi hay hợp âm. Mô hình bài chưa hỗ trợ.
- Không đọc dòng đầu khai báo nhịp hay tempo trong file. Chỉ dùng cờ.

## Các cách làm đã cân nhắc

1. **[Đề xuất, chọn]** Parser nằm trong `core` (`core/src/text.rs`). CLI là crate riêng `cli/`, binary `tapnotes-cli`, chỉ đọc tham số, gọi parser và ghi file. Parser dùng lại `validate` và có test như phần còn lại của `core`.
2. Thêm tham số dòng lệnh vào `tapnotes.exe`. Loại, vì bản release có `windows_subsystem = "windows"` nên không in được lỗi ra console.
3. Cả parser lẫn CLI trong một crate. Loại, vì parser không dùng lại được (ví dụ cho Android) và khó test riêng.

## Dòng lệnh

```
tapnotes-cli <file.txt> [--name <tên>] [--beats 2|3|4] [--tempo <40..200>] [--out <file>] [--force]
```

| Cờ | Mặc định | Ghi chú |
|---|---|---|
| `<file.txt>` | bắt buộc | UTF-8 |
| `--name` | `Untitled` | tên bài, không được trống |
| `--beats` | `4` | 2, 3 hoặc 4 |
| `--tempo` | `80` | trong khoảng `MIN_BPM..=MAX_BPM` của `core/src/clock.rs` |
| `--out` | cùng thư mục và tên với input, đuôi `.tapnotes` | |
| `--force` | tắt | không có thì từ chối ghi đè file đã có |

**[Đề xuất]** Không dùng crate `clap`. Năm cờ đọc bằng `std::env::args` là đủ. **[Đề xuất]** CLI in lỗi ra `stderr` và thoát mã 1, không dùng `applog`.

Thành công: in `Đã ghi <đường dẫn>` ra `stdout`, thoát mã 0.

## Định dạng file text

Chi tiết đầy đủ và ví dụ nằm ở `docs/score-text-format.md`. Tóm tắt:

- Mỗi tay một dòng: `R:` (tay phải) và `L:` (tay trái). Dòng không có tiền tố là tay phải. Dòng trống và dòng bắt đầu bằng `#` được bỏ qua.
- `|` ngăn ô nhịp. Số ô nhịp của bài là số ô của dòng. Hai tay phải bằng nhau, tối đa `MAX_BARS` (8). Tay thiếu dòng thì toàn dấu lặng.
- Mỗi token là `số_đếm` hoặc `số_đếm/cao_độ`.
  - Số đếm: `1`..`beats`, `e`, `&`, `a`, `la`, `li`. `e`, `&`, `a`, `la`, `li` thuộc về phách số nguyên đứng ngay trước nó.
  - Cao độ: `C4`, `F#4`, `Bb3`, hoặc `r` cho dấu lặng. Quãng tám bắt buộc. Bỏ cả phần `/…` thì dùng Đô4 (tay phải) hoặc Đô3 (tay trái).
- **Trường độ không viết.** Trường độ bằng khoảng cách tới số đếm kế tiếp, nốt cuối ô kéo tới hết ô.

### Đổi số đếm ra tick (12 tick một nốt đen)

| Token | Tick trong ô |
|---|---|
| `b` (số nguyên) | `(b-1)*12` |
| `e` | phách trước đó `+3` |
| `&` | `+6` |
| `a` | `+9` |
| `la` | `+4` (chùm ba) |
| `li` | `+8` (chùm ba) |

### Quy tắc kiểm tra

1. Mỗi ô phải bắt đầu ở số đếm `1`. Muốn im lặng thì viết `1/r`.
2. Số đếm tăng dần trong ô, không lặp. Số nguyên không vượt `beats`.
3. Chùm ba phải đủ ba token liền nhau `b la li`, và phách đó không có `e`, `&`, `a`.
4. Trường độ tính ra phải là một trong 48, 36, 24, 18, 12, 9, 6, 3 tick (`Duration::ticks`). Giá trị khác, ví dụ 15, là lỗi.
5. Sau đó gọi `validate` của `core` cho các luật còn lại: cao độ trong khuông (phải `A3`–`C6`, trái `C2`–`E4`), tempo, số ô, tên.

Chùm ba tạo `Item::Triplet` (mỗi nốt có cao độ riêng). Mọi token khác tạo `Item::Single`.

## Đơn vị mã

- `core/src/text.rs`: `pub fn parse(text: &str, name: &str, beats: u8, tempo: u16) -> Result<Lesson, TextError>`. `TextError` mang số dòng, số ô và `Display` tiếng Việt. Lỗi từ `validate` được bọc lại, không viết lại luật.
- `cli/`: thành viên mới của workspace (`Cargo.toml` gốc), phụ thuộc `tapnotes-core`. `main` đọc cờ, đọc file, gọi `parse`, gọi `file::to_json`, ghi file.

## Kiểm thử

- Test trong `core` cho `parse`: ví dụ chuẩn đổi ra đúng `Lesson`, từng quy tắc kiểm tra có một ca lỗi (kèm số dòng, số ô), nhịp 2/4 và 3/4, chùm ba, hai tay lệch số ô.
- Round trip: ví dụ trong `docs/score-text-format.md` đưa qua `parse`, `to_json`, `from_json` ra đúng bài ban đầu.
- Test của CLI: tạo file tạm bằng `tempfile`, chạy qua hàm `run`, kiểm tra file ra và việc từ chối ghi đè khi thiếu `--force`.

## Việc để người xây quyết

- Lời nhắn cụ thể cho từng lỗi (miễn là nêu được dòng, ô và nguyên nhân).
- Cách chia `main` thành hàm `run(args) -> Result<(), String>` để test được.
