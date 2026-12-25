---
id: doc-3
title: 'Spec: sight-reading familiar songs'
created_date: '2026-12-24T15:20:45Z'
updated_date: '2026-12-24T15:32:02Z'
labels:
  - spec
  - ready-for-agent
---
## Problem Statement

The learner wants to get used to sight-reading (`thị tấu`): seeing a piece on the staff and playing it at once, in time. Nothing in the app lets them. `Đọc nốt` names one note at a time, without rhythm. `Luyện nhịp` has rhythm, but its rows show no staff and no pitch, although every lesson has both. Only the desktop editor draws a lesson on two staves, and it is for writing, not for reading at an instrument.

The Built-in lessons are also not tunes anyone knows, so a learner who reads a note wrongly cannot hear that it is wrong. And a lesson has at most 8 bars, too few for most songs.

## Solution

The home page gets room by grouping: two large cards, `Thực hành` (Practice) and `Nhạc lý`. `Thực hành` holds `Luyện nhịp`, `Đọc nốt`, `Luyện tai` and a new part, `Thị tấu`.

`Thị tấu` shows a piece on two staves with the pitch and duration of every note. The learner plays it on their own instrument or reads it silently. The app listens to nothing and gives no score.

It comes with ten familiar Songs, easy ones first, each with the melody in the right hand and a simple accompaniment in the left. Pieces the learner has imported are there too. `Chạy` counts in, clicks at the chosen BPM and marks the bar that is due, not the note, so that the learner still has to read. `Nghe mẫu` plays the piece. The names of the notes can be shown underneath, and are hidden at first. One hand or both can be shown.

A piece may have up to 32 bars, everywhere in TapNotes.

## User Stories

1. As a learner, I want a `Thị tấu` card on the `Thực hành` page, so that I find sight-reading beside the other exercises.
2. As a learner, I want a list of the pieces I can read, so that I can choose one.
3. As a learner, I want the Songs ordered from easy to hard, so that I know where to begin.
4. As a learner, I want to see the meter and number of bars of a piece in the list, so that I can judge it before opening it.
5. As a learner, I want Songs I already know by ear, so that I notice when I read something wrongly.
6. As a learner, I want my imported pieces in the same list, so that I can read songs that do not ship with the app.
7. As a learner, I want the piece I last read to be easy to find again, so that I can go on with it.
8. As a learner, I want the treble staff for the right hand and the bass staff for the left, one above the other, so that it looks like printed piano music.
9. As a learner, I want each note at its pitch, so that I practise reading pitch.
10. As a learner, I want each note and rest drawn with its duration, with stems, flags, beams, dots, triplets and ties, so that I practise reading rhythm.
11. As a learner, I want notes of both hands that sound together to stand in line, so that I can see what to play together.
12. As a learner, I want ♯, ♭ and ♮ where they are needed, so that I play the right key.
13. As a learner, I want clefs on every line and the time signature at the start, so that I never have to guess them.
14. As a learner, I want to look over the piece for as long as I like before it runs, so that I can prepare.
15. As a learner, I want to scroll through the whole piece while it is stopped, so that I can see all of it.
16. As a learner, I want to show only the right hand, only the left or both, so that I can start with one.
17. As a learner, I want the staff larger when one hand is shown, so that it is easier to read from my instrument.
18. As a learner, I want to press `Chạy` and hear a count-in, so that I start in time.
19. As a learner, I want a click on the Counts while it runs, so that I keep going instead of stopping to correct.
20. As a learner, I want the notes silent during `Chạy`, so that I read rather than echo.
21. As a learner, I want the bar that is due marked, so that I find my place again when I am lost.
22. As a learner, I want no single note marked during `Chạy`, so that I still have to read.
23. As a learner, I want the music to move on by itself, with the next bar in view before it begins, so that I can read ahead with both hands on the instrument.
24. As a learner, I want to set the BPM, so that I can start slowly.
25. As a learner, I want a piece to open at its own BPM, so that I know how it is meant to go.
26. As a learner, I want `Nghe mẫu` to play what is shown, so that I can compare it with what I played.
27. As a learner, I want to stop at any moment with the button or Back, so that I can start again.
28. As a learner, I want it to stop at the end by itself with no score, so that there is no pressure while I get used to it.
29. As a learner, I want to turn on the names of the notes, so that I can get past one I do not know.
30. As a learner, I want the names hidden at first, so that I read the notes and not the letters.
31. As a learner, I want the app to remember whether names are shown and which hands, so that I do not set them every time.
32. As a learner with a calibrated device, I want the marked bar to follow what I hear, so that eye and ear agree.
33. As a learner whose device cannot play sound, I want to be told, so that I do not wait for a click.
34. As a learner, I want the screen to stay on while a piece runs, so that I need not touch it.
35. As a learner, I want the Path and my progress left as they are, so that `Thị tấu` never holds me back.
36. As a learner of rhythm, I want the Songs kept out of `Luyện nhịp`, so that its list and count stay as they are.
37. As a learner with large text, I want the home page and the `Thực hành` page to stay readable, so that I can still use them.
38. As a user of a screen reader, I want the buttons and the current bar read out, so that I can use the screen.
39. As someone who writes pieces, I want up to 32 bars in the desktop editor, so that I can write a whole song.
40. As someone who writes pieces as text, I want up to 32 bars in `tapnotes-cli`, so that a song need not be cut.
41. As someone who has a song under copyright, I want its files kept on my computer and out of the public repo, so that nothing is published.
42. As that person, I want to import it like any `.tapnotes` file and read it in `Thị tấu`, so that it works like a Song.
43. As a learner, I want the home page to show only `Thực hành` and `Nhạc lý`, so that it is not crowded.
44. As a learner, I want Back from an exercise to lead to the page it was grouped on, so that I can go to another one there with one press.
45. As a learner, I want `Học tiếp` to stay on the home page and open the next step directly, so that grouping does not slow me down.
46. As the user, I want to hear each Song before it counts as done, so that a folk tune matches the version I know.

