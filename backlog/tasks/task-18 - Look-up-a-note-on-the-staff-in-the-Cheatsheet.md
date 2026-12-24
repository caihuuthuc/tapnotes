---
id: TASK-18
title: Look up a note on the staff in the Cheatsheet
status: Done
assignee:
  - '@claude'
created_date: '2026-12-24T20:45:11Z'
updated_date: '2026-12-24T21:34:23Z'
field_updated_at:
  content: '2026-12-24T21:34:23.872Z'
  status: '2026-12-24T21:34:23.872Z'
  assignee: '2026-12-24T21:34:23.872Z'
labels:
  - ready-for-agent
dependencies:
  - TASK-17
documentation:
  - doc-4
  - GLOSSARY.md
type: feature
ordinal: 18000
workflow_history:
  - at: '2026-12-24T20:45:15Z'
    status: To Do
  - at: '2026-12-24T21:34:23Z'
    from: To Do
    status: Done
    checked: {ac: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The learner does not know the notes on the staff by heart yet, so this tab comes before the others. Naming every note would make them read letters instead of notes: a few landmarks are named, and every other note is counted from the nearest one.

Second of five tickets from doc-4. It also makes what the other tabs build on: the lookup module in `core` and the painter for its shapes.

Easy to miss:
- The rules live in `core`; the app sends a choice and paints what comes back (CODING_STANDARDS.md).
- Middle C is one key with a note on both staves: marking the key marks both.
- The lesson editor has no painter for piano keys, and its staff drawing is its own.
- Only tabs that exist are shown: none leads nowhere.
- All tickets of doc-4 come together on the branch `cheatsheet` first: start this one on a branch from it and merge back into it. No hook and no CI runs there, so `scripts/check.ps1` must pass before merging. `cheatsheet` goes into `learning-path` once, after the last ticket (TASK-21) and when the user says so.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The tab `Nốt` shows the treble staff from middle C to the high A and the bass staff from the low E to middle C, without signs, and a piano with every key these notes need
- [x] #2 The landmarks are coloured and named: middle C on both staves, Sol on line 2 and Đô in space 3 of the treble staff, Fa on line 4 and Đô in space 2 of the bass staff, counted from the bottom
- [x] #3 Pointing at or clicking another note shows its name, how it is counted from the nearest landmark, such as "La: trên Sol một bậc", and its key on the piano
- [x] #4 Clicking a white key marks its note on the staff, and middle C marks it on both staves
- [x] #5 `Hiện hết tên` names every note and is off at first
- [x] #6 One sentence says what ♯ and ♭ do to a note
- [x] #7 The tab and its choices are the same after a restart
- [x] #8 Tests in core cover the name, key and distance to the landmark of every note in range, note to key and back, which notes are named, and that every shape stays inside its drawing
- [x] #9 docs/design-system.md and a drawing in docs/design show the tab
- [x] #10 `scripts/check.ps1` passes, and the tab was looked at and clicked in the real program
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Look: follow the drawing docs/design/desktop-cheatsheet.png; its colours are listed in the notes of TASK-17.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The tab Nốt: both staves with their landmarks, the note looked up with its distance and its key, all names on demand. New: core::lookup (pictures of toned parts), the painter and widgets of the Cheatsheet. Proof: tests in core and of the window without a window, pictures of the real program compared with the drawing, a note clicked in it and kept after a restart, scripts/check.ps1.
<!-- SECTION:FINAL_SUMMARY:END -->
