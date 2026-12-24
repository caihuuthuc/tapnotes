---
id: TASK-9
title: Lead learners along one Path through the exercises with Levels
status: To Do
assignee: []
created_date: '2026-12-24T03:24:55Z'
updated_date: '2026-12-24T03:40:02Z'
field_updated_at:
  content: '2026-12-24T03:40:02.433Z'
labels:
  - ready-for-agent
dependencies: []
documentation:
  - doc-2
  - GLOSSARY.md
  - docs/exercises.md
  - docs/design/mobile-path.png
type: feature
ordinal: 9000
workflow_history:
  - at: '2026-12-24T03:24:56Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A beginner sees four equal cards and no sign of where to begin, so they may open Chords before they can read a note. Passing a Level only leads on within the same exercise, even when another exercise is needed first.

This is the first of three tickets from doc-2, which holds the stages and the exact rules for passed, next and early. Here the Path covers Note reading, Intervals, Scales and keys, Chords and Ear training; the rhythm column of the table comes with the third ticket.

Easy to miss:
- The Path advises and never locks: a faded Level opens with one press and no dialog.
- Passing is worked out from the progress already stored; nothing new is stored.
- The work is done on the shared branch `learning-path`, not on develop: start this ticket on a branch from it and merge back into it. CI does not run there, so `scripts/check.ps1 -Android` must pass here before merging.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The home page has one filled button, `Học tiếp`, that names and opens the first Level on the Path not passed yet; the four cards stay
- [ ] #2 Opened that way, a Level shows its page the first time, keeps the points it had, and Back works as from the list
- [ ] #3 When every Level on the Path is passed, a short line takes the place of the button
- [ ] #4 An early Level is faded but readable in its list, says which one Level to learn first, also from another exercise, and still opens with one press
- [ ] #5 A passed Level is never faded, one star is enough, and exercises of the same stage do not hold each other back
- [ ] #6 A screen reader reads the advice of a faded Level
- [ ] #7 After a pass the main button leads to the next Level of the same exercise when it is not early, else to the next one on the Path, naming the other exercise; after the last there is none
- [ ] #8 Stars and points from before this change count from the first start
- [ ] #9 The order is in one place in core, and a test fails when a Level is on it never or twice
- [ ] #10 Tests cover the rules in core, the bridge in ffi, and the button, the advice and the change of exercise on Compose screens
- [ ] #11 docs/exercises.md describes the Path, and the README pictures match the screens
- [ ] #12 `scripts/check.ps1 -Android` passes, and the button, a faded Level and a change of exercise were tried on the emulator
<!-- AC:END -->
