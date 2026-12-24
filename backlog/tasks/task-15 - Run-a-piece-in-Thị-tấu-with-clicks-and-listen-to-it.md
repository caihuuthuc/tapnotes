---
id: TASK-15
title: Run a piece in Thị tấu with clicks, and listen to it
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-24T15:37:10Z'
updated_date: '2026-12-24T18:29:49Z'
field_updated_at:
  status: '2026-12-24T18:29:49.079Z'
  assignee: '2026-12-24T18:29:49.079Z'
  content: '2026-12-24T18:29:49.079Z'
labels:
  - ready-for-agent
dependencies:
  - TASK-14
documentation:
  - doc-3
  - GLOSSARY.md
type: feature
ordinal: 15000
workflow_history:
  - at: '2026-12-24T15:37:13Z'
    status: To Do
  - at: '2026-12-24T18:29:49Z'
    from: To Do
    status: In Progress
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
- [ ] #1 `Chạy` counts in, then plays only the clicks at the chosen BPM; `Nghe mẫu` does the same and also plays the notes of the hands shown
- [ ] #2 While either runs, the bar that is due is marked as a whole on the staves shown, and no single note is
- [ ] #3 The view moves on by whole lines of music, and the next bar is always in view before it begins, also in a piece of 32 bars
- [ ] #4 A piece opens at its own BPM, and the BPM can be changed within the limits there are while nothing runs
- [ ] #5 The mark follows the calibrated delay
- [ ] #6 The button and Back stop it; at the end it stops by itself; there is no score, no result and no change to any progress
- [ ] #7 While one runs, the other, the hands, the BPM and the choice of piece are not offered; leaving the screen or the app stops the sound, and the screen stays on while it runs
- [ ] #8 When the device cannot play sound the screen says so
- [ ] #9 The buttons and the bar that is due are read out by a screen reader
- [ ] #10 Tests cover what sounds in core, the states and the end in ffi, and running, the end, Back and leaving on Compose screens
- [ ] #11 docs/exercises.md and docs/design-system.md describe running and listening
- [ ] #12 `scripts/check.ps1 -Android` passes, and a piece of more than one screen was run and listened to on the emulator; that sound and mark agree on a real phone is left to the user and said so
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. core: Mix for chosen hands; Run tells the bar that is due
2. ffi: Session.play_piece; frames Reading and Ended, no report
3. Android: Runner plays a piece; the bar of a piece has Chạy, Nghe mẫu and BPM; while running, a side column (stop, count) and the sheet scaled so that two lines always fit, scrolled by whole lines
4. Docs, design drawing, pictures; emulator; check.ps1 -Android; review; merge into learning-path
<!-- SECTION:PLAN:END -->
