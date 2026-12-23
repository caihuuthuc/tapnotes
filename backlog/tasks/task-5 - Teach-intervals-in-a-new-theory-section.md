---
id: TASK-5
title: Teach intervals in a new theory section
status: To Do
assignee: []
created_date: '2026-12-23T01:20:31Z'
updated_date: '2026-12-23T01:23:46Z'
field_updated_at:
  content: '2026-12-23T01:23:46.218Z'
labels: []
dependencies:
  - TASK-4
documentation:
  - GLOSSARY.md
  - docs/design/theory.png
type: feature
ordinal: 5000
workflow_history:
  - at: '2026-12-23T01:20:34Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The app teaches rhythm and note names but nothing about how notes relate, and scales, keys and chords all rest on intervals. This is the first of four steps and builds what the others reuse.

Rules shared by the theory exercises, settled with the user:
- As in Đọc nốt: 20 points pass a level, a right answer gives one and a wrong one takes one, missed questions come up more, any level may be opened at once. Answers are buttons only.
- Stars come from the mean time per question, with limits set per level. They are first guesses, to be tuned after trying.
- Vietnamese names; keys and chords also carry the international symbol, as in Đô trưởng (C) and La thứ (Am).
- Web and Android together, not desktop. Terms are in GLOSSARY.md.

Settled for this step:
- Out of scope: intervals above the octave, and augmented or diminished ones other than 4 tăng and 5 giảm.
- Two notes stand side by side, the lower first. Stacked notes are left for chords.
- The keyboard picture is only to look at, and never shows during a question, where it would give the answer away.
- Nhạc lý lists its topics; only Quãng exists after this step.

Easy to miss:
- Stored reading progress is an array of exactly eight levels: a new level there would drop it all. Theory progress needs its own entry, able to grow.
- The answer screens are written for seven note names, `staff` draws one note, and an answer counts for at most 10 s, too short for the slower levels.
- 4 tăng and 5 giảm are rare among natural notes (Fa–Si and Si–Fa), so level 4 must weigh them up or guessing đúng passes it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Home has a Nhạc lý card on web and Android, leading to a list of topics with Quãng in it
- [ ] #2 Quãng has seven levels: count 1–5 in treble; count 1–8 in both clefs; 2 and 3 trưởng or thứ; 4 and 5 đúng, tăng or giảm; 6 and 7 trưởng or thứ; all with natural notes; all with ♯ and ♭
- [ ] #3 Every answer is one button with its full name, such as `3 thứ`; the 14 of levels 6 and 7 fit in two rows in landscape and four in portrait, at least 48 px high
- [ ] #4 Two stars take a mean under 5 s and three under 2.5 s on levels 1–2, 8 s and 4 s on levels 3–7
- [ ] #5 In every level each answer comes up often enough that always giving the same one does not pass it, and a test shows it
- [ ] #6 After an answer both notes sound one after the other, and the message names the interval
- [ ] #7 Each level has a short page with a picture, two or three sentences and a button to hear it; it opens by itself the first time and again from a `?` button
- [ ] #8 A piano keyboard marks the two notes on that page and after a wrong answer, never while a question is open
- [ ] #9 Progress is kept per level across restarts, and stored Đọc nốt progress from before this change still loads
- [ ] #10 Levels are called Cấp everywhere in the app, Đọc nốt included
- [ ] #11 Rules, questions and drawings are in core with tests; README.md and docs/design-system.md describe the section
- [ ] #12 `scripts/check.ps1 -Android` passes, and a level has been played on web and on Android
<!-- AC:END -->
