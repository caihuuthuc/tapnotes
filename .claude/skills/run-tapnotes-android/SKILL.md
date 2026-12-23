---
name: run-tapnotes-android
description: Build, cài và bấm thử app Android TapNotes trên máy ảo; đọc chữ trên màn hình, chụp ảnh. Use when a change must be seen or played in the Android app, "chạy thử app", "chụp màn hình app".
---

# Chạy app Android trên máy ảo

Chạy ở gốc repo, PowerShell.

1. Mở máy ảo `tapnotes_test`, chạy nền vì lệnh không tự kết thúc:

```powershell
& "$env:LOCALAPPDATA\Android\Sdk\emulator\emulator.exe" -avd tapnotes_test -no-window -no-snapshot-save -no-boot-anim
```

2. Build thư viện Rust. Làm lại mỗi khi sửa `core/` hoặc `ffi/`; có thể mất vài phút, nên chạy nền. Máy ảo cần `-Emulator`:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/build-android.ps1 -Emulator
```

3. Build app và cài:

```powershell
$env:JAVA_HOME = 'C:\Program Files\Android\Android Studio\jbr'; $env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk"; .\android\gradlew.bat -p android -q installDebug
```

4. Mở app:

```powershell
& "$env:LOCALAPPDATA\Android\Sdk\platform-tools\adb.exe" -e shell am start -W -n io.tapnotes.app/.MainActivity
```

5. Bấm theo chữ trên màn hình. Lệnh in ra chữ của màn hình sau khi bấm:

```powershell
python .claude/skills/run-tapnotes-android/phone.py tap "Nhạc lý" "Quãng"
```

`show` chỉ đọc màn hình. `shot <file.png>` chụp ảnh; lưu ngoài repo.

Xong khi đã tự đi qua phần vừa sửa và lệnh sau không in lỗi nào của app:

```powershell
& "$env:LOCALAPPDATA\Android\Sdk\platform-tools\adb.exe" -e logcat -d -s AndroidRuntime:E
```

6. Tắt máy ảo nếu chính bạn đã mở:

```powershell
& "$env:LOCALAPPDATA\Android\Sdk\platform-tools\adb.exe" -e emu kill
```

## Gotchas

- `… isn't responding` che màn hình khi máy đang bận build: chạy `phone.py tap Wait`.
- Tiến độ nằm trong `shared_prefs/tapnotes.xml` của app. Xem bằng `adb -e shell run-as io.tapnotes.app cat shared_prefs/tapnotes.xml`.
- Máy ảo không cho biết độ trễ và âm thanh thật. Hai thứ đó cần điện thoại thật.
