---
name: run-tapnotes-web
description: Open the TapNotes web app, check every Lecture page by itself (wider than the screen, notes above their keys, tapped keys, speed) and take pictures. Use when `web/` or the Lectures in `core` changed, before committing it, or when a page must be seen, "chạy thử web", "chụp trang web".
---

# Run the web app

Run from the repo root, in PowerShell. Needs Node 22 or later and Chrome or Edge.

1. Run the server in the background. It builds again after every change in `web/` or `core/`. When http://localhost:8080 already opens, use that one:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/build-web.ps1
```

2. Check. The command waits until the build has your last change, and fails when it still has not after 3 minutes. It goes through every section of every Lecture at the size of a phone, a computer and a wide screen (where a Lecture page must fit without scrolling), in about 20 seconds:

```powershell
node .claude/skills/run-tapnotes-web/page.mjs check
```

It passes when all three lines, `phone`, `computer` and `wide`, say `0 wrong`.

To run it as CI does, use `scripts/test-web.ps1` with Trunk, Python and Chrome or Edge. When `TAPNOTES_SCREENSHOTS` is set, that folder gets the last state of every size that failed, or the pictures of step 4 when all checks pass. CI attaches them to the run as `web-check-screenshots`.

3. Look at the page you changed at both widths, 390 and 1280. The command presses the buttons with the given words in turn, then takes a picture of the whole page; save it outside the repo:

```powershell
node .claude/skills/run-tapnotes-web/page.mjs shot "$env:TEMP\web.png" 390 "Vào bài học"
```

4. After a change of the interface, compare it with the design before you report it done: `check` does not know that an illustration is missing. Take pictures of the three screens that are drawn:

```powershell
node .claude/skills/run-tapnotes-web/page.mjs screens "$env:TEMP\tapnotes-screens"
```

Look at each picture beside the frame with the same number on the page `Current` of `docs/design/web.figcraft` (exported to `docs/design/web-current.png`). Go through each part of the frame: illustration, buttons, layout, colours, text sizes. The names and numbers of Lectures and the notes in a frame are only examples. Where they differ, correct the app, or correct the drawing with the skill `draw-tapnotes-design` when the app is right; tell the user what still differs. A frame added to `Current` gets its screen in `screens` in `page.mjs`.

A new fault that `check` missed: add it to `walk` (a page at rest) or `play` (tapping and playing), then break the app to see it reported.

## Gotchas

- `check` cannot hear. Whether the sound is right is for the user to hear.
- The rules of playback (which button stops, what a new speed does) are in `core/src/lecture/player.rs`, with their tests.
