---
name: run-tapnotes-android
description: Build, install and try the TapNotes Android app on an emulator; read the words on the screen, take pictures. Use when a change must be seen or played in the Android app, "chạy thử app", "chụp màn hình app".
---

# Run the Android app on an emulator

Run from the repo root, in PowerShell.

1. Start the emulator `tapnotes_test` if it is not running, then build, install and open the app. Repeat after every code change. It takes a few minutes, so run it in the background:

```powershell
python .claude/skills/run-tapnotes-android/phone.py up
```

For an x86_64 APK that is already built, `phone.py up <file.apk>` installs that one again. `phone.py icon <file.png>` takes a picture of the installed icon, from Android's app info page.

2. Tap by the words on the screen. The command prints the words of the screen after the taps:

```powershell
python .claude/skills/run-tapnotes-android/phone.py tap "Nhạc lý" "Quãng"
```

`show` only reads the screen. `shot <file.png>` takes a picture; save it outside the repo. To see several screens, `walk <file.png> "Nhạc lý" + "Quãng" +` taps in turn, takes a picture at every `+` and joins them into one image (needs Pillow).

A screen that is running: `+3.5` takes the picture 3.5 seconds after the last tap, without waiting for the screen to be still, and prints whether the app is playing sound:

```powershell
python .claude/skills/run-tapnotes-android/phone.py walk <file.png> "Thực hành" "Thị tấu" "Khúc hoan ca" "Chạy" +1 +8
```

A screen with long text or a new layout: also look at it with large text and on a small phone. `--font` and `--size` (dp) last for that command only; the app opens again from the start:

```powershell
python .claude/skills/run-tapnotes-android/phone.py --font 2 --size 740x360 walk <file.png> "Nhạc lý" +
```

3. To see a level being passed: `pass` sets the level to 19 points, then guesses until one is right. A guess takes about half a minute, so run it in the background for a level with many answers. It overwrites the progress of that level on the emulator, so run `save <file.xml>` before it and `restore <file.xml>` after it. The exercise is `ear`, `intervals`, `keys`, `chords` or `reading`:

```powershell
python .claude/skills/run-tapnotes-android/phone.py pass ear 3
```

Done when you have walked through the part you changed and this prints no error of the app:

```powershell
& "$env:LOCALAPPDATA\Android\Sdk\platform-tools\adb.exe" -e logcat -d -s AndroidRuntime:E
```

4. After a change to playback, `Session.start` or the longest allowed lesson: measure the time from tapping ▶ to the count-in with the longest lesson. The command fails above 500 ms; an emulator that has just started can be slow the first time only, so run it once more:

```powershell
python .claude/skills/run-tapnotes-android/phone.py start
```

5. A screen shown in `README.md` changed: take that picture again into `docs/images`, then look at it. The name is the last part of `android-<name>.png`; without a name all ten are taken, in about four minutes:

```powershell
python .claude/skills/run-tapnotes-android/phone.py readme home
```

6. Stop the emulator if you started it:

```powershell
& "$env:LOCALAPPDATA\Android\Sdk\platform-tools\adb.exe" -e emu kill
```

## Gotchas

- `phone.py up` hides Android's error dialogs, even when TapNotes crashes. When the app is gone from the screen, read `adb -e logcat -d -s AndroidRuntime:E`. Run `check.ps1` after you have finished trying the app.
- Progress is in the app's `shared_prefs/tapnotes.xml`. Read it with `adb -e shell run-as io.tapnotes.app cat shared_prefs/tapnotes.xml`.
- The emulator does not show real latency or sound. Those two need a real phone.
