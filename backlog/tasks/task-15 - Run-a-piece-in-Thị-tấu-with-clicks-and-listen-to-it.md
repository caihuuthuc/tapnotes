---
id: TASK-15
title: Run a piece in Thị tấu with clicks, and listen to it
status: Done
assignee:
  - '@claude'
created_date: '2026-12-24T15:37:10Z'
updated_date: '2026-12-24T19:52:27Z'
field_updated_at:
  status: '2026-12-24T19:52:27.661Z'
  assignee: '2026-12-24T18:29:49.079Z'
  content: '2026-12-24T19:52:27.661Z'
labels:
  - ready-for-agent
dependencies:
  - TASK-14
documentation:
  - doc-3
  - GLOSSARY.md
modified_files:
  - GLOSSARY.md
  - android/app/src/main/java/io/tapnotes/app/Drawer.kt
  - android/app/src/main/java/io/tapnotes/app/MainActivity.kt
  - android/app/src/main/java/io/tapnotes/app/Runner.kt
  - android/app/src/main/java/io/tapnotes/app/SightScreen.kt
  - android/app/src/test/java/io/tapnotes/app/SightScreenTest.kt
  - core/src/render.rs
  - core/src/run.rs
  - core/src/schedule.rs
  - docs/design-system.md
  - docs/design/mobile-sight-reading.png
  - docs/design/mobile.figcraft
  - docs/exercises.md
  - docs/images/android-sheet.png
  - ffi/src/lib.rs
  - ffi/src/session.rs
type: feature
ordinal: 15000
workflow_history:
  - at: '2026-12-24T15:37:13Z'
    status: To Do
  - at: '2026-12-24T18:29:49Z'
    from: To Do
    status: In Progress
  - at: '2026-12-24T18:48:26Z'
    checked: {ac: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]}
  - at: '2026-12-24T19:52:27Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Sight-reading means keeping time without stopping to correct. A still page does not train that. `Chạy` gives the clicks and shows which bar is due; `Nghe mẫu` lets the learner compare what they played.

Fourth of five tickets from doc-3.

Easy to miss:
- The bar is marked, never a single note, so that the learner still has to read.
- It uses the count-in, the BPM limits and the Calibration delay of a Run, but takes no taps, gives no result and stores no progress.
- Actions that come later belong to the screen that started them (CODING_STANDARDS.md).
- The work is done on the shared branch `learning-path`, not on develop: start this ticket on a branch from it and merge back into it. CI does not run there, so `scripts/check.ps1 -Android` must pass here before merging.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `Chạy` counts in, then plays only the clicks at the chosen BPM; `Nghe mẫu` does the same and also plays the notes of the hands shown
- [x] #2 While either runs, the bar that is due is marked as a whole on the staves shown, and no single note is
- [x] #3 The view moves on by whole lines of music, and the next bar is always in view before it begins, also in a piece of 32 bars
- [x] #4 A piece opens at its own BPM, and the BPM can be changed within the limits there are while nothing runs
- [x] #5 The mark follows the calibrated delay
- [x] #6 The button and Back stop it; at the end it stops by itself; there is no score, no result and no change to any progress
- [x] #7 While one runs, the other, the hands, the BPM and the choice of piece are not offered; leaving the screen or the app stops the sound, and the screen stays on while it runs
- [x] #8 When the device cannot play sound the screen says so
- [x] #9 The buttons and the bar that is due are read out by a screen reader
- [x] #10 Tests cover what sounds in core, the states and the end in ffi, and running, the end, Back and leaving on Compose screens
- [x] #11 docs/exercises.md and docs/design-system.md describe running and listening
- [ ] #12 `scripts/check.ps1 -Android` passes, and a piece of more than one screen was run and listened to on the emulator; that sound and mark agree on a real phone is left to the user and said so
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. core: Mix for chosen hands; Run tells the bar that is due
2. ffi: Session.play_piece; frames Reading and Ended, no report
3. Android: Runner plays a piece; the bar of a piece has Chạy, Nghe mẫu and BPM; while running, a side column (stop, count) and the sheet scaled so that two lines always fit, scrolled by whole lines
4. Docs, design drawing, pictures; emulator; check.ps1 -Android; review; merge into learning-path
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
check.ps1 -Android passed on the final code: 83 Kotlin tests, none skipped. On the emulator at 740 x 360 dp Khúc hoan ca (4 lines, 16 bars) ran to its end with both hands; Nghe mẫu was started with one hand, names and text size 2; Home stopped the sound; the count-in came 41 ms after the press for 32 bars in Rhythm practice. While a piece runs the bar on top gives way to a column with stop and count-in, and the sheet is scaled so that two lines fit. Reviewed on standards and spec, findings fixed. Open (AC 12): nobody has listened to it yet, and whether sound and mark agree needs a real phone.

Closed on the user's decision with AC 12 unchecked: the check passed and a piece of more than one screen ran on the emulator, but no listening was reported, nor a comparison of sound and mark on a real phone.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Thị tấu runs a piece with only clicks (Chạy) or with its notes (Nghe mẫu). The bar that is due is marked as a whole, two lines are always in view, and the run stops by itself, by the button, by Back or on leaving. No score and no progress.
<!-- SECTION:FINAL_SUMMARY:END -->
