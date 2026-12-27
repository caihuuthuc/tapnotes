---
id: TASK-27
title: Show a piano where a guitar Lecture compares the two
status: Done
assignee: []
created_date: '2026-12-26T18:51:18Z'
updated_date: '2026-12-26T19:39:36Z'
field_updated_at:
  status: '2026-12-26T19:39:36.443Z'
  content: '2026-12-26T19:39:36.443Z'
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
  - at: '2026-12-26T19:39:34Z'
    from: To Do
    status: In Progress
    checked: {ac: [1, 2, 3, 4]}
  - at: '2026-12-26T19:39:36Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Two sections of the guitar course explain the guitar by the piano without showing one. doc-6 has the decisions. A first attempt lies uncommitted in core/src/lecture/guitar.rs and core/src/lecture/topics/guitar/reading.rs: drawings done, lighting missing.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Viết cao, kêu thấp and Mỗi ngăn nửa cung show a piano with the keys that sound marked and named
- [x] #2 A piano note lights only its key; a guitar note lights its place and the key that sounds the same
- [x] #3 Examples without a piano light as before, with a core test for the tune of Đệm một bài hát
- [x] #4 page.mjs check finds 0 wrong on phone, computer and wide, and both sections were looked at
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A piano stands beside the neck in the two sections that compare them. Example.compared names its drawing: all that is heard lights there too, so a guitar note lights its place and the key that sounds the same. Checked by core tests, scripts/check.ps1, page.mjs check and by reading what lights in the page. Not reviewed.
<!-- SECTION:FINAL_SUMMARY:END -->
