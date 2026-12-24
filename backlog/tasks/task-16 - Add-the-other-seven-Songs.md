---
id: TASK-16
title: Add the other seven Songs
status: Done
assignee:
  - '@claude'
created_date: '2026-12-24T15:37:14Z'
updated_date: '2026-12-24T20:28:09Z'
field_updated_at:
  status: '2026-12-24T20:28:09.392Z'
  assignee: '2026-12-24T20:15:07.205Z'
  content: '2026-12-24T20:28:09.392Z'
labels:
  - ready-for-agent
dependencies:
  - TASK-15
documentation:
  - doc-3
  - GLOSSARY.md
modified_files:
  - core/src/songs.rs
  - docs/exercises.md
  - android/app/src/test/java/io/tapnotes/app/SightScreenTest.kt
type: feature
ordinal: 16000
workflow_history:
  - at: '2026-12-24T15:37:16Z'
    status: To Do
  - at: '2026-12-24T20:15:07Z'
    from: To Do
    status: In Progress
  - at: '2026-12-24T20:25:35Z'
    checked: {ac: [1, 2, 3, 4, 5, 7, 8]}
  - at: '2026-12-24T20:28:09Z'
    from: In Progress
    status: Done
    checked: {ac: [6]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Three Songs are soon known by heart. The user asked for tunes they know, and gave Vietnamese children's songs as examples.

Last of five tickets from doc-3. The seven: Jingle Bells, Đêm thánh vô cùng, Bắc kim thang, Lý cây xanh, Cò lả, Inh lả ơi, Trống cơm.

Easy to miss:
- The repo is public: only folk tunes and tunes out of copyright. That Bắc kim thang, Lý cây xanh, Cò lả, Inh lả ơi and Trống cơm are folk tunes still has to be checked against a source, and an arrangement can be protected even when the tune is not.
- Folk tunes have many versions, so only the user can say whether it is the one they know.
- A tune with ornaments is simplified to fit the durations and range of a lesson; if one still does not fit, ask the user instead of cutting it.
- Songs under copyright, such as Cháu lên ba, are not part of this ticket: the user imports them from `local-songs`, which git ignores.
- The work is done on the shared branch `learning-path`, not on develop: start this ticket on a branch from it and merge back into it. CI does not run there, so `scripts/check.ps1 -Android` must pass here before merging.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each of the seven Songs is in `Thị tấu`, or was left out for a reason written in the notes of this ticket and told to the user
- [x] #2 For each Song, the source of its melody and what shows that it is free to use are noted beside it
- [x] #3 Each has the melody in the right hand and a simple left hand, one note at a time, in a key that needs few signs, and is at most 32 bars long
- [x] #4 The list of Songs goes from easy to hard
- [x] #5 Every Song passes the checks of a lesson and has a name of its own; an imported piece that had the name before keeps its progress under another name
- [x] #6 The user has listened to every Song and says that the melody is right
- [x] #7 docs/exercises.md lists the Songs
- [x] #8 `scripts/check.ps1 -Android` passes
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. For each tune: read a notated source, note where it comes from and why it is free to use.
2. One Song at a time in core/src/songs.rs: a failing test with the tune in degrees, then the Song with our own left hand.
3. Update docs/exercises.md.
4. scripts/check.ps1 -Android, review, then the user listens to all seven before the merge into learning-path.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
All seven Songs are written; none was left out. The source and what shows each is free to use stand beside it in core/src/songs.rs.
Order: Inh lả ơi and Lý cây xanh have only quarters and eighths, so they come before Đêm thánh vô cùng.
Sources differ for: Lý cây xanh (the last bars; the version with "líu lo là líu lo" was taken), Trống cơm (small turns; six quick notes before the end became four), Cò lả (grace notes left out, first verse only).
Trống cơm was not taken from the 1973 print that names Y Vân as its author, but from one that calls it a folk song.
Bắc kim thang: the print names Trần Kiết Tường as collector. One researcher thinks the tune may be a Western one; no author was found.
Cò lả stays in F, which needs no sign because the tune has no B; the others are in C major or have no sign either.

Checks: clippy, all Rust tests, the Android library build and the 83 Kotlin tests pass, run as the separate steps of scripts/check.ps1 -Android. Reviewed once, no changes needed. Open: #6, the user listens to the previews. Not merged into learning-path until then.

2026-12-25: the user listened to all seven and says the melodies are right.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Thị tấu has ten Songs, easy to hard: the seven new ones are Jingle Bells, Inh lả ơi, Lý cây xanh, Đêm thánh vô cùng, Bắc kim thang, Cò lả and Trống cơm. Each has its source and rights beside it in core/src/songs.rs and a test that compares its tune with the source. Clippy, all Rust tests, the Android build and the Kotlin tests pass, and the user confirmed the melodies. Not opened on an emulator or phone.
<!-- SECTION:FINAL_SUMMARY:END -->
