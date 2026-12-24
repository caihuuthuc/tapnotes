---
id: TASK-14
title: Read a piece on two staves in Thị tấu
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-24T15:37:07Z'
updated_date: '2026-12-24T17:38:18Z'
field_updated_at:
  status: '2026-12-24T17:38:18.645Z'
  assignee: '2026-12-24T17:38:18.645Z'
labels:
  - ready-for-agent
dependencies:
  - TASK-12
  - TASK-13
documentation:
  - doc-3
  - GLOSSARY.md
type: feature
ordinal: 14000
workflow_history:
  - at: '2026-12-24T15:37:10Z'
    status: To Do
  - at: '2026-12-24T17:38:18Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The learner wants to get used to sight-reading: pitch and duration on real staves, with songs they already know. Nothing in the Android app shows a lesson that way. With this ticket they can choose a piece, look through it and play it at their own pace; running it comes next.

Third of five tickets from doc-3.

Easy to miss:
- core works out the whole drawing for a given width; Android only paints shapes. The desktop editor keeps its own drawing.
- A lesson has no key signature: signs stand before the notes, a sign holds for the rest of its bar, and ♮ cancels it.
- Songs are not Built-in lessons: they stay out of `Luyện nhịp`, its count and the Path, but share the rule for unique names with imported lessons.
- Songs under copyright never go into the repo, the app or its tests. Melodies are written from a source that may be used, not from memory alone.
- The work is done on the shared branch `learning-path`, not on develop: start this ticket on a branch from it and merge back into it. CI does not run there, so `scripts/check.ps1 -Android` must pass here before merging.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `Thực hành` has a fourth card, `Thị tấu`; it opens a list with the Songs, then the imported pieces if there are any, each with its meter and number of bars; the piece read last can be told apart
- [ ] #2 `Thêm bài` in that list imports a .tapnotes file, which can then be read there; the 32 Built-in lessons are not in the list, and the Songs are not in `Luyện nhịp`, its count or the Path
- [ ] #3 Three Songs ship: Kìa con bướm vàng, Twinkle Twinkle Little Star and Khúc hoan ca, each with the melody in the right hand and a simple left hand; for each, a source that shows it is free to use is noted beside it
- [ ] #4 A piece shows the treble staff above the bass staff with clefs on every line, the time signature at the start, and every note and rest at its pitch and with its duration: stems, flags, beams, dots, triplets, ties, ledger lines, ♯, ♭ and ♮
- [ ] #5 Notes of both hands that sound together stand in line, every bar appears exactly once and whole, and nothing is drawn outside the picture at the narrowest width
- [ ] #6 The right hand, the left or both can be shown; one hand alone is drawn larger
- [ ] #7 The Vietnamese names of the notes can be shown under them; they are hidden at first, and a tied note is not named again
- [ ] #8 Names, hands and the last piece are remembered after a restart and are part of the backup
- [ ] #9 The whole piece can be scrolled through; Back leads to the list, then to `Thực hành`
- [ ] #10 Tests cover the drawing and the Songs in core, the bridge in ffi, and the way through the screens in Compose
- [ ] #11 docs/exercises.md, docs/design-system.md and the README describe `Thị tấu`
- [ ] #12 `scripts/check.ps1 -Android` passes, and a piece was looked at on the emulator at 740 × 360 dp with one hand and with both; the user was shown the pictures and finds the staff readable
<!-- AC:END -->
