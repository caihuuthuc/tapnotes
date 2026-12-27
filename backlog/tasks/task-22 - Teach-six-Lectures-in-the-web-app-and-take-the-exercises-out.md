---
id: TASK-22
title: Teach six Lectures in the web app and take the exercises out
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-25T06:24:58Z'
updated_date: '2026-12-25T06:47:18Z'
field_updated_at:
  content: '2026-12-25T06:47:18.749Z'
labels:
  - ready-for-agent
dependencies: []
documentation:
  - docs/adr/0002-web-teaches-android-trains.md
  - GLOSSARY.md
type: feature
ordinal: 22000
workflow_history:
  - at: '2026-12-25T06:25:00Z'
    status: In Progress
  - at: '2026-12-25T06:39:21Z'
    checked: {ac: [1, 2, 3, 4, 5, 6, 7, 8]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ADR 0002 gives the web app one job: Lectures, each with a Piano guide, for a beginner at a computer. Today it still holds three exercises, which Android has too.

Decided by the user on 2026-12-25: six Lectures at first (keys and note names; the two staves; note lengths and beats; half and whole steps with the C major scale; Intervals; major and minor triads); a Piano guide goes step by step, each step with the keys, the fingers, the notes on the staff and Nghe; what the old app saved in the browser stays there untouched.

Only the user can judge how it sounds and how the Vietnamese reads.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The web app has six Lectures in one order; none is locked
- [x] #2 Every Lecture ends with a Piano guide whose steps each show the keys, the fingers and the notes on the staff, and play them with Nghe
- [x] #3 The rhythm, note reading and interval exercises are gone from the web, with their questions and scores
- [x] #4 The browser remembers which Lectures are finished, and nothing else; what the old app saved is neither read nor deleted
- [x] #5 Nothing sounds without Nghe; another step, another Lecture or leaving the page stops the sound
- [x] #6 Tests in core cover that staff, keys, fingers and sound of every step agree
- [x] #7 scripts/check.ps1 checks the web app again, and passes
- [x] #8 README, docs/design-system.md and a drawing in docs/design show the new web app
- [ ] #9 The user has read the six Lectures and listened to a Piano guide
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. core/src/lecture.rs: the Lectures, the steps of a Piano guide with their drawings and sound, and which are finished; tests first.
2. web: a page with the Lectures and one for a Lecture; remove the exercises and what only they used.
3. check.ps1, CI, README, design system and drawing.
4. Try it in the browser.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Tried in the browser with the speakers disconnected: Nghe, stopping, the end of a sound, finishing a Lecture, old saved data untouched, 390 px width. Nobody has heard a Lecture yet. Open: #9, for the user.

Review 2026-12-25 (standards, spec) done and its findings fixed. Open: criterion 9, the user reads the six Lectures and listens to a Piano guide.
<!-- SECTION:NOTES:END -->
