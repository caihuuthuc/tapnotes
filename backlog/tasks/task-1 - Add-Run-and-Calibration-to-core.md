---
id: TASK-1
title: Add Run and Calibration to core
status: Done
assignee: []
created_date: '2026-12-20T10:35:09Z'
updated_date: '2026-12-20T10:37:40Z'
field_updated_at:
  status: '2026-12-20T10:37:40.808Z'
  content: '2026-12-20T10:37:40.808Z'
labels: []
dependencies: []
documentation:
  - doc-1
ordinal: 1000
workflow_history:
  - at: '2026-12-20T10:35:11Z'
    status: To Do
  - at: '2026-12-20T10:36:18Z'
    from: To Do
    status: In Progress
  - at: '2026-12-20T10:37:40Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
First step of the spec; web and ffi build on it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 core/src/run.rs has Run and Calibration as the spec describes, exported from core
- [x] #2 Tests cover the behaviour of the current ffi Take tests
- [x] #3 Tests cover: delay shifts highlight and count-in; run end judged in heard time; calibration ignores delay
- [x] #4 cargo test -p tapnotes-core passes
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added core/src/run.rs (Run, RunFrame, Calibration, CalibrationFrame); cargo test -p tapnotes-core passes. web and ffi unchanged (task-2, task-3).
<!-- SECTION:FINAL_SUMMARY:END -->
