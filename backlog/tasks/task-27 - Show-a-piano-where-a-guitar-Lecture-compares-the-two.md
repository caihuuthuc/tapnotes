---
id: TASK-27
title: Show a piano where a guitar Lecture compares the two
status: To Do
assignee: []
created_date: '2026-12-26T18:51:18Z'
labels:
  - ready-for-agent
dependencies: []
documentation:
  - doc-6
type: feature
ordinal: 27000
workflow_history:
  - at: '2026-12-26T18:51:20Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Two sections of the guitar course explain the guitar by the piano without showing one. doc-6 has the decisions. A first attempt lies uncommitted in core/src/lecture/guitar.rs and core/src/lecture/topics/guitar/reading.rs: drawings done, lighting missing.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Viết cao, kêu thấp and Mỗi ngăn nửa cung show a piano with the keys that sound marked and named
- [ ] #2 A piano note lights only its key; a guitar note lights its place and the key that sounds the same
- [ ] #3 Examples without a piano light as before, with a core test for the tune of Đệm một bài hát
- [ ] #4 page.mjs check finds 0 wrong on phone, computer and wide, and both sections were looked at
<!-- AC:END -->
