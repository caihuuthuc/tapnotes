---
id: TASK-2
title: Use the core Run in ffi and Android
status: To Do
assignee: []
created_date: '2026-12-20T10:35:12Z'
labels: []
dependencies:
  - TASK-1
documentation:
  - doc-1
ordinal: 2000
workflow_history:
  - at: '2026-12-20T10:35:16Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Replace Take with the core types.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Take is gone; ffi/src/session.rs only converts clocks and maps results to its UniFFI types
- [ ] #2 Highlight and count-in follow the manual delay on Android
- [ ] #3 ffi exports both calibration click counts and Kotlin uses them
- [ ] #4 cargo test for the ffi crate passes
<!-- AC:END -->
