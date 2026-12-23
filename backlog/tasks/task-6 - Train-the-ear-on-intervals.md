---
id: TASK-6
title: Train the ear on intervals
status: To Do
assignee: []
created_date: '2026-12-23T01:20:34Z'
updated_date: '2026-12-23T02:34:12Z'
field_updated_at:
  content: '2026-12-23T02:34:12.456Z'
labels: []
dependencies:
  - TASK-5
documentation:
  - GLOSSARY.md
  - docs/design/mobile-ear-training.png
  - docs/design/mobile-home.png
type: feature
ordinal: 6000
workflow_history:
  - at: '2026-12-23T01:20:37Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Naming an interval on paper and knowing it by ear are separate skills that grow at different speeds, and the app only trains the eye. Ear training is therefore a section of its own, not a mode of the theory topics.

Rules shared by the theory exercises, settled with the user:
- As in Đọc nốt: 20 points pass a level, a right answer gives one and a wrong one takes one, missed questions come up more, any level may be opened at once. Answers are buttons only.
- Stars come from the mean time per question, with limits set per level. They are first guesses, to be tuned after trying.
- Vietnamese names; keys and chords also carry the international symbol, as in Đô trưởng (C) and La thứ (Am).
- Web and Android together, not desktop. Terms are in GLOSSARY.md.

Settled for this step:
- The tritone is one answer, `4 tăng / 5 giảm`: the two sound the same.
- Listening again is free. The clock starts when the first playing ends, so it only costs stars.

Easy to miss:
- Only one note can be rendered at a time today; two must also sound together without clipping.
- Browsers start sound only after a tap: opening a level counts as one, a reload does not.
- Without a sound device the exercise cannot be done, unlike Đọc nốt, which goes on silently.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Home has four cards, Luyện nhịp, Đọc nốt, Nhạc lý and Luyện tai: one row in landscape, two by two in portrait (web)
- [ ] #2 Luyện tai has seven levels: second note higher, lower or the same; 3 trưởng, 5 đúng, 8 đúng; 3 trưởng or thứ; 2 trưởng or thứ; 4 đúng, `4 tăng / 5 giảm`, 5 đúng; 6 and 7; all of them rising, falling and together
- [ ] #3 Levels 2–6 only rise, the first note changes at random, and every note stays between A3 and C6
- [ ] #4 A question plays by itself; `Nghe lại` plays it again any number of times without costing points
- [ ] #5 The time of an answer counts from the end of the first playing; two stars take a mean under 5 s, three under 2.5 s
- [ ] #6 Nothing on screen or read by a screen reader gives the interval away before the answer
- [ ] #7 After an answer the staff shows the two notes and the message names the interval; after a wrong one the chosen interval sounds, then the right one
- [ ] #8 When sound cannot be played the learner is told so and no points are taken
- [ ] #9 Each level has its page and `?` button as in Quãng, and progress is kept across restarts
- [ ] #10 Rules are in core with tests; README.md and docs/design-system.md describe the section
- [ ] #11 `scripts/check.ps1 -Android` passes, and a level has been played by ear on web and on Android
<!-- AC:END -->
