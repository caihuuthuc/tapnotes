---
id: TASK-21
title: Hear Intervals, Scales and Chords in the Cheatsheet
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-24T20:45:26Z'
updated_date: '2026-12-24T22:02:01Z'
field_updated_at:
  content: '2026-12-24T22:02:01.850Z'
  status: '2026-12-24T22:02:01.849Z'
  assignee: '2026-12-24T22:02:01.850Z'
labels:
  - ready-for-agent
dependencies:
  - TASK-20
documentation:
  - doc-4
  - GLOSSARY.md
type: feature
ordinal: 21000
workflow_history:
  - at: '2026-12-24T20:45:29Z'
    status: To Do
  - at: '2026-12-24T22:02:01Z'
    from: To Do
    status: In Progress
    checked: {ac: [1, 2, 3, 4, 5, 6, 7]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seeing an Interval or a Chord does not tell the learner how it sounds. Another music app is often playing at the same time, so sound comes only when asked for.

Last of five tickets from doc-4.

Easy to miss:
- The exercises already say which notes sound and when; use that instead of a second timing.
- The sound belongs to the choice that started it: when the choice, the tab or the window is gone, so is the sound (CODING_STANDARDS.md).
- Only the user can judge the sound, and whether the window is in the way beside their own app. Tell them before starting.
- All tickets of doc-4 come together on the branch `cheatsheet` first: start this one on a branch from it and merge back into it. No hook and no CI runs there, so `scripts/check.ps1` must pass before merging. `cheatsheet` goes into `learning-path` once, after the last ticket (TASK-21) and when the user says so.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `Nghe` in `Quãng`, `Gam` and `Hợp âm` plays the notes shown: the two notes of the Interval one after the other, the Scale upwards, the Chord note by note and then together
- [x] #2 Nothing sounds without `Nghe`
- [x] #3 Changing the choice or the tab, or hiding the window, stops the sound; pressing `Nghe` again starts it anew
- [x] #4 When there is no working sound device the window says so and everything else keeps working
- [x] #5 Tests in core cover that the notes that sound are those shown
- [x] #6 docs/design-system.md, the drawing in docs/design and the README show `Nghe`
- [x] #7 `scripts/check.ps1` passes
- [ ] #8 The user has listened to an Interval, a Scale and a Chord, and used the window beside their own music app
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Look: follow the drawing docs/design/desktop-cheatsheet.png; its colours are listed in the notes of TASK-17.

Proof (2026-12-25): core tests compare what sounds with staff and piano for every choice; app tests cover no sound without Nghe, stopping with choice, tab, staff and window, starting anew, no device and a device that goes away. The real output device was opened and played to its end with silence only: it was 5 am and the speakers were at full volume. So nobody has heard Nghe yet.
Open: #8, for the user.
<!-- SECTION:NOTES:END -->
