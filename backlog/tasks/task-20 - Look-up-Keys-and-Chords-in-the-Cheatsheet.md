---
id: TASK-20
title: Look up Keys and Chords in the Cheatsheet
status: Done
assignee:
  - '@claude'
created_date: '2026-12-24T20:45:22Z'
updated_date: '2026-12-24T21:51:24Z'
field_updated_at:
  content: '2026-12-24T21:51:24.338Z'
  status: '2026-12-24T21:51:24.338Z'
  assignee: '2026-12-24T21:51:24.338Z'
labels:
  - ready-for-agent
dependencies:
  - TASK-19
documentation:
  - doc-4
  - GLOSSARY.md
type: feature
ordinal: 20000
workflow_history:
  - at: '2026-12-24T20:45:25Z'
    status: To Do
  - at: '2026-12-24T21:51:24Z'
    from: To Do
    status: Done
    checked: {ac: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From a key signature the learner wants to know the Key and the Chords that go with it, and from the name of a Chord its notes. With these two tabs the Cheatsheet covers all of `nhac-ly.html`, which the learner does not use and wants gone.

Fourth of five tickets from doc-4.

Easy to miss:
- In a minor Key, V is a major Chord because Degree VII is raised.
- Inversions are for triads only, as in the exercises; the dominant seventh stays in root position.
- `docs/cheatsheet/nhac-ly.html` was never committed, so deleting it cannot be undone. The user has confirmed it, but only after every memory aid is in the app: compare them one by one first. It is in the main folder, not in a worktree.
- All tickets of doc-4 come together on the branch `cheatsheet` first: start this one on a branch from it and merge back into it. No hook and no CI runs there, so `scripts/check.ps1` must pass before merging. `cheatsheet` goes into `learning-path` once, after the last ticket (TASK-21) and when the user says so.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In `Giọng`, choosing a key signature of up to four sharps or flats shows the major Key and its relative minor, the Chords I, IV and V of both, and the raised Degree VII of the minor
- [x] #2 Clicking one of those Chords opens it in `Hợp âm`
- [x] #3 In `Hợp âm`, choosing a root, one of major, minor, diminished, augmented and dominant seventh, and for triads root position or an Inversion shows the notes, the name with its symbol and the Half steps between neighbouring notes, on staff and piano
- [x] #4 The notes of a Chord have their names beside the staff, from low to high
- [x] #5 Choices that need a double sharp or flat are faded; every other choice gives an answer
- [x] #6 All five tabs are there in the order `Nốt`, `Quãng`, `Gam`, `Giọng`, `Hợp âm`, on keys 1 to 5
- [x] #7 The memory aids are folded under the tabs: reading a key signature, finding the relative minor, the order of signs, and the seven Chords on a major Scale
- [x] #8 Every memory aid of nhac-ly.html was found in the app, and then the file was deleted
- [x] #9 Tests in core cover the eighteen Keys with their Chords, known Chords and Inversions, every choice offered and faded, and that labels do not overlap; a test of the app covers opening a Chord from `Giọng`
- [x] #10 docs/design-system.md, the drawing in docs/design and a picture in the README show the tabs
- [x] #11 `scripts/check.ps1` passes, and both tabs were looked at in the real program
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Look: follow the drawing docs/design/desktop-cheatsheet.png; its colours are listed in the notes of TASK-17.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The tabs Giọng and Hợp âm: both keys of a signature with I, IV, V and the raised VII, each opening in Hợp âm; chords of five kinds with Inversions. view::chords is split so that one note can have its own colour; the exercises' drawings are unchanged. Every line, table and picture of nhac-ly.html was compared with the app (its table of nine signatures is the one of the core test), then the file went to the Recycle Bin, not deleted for good. Proof: core and app tests, both tabs used in the real program, scripts/check.ps1.
<!-- SECTION:FINAL_SUMMARY:END -->
