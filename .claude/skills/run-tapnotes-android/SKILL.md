---
name: run-tapnotes-android
description: Build, cài và bấm thử app Android TapNotes trên máy ảo; đọc chữ trên màn hình, chụp ảnh. Use when a change must be seen or played in the Android app, "chạy thử app", "chụp màn hình app".
---

# Chạy app Android trên máy ảo

Chạy ở gốc repo, PowerShell.

1. Mở máy ảo `tapnotes_test` nếu chưa mở, build, cài và mở app. Làm lại sau mỗi lần sửa code. Mất vài phút, nên chạy nền:

```powershell
python .claude/skills/run-tapnotes-android/phone.py up
```

Với APK x86_64 đã build, dùng `phone.py up <file.apk>` để cài lại bản đó. Chụp icon của bản đã cài bằng `phone.py icon <file.png>`. Ảnh chụp từ trang thông tin ứng dụng của Android.

2. Bấm theo chữ trên màn hình. Lệnh in ra chữ của màn hình sau khi bấm:

```powershell
python .claude/skills/run-tapnotes-android/phone.py tap "Nhạc lý" "Quãng"
```

`show` chỉ đọc màn hình. `shot <file.png>` chụp ảnh; lưu ngoài repo. Cần xem nhiều màn hình: `walk <file.png> "Nhạc lý" + "Quãng" +` bấm lần lượt, chụp ở mỗi `+` và ghép thành một ảnh (cần Pillow).

Màn hình đang chạy: `+3.5` chụp ở 3,5 giây sau lần bấm cuối, không chờ màn hình đứng yên, và in ra app có đang phát âm thanh không:

```powershell
python .claude/skills/run-tapnotes-android/phone.py walk <file.png> "Thực hành" "Thị tấu" "Khúc hoan ca" "Chạy" +1 +8
```

Màn hình có chữ dài hoặc bố cục mới: xem thêm ở chữ lớn và máy nhỏ. `--font` và `--size` (dp) chỉ có tác dụng trong lệnh đó, app mở lại từ đầu:

```powershell
python .claude/skills/run-tapnotes-android/phone.py --font 2 --size 740x360 walk <file.png> "Nhạc lý" +
```

3. Cần thấy một cấp được qua: `pass` đặt cấp ở 19 điểm rồi đoán tới khi đúng, khoảng nửa phút mỗi lần đoán, nên chạy nền với cấp nhiều đáp án. Nó ghi đè tiến độ của cấp đó trên máy ảo, nên chạy `save <file.xml>` trước và `restore <file.xml>` sau. Bài tập là `ear`, `intervals`, `keys`, `chords` hoặc `reading`:

```powershell
python .claude/skills/run-tapnotes-android/phone.py pass ear 3
```

Xong khi đã tự đi qua phần vừa sửa và lệnh sau không in lỗi nào của app:

```powershell
& "$env:LOCALAPPDATA\Android\Sdk\platform-tools\adb.exe" -e logcat -d -s AndroidRuntime:E
```

4. Đã sửa phần phát âm thanh, `Session.start` hoặc giới hạn độ dài bài: đo thời gian từ lúc bấm ▶ tới lúc đếm vào với bài dài nhất. Quá 500 ms thì lệnh báo lỗi; máy ảo vừa bật có thể chậm riêng lần đầu, nên chạy lại một lần:

```powershell
python .claude/skills/run-tapnotes-android/phone.py start
```

5. Màn hình trong ảnh của `README.md` đã đổi: chụp lại đúng ảnh đó vào `docs/images`, rồi xem lại. Tên là phần cuối của `android-<tên>.png`; không ghi tên thì chụp cả mười ảnh, khoảng bốn phút:

```powershell
python .claude/skills/run-tapnotes-android/phone.py readme home
```

6. Tắt máy ảo nếu chính bạn đã mở:

```powershell
& "$env:LOCALAPPDATA\Android\Sdk\platform-tools\adb.exe" -e emu kill
```

## Gotchas

- `phone.py up` ẩn các hộp thoại báo lỗi của Android, kể cả khi TapNotes bị crash. App biến mất khỏi màn hình thì xem `adb -e logcat -d -s AndroidRuntime:E`. Chạy `check.ps1` sau khi thử app xong.
- Tiến độ nằm trong `shared_prefs/tapnotes.xml` của app. Xem bằng `adb -e shell run-as io.tapnotes.app cat shared_prefs/tapnotes.xml`.
- Máy ảo không cho biết độ trễ và âm thanh thật. Hai thứ đó cần điện thoại thật.
