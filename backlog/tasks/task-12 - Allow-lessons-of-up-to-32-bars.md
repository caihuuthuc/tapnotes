---
id: TASK-12
title: Allow lessons of up to 32 bars
status: Done
assignee:
  - '@claude'
created_date: '2026-12-24T15:37:02Z'
updated_date: '2026-12-24T16:56:17Z'
field_updated_at:
  status: '2026-12-24T16:56:17.286Z'
  assignee: '2026-12-24T16:27:21.063Z'
  content: '2026-12-24T16:56:17.287Z'
labels:
  - ready-for-agent
dependencies: []
documentation:
  - doc-3
  - GLOSSARY.md
type: feature
ordinal: 12000
workflow_history:
  - at: '2026-12-24T15:37:04Z'
    status: To Do
  - at: '2026-12-24T16:27:21Z'
    from: To Do
    status: In Progress
  - at: '2026-12-24T16:56:17Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4, 5, 6, 7]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Most songs do not fit in the 8 bars a lesson may have, and sight-reading (doc-3) needs whole songs. The longer limit is also useful alone: a whole song can be written and practised in `Luyện nhịp`.

First of five tickets from doc-3.

Easy to miss:
- The limit is one constant in core; the desktop editor, the CLI and the import take it from there, but the text format document repeats the number.
- Sound is rendered before it plays. 32 bars of 4/4 at 40 BPM last over three minutes. Change the way of rendering only if the measurement asks for it.
- Older versions of the app refuse a file of more than 8 bars. That is accepted.
- The work is done on the shared branch `learning-path`, not on develop: start this ticket on a branch from it and merge back into it. CI does not run there, so `scripts/check.ps1 -Android` must pass here before merging.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A lesson of 32 bars passes the check in core, from a text file and from a .tapnotes file; one of 33 bars is refused with a message that names the limit
- [x] #2 In the desktop editor a lesson can grow to 32 bars, all of them can be reached by scrolling and edited, and it can be saved, opened and exported
- [x] #3 `tapnotes-cli` checks, adds and shows a lesson of 32 bars
- [x] #4 On Android an imported lesson of 32 bars runs in `Luyện nhịp` to its end and shows its result
- [x] #5 Starting 32 bars of 4/4 at 40 BPM on the emulator does not freeze the screen; the time from the press to the count-in and the memory used are written in the notes of this ticket
- [x] #6 docs/score-text-format.md gives the new limit
- [x] #7 `scripts/check.ps1 -Android` passes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Start of 32 bars of 4/4 at 40 BPM (eighths in the right hand, quarters in the left) on the emulator, from the press to the count-in: 5520 ms with the former rendering, which froze the screen until Android closed the app (ANR); now 101 ms the first time, then 46 and 41 ms. Memory while it runs: 76.7 MB PSS against 75.0 MB stopped; the former buffer alone would be about 37 MB (computed). Sound is now mixed a piece at a time in the audio callback (core Mix), also in the desktop preview. An imported 32-bar lesson at 200 BPM ran to its result (128 + 256 notes); at 40 BPM only the start was run. Desktop: a temporary test drove the real window code with scroll and click events: every bar 1 to 32 came into view, bar 32 was added from the menu, got a note, was saved and opened again. Export was checked as the file it writes, read back; the save dialog itself was not pressed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
MAX_BARS is 32 and the text format document says so. Playback mixes the sound while it plays instead of rendering it first. check.ps1 -Android passes. Not heard on a real phone.
<!-- SECTION:FINAL_SUMMARY:END -->
