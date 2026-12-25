---
id: TASK-9
title: Lead learners along one Path through the exercises with Levels
status: Done
assignee:
  - '@claude'
created_date: '2026-12-24T03:24:55Z'
updated_date: '2026-12-24T04:13:23Z'
field_updated_at:
  status: '2026-12-24T04:13:23.911Z'
  assignee: '2026-12-24T03:41:13.691Z'
  content: '2026-12-24T04:13:23.911Z'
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
  - at: '2026-12-24T03:41:13Z'
    from: To Do
    status: In Progress
  - at: '2026-12-24T04:13:23Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]}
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
- [x] #1 The home page has one filled button, `Học tiếp`, that names and opens the first Level on the Path not passed yet; the four cards stay
- [x] #2 Opened that way, a Level shows its page the first time, keeps the points it had, and Back works as from the list
- [x] #3 When every Level on the Path is passed, a short line takes the place of the button
- [x] #4 An early Level is faded but readable in its list, says which one Level to learn first, also from another exercise, and still opens with one press
- [x] #5 A passed Level is never faded, one star is enough, and exercises of the same stage do not hold each other back
- [x] #6 A screen reader reads the advice of a faded Level
- [x] #7 After a pass the main button leads to the next Level of the same exercise when it is not early, else to the next one on the Path, naming the other exercise; after the last there is none
- [x] #8 Stars and points from before this change count from the first start
- [x] #9 The order is in one place in core, and a test fails when a Level is on it never or twice
- [x] #10 Tests cover the rules in core, the bridge in ffi, and the button, the advice and the change of exercise on Compose screens
- [x] #11 docs/exercises.md describes the Path, and the README pictures match the screens
- [x] #12 `scripts/check.ps1 -Android` passes, and the button, a faded Level and a change of exercise were tried on the emulator
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. core/src/path.rs: stages, passed from stored progress, next / after / advice; tests in core
2. ffi: Stored, Step, next_step, levels(stored) with advice, after(stored); bridge tests
3. Android: Học tiếp on Home, faded Levels, button after a pass, opening a step; Compose tests
4. docs/exercises.md, design-system.md, README pictures
5. check.ps1 -Android, try on the emulator, merge into learning-path
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The Path is core/src/path.rs: the stages in one list, and next, after and advice worked out from the stored progress. ffi gives next_step, levels(stored) with the advice and after(stored). The home page has Học tiếp, early Levels are faded with the advice, and the button after a pass follows the Path. Level cards now grow with large text and the list scrolls.
Checked: check.ps1 -Android passes. On the emulator at 740 x 360: the button, faded Levels also at font scale 1.3, a pass from Scales and keys to Intervals and from Ear training to Note reading, and Back. AC 6 is checked by the merged text of a card, not by TalkBack.
<!-- SECTION:FINAL_SUMMARY:END -->
