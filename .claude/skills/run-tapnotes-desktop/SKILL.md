---
name: run-tapnotes-desktop
description: Build, open and try the TapNotes desktop app or the Cheatsheet (bảng tra); read the words in the window, take pictures. Use when a change must be seen or tried in the desktop editor or the Cheatsheet, "chạy thử app desktop", "chụp màn hình desktop".
---

# Run the desktop app

Run from the repo root, in PowerShell. The app opens with data of its own in `%TEMP%\tapnotes-desktop-test`, apart from the user's lessons.

1. Build and open the app. After every code change, repeat step 4 and then step 1:

```powershell
powershell -ExecutionPolicy Bypass -File .claude/skills/run-tapnotes-desktop/window.ps1 up
```

2. Press a button by its words. The command prints the words of the window after the press; `show` only reads:

```powershell
powershell -ExecutionPolicy Bypass -File .claude/skills/run-tapnotes-desktop/window.ps1 tap "Sao chép để sửa"
```

3. Take a picture of the app's window alone; save it outside the repo:

```powershell
powershell -ExecutionPolicy Bypass -File .claude/skills/run-tapnotes-desktop/window.ps1 shot "$env:TEMP\desktop.png"
```

Add `-IncludeTitleBar` to see the icon in the Windows title bar.

4. Close the app when you have seen the part you changed:

```powershell
powershell -ExecutionPolicy Bypass -File .claude/skills/run-tapnotes-desktop/window.ps1 down
```

5. The desktop app shown in `README.md` changed: take `docs/images/desktop-app.png` again with empty data, then look at it. The app opens and closes by itself; run step 4 first if it is open:

```powershell
powershell -ExecutionPolicy Bypass -File .claude/skills/run-tapnotes-desktop/window.ps1 readme
```

## Cheatsheet

Add `-Cheatsheet` after the name of the command in every step; its picture in `README.md` is `docs/images/cheatsheet.png`, its data is in `%TEMP%\tapnotes-cheatsheet-test`. The one the script opens runs beside the Cheatsheet the user has open; its hot key is `Ctrl+Alt+9`.

```powershell
powershell -ExecutionPolicy Bypass -File .claude/skills/run-tapnotes-desktop/window.ps1 up -Cheatsheet
```

To see one state, write what is to be chosen into a JSON file, with the field names of `cheatsheet/src/settings.rs`; `cheatsheet-readme.json` beside the script is an example. The command opens it, takes the picture and closes it, without showing it on the screen:

```powershell
powershell -ExecutionPolicy Bypass -File .claude/skills/run-tapnotes-desktop/window.ps1 look "$env:TEMP\look.png" "$env:TEMP\state.json" -Cheatsheet
```

After a change to how the window is moved or resized, try it with the real mouse. The command takes over the mouse for a few seconds, so it only runs when the computer has been idle for 2 minutes:

```powershell
powershell -ExecutionPolicy Bypass -File .claude/skills/run-tapnotes-desktop/window.ps1 drag -Cheatsheet
```

## Gotchas

- The staves are a drawing without buttons: `tap` cannot choose a bar or a note. When you need a certain lesson, add it with `tapnotes-cli` and `$env:APPDATA = "$env:TEMP\tapnotes-desktop-test"`, then open the app again.
- To scroll the staves, press a bar, place a note or use the right-click menu, write a test with `Screen` in `desktop/src/app.rs`, after the model of `a_whole_song_is_scrolled_through_lengthened_and_saved`.
- The log of the run is in `%TEMP%\tapnotes-desktop-test\TapNotes\logs`.