## Implementation Decisions

The length of a piece:

- The limit goes from 8 to 32 bars. It is one constant in `core`; the desktop editor, the CLI, the import and the checks take it from there. The text format document says the new number.
- A piece of more than 8 bars is an ordinary lesson: it can also be used in `Luyện nhịp`, as imported ones are today. Versions of the app from before this change refuse such a file.
- Sound is rendered before it plays. The longest piece, 32 bars of 4/4 at 40 BPM, is over three minutes: starting it on a phone must not freeze the screen, and its memory is measured. Only if that fails is the way of rendering changed.
- The desktop editor must show and scroll all 32 bars.

The Songs:

- They ship in `core` as lessons, in a list of their own beside the Built-in lessons. They are not Built-in lessons: they do not appear in `Luyện nhịp`, are not counted there, and are not on the Path.
- The first ten, in this order unless writing them shows another to be easier: Kìa con bướm vàng, Twinkle Twinkle Little Star, Khúc hoan ca, Jingle Bells, Đêm thánh vô cùng, Bắc kim thang, Lý cây xanh, Cò lả, Inh lả ơi, Trống cơm.
- Only folk tunes and tunes out of copyright ship, because the repo is public. For each, the origin is checked against a source before it is added, and noted beside the Song. One that fails the check is left out and the user is told.
- The melody is written from a source that may be used, never from memory alone. The left hand is ours: mostly half and whole notes, one note at a time.
- A lesson has no key signature. Songs are put in a key that needs few signs, C major or A minor where possible, and signs are written before the notes. A tune that starts before the first beat begins with rests in a full bar.
- A long tune with ornaments is simplified until it fits the durations and the range the lesson format has. If one still does not fit, it is raised with the user rather than cut silently.
- Names stay unique across Built-in lessons, Songs and imported pieces, by the rule there is: an imported piece with a taken name gets another and keeps its progress.

The staff:

- `core` works out the drawing of a piece on two staves, as it already does for single notes, scales, chords and the rhythm rows; Android only paints shapes. It takes the piece, the hands to show, whether to name notes, and the width there is, and returns systems (lines of music) with the area of each bar.
- It uses the notation rules in `core` for staff position, ledger lines, beams and ties. The desktop editor keeps its own drawing.
- Bars break into systems by width, with whole bars only. Every system has its clefs; the first has the time signature.
- A sign stands before a note when the bar has not already set it, as in printed music, and ♮ cancels one within the bar.
- Names are the Vietnamese ones, Đô to Si with ♯ or ♭, without the octave, under each note that is played; a tied note is not named again.

Running it:

- It uses the sound, the count-in, the BPM limits and the delay of a Run. `Chạy` plays only clicks, as `Chỉ có click` does. `Nghe mẫu` plays the notes of the hands shown, with the clicks. Neither takes taps, gives a result or stores progress.
- In both, the bar that is due is marked as a whole, for both staves, in the pastel blue of the design system. No note is lit in either.
- The view moves by whole systems, and the bar after the current one is always visible before it begins.
- Only one of the two runs at a time. While one does, choosing another piece, hand or BPM is not offered. Leaving the screen stops the sound.
- The delayed actions of the screen belong to it, as `CODING_STANDARDS.md` asks.

The home page:

