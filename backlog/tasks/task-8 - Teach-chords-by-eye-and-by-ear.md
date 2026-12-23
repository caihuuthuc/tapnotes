---
id: TASK-8
title: Teach chords, by eye and by ear
status: Done
assignee:
  - '@claude'
created_date: '2026-12-23T01:20:41Z'
updated_date: '2026-12-23T13:24:48Z'
field_updated_at:
  status: '2026-12-23T13:24:48.896Z'
  assignee: '2026-12-23T13:01:32.822Z'
  content: '2026-12-23T13:24:48.896Z'
labels: []
dependencies:
  - TASK-6
  - TASK-7
documentation:
  - GLOSSARY.md
  - docs/design/mobile-theory.png
  - docs/design/mobile-ear-training.png
modified_files:
  - .claude/skills/run-tapnotes-android/SKILL.md
  - .claude/skills/run-tapnotes-android/phone.py
  - GLOSSARY.md
  - README.md
  - android/app/src/main/java/io/tapnotes/app/AppState.kt
  - android/app/src/main/java/io/tapnotes/app/EarScreen.kt
  - android/app/src/main/java/io/tapnotes/app/HomeScreen.kt
  - android/app/src/main/java/io/tapnotes/app/ReadingScreen.kt
  - android/app/src/main/java/io/tapnotes/app/TheoryScreen.kt
  - android/app/src/test/java/io/tapnotes/app/EarScreenTest.kt
  - android/app/src/test/java/io/tapnotes/app/TheoryScreenTest.kt
  - core/src/chords.rs
  - core/src/ear.rs
  - core/src/intervals.rs
  - core/src/keys.rs
  - core/src/lib.rs
  - core/src/render.rs
  - core/src/view.rs
  - docs/design-system.md
  - ffi/src/ear.rs
  - ffi/src/theory.rs
type: feature
ordinal: 8000
workflow_history:
  - at: '2026-12-23T01:20:43Z'
    status: To Do
  - at: '2026-12-23T13:01:32Z'
    from: To Do
    status: In Progress
  - at: '2026-12-23T13:22:53Z'
    checked: {ac: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]}
  - at: '2026-12-23T13:24:48Z'
    from: In Progress
    status: Done
    checked: {ac: [11]}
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
- [x] #1 Nhạc lý lists Hợp âm with seven levels: trưởng or thứ; those and giảm, tăng; the name of a chord in root position; root position, first or second inversion; dominant seventh or triad; degree I, IV or V in a major key; the same in a minor key
- [x] #2 Luyện tai gets levels 8–10: trưởng or thứ; those and giảm, tăng; triad or dominant seventh
- [x] #3 Chord names carry their symbol, as in La thứ (Am) and Sol bảy (G7)
- [x] #4 Chords are drawn as stacked notes with their signs and ledger lines, none overlapping
- [x] #5 In a minor key the chord on V is shown and played with its raised third
- [x] #6 After an answer the chord sounds, its notes one by one and then together, without clipping
- [x] #7 Luyện tai progress stored before this change still loads
- [x] #8 Star limits are set per level and written down in docs/design-system.md
- [x] #9 Each level has its page with a keyboard and its `?` button, and progress is kept across restarts
- [x] #10 Rules are in core with tests; README.md describes the topic
- [x] #11 `scripts/check.ps1 -Android` passes, and a level by eye and one by ear have been played on Android
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. core/chords.rs: chords, seven levels, pages, own stored entry (tapnotes.chords); view.rs draws stacked notes and names several keys
2. core/ear.rs: levels 8-10 on the same chords; render.rs keeps four notes below clipping
3. ffi and Android: a third topic, ten ear levels, the chord sounds after an answer
4. README, design-system, GLOSSARY, phone.py; scripts/check.ps1 -Android; play a level by eye and one by ear
Tests at the seams README.md names: core, ffi, Compose screens with a fake trainer.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Nhạc lý has a third topic, Hợp âm, in seven levels, and Luyện tai has levels 8-10 on the same chords. Rules, questions, pages and texts are in core/src/chords.rs and ear.rs; view.rs draws stacked notes, their signs in two columns where they would touch, and names every marked key. Progress of Hợp âm has its own entry, tapnotes.chords.

Chosen here: by ear only the kind is asked, in root position, with every answer possible on every root; the chord sounds as a block while it is asked for, because its notes could be counted. Ba nốt against bảy át uses major and minor triads. Stars need 8 s (levels 1-4), 5 s (5) and 10 s (6-7), half of that for three; Luyện tai keeps 5 s. Four notes together peak below 1 as they are, so nothing is scaled down; a test guards it.

Checked: scripts/check.ps1 -Android; spelling against tables written by hand, I, IV and V in all 18 keys. On the emulator Hợp âm level 4 and Luyện tai level 8 were played from 19 points to a pass, their stars were still there after a restart, and Luyện tai progress stored with seven levels still loaded.

Not checked: a real phone, listening by ear, and whether the star limits feel right.
<!-- SECTION:FINAL_SUMMARY:END -->
