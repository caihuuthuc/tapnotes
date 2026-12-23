---
id: TASK-8
title: Teach chords, by eye and by ear
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-23T01:20:41Z'
updated_date: '2026-12-23T13:01:32Z'
field_updated_at:
  content: '2026-12-23T13:01:32.823Z'
  status: '2026-12-23T13:01:32.822Z'
  assignee: '2026-12-23T13:01:32.822Z'
labels: []
dependencies:
  - TASK-6
  - TASK-7
documentation:
  - GLOSSARY.md
  - docs/design/mobile-theory.png
  - docs/design/mobile-ear-training.png
type: feature
ordinal: 8000
workflow_history:
  - at: '2026-12-23T01:20:43Z'
    status: To Do
  - at: '2026-12-23T13:01:32Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Chords are the last piece of the theory section: with them a learner can read a chord symbol and see what I, IV and V do in a key.

Rules shared by the theory exercises, settled with the user:
- As in Đọc nốt: 20 points pass a level, a right answer gives one and a wrong one takes one, missed questions come up more, any level may be opened at once. Answers are buttons only.
- Stars come from the mean time per question, with limits set per level. They are first guesses, to be tuned after trying.
- Vietnamese names; keys and chords also carry the international symbol, as in Đô trưởng (C) and La thứ (Am).
- Android only, not desktop. Terms are in GLOSSARY.md.

Settled for this step:
- Triads (trưởng, thứ, giảm, tăng), their inversions, the dominant seventh, and degrees I, IV and V. Other sevenths and progressions are out of scope.
- In a minor key V is major, from harmonic minor.
- Three levels are added at the end of Luyện tai.

Easy to miss:
- Luyện tai progress stored with seven levels must still load once there are ten.
- An augmented triad sounds the same in every inversion, so it cannot be asked by ear for its root or inversion.
- Up to four notes sound at once; one note alone peaks at 0.3.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Nhạc lý lists Hợp âm with seven levels: trưởng or thứ; those and giảm, tăng; the name of a chord in root position; root position, first or second inversion; dominant seventh or triad; degree I, IV or V in a major key; the same in a minor key
- [ ] #2 Luyện tai gets levels 8–10: trưởng or thứ; those and giảm, tăng; triad or dominant seventh
- [ ] #3 Chord names carry their symbol, as in La thứ (Am) and Sol bảy (G7)
- [ ] #4 Chords are drawn as stacked notes with their signs and ledger lines, none overlapping
- [ ] #5 In a minor key the chord on V is shown and played with its raised third
- [ ] #6 After an answer the chord sounds, its notes one by one and then together, without clipping
- [ ] #7 Luyện tai progress stored before this change still loads
- [ ] #8 Star limits are set per level and written down in docs/design-system.md
- [ ] #9 Each level has its page with a keyboard and its `?` button, and progress is kept across restarts
- [ ] #10 Rules are in core with tests; README.md describes the topic
- [ ] #11 `scripts/check.ps1 -Android` passes, and a level by eye and one by ear have been played on Android
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. core/chords.rs: chords, seven levels, pages, own stored entry (tapnotes.chords); view.rs draws stacked notes and names several keys
2. core/ear.rs: levels 8-10 on the same chords; render.rs keeps four notes below clipping
3. ffi and Android: a third topic, ten ear levels, the chord sounds after an answer
4. README, design-system, GLOSSARY, phone.py; scripts/check.ps1 -Android; play a level by eye and one by ear
Tests at the seams README.md names: core, ffi, Compose screens with a fake trainer.
<!-- SECTION:PLAN:END -->
