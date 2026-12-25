# Định dạng file text của bài TapNotes

Tài liệu này đủ để một AI (hoặc người) viết file text cho `tapnotes-cli`. Đọc hết rồi viết, không cần đoán.

## Cách dùng

Chạy ở thư mục gốc của repo:

```powershell
cargo run -q -p tapnotes-cli -- list
```

```powershell
cargo run -q -p tapnotes-cli -- show "Chùm ba"
```

```powershell
cargo run -q -p tapnotes-cli -- check bai.txt --beats 4 --name "Tên bài"
```

```powershell
cargo run -q -p tapnotes-cli -- add bai.txt --beats 4 --tempo 80 --name "Tên bài"
```

- `list`: các bài đang có.
- `show`: in một bài theo định dạng dưới đây, dùng làm mẫu.
- `check`: kiểm tra file, không thêm bài.
- `add`: thêm bài vào app desktop. App đang mở thì mở lại để thấy.

`--beats` là `2`, `3`, `4` (nhịp 2/4, 3/4, 4/4) hoặc `6` (nhịp 6/8, xem mục [Nhịp 6/8](#nhịp-68)). `--tempo` từ 40 đến 200, đếm số phách mỗi phút: nốt đen, còn ở 6/8 là nốt đen chấm.

Mặc định: `--beats 4`, `--tempo 80`, `--name Untitled`. Nhịp **không** viết trong file text. CLI không sửa và không xóa bài.

## Cấu trúc file

```
# dòng bắt đầu bằng # là ghi chú
R: <các ô nhịp của tay phải, ngăn bằng |>
L: <các ô nhịp của tay trái, ngăn bằng |>
```

- `R:` tay phải (khuông khóa Sol). `L:` tay trái (khuông khóa Fa). Dòng không có tiền tố là tay phải.
- Mỗi tay một dòng. Hai tay phải có **cùng số ô nhịp**, từ 1 đến 32.
- Chỉ viết một tay thì tay kia là dấu lặng toàn bài.

## Token

Mỗi nốt hoặc dấu lặng là một token, ngăn bằng khoảng trắng:

```
số_đếm            nốt mặc định (tay phải Đô4, tay trái Đô3)
số_đếm/cao_độ     nốt có cao độ, ví dụ 2/E4
số_đếm/r          dấu lặng, ví dụ 4/r
số_đếm/t          nối với nốt liền trước, ví dụ 1/t
```

**Số đếm** là thời điểm nốt bắt đầu trong ô. Bảng này cho 2/4, 3/4 và 4/4; nhịp 6/8 đếm khác, xem [Nhịp 6/8](#nhịp-68):

| Số đếm | Nghĩa |
|---|---|
| `1`..`beats` | đầu phách đó |
| `e` | 1/4 phách sau phách số nguyên đứng trước |
| `&` | giữa phách |
| `a` | 3/4 phách |
| `la`, `li` | nốt thứ 2 và 3 của chùm ba trong phách |

`e`, `&`, `a`, `la`, `li` thuộc phách số nguyên đứng ngay trước nó trong ô.

Khi một phách không có nốt ở đầu phách, ghi số phách liền trước: `2e`, `2&`, `2a`. Ví dụ đen chấm rồi móc đơn là `1 2& 3 4`. Viết `1 & 3 4` thì `&` là của phách 1.

**Cao độ** là `A`..`G`, tùy chọn `#` (thăng) hoặc `b` (giáng), rồi **một chữ số quãng tám bắt buộc**. `C4` là Đô giữa. Ví dụ: `C4`, `F#4`, `Bb3`. Không được bỏ quãng tám (`E` là sai).

Khuông cho phép: tay phải `A3`..`C6`, tay trái `C2`..`E4`.

## Trường độ

**Không viết trường độ.** Trường độ của một token là khoảng từ nó tới token kế tiếp trong ô. Token cuối ô kéo tới hết ô.

Trường độ tính ra chỉ được là: nốt tròn, trắng chấm, trắng, đen chấm, đen, móc đơn chấm, móc đơn, móc kép (1 nốt đen = 12 tick, tương ứng 48, 36, 24, 18, 12, 9, 6, 3 tick). Khoảng cách khác là lỗi.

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
| `1 2& 3 4` | đen chấm, móc đơn, hai đen |

## Nhịp 6/8

Với `--beats 6`, số đếm là **móc đơn**, từ `1` tới `6`. Ô nhịp dài 36 tick, có hai phách, mỗi phách một nốt đen chấm: phách 1 ở số đếm `1`, phách 2 ở số đếm `4`.

| Số đếm | Nghĩa |
|---|---|
| `1`..`6` | đầu móc đơn đó |
| `&` | móc kép ở giữa số đếm đứng trước và số đếm kế tiếp; `2&` khi số đếm 2 không có nốt |

Không dùng `e`, `a`, `la`, `li` và không có chùm ba: một phách đã có ba móc đơn. Nốt được ngân qua giữa ô.

| Ô | Kết quả |
|---|---|
| `1 2 3 4 5 6` | sáu móc đơn, nối đuôi 3+3 |
| `1 4` | hai nốt đen chấm |
| `1 3 4 6` | đen, móc đơn, đen, móc đơn |
| `1` | một nốt trắng chấm |
| `1 2 3 & 4 6` | hai móc đơn, hai móc kép, đen, móc đơn |

```
R: 1/C4 2/D4 3/E4 4/G4 6/E4 | 1/D4 3/E4 4/C4
L: 1/C3 4/G2 | 1/G2 4/C3
```

## Dấu nối

`/t` kéo dài nốt liền trước: vẽ thành một nốt riêng có dấu nối, cùng cao độ, và **không gõ lại**. Nốt liền trước có thể ở ô trước, nên đây là cách viết nốt ngân qua vạch nhịp. Nối nhiều nốt liên tiếp được. Ngay trước `/t` phải là một nốt, không phải dấu lặng.

```
R: 1 2 3 4 | 1/t 2 3
```

Phách 1 của ô 2 không gõ, chỉ giữ nốt của phách 4 ô 1.

## Quy tắc

1. Mỗi ô bắt đầu ở số đếm `1`. Muốn im lặng từ đầu ô thì viết `1/r`.
2. Trong một ô, số đếm tăng dần và không lặp. Số nguyên không vượt `beats` (ở 6/8 là 6). Ở 2/4 không có `3`, `4`. Ở 3/4 không có `4`.
3. Chùm ba (không có ở 6/8) luôn đủ ba token liền nhau `b la li`. Phách đó không được có `e`, `&`, `a`. Sau `li` phải là số của phách kế tiếp, trừ khi chùm ba ở phách cuối ô. Mỗi nốt trong chùm có thể có cao độ hoặc `r` riêng.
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
| ô nhịp phải bắt đầu ở số đếm 1 | ô mở đầu bằng `2`, `&`… | thêm `1/r` ở đầu |
| số đếm vượt quá ô nhịp | số nguyên lớn hơn `beats` | bỏ token hoặc đổi `--beats` |
| khoảng cách giữa hai số đếm không phải một trường độ | khoảng cách là 15, 30… tick | đổi chỗ đặt token |
| chùm ba phải đủ `b la li` và được nối tiếp bằng phách kế | không đủ ba token | viết đủ `b la li` |
| nốt "3/G3" nằm ngoài khuông (phải A3–C6, trái C2–E4) | cao độ ngoài giới hạn mỗi tay | đổi quãng tám |
| dấu nối … không có nốt liền trước | trước `/t` là dấu lặng hoặc đầu bài | viết một nốt trước nó, hoặc bỏ `/t` |
| không hiểu "la" (hoặc `li`, `e`, `a`) ở nhịp 6/8 | 6/8 chỉ có `1`..`6` và `&` | viết bằng số đếm móc đơn |
| hai tay khác số ô nhịp | số `|` hai dòng không bằng nhau | thêm hoặc bớt ô |

## Gợi ý cho AI

Khi được nhờ viết một bài:

1. Chạy `list` để tránh trùng tên. `show` một bài gần giống nếu cần mẫu.
2. Hỏi hoặc giả định `--beats`, viết file text theo cấu trúc trên.
3. Chạy `check`, sửa tới khi `Hợp lệ`.
4. Chạy `add`, rồi báo tên bài đã thêm.
