---
id: TASK-3
title: Use the core Run in web
status: To Do
assignee: []
created_date: '2026-12-20T10:35:17Z'
labels: []
dependencies:
  - TASK-1
documentation:
  - doc-1
ordinal: 3000
workflow_history:
  - at: '2026-12-20T10:35:20Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Replace the run rules in web/src/app.rs with the core types.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 web/src/app.rs has no count-in, delay, scoring or run-end arithmetic of its own
- [ ] #2 Run end is judged in heard time
- [ ] #3 Screens look as before
- [ ] #4 Web crate builds for wasm32-unknown-unknown and its tests pass
<!-- AC:END -->
