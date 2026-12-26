---
id: TASK-24
title: Teach guitar in web Lectures
status: To Do
assignee: []
created_date: '2026-12-26T14:22:00Z'
updated_date: '2026-12-26T14:31:40Z'
field_updated_at:
  content: '2026-12-26T14:31:40.707Z'
labels: []
dependencies: []
documentation:
  - doc-5
type: feature
ordinal: 24000
workflow_history:
  - at: '2026-12-26T14:22:01Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The web half of doc-5: core and web for the guitar course. One part per commit, in this order: reading in the first position (with the neck drawing, written pitch and the plucked tone); accompaniment (chords, chord changes, strumming, picking, capo, barre, a familiar Song); higher positions to fret 12, tab and fingerstyle.
Start after the uncommitted web redesign is committed.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The learner chooses Piano or Guitar, the choice is remembered, and finished Lectures are kept apart
- [ ] #2 Lectures teach strings, frets and reading in the first position, each with a Guitar guide where a written note, its place on the neck and its sound agree
- [ ] #3 Lectures teach accompaniment, with chord diagrams and strumming and picking patterns
- [ ] #4 Lectures teach higher positions to fret 12, tab and fingerstyle
- [ ] #5 Tests in core over all Lectures pass for guitar, including a left hand that can reach every passage
- [ ] #6 GLOSSARY.md, docs/design-system.md and the drawings in docs/design match what changed
- [ ] #7 The user has checked the tone and strumming by ear and the fingerings on a real guitar
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Core design: an `Example` module

`Example` is a picture that can be heard. Lecture sections, comparisons and guide passages all hold one.

```rust
impl Example {
    pub fn drawings(&self) -> &[Drawing];
    pub fn play(&self, speed: f64) -> Playback;
    pub fn tap(&self, drawing: usize, key: KeyId, speed: f64) -> Playback;
}

impl Playback {
    pub fn samples(&self, rate: u32) -> Vec<f32>;
    pub fn lit(&self, secs: f64) -> Vec<(usize, KeyId)>; // which drawing, which place
}
```

- An app draws the drawings, plays the samples and asks what is lit. Nothing else.
- Hidden inside: the instrument, the guitar's octave, string and fret, which drawing lights, piano or plucked tone, speed.
- `KeyId` is opaque to apps: a piano key, or a string and fret.
- The piano and guitar seam is inside `core`, where an `Example` is built. No `enum Guide`; `Lecture` only gains its instrument, to filter the course.
- `places`, `sounding` and `written_at` are private to the guitar module. `keyboard_of` and `held_at` stop being public.
- A new drawing for the neck (and the chord diagram); each place is a shape of its own, as a piano key is.

### Order

1. Move the piano onto `Example` with behaviour unchanged, the existing tests as the check.
2. Add the guitar as the second adapter; apps change only to draw the new shapes.

### Tests

Through this interface: for every `Example` of every Lecture, what is lit over time matches the notes on the staff and the pitches heard, and a left hand can reach every guitar passage.
<!-- SECTION:PLAN:END -->
