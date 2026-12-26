---
name: run-tapnotes-desktop
description: Build, mở và bấm thử app desktop TapNotes hoặc bảng tra (Cheatsheet); đọc chữ trong cửa sổ, chụp ảnh. Use when a change must be seen or tried in the desktop editor or the Cheatsheet, "chạy thử app desktop", "chụp màn hình desktop".
---

# Chạy app desktop

Chạy ở gốc repo, PowerShell. App mở với dữ liệu riêng trong `%TEMP%\tapnotes-desktop-test`, không đụng tới bài của người dùng.

1. Build và mở app. Làm lại từ bước 4 rồi bước 1 sau mỗi lần sửa code:

```powershell
powershell -ExecutionPolicy Bypass -File .claude/skills/run-tapnotes-desktop/window.ps1 up
```

2. Bấm nút theo chữ. Lệnh in ra chữ của cửa sổ sau khi bấm; `show` chỉ đọc:

```powershell
powershell -ExecutionPolicy Bypass -File .claude/skills/run-tapnotes-desktop/window.ps1 tap "Sao chép để sửa"
```

3. Chụp riêng cửa sổ của app; lưu ngoài repo:

```powershell
powershell -ExecutionPolicy Bypass -File .claude/skills/run-tapnotes-desktop/window.ps1 shot "$env:TEMP\desktop.png"
```

Thêm `-IncludeTitleBar` để thấy icon trên thanh tiêu đề Windows.

4. Đóng app khi đã xem xong phần vừa sửa:

```powershell
powershell -ExecutionPolicy Bypass -File .claude/skills/run-tapnotes-desktop/window.ps1 down
```

5. App desktop trong ảnh của `README.md` đã đổi: chụp lại `docs/images/desktop-app.png` với dữ liệu trống, rồi xem lại ảnh. App tự mở và tự đóng; chạy bước 4 trước nếu app đang mở:

```powershell
powershell -ExecutionPolicy Bypass -File .claude/skills/run-tapnotes-desktop/window.ps1 readme
```

## Bảng tra (Cheatsheet)

Thêm `-Cheatsheet` vào sau tên lệnh ở mọi bước; ảnh của `README.md` là `docs/images/cheatsheet.png`; dữ liệu nằm trong `%TEMP%\tapnotes-cheatsheet-test`. Bản mở bằng script chạy được bên cạnh bảng tra người dùng đang mở; phím tắt của nó là `Ctrl+Alt+9`.

```powershell
powershell -ExecutionPolicy Bypass -File .claude/skills/run-tapnotes-desktop/window.ps1 up -Cheatsheet
```

Xem một trạng thái: viết phần cần chọn vào file JSON, tên trường như `cheatsheet/src/settings.rs`, ví dụ `cheatsheet-readme.json` cạnh script. Lệnh tự mở, chụp và đóng, không hiện lên màn hình:

```powershell
powershell -ExecutionPolicy Bypass -File .claude/skills/run-tapnotes-desktop/window.ps1 look "$env:TEMP\look.png" "$env:TEMP\state.json" -Cheatsheet
```

Sửa cách dời hay đổi cỡ cửa sổ: thử bằng chuột thật. Lệnh giành chuột vài giây, nên chỉ chạy khi máy đã nghỉ 2 phút:

```powershell
powershell -ExecutionPolicy Bypass -File .claude/skills/run-tapnotes-desktop/window.ps1 drag -Cheatsheet
```

## Gotchas

- Khuông nhạc là hình vẽ, không có nút: `tap` không chọn được ô hay nốt. Cần một bài cụ thể thì thêm bằng `tapnotes-cli` với `$env:APPDATA = "$env:TEMP\tapnotes-desktop-test"`, rồi mở lại app.
- Cần cuộn khuông, bấm ô nhịp, đặt nốt hay dùng menu chuột phải: viết test với `Screen` trong `desktop/src/app.rs`, theo mẫu `a_whole_song_is_scrolled_through_lengthened_and_saved`.
- Log của lần chạy nằm trong `%TEMP%\tapnotes-desktop-test\TapNotes\logs`.
