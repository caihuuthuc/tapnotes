---
name: run-tapnotes-web
description: Mở app web TapNotes, tự kiểm tra mọi trang bài giảng (tràn màn hình, nốt thẳng phím, bấm phím, tốc độ) và chụp ảnh. Use when `web/` or the Lectures in `core` changed, before committing it, or when a page must be seen, "chạy thử web", "chụp trang web".
---

# Chạy app web

Chạy ở gốc repo, PowerShell. Cần Node 22 trở lên và Chrome hoặc Edge.

1. Chạy server ở nền. Nó tự build lại sau mỗi lần sửa code; http://localhost:8080 đã mở được thì dùng luôn:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/build-web.ps1
```

2. Server báo `success` cho lần sửa cuối thì kiểm tra. Lệnh đi qua mọi mục của mọi bài ở cỡ điện thoại, máy tính và màn hình rộng (ở đó trang bài giảng không được phải cuộn), khoảng 20 giây:

```powershell
node .claude/skills/run-tapnotes-web/page.mjs check
```

Đạt khi cả ba dòng `phone`, `computer` và `wide` ghi `0 wrong`.

Để chạy như CI, dùng `scripts/test-web.ps1` với Trunk, Python và Chrome hoặc Edge. Khi đặt `TAPNOTES_SCREENSHOTS`, công cụ lưu vào thư mục đó ảnh trạng thái cuối của các kích thước bị lỗi, hoặc ảnh của bước 4 khi mọi kiểm tra đều đạt. CI đính kèm chúng vào lần chạy, tên `web-check-screenshots`.

3. Xem trang vừa sửa ở cả hai cỡ, 390 và 1280. Lệnh bấm lần lượt các nút có chữ đã cho rồi chụp cả trang; lưu ngoài repo:

```powershell
node .claude/skills/run-tapnotes-web/page.mjs shot "$env:TEMP\web.png" 390 "Vào bài học"
```

4. Đổi giao diện thì đối chiếu với bản thiết kế trước khi báo xong: `check` không biết thiếu một hình minh họa. Chụp ba màn hình đã vẽ:

```powershell
node .claude/skills/run-tapnotes-web/page.mjs screens "$env:TEMP\tapnotes-screens"
```

Xem từng ảnh cạnh khung cùng số ở trang `Current` của `docs/design/web.figcraft` (ảnh xuất: `docs/design/web-current.png`). Đi qua từng phần của khung: hình minh họa, nút, bố cục, màu, cỡ chữ. Tên bài, số bài và nốt trong khung chỉ là ví dụ. Mỗi chỗ khác thì sửa app, hoặc sửa bản vẽ theo skill `draw-tapnotes-design` khi app mới đúng; báo người dùng những chỗ còn khác. Thêm khung vào trang `Current` thì thêm màn hình đó vào `screens` trong `page.mjs`.

Lỗi mới mà `check` chưa bắt được: thêm vào `walk` (trang đứng yên) hoặc `play` (bấm và phát), rồi thử làm hỏng app để thấy nó báo.

## Gotchas

- `check` không nghe được âm thanh. Âm thanh có đúng không thì người dùng phải nghe.
- Quy tắc của việc phát (nút nào dừng, đổi tốc độ thì sao) nằm trong `core/src/lecture/player.rs` và có test ở đó.
