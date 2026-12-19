# Định dạng file text của bài TapNotes

Tài liệu này đủ để một AI (hoặc người) viết file text cho `tapnotes-cli`. Đọc hết rồi viết, không cần đoán.

## Cách dùng

```powershell
tapnotes-cli bai.txt --name "Tên bài" --beats 4 --tempo 80
```

Kết quả là file `bai.tapnotes`. Nhập file này vào app bằng chức năng nhập có sẵn.

`--beats` là 2, 3 hoặc 4 (mặc định 4). Nhịp **không** viết trong file text.

## Cấu trúc file

```
# dòng bắt đầu bằng # là ghi chú
R: <các ô nhịp của tay phải, ngăn bằng |>
L: <các ô nhịp của tay trái, ngăn bằng |>
```

- `R:` tay phải (khuông khóa Sol). `L:` tay trái (khuông khóa Fa). Dòng không có tiền tố là tay phải.
- Mỗi tay một dòng. Hai tay phải có **cùng số ô nhịp**, từ 1 đến 8.
- Chỉ viết một tay thì tay kia là dấu lặng toàn bài.

## Token

Mỗi nốt hoặc dấu lặng là một token, ngăn bằng khoảng trắng:

```
số_đếm            nốt mặc định (tay phải Đô4, tay trái Đô3)
số_đếm/cao_độ     nốt có cao độ, ví dụ 2/E4
số_đếm/r          dấu lặng, ví dụ 4/r
```

**Số đếm** là thời điểm nốt bắt đầu trong ô:

| Số đếm | Nghĩa |
|---|---|
| `1`..`beats` | đầu phách đó |
| `e` | 1/4 phách sau phách số nguyên đứng trước |
| `&` | giữa phách |
| `a` | 3/4 phách |
| `la`, `li` | nốt thứ 2 và 3 của chùm ba trong phách |

`e`, `&`, `a`, `la`, `li` luôn thuộc phách số nguyên đứng ngay trước nó trong ô.

**Cao độ** là `A`..`G`, tùy chọn `#` (thăng) hoặc `b` (giáng), rồi **một chữ số quãng tám bắt buộc**. `C4` là Đô giữa. Ví dụ: `C4`, `F#4`, `Bb3`. Không được bỏ quãng tám (`E` là sai).

Khuông cho phép: tay phải `A3`..`C6`, tay trái `C2`..`E4`.

## Trường độ

**Không viết trường độ.** Trường độ của một token là khoảng từ nó tới token kế tiếp trong ô. Token cuối ô kéo tới hết ô.

Trường độ tính ra chỉ được là: nốt tròn, trắng chấm, trắng, đen chấm, đen, móc đơn chấm, móc đơn, móc kép (1 phách = 12 tick, tương ứng 48, 36, 24, 18, 12, 9, 6, 3 tick). Khoảng cách khác là lỗi.

Ví dụ trong ô 4/4:

| Ô | Kết quả |
|---|---|
| `1 2 3 4` | bốn nốt đen |
| `1 3` | hai nốt trắng |
| `1` | một nốt tròn |
| `1 2` | đen, rồi trắng chấm |
| `1 & 2 3 4` | hai móc đơn, rồi ba nốt đen |
| `1 e & a 2 3 4` | bốn móc kép, rồi ba nốt đen |
| `1 la li 2 3 4` | chùm ba, rồi ba nốt đen |
| `1/C4 2/r 3 4` | đen, lặng đen, hai đen |

## Quy tắc

1. Mỗi ô bắt đầu ở số đếm `1`. Muốn im lặng từ đầu ô thì viết `1/r`.
2. Trong một ô, số đếm tăng dần và không lặp. Số nguyên không vượt `beats`. Ở 2/4 không có `3`, `4`. Ở 3/4 không có `4`.
3. Chùm ba luôn đủ ba token liền nhau `b la li`. Phách đó không được có `e`, `&`, `a`. Mỗi nốt trong chùm có thể có cao độ hoặc `r` riêng.
4. Mỗi tay một giọng đơn. Không viết hai nốt cùng số đếm trong một tay.
5. Hai nốt của hai tay bắt đầu cùng số đếm sẽ thẳng hàng trên hai khuông.

## Ví dụ hoàn chỉnh

3 ô nhịp 2/4 (`--beats 2`):

```
R: 1/C4 2/E4 | 1/G4 &/A4 2/G4 | 1/C5 2/r
L: 1/C3      | 1/G2 2/G2      | 1/C3
```

- Tay phải ô 1: hai nốt đen. Ô 2: một nốt đen, hai nốt móc đơn. Ô 3: nốt đen và dấu lặng đen.
- Tay trái ô 1: nốt trắng Đô3. Ô 2: hai nốt đen. Ô 3: nốt trắng.

3 ô nhịp 4/4 (`--beats 4`), chỉ có tay phải, mặc định Đô4:

```
R: 1 2 3 4 | 1 & 2 & 3 4 | 1 la li 2 3 4
```

## Lỗi thường gặp

| Thông báo | Nguyên nhân | Cách sửa |
|---|---|---|
| ô nhịp không bắt đầu ở số đếm 1 | ô mở đầu bằng `2`, `&`… | thêm `1/r` ở đầu |
| số đếm 3 không có trong nhịp 2/4 | số nguyên lớn hơn `beats` | bỏ token hoặc đổi `--beats` |
| trường độ không hợp lệ | khoảng cách là 15, 30… tick | đổi chỗ đặt token |
| chùm ba thiếu `la` hoặc `li` | không đủ ba token | viết đủ `b la li` |
| nốt nằm ngoài khuông | cao độ ngoài giới hạn mỗi tay | đổi quãng tám |
| hai tay khác số ô nhịp | số `|` hai dòng không bằng nhau | thêm hoặc bớt ô |

## Gợi ý cho AI

Khi được nhờ viết một bài: hỏi hoặc giả định `--beats`, viết file text đúng cấu trúc trên, rồi nói rõ lệnh `tapnotes-cli` cần chạy. Với mỗi ô, cộng trường độ ra phải đủ `beats` phách. Trước khi trả lời, tự kiểm tra từng quy tắc ở mục Quy tắc.
