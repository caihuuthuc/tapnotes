---
id: TASK-23
title: Cover all of basic music theory in 24 Lectures
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-25T06:58:05Z'
updated_date: '2026-12-25T07:49:43Z'
field_updated_at:
  content: '2026-12-25T07:49:43.710Z'
labels: []
dependencies: []
type: feature
ordinal: 23000
workflow_history:
  - at: '2026-12-25T06:58:07Z'
    status: In Progress
  - at: '2026-12-25T06:59:19Z'
    checked: {ac: [1]}
  - at: '2026-12-25T07:44:09Z'
    checked: {ac: [2]}
  - at: '2026-12-25T07:47:21Z'
    checked: {ac: [3]}
  - at: '2026-12-25T07:49:43Z'
    checked: {ac: [4]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Decided by the user on 2026-12-25: the web app covers basic music theory and basic harmony, whatever Android asks about. 24 Lectures in five parts, one part per commit; the user reads and listens after each. Left out: counterpoint, four-part writing, orchestration, atonal music.

Part 1, reading and rhythm: keys; staves; lengths; 2/4, 3/4, 4/4; dots, ties, pickup; sixteenths, triplets, syncopation; 6/8, 9/8, 12/8.
Part 2, scales and keys: half steps and C major; accidentals, naturals, enharmonics; major scales and key signatures; the three minor scales and relative keys; circle of fifths; degrees.
Part 3, intervals and chords: intervals; all interval qualities and inversion; major and minor triads; diminished, augmented, sus, inversions; seventh chords.
Part 4, harmony: chords on each degree; functions and cadences; progressions and voice leading; non-chord notes, borrowed chords, modulation.
Part 5, real scores: dynamics, tempo, articulation, ornaments, repeats; phrases and form, pentatonic, blues, modes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Part 1 has its seven Lectures
- [x] #2 Part 2 has its six Lectures
- [x] #3 Part 3 has its five Lectures
- [x] #4 Part 4 has its four Lectures
- [ ] #5 Part 5 has its two Lectures
- [ ] #6 The user has read each part and listened to it
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Part 1 done: rhythm Lectures in core/src/lecture/topics/rhythm.rs, a passage about rhythm keeps its meter and sounds with its beats. Waiting for the user to read and listen before part 2.
<!-- SECTION:NOTES:END -->
