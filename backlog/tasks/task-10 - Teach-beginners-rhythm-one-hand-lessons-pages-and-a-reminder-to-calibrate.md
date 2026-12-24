---
id: TASK-10
title: 'Teach beginners rhythm: one-hand lessons, pages and a reminder to calibrate'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-24T03:24:57Z'
updated_date: '2026-12-24T13:16:33Z'
field_updated_at:
  status: '2026-12-24T13:11:38.747Z'
  assignee: '2026-12-24T13:11:38.747Z'
  content: '2026-12-24T13:16:33.978Z'
labels:
  - ready-for-agent
dependencies: []
documentation:
  - doc-2
  - GLOSSARY.md
  - docs/exercises.md
  - docs/design/mobile-path.png
type: feature
ordinal: 10000
workflow_history:
  - at: '2026-12-24T03:24:58Z'
    status: To Do
  - at: '2026-12-24T13:11:38Z'
    from: To Do
    status: In Progress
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
- [ ] #1 A group `Một tay` comes first with four lessons: quarter notes, half and whole notes for the right hand; quarter rests, eighth notes for the left; each can be played and passed
- [ ] #2 A new learner finds the first of them chosen; a learner from before keeps their lesson, best BPM and ✓
- [ ] #3 An imported lesson with the name of a new one gets another name, keeps its progress and still opens
- [ ] #4 Every lesson of `Một tay` and `Từng kiểu nhịp`, and the first long ones with 2/4, 6/8, eighth rests, dotted eighths and ties, has a page with the notes, their Counts, a few sentences and `Nghe thử`
- [ ] #5 The page opens by itself the first time the lesson is opened, also when it was already chosen on entering Rhythm practice; after a restart no second time; and again with `?` while the lesson is stopped
- [ ] #6 Lessons without a page, imported ones among them, open as before
- [ ] #7 When the first Built-in lesson is opened, before its page, a reminder offers to calibrate or skip, once; both lead on to that lesson
- [ ] #8 There is no reminder when the device is calibrated or any lesson was passed, and that it was shown stays out of the backup
- [ ] #9 Tests cover the lessons, names and pages in core, and the page and the reminder on Compose screens
- [ ] #10 GLOSSARY.md has the third group of Built-in lessons, docs/exercises.md the lessons, pages and reminder, and the README pictures match the screens
- [ ] #11 `scripts/check.ps1 -Android` passes, and a one-hand lesson, a page and the reminder were tried on the emulator
- [ ] #12 The main button of a lesson page, `Bắt đầu`, closes the page and runs the lesson at once with its count-in; Back leads to the stopped lesson
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. core: group Một tay in builtins, rename of imported lessons on load, module lesson_page (excerpt, Counts, text), pages seen, rule for the reminder
2. ffi: Shelf gives pages, renames and the reminder; Session.listen plays a lesson
3. Android: page and reminder before the first Run, ? button; the reminder flag stays in the device prefs
4. Docs, README pictures, emulator, check.ps1 -Android, review, merge into learning-path
<!-- SECTION:PLAN:END -->
