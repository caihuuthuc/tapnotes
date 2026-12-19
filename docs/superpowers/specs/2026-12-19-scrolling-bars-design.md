# Thiết kế: nốt cuộn theo ô nhịp như lời ở màn Hát của backtuot

Trạng thái: **đã duyệt** (2026-12-19). Chỉ app web.

## Mục đích

Mắt nhìn một chỗ: ô đang chơi rõ nhất, luôn ở một chỗ; thấy trước ô kế. Hiện nay cả bài vẽ cùng một cỡ nên bài dài thì nốt rất nhỏ.

## Hành vi

Một ô nhịp đóng vai một câu lời. Hai tay cuộn cùng lúc.

Mọi ô cùng một cỡ (bản đầu thu nhỏ các ô sau, dùng thử thấy khó theo dõi). Ô đang chơi nằm hơi cao hơn giữa nửa màn hình.

| Ô | Độ rõ |
|---|---|
| Vừa chơi | 0.55 |
| Đang chơi | 1.0 |
| Kế | 0.75 |
| Sau nữa | 0.39 |
| Còn lại | ẩn |

- Chuyển mượt trong 0,5 giây, bắt đầu 0,25 giây trước phách đầu của ô mới, nên đúng phách đó thì đã đi được nửa đường.
- Chưa bấm **Chạy**, đang đếm 3 2 1, và sau khi hết bài: ô 1 ở giữa.
- Nốt đang vang đổi màu như cũ.
- Hình nốt giống desktop (đầu nốt, móc, chùm nốt, số 3), không khuông, không khoá, mọi nốt cùng độ cao, đuôi luôn quay lên. Dấu lặng đen, móc đơn, móc kép vẽ riêng vì desktop dùng phông chỉ có trên Windows.
- Máy bật "giảm chuyển động" thì đổi ô ngay, không trượt.

## Không làm

Không đổi chấm điểm, thời gian, âm thanh. Không đổi app desktop. Không thêm tuỳ chọn cỡ chữ.

## Cách đã cân nhắc (Claude chọn)

| Cách | Được | Mất |
|---|---|---|
| Giữ SVG, mỗi ô một nhóm, CSS tự làm chuyển động **(chọn)** | Ít code, mượt, giữ nguyên cách vẽ nốt | Đường cong chuyển động chỉ chỉnh được bằng CSS |
| Tự tính từng khung hình như `draw_lyrics` | Điều khiển được mọi thứ | Nhiều code, vẽ lại 60 lần mỗi giây trên điện thoại |

## Kiểm tra

Test cho việc chọn ô đang chơi và cỡ, vị trí, độ rõ của từng ô; sau đó xem trong trình duyệt.
