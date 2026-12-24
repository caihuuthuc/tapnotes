---
id: TASK-16
title: Add the other seven Songs
status: To Do
assignee: []
created_date: '2026-12-24T15:37:14Z'
updated_date: '2026-12-24T15:37:27Z'
field_updated_at:
  content: '2026-12-24T15:37:27.543Z'
labels:
  - ready-for-agent
dependencies:
  - TASK-15
documentation:
  - doc-3
  - GLOSSARY.md
type: feature
ordinal: 16000
workflow_history:
  - at: '2026-12-24T15:37:16Z'
    status: To Do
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
- [ ] #1 Each of the seven Songs is in `Thị tấu`, or was left out for a reason written in the notes of this ticket and told to the user
- [ ] #2 For each Song, the source of its melody and what shows that it is free to use are noted beside it
- [ ] #3 Each has the melody in the right hand and a simple left hand, one note at a time, in a key that needs few signs, and is at most 32 bars long
- [ ] #4 The list of Songs goes from easy to hard
- [ ] #5 Every Song passes the checks of a lesson and has a name of its own; an imported piece that had the name before keeps its progress under another name
- [ ] #6 The user has listened to every Song and says that the melody is right
- [ ] #7 docs/exercises.md lists the Songs
- [ ] #8 `scripts/check.ps1 -Android` passes
<!-- AC:END -->
