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

Để chạy như CI, dùng `scripts/test-web.ps1` với Trunk, Python và Chrome hoặc Edge. Khi đặt `TAPNOTES_SCREENSHOTS`, công cụ lưu ảnh trạng thái cuối của các kích thước bị lỗi vào thư mục đó.

3. Xem trang vừa sửa ở cả hai cỡ, 390 và 1280. Lệnh bấm lần lượt các nút có chữ đã cho rồi chụp cả trang; lưu ngoài repo:

```powershell
node .claude/skills/run-tapnotes-web/page.mjs shot "$env:TEMP\web.png" 390 "Vào bài học"
```

Lỗi mới mà `check` chưa bắt được: thêm vào `walk` (trang đứng yên) hoặc `play` (bấm và phát), rồi thử làm hỏng app để thấy nó báo.

## Gotchas

- `check` không nghe được âm thanh. Âm thanh có đúng không thì người dùng phải nghe.
- Quy tắc của việc phát (nút nào dừng, đổi tốc độ thì sao) nằm trong `core/src/lecture/player.rs` và có test ở đó.
