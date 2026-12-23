---
id: TASK-4
title: Add 6/8 lessons to core, desktop, CLI, web and Android
status: Done
assignee:
  - '@claude'
created_date: '2026-12-23T01:12:48Z'
updated_date: '2026-12-23T02:34:07Z'
field_updated_at:
  status: '2026-12-23T02:14:37.032Z'
  assignee: '2026-12-23T01:41:29.093Z'
  content: '2026-12-23T02:34:07.810Z'
labels: []
dependencies: []
documentation:
  - docs/adr/0001-bpm-counts-beats.md
  - GLOSSARY.md
  - docs/score-text-format.md
  - docs/design/mobile-practice.png
  - docs/design/desktop-editor.png
modified_files:
  - .claude/skills/run-tapnotes-cli/SKILL.md
  - README.md
  - android/app/src/main/java/io/tapnotes/app/Drawer.kt
  - android/app/src/main/java/io/tapnotes/app/MainActivity.kt
  - android/app/src/main/java/io/tapnotes/app/Screens.kt
  - android/app/src/main/java/io/tapnotes/app/Zones.kt
  - cli/src/main.rs
  - cli/src/tests.rs
  - core/src/builtins.rs
  - core/src/clock.rs
  - core/src/file.rs
  - core/src/lesson.rs
  - core/src/notation.rs
  - core/src/practice.rs
  - core/src/render.rs
  - core/src/run.rs
  - core/src/schedule.rs
  - core/src/text.rs
  - core/src/timeline.rs
  - core/src/view.rs
  - core/tests/six_eight.rs
  - desktop/src/app.rs
  - desktop/src/draw.rs
  - desktop/src/edit.rs
  - docs/design-system.md
  - docs/score-text-format.md
  - ffi/src/lib.rs
  - ffi/src/session.rs
  - web/src/app.rs
  - web/src/drawer.rs
  - web/src/notes.rs
  - web/style.css
type: feature
ordinal: 4000
workflow_history:
  - at: '2026-12-23T01:12:49Z'
    status: To Do
  - at: '2026-12-23T01:41:29Z'
    from: To Do
    status: In Progress
  - at: '2026-12-23T02:14:37Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Every lesson today is in 2/4, 3/4 or 4/4: the code takes a quarter note as the beat everywhere, so compound meter cannot be written, imported or practised, and it is the one common meter a learner of rhythm still misses.

Settled with the user:
- `beats = 6` means 6/8; no new field. A bar is 36 ticks, as in 3/4, in two beats of 18. BPM counts beats (docs/adr/0001-bpm-counts-beats.md); Beat, BPM and Count are in GLOSSARY.md.
- Counts are eighths, 1 to 6, with `&` for the sixteenth between two of them; `e`, `a`, `la` and `li` are not used in 6/8.
- A note may be held across the middle of the bar, as in 4/4. Changing meter in desktop clears the notes after asking, between 3/4 and 6/8 too.
- Out of scope: 9/8, 12/8, duplets.

Easy to miss:
- 200 BPM in 6/8 is 300 quarters a minute, above the clamp in `Transport`.
- `score` drops taps nearer to the last count-in click than to the first note, and assumes that click is one beat early; in 6/8 it is one eighth early.
- `current_bar` (also exported by ffi) and the desktop preview position turn BPM into ticks on their own.
- Results pictures and the practice screen have no staff, so the meter cannot go on one.

One branch, `six-eight` from `develop`, and one PR. It also carries GLOSSARY.md and the ADR, which are not committed yet.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A 6/8 lesson validates with 36-tick bars and a tempo of 40 to 200; a triplet in 6/8 is rejected with a message in Vietnamese
- [x] #2 At 60 BPM a 6/8 bar lasts 2 seconds in the rendered sound, the scoring, the highlight and the desktop preview; at 200 BPM it lasts 0.6 seconds
- [x] #3 A 6/8 run clicks on all six eighths, accented on 1 and 4, after a count-in of six such clicks shown as 6 5 4 3 2 1
- [x] #4 A tap late on the last count-in click of a 6/8 run is not counted as extra, and a tap a little early on the first note is scored
- [x] #5 Sound, count-in, scoring and stored progress of lessons in 2/4, 3/4 and 4/4 are unchanged
- [x] #6 Beams in 6/8 join notes within each dotted-quarter beat, so six eighths are drawn as 3+3
- [x] #7 Rests filled in by the app never cross the middle of a 6/8 bar
- [x] #8 Text such as `1 2 3 & 4 6` parses in 6/8 and `write` gives back text that parses to the same lesson; counts above 6 and `e`, `a`, `la`, `li` are errors
- [x] #9 A 6/8 lesson is written as file version 3 and reads back; other lessons keep version 1 or 2
- [x] #10 Desktop offers 6/8, draws 6 over 8 on both staves, disables the triplet tool in 6/8 and names the right beat in the status line
- [x] #11 tapnotes-cli takes `--beats 6`, and `list` shows such a lesson as 6/8
- [x] #12 Web and Android show the meter of every lesson in the top bar of the practice screen, by the run button on web
- [x] #13 The BPM control on desktop, web and Android shows a quarter note, or a dotted quarter in 6/8; the lesson list still says BPM
- [x] #14 Two built-in lessons at 60 BPM follow `Nhịp 3/4, 8 ô`, left hand on 1 and 4: `Nhịp 6/8, 4 ô` with right hand `1 2 3 4 5 6 | 1 4 5 6 | 1 2 3 4 | 1`, and `Nhịp 6/8, đen và móc đơn, 4 ô` with `1 3 4 6 | 1 3 4 | 1 2 3 4 6 | 1`
- [x] #15 docs/score-text-format.md, README.md and the tapnotes-cli skill describe 6/8
- [x] #16 `scripts/check.ps1 -Android` passes, and a 6/8 lesson has been played on web and written on desktop
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
6/8 works in core, desktop, CLI, web and Android. core/src/lesson.rs has a Meter type that holds every rule that depends on the meter; the other crates ask it.

Checked: scripts/check.ps1 -Android passes. The 26 older built-in lessons give byte-identical sound, scoring, text, JSON and drawing before and after. A 6/8 lesson was played on web at 60 and 200 BPM, written and saved on desktop (the CLI reads it back as 6/8), and run on the Android emulator.

Not checked: a real phone, and listening to the clicks by ear.
<!-- SECTION:FINAL_SUMMARY:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-23T01:16:16Z by @claude

> The design (docs/design/six-eight.png, frame 11) proposes that above 60 BPM the count-in shows 2, 1 by beat instead of 6 to 1, with the six clicks unchanged: at 120 BPM a number would last only 167 ms. Accept it?

Answered 2026-12-23T01:25:37Z

> No. The count-in always shows 6 5 4 3 2 1, one number per click, at every tempo. This overrides frame 11 of the design.
<!-- SECTION:QUESTIONS:END -->
