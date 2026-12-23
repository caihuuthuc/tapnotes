---
id: TASK-3
title: Use the core Run in web
status: Done
assignee: []
created_date: '2026-12-20T10:35:17Z'
updated_date: '2026-12-20T10:43:37Z'
field_updated_at:
  status: '2026-12-20T10:43:37.961Z'
  content: '2026-12-20T10:43:37.961Z'
labels: []
dependencies:
  - TASK-1
documentation:
  - doc-1
modified_files:
  - web/src/app.rs
  - web/src/timing.rs
ordinal: 3000
workflow_history:
  - at: '2026-12-20T10:35:20Z'
    status: To Do
  - at: '2026-12-20T10:43:37Z'
    from: To Do
    status: Done
    checked: {ac: [1, 2, 3, 4]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Replace the run rules in web/src/app.rs with the core types.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 web/src/app.rs has no count-in, delay, scoring or run-end arithmetic of its own
- [x] #2 Run end is judged in heard time
- [x] #3 Screens look as before
- [x] #4 Web crate builds for wasm32-unknown-unknown and its tests pass
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
web/src/app.rs now drives core Run and Calibration; timing.rs drops the orphaned re-exports. wasm32 build and tapnotes-web tests pass. AC 3 rests on the view code being unchanged; the app was not run in a browser.
<!-- SECTION:FINAL_SUMMARY:END -->
