---
id: TASK-14
title: Read a piece on two staves in Thị tấu
status: Done
assignee:
  - '@claude'
created_date: '2026-12-24T15:37:07Z'
updated_date: '2026-12-24T18:16:36Z'
field_updated_at:
  status: '2026-12-24T18:16:36.126Z'
  assignee: '2026-12-24T17:38:18.645Z'
  content: '2026-12-24T18:16:36.126Z'
labels:
  - ready-for-agent
dependencies:
  - TASK-12
  - TASK-13
documentation:
  - doc-3
  - GLOSSARY.md
modified_files:
  - .claude/skills/run-tapnotes-android/SKILL.md
  - .claude/skills/run-tapnotes-android/phone.py
  - GLOSSARY.md
  - README.md
  - android/app/src/main/java/io/tapnotes/app/AppState.kt
  - android/app/src/main/java/io/tapnotes/app/Drawer.kt
  - android/app/src/main/java/io/tapnotes/app/HomeScreen.kt
  - android/app/src/main/java/io/tapnotes/app/MainActivity.kt
  - android/app/src/main/java/io/tapnotes/app/SightScreen.kt
  - android/app/src/test/java/io/tapnotes/app/AppStateTest.kt
  - android/app/src/test/java/io/tapnotes/app/PathTest.kt
  - android/app/src/test/java/io/tapnotes/app/SightScreenTest.kt
  - core/src/lib.rs
  - core/src/library.rs
  - core/src/notation.rs
  - core/src/sheet.rs
  - core/src/songs.rs
  - core/src/view.rs
  - desktop/src/staff.rs
  - docs/design-system.md
  - docs/design/mobile-home.png
  - docs/design/mobile-sight-reading.png
  - docs/design/mobile.figcraft
  - docs/exercises.md
  - docs/images/android-home.png
  - docs/images/android-sheet.png
  - ffi/src/lib.rs
type: feature
ordinal: 14000
workflow_history:
  - at: '2026-12-24T15:37:10Z'
    status: To Do
  - at: '2026-12-24T17:38:18Z'
    from: To Do
    status: In Progress
  - at: '2026-12-24T18:05:38Z'
    checked: {ac: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]}
  - at: '2026-12-24T18:12:02Z'
    checked: {ac: [12]}
  - at: '2026-12-24T18:16:36Z'
    from: In Progress
    status: Done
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
- [x] #1 `Thực hành` has a fourth card, `Thị tấu`; it opens a list with the Songs, then the imported pieces if there are any, each with its meter and number of bars; the piece read last can be told apart
- [x] #2 `Thêm bài` in that list imports a .tapnotes file, which can then be read there; the 32 Built-in lessons are not in the list, and the Songs are not in `Luyện nhịp`, its count or the Path
- [x] #3 Three Songs ship: Kìa con bướm vàng, Twinkle Twinkle Little Star and Khúc hoan ca, each with the melody in the right hand and a simple left hand; for each, a source that shows it is free to use is noted beside it
- [x] #4 A piece shows the treble staff above the bass staff with clefs on every line, the time signature at the start, and every note and rest at its pitch and with its duration: stems, flags, beams, dots, triplets, ties, ledger lines, ♯, ♭ and ♮
- [x] #5 Notes of both hands that sound together stand in line, every bar appears exactly once and whole, and nothing is drawn outside the picture at the narrowest width
- [x] #6 The right hand, the left or both can be shown; one hand alone is drawn larger
- [x] #7 The Vietnamese names of the notes can be shown under them; they are hidden at first, and a tied note is not named again
- [x] #8 Names, hands and the last piece are remembered after a restart and are part of the backup
- [x] #9 The whole piece can be scrolled through; Back leads to the list, then to `Thực hành`
- [x] #10 Tests cover the drawing and the Songs in core, the bridge in ffi, and the way through the screens in Compose
- [x] #11 docs/exercises.md, docs/design-system.md and the README describe `Thị tấu`
- [x] #12 `scripts/check.ps1 -Android` passes, and a piece was looked at on the emulator at 740 × 360 dp with one hand and with both; the user was shown the pictures and finds the staff readable
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Core lays the piece out (core/src/sheet.rs) and holds the three Songs (core/src/songs.rs, sources in comments); ffi passes it on; Android paints it (SightScreen.kt). check.ps1 -Android passed on the final code: 303 Rust tests and 75 Kotlin tests, none skipped. Looked at on the emulator at 740 x 360 dp: the list, both hands, one hand, names, and text size 2. Reviewed against the standards and the spec; the 3 of a triplet no longer stands on a rest. Open: the user's word on the pictures (AC 12), and the user listening to the three Songs.

2026-12-25: the user was shown the emulator pictures and each Song in full, and finds the staff readable. Still open: the user listening to the three Songs, which doc-3 asks for before they count as done.

2026-12-25: the user approved the three Songs after being sent recordings of them, and asked to close and merge.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Thực hành has a fourth card, Thị tấu: a list of three Songs and the imported pieces, each opening on two staves with a choice of hand and note names. Core lays out the drawing, ffi passes it on, Android paints it. check.ps1 -Android passed on the final code (75 Kotlin tests, none skipped); looked at on the emulator at 740 x 360 dp. Reviewed on standards and spec, findings fixed. Known: the desktop editor and tapnotes-cli accept a Song's name for a lesson; Android renames it on import.
<!-- SECTION:FINAL_SUMMARY:END -->
