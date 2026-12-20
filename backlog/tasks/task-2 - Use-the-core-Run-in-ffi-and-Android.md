---
id: TASK-2
title: Use the core Run in ffi and Android
status: Done
assignee: []
created_date: '2026-12-20T10:35:12Z'
updated_date: '2026-12-20T10:43:45Z'
field_updated_at:
  status: '2026-12-20T10:43:45.507Z'
  content: '2026-12-20T10:43:45.507Z'
labels: []
dependencies:
  - TASK-1
documentation:
  - doc-1
ordinal: 2000
workflow_history:
  - at: '2026-12-20T10:35:16Z'
    status: To Do
  - at: '2026-12-20T10:38:39Z'
    from: To Do
    status: In Progress
  - at: '2026-12-20T10:43:30Z'
    checked: {ac: [1]}
  - at: '2026-12-20T10:43:32Z'
    checked: {ac: [2]}
  - at: '2026-12-20T10:43:35Z'
    checked: {ac: [3]}
  - at: '2026-12-20T10:43:42Z'
    checked: {ac: [4]}
  - at: '2026-12-20T10:43:45Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Replace Take with the core types.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Take is gone; ffi/src/session.rs only converts clocks and maps results to its UniFFI types
- [x] #2 Highlight and count-in follow the manual delay on Android
- [x] #3 ffi exports both calibration click counts and Kotlin uses them
- [x] #4 cargo test for the ffi crate passes
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
ffi Session now wraps core Run/Calibration; click counts exported as clickCounts(). cargo test -p tapnotes-ffi and Kotlin compile pass; not tried on a device.
<!-- SECTION:FINAL_SUMMARY:END -->
