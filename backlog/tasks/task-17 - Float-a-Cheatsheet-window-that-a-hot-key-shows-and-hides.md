---
id: TASK-17
title: Float a Cheatsheet window that a hot key shows and hides
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-24T20:45:07Z'
updated_date: '2026-12-24T22:03:08Z'
field_updated_at:
  status: '2026-12-24T21:23:10.771Z'
  assignee: '2026-12-24T21:23:10.771Z'
  content: '2026-12-24T22:03:08.855Z'
labels:
  - ready-for-agent
dependencies: []
documentation:
  - doc-4
  - GLOSSARY.md
type: feature
ordinal: 17000
workflow_history:
  - at: '2026-12-24T20:45:10Z'
    status: To Do
  - at: '2026-12-24T21:23:10Z'
    from: To Do
    status: In Progress
    checked: {ac: [1, 3, 4, 5, 6, 7, 8, 9, 10]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The learner uses the Cheatsheet beside another music app, so it must stay in view there and come and go with one key press. Everything else in doc-4 hangs on this, and it holds the greatest risk: a hidden egui window may not run its update loop on Windows, and then neither the hot key nor the tray could bring it back.

First of five tickets from doc-4. It ends with a window that has no lookups yet.

Easy to miss:
- Try the hot key and the tray on a hidden window before building the rest. If egui cannot do it, show and hide the window through Windows directly.
- X hides, it does not quit; only `Thoát` quits.
- Losing the focus never hides the window.
- The lesson editor stays as it is, and the file of remembered things is not the lesson database.
- The entry **Cheatsheet** for `GLOSSARY.md` may still be uncommitted in the main folder: bring it to this branch.
- All tickets of doc-4 come together on the branch `cheatsheet` first: start this one on a branch from it and merge back into it. No hook and no CI runs there, so `scripts/check.ps1` must pass before merging. `cheatsheet` goes into `learning-path` once, after the last ticket (TASK-21) and when the user says so.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A new crate in the workspace builds `tapnotes-cheatsheet.exe`: a light window of about 420 × 600 that can be resized and stays above other windows, also after another app is clicked
- [ ] #2 `Ctrl+Alt+N` pressed in another app shows the window when hidden and hides it when shown, also after it has been hidden for some minutes; `Esc` hides it while it has the focus
- [x] #3 When another program holds `Ctrl+Alt+N`, the window says so and the tray still works
- [x] #4 X hides the window; the tray icon has a menu with `Hiện` and `Thoát`, and `Thoát` ends the process
- [x] #5 Starting the program a second time shows the window that is there, and only one process is left
- [x] #6 A pin button turns staying on top off and on
- [x] #7 Position, size and pin are the same after a restart; a missing or damaged file gives the defaults, and a position on no present screen opens on the main one
- [x] #8 It does not start with Windows by itself
- [x] #9 Tests without a real window cover `Esc`, the damaged and the missing file, and the position on a screen that is gone
- [x] #10 GLOSSARY.md has Cheatsheet; the README says how to build, run and use it; docs/design-system.md describes the window
- [ ] #11 `scripts/check.ps1` passes, and hot key, tray, second start, pin and X were tried by hand on the real program
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Look chosen by the user on 2026-12-25: the drawing docs/design/desktop-cheatsheet.png (page Cheatsheet in desktop.figcraft), in Notion's colours. The desktop editor keeps its own colours.
- Text #1A1A1A, secondary #5D5B54, hint #787671, disabled #A4A097; border #E5E3DF; idle button #F6F5F4; page #FFFFFF.
- Accent #5645D4 on #E6E0F5: chosen button, note being looked up, root, raised VII. Black key in use #D6B6F6.
- Landmark #793400 on #FFE8D4: landmark notes and keys, and the notice that the hot key is taken.
- Failure notice #A02E6D on #FDE0EC. Open tab: ink text with an ink underline.
- Corners: 8 for buttons, 10 for notices, 12 for cards. Font Segoe UI.

Proof on the real program (2026-12-25): shown at start, topmost also when another window has the focus, hidden and shown after 150 s hidden with 0 CPU, Esc, X, second start, tray menu and click, Thoát while hidden and shown, hot key held by another program, same place after a restart. scripts/check.ps1 passed.
Open: the PC was locked, so Ctrl+Alt+N was sent to the program as the message Windows sends (WM_HOTKEY), not pressed on a keyboard. Press it once in another app to close #2 and #11.

2026-12-25, release build: the pin pressed four times through accessibility, topmost went off, on, off, on. scripts/check.ps1 passes. Still open in #2 and #11: Ctrl+Alt+N on a real keyboard, since the PC was locked.
<!-- SECTION:NOTES:END -->