- It has two cards side by side, `Thực hành` on the left ("Nhịp, đọc nốt, thị tấu, luyện tai") and `Nhạc lý` on the right ("Quãng, gam, hợp âm"). The title and `Học tiếp` stay as they are, and `Học tiếp` remains the only filled button.
- `Thực hành` is a page like that of `Nhạc lý`: a back button, its title and one row of four cards, `Luyện nhịp`, `Đọc nốt`, `Thị tấu`, `Luyện tai`. The cards are those the home page has today. The page of `Nhạc lý` does not change.
- Back from one of the four leads to `Thực hành`, and from there to the home page; their buttons say `‹ Thực hành` instead of `‹ Trang chủ`. This also holds when the exercise was opened with `Học tiếp`.
- Until `Thị tấu` exists, `Thực hành` has the other three cards. No card leads nowhere.
- Both pages stay readable at 740 × 360 dp, with large text too.

The screen:

- `Thị tấu` opens a list, then the piece. Back goes from the running piece to the stopped one, to the list, to `Thực hành`.
- The list has the Songs first, then the imported pieces if there are any. Adding a piece uses the same `Thêm bài` as `Luyện nhịp`.
- The 32 Built-in lessons are not in it: they were written for rhythm.
- Names shown, hands shown and the last piece are stored with the learner's settings and are part of the backup. The BPM is not: a piece opens at its own.

Songs under copyright:

- They are never put in the repo, the app or its tests. Their files live in `local-songs`, which git ignores, and are imported by the user. They need a score from the user, and are not part of any ticket's acceptance.

Words:

- `GLOSSARY.md` has **Sight-reading** (thị tấu), **Song** (bài hát) and **Practice** (thực hành). `docs/exercises.md`, `docs/design-system.md`, the README and the text format document are updated with the change that affects them.

## Testing Decisions

- A good test gives a piece and what the learner does, and looks at what comes out: what is drawn, what sounds, what is on screen. It does not look at how a system is built up.
- Three seams, all existing:
  - `core`, through public functions. The limit: 32 bars pass and 33 do not, also from text and from a file. The Songs: valid, named apart from the Built-in lessons and each other, not on the Path, not among the Built-in lessons. The drawing: known notes at known positions; notes that sound together stand in line; every bar appears exactly once; all shapes stay inside the drawing at the narrowest width; signs within a bar; names on and off; one hand and both. The sound: only clicks for `Chạy`, only the hands shown for `Nghe mẫu`.
  - `ffi`, only what exists in the bridge: the list, the drawing and the state of a running piece reach the objects Kotlin uses, and the end of a piece gives no result and no progress.
  - Compose screens, with the clock and sound of the tests held: home to `Thực hành` to list to piece and back; Back from each of the four exercises, also after `Học tiếp`; `Chạy`, the end and Back; names and hands are remembered; an imported piece is listed; the home page and `Thực hành` at the smallest size and with large text.
- Prior art: the tests of drawings, of Built-in lessons and of the bar limit in `core`; those of sessions in `ffi`; the screen tests of Rhythm practice, Theory and the Path.
- How well the staff reads is looked at on the emulator at 740 × 360 dp. The user listens to every Song. Sound against the marked bar needs a real phone.

## Out of Scope

- Hearing or checking what the learner plays: no microphone, no MIDI, no keyboard to press, no tapping.
- Scores, stars, passing, and a place on the Path.
- New pieces made by the app at random.
- Key signatures in a lesson, chords or two voices in one hand, slurs, fingering, dynamics, repeats and lyrics.
- Repeating a piece or a part of it by itself.
- Sight-reading in the desktop app or the web app, which is deprecated.
- Shipping songs under copyright.

## Further Notes

- Agreed with the user: showing pitch and duration on the staves, to get used to sight-reading; familiar songs as its content; the ten Songs; 32 bars; a left hand written by us; a card of its own; the home page grouped into `Thực hành` and `Nhạc lý`, seen as a sketch; `Chạy` with clicks and a marked bar, and `Nghe mẫu`; names hidden at first; doing this before TASK-11; songs under copyright kept only on the user's computer.
- Told to the user with the choice to object, and not objected to: the Built-in lessons stay out of `Thị tấu` and the Songs out of `Luyện nhịp`; the three test seams; the user hears each Song before it is done.
- Worked out while writing, not discussed: the order of the Songs, the key they are written in, signs instead of a key signature, moving by whole systems, what is stored, and the clicks under `Nghe mẫu`.
- The user first wants to read these songs under copyright, when they send the scores: Cháu lên ba, Một con vịt, Cả nhà thương nhau, Con cò bé bé.
- This is more than one ticket. The limit of 32 bars and the grouped home page each stand alone and come first; then the screen with the first few Songs; then the other Songs.
- It does not depend on TASK-11 and does not change it.
