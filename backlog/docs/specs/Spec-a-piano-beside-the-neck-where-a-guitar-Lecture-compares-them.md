---
id: doc-6
title: 'Spec: a piano beside the neck where a guitar Lecture compares them'
created_date: '2026-12-26T18:51:09Z'
updated_date: '2026-12-26T18:51:27Z'
labels:
  - spec
  - ready-for-agent
---
## Problem Statement

Two sections of the guitar course explain the guitar by the piano, but show no piano. "Viết cao, kêu thấp" lets the learner hear a written C on the piano and then on the guitar, and tells them which key to press to tune a string. "Mỗi ngăn nửa cung" says that one fret up is like the next key of a piano. The learner sees the staff and the neck, and has to imagine the keys.

## Solution

In these two sections a piano stands with the staff and the neck. The keys that sound are marked and named. While "Nghe" plays, the learner sees each note on the instrument that plays it, and a note of the guitar also on the piano key that sounds the same.

## User Stories

1. As a learner of the guitar, I want to see a piano where a Lecture compares the guitar with one, so that I do not have to imagine the keys.
2. As a learner who knows the piano, I want to see which key sounds like a place on the neck, so that I can build on what I know.
3. As a learner, I want to see that a written C is middle C on the piano and the C an octave lower on the guitar, so that I understand why the guitar sounds lower than it is written.
4. As a learner, I want to see that E, F, F♯ and G are keys next to each other, black one included, so that I understand that a fret is a half step.
5. As a learner, I want the piano key to light when the piano plays, so that I can tell which instrument I hear.
6. As a learner, I want the place on the neck and the key that sounds the same to light together when the guitar plays, so that I see how they correspond.
7. As a learner, I want nothing on the neck to light while only the piano plays, so that I am not misled about what is played.
8. As a learner, I want to tap a key and hear a piano, so that I can compare by ear.
9. As a learner, I want to tap a place on the neck and hear a guitar, so that I can compare by ear.
10. As a learner tuning by a piano, I want the marked key to be the one that sounds like the string, so that I tune to the right octave.
11. As a learner, I want the keys to carry their names, so that I can match them with the names under the staff.
12. As a learner with a phone, I want the three pictures to fit the width of the screen, so that I only scroll down.
13. As a learner with a wide screen, I want to see the three pictures and "Nghe" without scrolling, so that I can listen and look at once.
14. As a learner, I want the other sections of the guitar course to stay without a piano, so that I am not distracted where nothing is compared.
15. As a learner of the piano course, I want my Lectures unchanged.

## Implementation Decisions

- Only the two sections named above get a piano. The sections that merely point to a piano Lecture do not compare anything and stay as they are. The section on left-hand fingers says their numbers differ from the piano's: that is about hands, not keys.
- The written music of the guitar course gets one more way to become an Example: the usual one, with the keyboard of the piano Lectures after the neck. It marks the pitches that sound: for a note with a place on the neck an octave below the written one, for a note of the piano the written one.
- What is lit changes in the Lecture's Example and its Sound, not in the apps. Today a note without a place on the neck is one "heard along on the piano" and lights nothing. Where the Example shows a piano it has to light its key.
- Today one instrument is chosen for everything that is held at a moment. An Example with both instruments needs the choice for each Spot, so that a place lights on the neck and a key on the piano.
- A note of the guitar also lights the piano key that sounds the same. This was decided when the spec was written, not by the user: without it the piano in "Mỗi ngăn nửa cung" would never light. It applies only to an Example made to compare the two.
- An Example without a piano behaves as before: in "Đệm một bài hát" the melody of the piano stays unlit.
- The text of "Viết cao, kêu thấp" gets a sentence that names the two keys: middle C, and the C an octave to its left.
- On the web nothing new is needed: the staff and two instruments already flow as they do in the piano course.

## Testing Decisions

- One seam: an Example of the Lectures in core, through what it draws, what is lit while it plays, and what a tap plays. Nothing is tested through private helpers, and the web has no tests of its own rules. The tests of the guitar Lectures there are the prior art.
- "Viết cao, kêu thấp": the neck marks string 5 fret 3, the piano marks the two Cs; first only middle C is lit, then the place and the lower C together.
- "Mỗi ngăn nửa cung": the piano marks four neighbouring keys, and each lights with its fret.
- An Example of a tune with the piano as melody and no piano drawn still lights only what the guitar plays.
- The tests over all Lectures of both courses keep passing.
- The page check of the web app passes on the phone, the computer and the wide screen, and both sections are looked at in a picture.

## Out of Scope

- A piano in the Guitar guides, in the other sections, in the Android exercises or in the Cheatsheet.
- Listening through the microphone, or a tuner.
- A switch to show or hide the piano.

## Further Notes

- A first attempt was in the working tree, uncommitted, on 2026-12-27: the drawings and the added sentence are there, the lighting is not. Its one new test fails because the piano's note lights nothing. That test expects only the place to light for the guitar's note; it has to follow the decision above.
- "Đô" and "Đô giữa" both stand under middle C on the keyboard of the Lectures. Look whether this is crowded beside the lower C.
