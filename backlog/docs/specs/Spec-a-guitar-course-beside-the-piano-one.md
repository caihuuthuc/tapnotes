---
id: doc-5
title: 'Spec: a guitar course beside the piano one'
created_date: '2026-12-26T14:20:39Z'
labels:
  - spec
  - ready-for-agent
---
## Problem Statement

The learner also wants to play the guitar, and to read guitar music from the staff. TapNotes only speaks of the piano: every Lecture ends with a Piano guide, every picture of an instrument is a keyboard, and the exercises read the treble and bass staves at the pitch a piano sounds. A beginner holding a guitar cannot find where a written note lies on the neck, how a chord is held, or how to strum along with a song.

## Solution

A guitar course of its own beside the piano one, built to be used for a long time. The learner chooses Piano or Guitar.

As everywhere in TapNotes, the web app teaches and the Android app trains:

- **Web:** guitar Lectures, each with a Guitar guide: reading the guitar staff, finding the notes on the neck, chords and how to strum or pick them.
- **Android:** guitar exercises with Levels, on a Path of their own: naming written notes, finding them on the neck, knowing chords, keeping a strumming rhythm.
- **Cheatsheet:** look up a note or a chord on the neck.

It is built in that order of learning: reading single notes first, then accompaniment, then the higher positions and fingerstyle.

## User Stories

Choosing the instrument:

1. As a learner, I want to choose Piano or Guitar, so that I only see what belongs to the instrument in my hands.
2. As a learner, I want the app to remember my choice, so that I need not choose again each time.
3. As a learner, I want my progress on each instrument kept apart, so that finishing a piano Lecture does not mark a guitar one as learned.
4. As a learner who already knows the piano course, I want guitar Lectures to point to the theory Lecture they rest on instead of repeating it, so that I do not read the same thing twice.

The instrument and the staff:

5. As a beginner, I want to learn the names of the six strings, so that I can tune and find my way.
6. As a beginner, I want to see and hear each open string, so that I can tune by ear.
7. As a beginner, I want to learn the frets as Half steps, so that I can count from a note I know.
8. As a learner, I want to know that guitar music sounds an octave below what is written, so that I am not confused when it does not match the piano.
9. As a learner, I want to learn the notes of the first position string by string, so that the whole staff does not arrive at once.
10. As a learner, I want notes on ledger lines below the staff introduced with their strings, so that the low Mi stops looking unreadable.
11. As a learner, I want every written note shown beside its place on the neck, so that I connect the two.
12. As a learner, I want the place to light up while the note sounds, so that I can follow by eye.
13. As a learner, I want to press a place on the neck and hear it, so that I can check my own instrument against it.
14. As a learner, I want to see which finger of the left hand presses, so that I do not form bad habits.
15. As a learner, I want sharps and flats in the first position, and to see that one place carries two names, so that key signatures do not stop me.
16. As a learner, I want short melodies on one and then several strings, so that I read music and not only single notes.
17. As a learner, I want to slow a passage down and repeat it, so that I can play along.

Accompaniment:

18. As a learner, I want to learn the open chords from a diagram showing strings, frets, fingers and strings not to strike, so that I can hold them correctly.
19. As a learner, I want to hear a chord strummed and each of its strings alone, so that I can find the string that sounds wrong.
20. As a learner, I want practice in changing between two chords, so that changes become smooth.
21. As a learner, I want strumming patterns shown with down and up strokes and their Counts, so that my right hand keeps time.
22. As a learner, I want picking patterns with the right-hand fingers p, i, m, a, so that I can accompany quietly.
23. As a learner, I want to learn what a capo does, so that I can play a song in a singer's Key with shapes I know.
24. As a learner, I want barre chords after the open ones, so that I can play any chord.
25. As a learner, I want to accompany a familiar Song from its chords, so that I hear that I can really do it.

Further:

26. As a learner who reads the first position, I want the higher positions up to the twelfth fret, so that I can read higher music.
27. As a learner, I want to see tab beside the staff when I ask for it, so that I can use tabs found elsewhere without depending on them.
28. As a learner, I want to read melody and bass together, so that I can begin fingerstyle.

