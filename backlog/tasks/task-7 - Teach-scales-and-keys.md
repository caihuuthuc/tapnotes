---
id: TASK-7
title: Teach scales and keys
status: Done
assignee: []
created_date: '2026-12-23T01:20:38Z'
updated_date: '2026-12-23T12:41:24Z'
field_updated_at:
  status: '2026-12-23T12:41:24.396Z'
  content: '2026-12-23T12:41:22.403Z'
labels: []
dependencies:
  - TASK-5
documentation:
  - GLOSSARY.md
  - docs/design/mobile-theory.png
modified_files:
  - .claude/skills/run-tapnotes-android/SKILL.md
  - .claude/skills/run-tapnotes-android/phone.py
  - GLOSSARY.md
  - README.md
  - android/app/src/main/java/io/tapnotes/app/AppState.kt
  - android/app/src/main/java/io/tapnotes/app/HomeScreen.kt
  - android/app/src/main/java/io/tapnotes/app/TheoryScreen.kt
  - android/app/src/test/java/io/tapnotes/app/TheoryScreenTest.kt
  - core/src/intervals.rs
  - core/src/keys.rs
  - core/src/lib.rs
  - core/src/reading.rs
  - core/src/view.rs
  - docs/design-system.md
  - ffi/src/ear.rs
  - ffi/src/intervals.rs
  - ffi/src/lib.rs
  - ffi/src/theory.rs
type: feature
ordinal: 7000
workflow_history:
  - at: '2026-12-23T01:20:40Z'
    status: To Do
  - at: '2026-12-23T12:20:59Z'
    from: To Do
    status: In Progress
  - at: '2026-12-23T12:41:22Z'
    checked: {ac: [1, 2, 3, 4, 5, 6, 7, 8, 9]}
  - at: '2026-12-23T12:41:24Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Đọc nốt asks for a note under a key signature and tells the learner the key, so nobody has to know what key a signature stands for, and minor keys do not appear at all. Chords on degrees I, IV and V need both.

Rules shared by the theory exercises, settled with the user:
- As in Đọc nốt: 20 points pass a level, a right answer gives one and a wrong one takes one, missed questions come up more, any level may be opened at once. Answers are buttons only.
- Stars come from the mean time per question, with limits set per level. They are first guesses, to be tuned after trying.
- Vietnamese names; keys and chords also carry the international symbol, as in Đô trưởng (C) and La thứ (Am).
- Android only, not desktop. Terms are in GLOSSARY.md.

Settled for this step:
- Keys of up to four signs. Minor is natural and harmonic; melodic minor is out of scope.
- Harmonic minor is there because the chord on degree V of a minor key needs it.

Easy to miss:
- `key_name` in core/src/reading.rs knows major keys only.
- The raised seventh of harmonic minor is a sign before the note, on top of the signature, and may be a natural sign (Si in Đô thứ), which core does not draw yet.
- A signature alone does not tell a major key from its relative minor, so the question must say which is wanted.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Nhạc lý lists Gam và giọng with seven levels: cung or nửa cung between neighbouring notes; the degree of a note in a major key; the major key of 0–2 signs; the major key of 3–4 signs; the relative minor of a major key; the minor key of 0–4 signs; whether a scale is major, natural minor or harmonic minor
- [x] #2 Degrees are written I to VII and never called by the word used for levels
- [x] #3 Keys are written with their symbol, as in Mi♭ trưởng (E♭) and Đô thứ (Cm)
- [x] #4 A scale is drawn as eight notes on one staff, with ♯, ♭ and ♮ where needed, and is readable on a 375 px wide screen
- [x] #5 After an answer the interval or scale asked about sounds, and the message names it
- [x] #6 Star limits are set per level and written down in docs/design-system.md
- [x] #7 Each level has its page with a keyboard showing whole and half steps, its `?` button, and progress kept across restarts
- [x] #8 Rules are in core with tests covering every key of up to four signs, major and minor; README.md describes the topic
- [x] #9 `scripts/check.ps1 -Android` passes, and a level has been played on Android
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. core/view.rs: natural sign, a row of notes under a key signature, a keyboard with whole and half steps
2. core/keys.rs: keys and their scales, seven levels, pages, own stored entry (tapnotes.keys)
3. ffi: one TheoryTrainer for every topic instead of IntervalTrainer, so that chords only add a case
4. Android: list of topics, one screen for all of them, buttons with a symbol
5. README, design-system, GLOSSARY; scripts/check.ps1 -Android; play a level on Android
Tests at the seams README.md names: core, ffi, Compose screens with a fake trainer.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Nhạc lý has a second topic, Gam và giọng, in seven levels. Rules, questions, pages and texts are in core/src/keys.rs; view.rs draws the natural sign, a scale under a key signature and a keyboard with whole and half steps. The bridge has one TheoryTrainer for every topic instead of IntervalTrainer, and TheoryScreen.kt one screen for all, so chords only add a case. Progress has its own entry, tapnotes.keys.

Chosen here: every level asks in both clefs; degrees use all nine major keys; after an answer about a key its whole scale sounds, 0.3 s a note, so the next question comes after about 2.7 s; stars need 5 s (levels 1-4), 8 s (5-6) and 10 s (7), and half of that for three.

Checked: scripts/check.ps1 -Android; core tests hold every key of up to four signs against a table written by hand; level 3 played from 19 points to its pass on the emulator, its stars still there after a restart.

Not checked: a real phone, listening by ear, a natural sign seen on the device (its outline was looked at alone), and whether the star limits feel right.
<!-- SECTION:FINAL_SUMMARY:END -->
