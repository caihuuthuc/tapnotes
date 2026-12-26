---
name: draw-tapnotes-design
description: Sửa hoặc thêm bản vẽ màn hình TapNotes trong docs/design/*.figcraft bằng FigCraft, rồi xuất ảnh. Use when a screen of the app changed or is being designed, or a drawing in docs/design must be read.
---

# Vẽ màn hình TapNotes

Khi đổi hướng thẩm mỹ, trình bày các hướng trên một màn hình đại diện để người dùng duyệt trước khi nhân rộng hoặc sửa app. Với icon, xem ở kích thước header và favicon trên nền sáng và tối. Đặt phương án đang duyệt trong `docs/design/drafts/`. Phương án được chọn thì chép vào file chuẩn trong `docs/design/` trước khi sửa app; với web là trang `Current` của `web.figcraft`. Sau khi triển khai, so ảnh chụp app với trang đó.

1. Mở `docs/design/mobile.figcraft` (hoặc `desktop.figcraft`, `web.figcraft`) bằng `open_file`. Kết quả liệt kê id của các trang.
2. Đọc từ ngoài vào trong, mỗi bước chỉ lấy phần cần:
   - `page.select {id}`, rồi `inspect_document` với `outline: true` và `depth: 2` (khoảng 5.000 ký tự). Mọi trang cùng lúc là hơn 100.000. Trang Components: `depth: 1` đủ để lấy id cho `instance.create`; `depth: 2` là 22.000.
   - `get_node` với `fields` cho đúng khung sẽ sửa.
   - Tìm lệnh: `list_commands` với `brief: true`; tham số của một lệnh: `filter` bằng đúng id của nó, ví dụ `transform.scale`.
3. Sửa bằng `batch`. Nút, thẻ, thanh trên lấy từ trang Components bằng `instance.create`, đổi chữ bằng `instance.setProperties`. Màn hình mới là trang mới, tên tiếng Anh: trang "Sight reading" thành ảnh `mobile-sight-reading.png`.
   Màn hình hay phần mới có nhiều hình và chữ: viết thành một file SVG trong `target/`, `<text>` có `font-family`, mỗi phần là một `<g id="tên lớp">`, rồi đưa vào bằng `file.import {path, x, y}`. Chữ vẫn sửa được và tên lớp được giữ, nên cả màn hình chỉ tốn một lệnh. Phần nào có ở trang Components thì vẫn dùng `instance.create`.
4. Khuông nhạc: ghi hình mà `core` vẽ ra thành SVG, nhập vào rồi `layers.reparent` vào khung, để bản vẽ giống app. `tapnotes-cli preview` cho SVG của cả một bài.
5. Xem lại bằng `screenshot` với `ids` của khung vừa sửa, và của khung khác trên trang nếu đã dời hay thu phóng. Đúng rồi thì `save_file`.
6. Xuất ảnh, ghi tên mọi trang đã đổi, rồi xem ảnh:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/export-design.ps1 mobile-home
```

Xong khi dòng của màn hình đó trong `docs/design-system.md`, bản vẽ và ảnh cùng khớp với app.

## Trang Cheatsheet

Trang này vẽ bằng script: sửa `cheatsheet.py`, rồi thay cả mười khung.

1. Lấy id các khung hiện có: `inspect_document` với `depth: 1` ở trang Cheatsheet.
2. Chạy script với thư mục nằm trong repo (FigCraft chỉ đọc được ở đó) và các id ấy:

```powershell
python .claude/skills/draw-tapnotes-design/cheatsheet.py target/cheatsheet-drawing 4009 4292
```

3. Đưa JSON in ra vào `commands` của `batch`, rồi làm tiếp từ bước 5 ở trên. Nhãn trên mỗi khung là bản sao riêng, sửa bằng `instance.setProperties`.

## Gotchas

- `cx`, `cy` của `transform.scale` là tọa độ của trang, còn `x`, `y` của `node.set` tính từ khung cha.
- `instance.setProperties` báo xong mà chữ không đổi khi lớp chữ của bản sao đó từng được sửa riêng: `node.set` thẳng `characters` của lớp chữ.
- Nốt tròn nhập từ SVG bị tô đặc: lỗ phải đi ngược chiều viền ngoài. Đặt lại `path` của nó: `M-8.5,0a8.5,5.2 0 1,0 17,0a8.5,5.2 0 1,0 -17,0ZM-4,-1C-3,4.1 5,6.2 4,1C3,-4.1 -5,-6.2 -4,-1Z`.
- Khung nhập từ SVG có nền trắng: đặt `fills: []`.