Training on Android:

29. As a learner, I want to see a written note and name it, so that reading becomes quick.
30. As a learner, I want to see a written note and tap its place on the neck, so that reading leads to my hands.
31. As a learner, I want to see a place on the neck and name the note, so that I know the neck both ways.
32. As a learner, I want to be shown a chord diagram and name the chord, and the reverse, so that I remember the shapes.
33. As a learner, I want to tap a strumming pattern and see how close each stroke was, so that I learn to keep time.
34. As a learner, I want Levels that add one string or one group of notes at a time, so that each step is small.
35. As a learner, I want a guitar Path with a button for the next step, so that I need not decide what to learn.
36. As a learner, I want any Level to open at any time, so that I can skip what I know.

Looking up:

37. As a learner playing my guitar, I want to look up where a note lies, so that I can carry on with the piece.
38. As a learner, I want to look up a chord and see ways to hold it, so that I can pick one I can manage.

## Implementation Decisions

- ADR 0002 holds for guitar: Lectures on the web, exercises only on Android, no shared progress between them.
- All rules live in `core`; the apps draw what it returns. That covers the guitar staff, the neck, chord diagrams, which place a note is played at, and what is held while a sound plays.
- Guitar notes are kept at their **written** pitch. The sound and the MIDI number are an octave lower, worked out in one place in `core`.
- Standard tuning, right-handed, frets 0 to 12.
- The neck and the chord diagram are new drawings, built from the same kind of shapes as the staff and the keyboard, with places on the neck as shapes of their own that can be pressed and lit, as piano keys are.
- A written note can lie at several places. In a passage the place is stated, not guessed.
- A Lecture carries the instrument it belongs to and a guide for that instrument. A guitar passage gives the notes, the places and the fingers. Ids of guitar Lectures never clash with those already stored as finished.
- Guitar exercises use the existing Level, points and Path ideas. The guitar Path is separate and never locks. Piano Levels, Path and stored progress are unchanged.
- The range the existing rhythm lessons allow is not widened. Guitar reading does not go through the lesson file format.
- A strumming pattern is tapped and scored like a Run; down and up is told by the pattern, not sensed from the tap.
- The guitar gets its own plucked-string tone.
- New terms enter `GLOSSARY.md` with the change that brings them: Guitar guide (hướng dẫn tập guitar), neck (cần đàn), string (dây), fret (ngăn), first position (thế một), chord shape (thế bấm), strum (quạt), pick (rải), capo, written and sounding pitch.
- Delivery in this order, each part usable on its own: (1) Lectures on reading in the first position, with the neck drawing and tone; (2) Android reading exercises and the guitar Path; (3) accompaniment Lectures and chord and strumming exercises; (4) Cheatsheet lookup; (5) higher positions, tab and fingerstyle.
- Screens changed update `docs/design-system.md` and the drawings in `docs/design/`.

## Testing Decisions

- A good test states what a learner could check: this written note sounds this pitch, lies at these places, is drawn here, lights this place.
- One main seam: what `core` returns (Lectures, drawings, sounds, questions). The apps are not tested for rules.
- Prior art: the tests over all Lectures (drawing, keys and sound agree; a hand can play every passage; everything stays inside its drawing). The same checks apply to guitar, including a left hand that can reach every passage.
- Prior art for exercises: the Level, question and Path tests in `core`, and the Kotlin screen tests for Android.
- The web app gets clippy only, plus a look in a browser.
- Only the user can check: the guitar tone and the strumming patterns by ear, fingerings on a real guitar, and tapping on a real phone.

## Out of Scope

- Listening through the microphone: no tuner, no judging of what is played.
- Other tunings, left-handed pictures, seven or twelve strings, bass guitar, ukulele.
- Electric techniques such as bends and effects.
- Writing guitar pieces in the desktop editor or the CLI, and importing tab or other file formats.
- Frets above the twelfth.

## Further Notes

- The user asked for all of it, to be built once and used for a long time. Tab, fingerstyle, barre chords, higher positions and the Cheatsheet are included on that reading; strike any of them to narrow it.
- The web redesign this builds on is not committed yet.
