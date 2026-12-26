---
id: TASK-25
title: Train guitar with exercises on Android
status: In Progress
assignee: []
created_date: '2026-12-26T14:22:02Z'
updated_date: '2026-12-26T16:58:33Z'
field_updated_at:
  status: '2026-12-26T16:58:33.726Z'
  content: '2026-12-26T16:58:33.726Z'
labels: []
dependencies:
  - TASK-24
documentation:
  - doc-5
type: feature
ordinal: 25000
workflow_history:
  - at: '2026-12-26T14:22:05Z'
    status: To Do
  - at: '2026-12-26T16:58:33Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The Android half of doc-5: guitar exercises with Levels on a Path of their own. Uses the neck, chord diagram and tone from core built in task-24.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Exercises name written notes, place them on the neck and name a place
- [ ] #2 Exercises name chord diagrams and pick the diagram of a chord
- [ ] #3 A strumming pattern is tapped and scored like a Run
- [ ] #4 A guitar Path opens the next step and never locks; piano Levels, Path and progress are unchanged
- [ ] #5 Core tests and Kotlin screen tests pass
- [ ] #6 The user has tapped the strumming patterns on a real phone
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. core: guitar_reading (name a written note, place it, name a place) and grips (name a diagram, pick one) as Exercises with Levels
2. core: strumming patterns as lessons for one hand, scored by Run, progress of their own
3. core: guitar Path over the three, apart from the piano one
4. ffi and Compose: instrument choice on the home page, remembered; screens; tests
5. Emulator, docs, drawings
<!-- SECTION:PLAN:END -->
