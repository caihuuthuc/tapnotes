---
id: TASK-26
title: Look up the guitar neck in the Cheatsheet
status: Done
assignee: []
created_date: '2026-12-26T14:22:05Z'
updated_date: '2026-12-26T18:04:46Z'
field_updated_at:
  status: '2026-12-26T18:04:46.491Z'
  content: '2026-12-26T18:04:46.491Z'
labels: []
dependencies:
  - TASK-24
documentation:
  - doc-5
type: feature
ordinal: 26000
workflow_history:
  - at: '2026-12-26T14:22:08Z'
    status: To Do
  - at: '2026-12-26T18:04:44Z'
    from: To Do
    status: In Progress
  - at: '2026-12-26T18:04:46Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The Cheatsheet part of doc-5. Uses the neck and chord diagram from core built in task-24.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A chosen note shows every place it lies on the neck and can be heard
- [x] #2 A chosen chord shows ways to hold it
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Core: every place of a note and the shapes of a chord (known and movable). Cheatsheet: sixth tab Guitar with a plucked sound. Docs and drawing.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Tab Guitar in the Cheatsheet: a note from E3 to E6 with all its places up to fret 12 and its sound, or a chord with two to four ways to hold it. Tests in core and in the Cheatsheet cover both; looked at in Vietnamese and English.
<!-- SECTION:FINAL_SUMMARY:END -->
