---
id: TASK-19
title: Look up Intervals and Scales in the Cheatsheet
status: To Do
assignee: []
created_date: '2026-12-24T20:45:16Z'
updated_date: '2026-12-24T20:53:10Z'
field_updated_at:
  content: '2026-12-24T20:53:10.328Z'
labels:
  - ready-for-agent
dependencies:
  - TASK-18
documentation:
  - doc-4
  - GLOSSARY.md
type: feature
ordinal: 19000
workflow_history:
  - at: '2026-12-24T20:45:20Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
While using another app the learner needs to know which note is a given Interval above another, and which notes a Scale has. The exercises on Android know this but only ask about it in an order of their own.

Third of five tickets from doc-4.

Easy to miss:
- Names of notes are always shown here, unlike in `Nốt`: the learner must not be held up by reading the staff.
- What the exercises keep private is made available, not written again, and the exercises behave as before.
- A choice that needs a double sharp or flat, or a key signature of more than four signs, is faded rather than left out.
- The memory aids come from `docs/cheatsheet/nhac-ly.html`, which is uncommitted and exists only in the main folder. Do not delete it in this ticket.
- All tickets of doc-4 come together on the branch `cheatsheet` first: start this one on a branch from it and merge back into it. No hook and no CI runs there, so `scripts/check.ps1` must pass before merging. `cheatsheet` goes into `learning-path` once, after the last ticket (TASK-21) and when the user says so.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In `Quãng`, choosing the lower note and an Interval from 1 to 8 with a quality the exercises name shows the upper note, the number of Half steps, and both notes on staff and piano
- [ ] #2 In `Gam`, choosing a tonic and major, natural minor or harmonic minor shows the notes with their Degrees and the whole and Half steps between them, on staff and piano; the raised Degree VII has its sign
- [ ] #3 `Gam` offers the nine major and nine minor Keys of up to four signs
- [ ] #4 Choices out of range are faded and cannot be chosen; every other choice gives an answer without a double sharp or flat
- [ ] #5 Every note on the staff has its name, and the treble or the bass staff can be chosen, treble at first
- [ ] #6 The memory aids of both tabs are folded away under them and open with a click: naming an Interval in two steps, what a sign does to it, Intervals between notes without signs, and the three kinds of Scale
- [ ] #7 The number keys change tabs in the order they are shown, and each tab keeps its choices, also after a restart
- [ ] #8 Tests in core cover known Intervals and Scales, every choice offered and faded, and that labels do not overlap; tests of the app cover the number keys and kept choices
- [ ] #9 docs/design-system.md and the drawing in docs/design show both tabs
- [ ] #10 `scripts/check.ps1` passes, and both tabs were looked at in the real program
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Look: follow the drawing docs/design/desktop-cheatsheet.png; its colours are listed in the notes of TASK-17.
<!-- SECTION:NOTES:END -->
