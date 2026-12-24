---
id: TASK-11
title: Put rhythm lessons on the Path
status: Done
assignee:
  - '@claude'
created_date: '2026-12-24T03:25:07Z'
updated_date: '2026-12-24T16:25:39Z'
field_updated_at:
  status: '2026-12-24T16:25:39.935Z'
  assignee: '2026-12-24T15:41:33.032Z'
  content: '2026-12-24T16:25:39.935Z'
labels:
  - ready-for-agent
dependencies:
  - TASK-9
  - TASK-10
documentation:
  - doc-2
  - GLOSSARY.md
  - docs/exercises.md
  - docs/design/mobile-path.png
type: feature
ordinal: 11000
workflow_history:
  - at: '2026-12-24T03:25:09Z'
    status: To Do
  - at: '2026-12-24T15:41:33Z'
    from: To Do
    status: In Progress
  - at: '2026-12-24T16:25:39Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With TASK-9 the Path skips rhythm, and with TASK-10 beginners can learn it but nothing leads them there. Mixed in, rhythm gives a beginner something to play in the first minute and spares them 32 lessons in a row.

This is the last of three tickets from doc-2, whose table says which lessons go in which stage.

Easy to miss:
- For Rhythm practice "before" follows the Path, not the order of the lesson list: some long lessons come before some of `Từng kiểu nhịp`.
- A pass stays 80% at any BPM; the ✓ keeps meaning the BPM of the lesson.
- Imported lessons are not on the Path.
- The work is done on the shared branch `learning-path`, not on develop: start this ticket on a branch from it and merge back into it. CI does not run there, so `scripts/check.ps1 -Android` must pass here before merging.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The Path has all 32 Built-in lessons in the stages of doc-2, and a test fails when one is on it never or twice
- [x] #2 A new learner is led by `Học tiếp` to the first one-hand lesson, with its page and the reminder to calibrate as when it is picked from the list
- [x] #3 `Học tiếp` opens a lesson at its own BPM and with both hands chosen
- [x] #4 A two-hand lesson counts as passed only after a pass with both hands, at any BPM; a one-hand lesson also with its hand alone chosen
- [x] #5 An early lesson is faded in the list, says what to learn first and still opens; passed and imported lessons are never faded
- [x] #6 The Levels take lessons of earlier stages into account in their advice
- [x] #7 The result of a passed Run offers the next item on the Path beside running again; with `Lặp bài` on the lesson goes on as before
- [x] #8 Best BPM from before this change counts from the first start
- [x] #9 Tests cover the rules in core, the bridge in ffi, and the button, the faded lesson and the result on Compose screens
- [x] #10 docs/exercises.md describes the whole Path, and the README pictures match the screens
- [x] #11 `scripts/check.ps1 -Android` passes, and going from a lesson to a Level and back to a lesson was tried on the emulator
- [x] #12 The buttons of the result stay in view at the bottom while the bars scroll; after a failed Run `Chạy lại` stays the main button
- [x] #13 GLOSSARY.md: **Step** and **Early** also cover Built-in lessons
- [x] #14 The lesson list of Rhythm practice says at its top how many Built-in lessons are passed, such as `Đã qua 6/32 bài`; its card on the home page shows no progress and names no lesson
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. core: lessons on the Path (path.rs), when a lesson is passed and the count (progress.rs)
2. ffi: Stored.rhythm, Screen.Rhythm, Shelf.rows with advice, Shelf.after, the count
3. Android: follow a Step to a lesson, faded lessons and the count in the drawer, buttons of the result
4. GLOSSARY, exercises.md, design-system.md, phone.py, README pictures
5. check.ps1 -Android, emulator, own review
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The result of a run passed with one hand of a two-hand lesson offers the same lesson as 'Hai tay · …', since it is still the first step not passed. An early lesson that is chosen keeps its blue name, with the advice under it. A passed run of an imported lesson offers no next step. Tried on the emulator: lesson, Level, lesson; the longest button at 200% text on 740 x 360 dp. Seen there, not part of this ticket: at 200% text the hand buttons and 'Đặt lại' in the menu are squeezed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The Path now has the 32 Built-in lessons in the stages of doc-2. Học tiếp opens a lesson at its own BPM with both hands; early lessons are faded with advice; the menu says how many are passed; a passed run offers the next step, and the buttons of the result stay in view. scripts/check.ps1 -Android passes, tried on the emulator, reviewed for standards and spec.
<!-- SECTION:FINAL_SUMMARY:END -->
