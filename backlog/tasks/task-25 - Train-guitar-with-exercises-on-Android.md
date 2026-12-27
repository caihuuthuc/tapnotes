---
id: TASK-25
title: Train guitar with exercises on Android
status: Done
assignee: []
created_date: '2026-12-26T14:22:02Z'
updated_date: '2026-12-26T19:49:34Z'
field_updated_at:
  status: '2026-12-26T19:49:34.245Z'
  content: '2026-12-26T19:46:06.997Z'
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
  - at: '2026-12-26T18:04:42Z'
    checked: {ac: [1, 2, 3, 4, 5]}
  - at: '2026-12-26T19:49:34Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The Android half of doc-5: guitar exercises with Levels on a Path of their own. Uses the neck, chord diagram and tone from core built in task-24.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Exercises name written notes, place them on the neck and name a place
- [x] #2 Exercises name chord diagrams and pick the diagram of a chord
- [x] #3 A strumming pattern is tapped and scored like a Run
- [x] #4 A guitar Path opens the next step and never locks; piano Levels, Path and progress are unchanged
- [x] #5 Core tests and Kotlin screen tests pass
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. core: guitar_reading (name a written note, place it, name a place) and grips (name a diagram, pick one) as Exercises with Levels
2. core: strumming patterns as lessons for one hand, scored by Run, progress of their own
3. core: guitar Path over the three, apart from the piano one
4. ffi and Compose: instrument choice on the home page, remembered; screens; tests
5. Emulator, docs, drawings
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-27: tapping on a real phone moved to TASK-28.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Guitar exercises in the Android app: Nốt trên cần đàn (11 levels), Thế bấm (7) and Quạt dây (12 patterns), with a Path of their own beside the piano one. Core, ffi and 99 Kotlin tests pass; walked through on the emulator. Reviewed on both axes and the findings fixed. Only criterion 6 is open: the user taps the patterns on a real phone.
<!-- SECTION:FINAL_SUMMARY:END -->
