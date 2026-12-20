---
id: TASK-1
title: Add Run and Calibration to core
status: To Do
assignee: []
created_date: '2026-12-20T10:35:09Z'
labels: []
dependencies: []
documentation:
  - doc-1
ordinal: 1000
workflow_history:
  - at: '2026-12-20T10:35:11Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
First step of the spec; web and ffi build on it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 core/src/run.rs has Run and Calibration as the spec describes, exported from core
- [ ] #2 Tests cover the behaviour of the current ffi Take tests
- [ ] #3 Tests cover: delay shifts highlight and count-in; run end judged in heard time; calibration ignores delay
- [ ] #4 cargo test -p tapnotes-core passes
<!-- AC:END -->
