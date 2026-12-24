---
id: TASK-11
title: Put rhythm lessons on the Path
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-24T03:25:07Z'
updated_date: '2026-12-24T15:41:33Z'
field_updated_at:
  content: '2026-12-24T15:41:33.032Z'
  status: '2026-12-24T15:41:33.032Z'
  assignee: '2026-12-24T15:41:33.032Z'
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
- [ ] #1 The Path has all 32 Built-in lessons in the stages of doc-2, and a test fails when one is on it never or twice
- [ ] #2 A new learner is led by `Học tiếp` to the first one-hand lesson, with its page and the reminder to calibrate as when it is picked from the list
- [ ] #3 `Học tiếp` opens a lesson at its own BPM and with both hands chosen
- [ ] #4 A two-hand lesson counts as passed only after a pass with both hands, at any BPM; a one-hand lesson also with its hand alone chosen
- [ ] #5 An early lesson is faded in the list, says what to learn first and still opens; passed and imported lessons are never faded
- [ ] #6 The Levels take lessons of earlier stages into account in their advice
- [ ] #7 The result of a passed Run offers the next item on the Path beside running again; with `Lặp bài` on the lesson goes on as before
- [ ] #8 Best BPM from before this change counts from the first start
- [ ] #9 Tests cover the rules in core, the bridge in ffi, and the button, the faded lesson and the result on Compose screens
- [ ] #10 docs/exercises.md describes the whole Path, and the README pictures match the screens
- [ ] #11 `scripts/check.ps1 -Android` passes, and going from a lesson to a Level and back to a lesson was tried on the emulator
- [ ] #12 The buttons of the result stay in view at the bottom while the bars scroll; after a failed Run `Chạy lại` stays the main button
- [ ] #13 GLOSSARY.md: **Step** and **Early** also cover Built-in lessons
- [ ] #14 The lesson list of Rhythm practice says at its top how many Built-in lessons are passed, such as `Đã qua 6/32 bài`; its card on the home page shows no progress and names no lesson
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. core: lessons on the Path (path.rs), when a lesson is passed and the count (progress.rs)
2. ffi: Stored.rhythm, Screen.Rhythm, Shelf.rows with advice, Shelf.after, the count
3. Android: follow a Step to a lesson, faded lessons and the count in the drawer, buttons of the result
4. GLOSSARY, exercises.md, design-system.md, phone.py, README pictures
5. check.ps1 -Android, emulator, own review
<!-- SECTION:PLAN:END -->
