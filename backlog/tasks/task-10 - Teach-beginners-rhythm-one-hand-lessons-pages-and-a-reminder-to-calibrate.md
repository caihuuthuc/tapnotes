---
id: TASK-10
title: 'Teach beginners rhythm: one-hand lessons, pages and a reminder to calibrate'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-24T03:24:57Z'
updated_date: '2026-12-24T14:35:23Z'
field_updated_at:
  status: '2026-12-24T13:44:43.187Z'
  assignee: '2026-12-24T13:11:38.747Z'
  content: '2026-12-24T14:35:23.033Z'
labels:
  - ready-for-agent
dependencies: []
documentation:
  - doc-2
  - GLOSSARY.md
  - docs/exercises.md
  - docs/design/mobile-path.png
modified_files:
  - .claude/skills/run-tapnotes-android/phone.py
  - GLOSSARY.md
  - android/app/src/main/java/io/tapnotes/app/AppState.kt
  - android/app/src/main/java/io/tapnotes/app/MainActivity.kt
  - android/app/src/main/java/io/tapnotes/app/RhythmScreen.kt
  - android/app/src/main/java/io/tapnotes/app/Runner.kt
  - android/app/src/main/java/io/tapnotes/app/Screens.kt
  - android/app/src/main/java/io/tapnotes/app/TheoryScreen.kt
  - android/app/src/main/java/io/tapnotes/app/Zones.kt
  - android/app/src/test/java/io/tapnotes/app/AppStateTest.kt
  - android/app/src/test/java/io/tapnotes/app/RhythmScreenTest.kt
  - cli/src/tests.rs
  - core/src/builtins.rs
  - core/src/lesson_page.rs
  - core/src/lib.rs
  - core/src/library.rs
  - core/src/practice.rs
  - core/src/progress.rs
  - core/src/render.rs
  - core/src/run.rs
  - core/src/schedule.rs
  - core/src/view.rs
  - docs/design-system.md
  - docs/exercises.md
  - docs/images/desktop-app.png
  - ffi/src/lib.rs
  - ffi/src/session.rs
type: feature
ordinal: 10000
workflow_history:
  - at: '2026-12-24T03:24:58Z'
    status: To Do
  - at: '2026-12-24T13:11:38Z'
    from: To Do
    status: In Progress
  - at: '2026-12-24T13:44:43Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rhythm practice explains nothing, all 28 Built-in lessons need both hands from the first one on, and on a device whose delay was never measured good taps can be marked wrong. A beginner is stuck before the first bar.

This is the second of three tickets from doc-2, under "Rhythm for beginners". It does not need the Path and is useful without it.

Easy to miss:
- Scoring, and the notes and order of the 28 lessons there are, do not change.
- The new lessons come first in the list, so the first Built-in lesson changes for everything that falls back to it.
- Page and reminder both come before the first Run: the reminder when the lesson is opened, then its page, then the count-in.
- Entering Rhythm practice with a lesson already chosen opens it too: a new learner finds the first one chosen and must still see its page.
- The work is done on the shared branch `learning-path`, not on develop: start this ticket on a branch from it and merge back into it. CI does not run there, so `scripts/check.ps1 -Android` must pass here before merging.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A group `Một tay` comes first with four lessons: quarter notes, half and whole notes for the right hand; quarter rests, eighth notes for the left; each can be played and passed
- [x] #2 A new learner finds the first of them chosen; a learner from before keeps their lesson, best BPM and ✓
- [x] #3 An imported lesson with the name of a new one gets another name, keeps its progress and still opens
- [x] #4 Every lesson of `Một tay` and `Từng kiểu nhịp`, and the first long ones with 2/4, 6/8, eighth rests, dotted eighths and ties, has a page with the notes, their Counts, a few sentences and `Nghe thử`
- [x] #5 The page opens by itself the first time the lesson is opened, also when it was already chosen on entering Rhythm practice; after a restart no second time; and again with `?` while the lesson is stopped
- [x] #6 Lessons without a page, imported ones among them, open as before
- [x] #7 When the first Built-in lesson is opened, before its page, a reminder offers to calibrate or skip, once; both lead on to that lesson
- [x] #8 There is no reminder when the device is calibrated or any lesson was passed, and that it was shown stays out of the backup
- [x] #9 Tests cover the lessons, names and pages in core, and the page and the reminder on Compose screens
- [x] #10 GLOSSARY.md has the third group of Built-in lessons, docs/exercises.md the lessons, pages and reminder, and the README pictures match the screens
- [x] #11 `scripts/check.ps1 -Android` passes, and a one-hand lesson, a page and the reminder were tried on the emulator
- [x] #12 The main button of a lesson page, `Bắt đầu`, closes the page and runs the lesson at once with its count-in; Back leads to the stopped lesson
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. core: group Một tay in builtins, rename of imported lessons on load, module lesson_page (excerpt, Counts, text), pages seen, rule for the reminder
2. ffi: Shelf gives pages, renames and the reminder; Session.listen plays a lesson
3. Android: page and reminder before the first Run, ? button; the reminder flag stays in the device prefs
4. Docs, README pictures, emulator, check.ps1 -Android, review, merge into learning-path
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Review found and fixed: the menu opened during the reminder's calibration let the lesson page open under it; a calibration started from the menu right after the chosen lesson was deleted was covered by the reminder or page; who had only imported a lesson was taken for a new learner. With the other hand chosen, a one-hand lesson has nothing to score and cannot be passed; since 7f2b283 the app says so and what to choose instead. The Android pictures of the README were retaken and show the same screens, so the earlier ones stay. Not checked: how the example sounds, which needs a real phone.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Rhythm practice starts with four one-hand lessons. 21 lessons have a page with their notes, Counts, a few sentences and an example to hear, which opens once by itself and again with ?. Before the first lesson the app reminds once to calibrate. Imported lessons make way for a new built-in name and keep their progress. scripts/check.ps1 -Android passes; tried on the emulator before the review fixes, which Compose tests cover.
<!-- SECTION:FINAL_SUMMARY:END -->
