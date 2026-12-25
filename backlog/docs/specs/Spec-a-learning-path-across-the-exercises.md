---
id: doc-2
title: 'Spec: a learning path across the exercises'
created_date: ''
updated_date: '2026-12-24T13:09:53Z'
labels:
  - spec
  - ready-for-agent
---
## Problem Statement

A learner who knows nothing about music opens the app and sees four cards side by side: `Luyện nhịp`, `Đọc nốt`, `Nhạc lý` and `Luyện tai`. Nothing says where to begin. Every Level of every exercise looks equally ready, so the learner may open Chords first, whose Level 1 already uses both clefs with ♯ and ♭, and get stuck without knowing that Note reading should have come earlier. Finishing a Level only leads to the next one of the same exercise, even when something from another exercise is needed first.

Rhythm practice is no easier to enter. Nothing explains what a Beat, a quarter note or a rest is, all 28 Built-in lessons need both hands from the first one on, and a tap must be within 40 ms, so that on a device whose delay was never measured a learner can tap well and still be marked wrong.

## Solution

One Path (`lộ trình`) runs through Rhythm practice, Note reading, Intervals, Scales and keys, Chords and Ear training. The home page has a `Học tiếp` button that always opens the next step on it. In the lists, a Level or Built-in lesson whose turn has not come is faded and says what to learn first, such as `Nên học trước: Đọc nốt cấp 6`. It still opens when pressed: the Path advises and never locks, so a learner who already knows music goes straight to what they need.

Rhythm practice gains what a beginner lacks: four easy lessons for one hand, a page that explains each new rhythm before it is played, and one reminder to calibrate before the first lesson.

The Path, stage by stage. Within a stage the order is as written. "One hand" are the four new lessons; "single" are the 12 lessons of `Từng kiểu nhịp`; "long" are the 16 of `Bài dài`, each counted in the order of today's list.

| Stage | Rhythm practice | Then |
|---|---|---|
| 1 | one hand 1–4 | Note reading 1–4 |
| 2 | single 1–3 | Intervals 1–2, Ear training 1 |
| 3 | single 4–6, long 1–2 | Note reading 5–6 |
| 4 | single 7–8, long 3–4 | Scales and keys 1 |
| 5 | single 9–10, long 5–8 | Intervals 3–7, Ear training 2–7 |
| 6 | single 11–12, long 9–12 | Note reading 7–8, Scales and keys 2–7 |
| 7 | long 13–16 | Chords 1–7, Ear training 8–10 |

## User Stories

The Path:

1. As a new learner, I want one obvious button on the home page, so that I know where to begin.
2. As a new learner, I want that button to name what it opens, so that I know what I am about to do.
3. As a new learner, I want to begin by tapping with one hand, so that I make music in the first minute.
4. As a new learner, I want the staff taught before anything that is built on it, so that I am never asked what I was not taught.
5. As a new learner, I want the page that explains a Level or lesson to open by itself the first time also when I come from `Học tiếp`, so that I am taught before I am asked.
6. As a learner, I want `Học tiếp` to move on as soon as I pass something, so that it never offers what I have finished.
7. As a learner, I want `Học tiếp` to bring me back to a Level I left half done, with its points, so that I do not lose work.
8. As a learner, I want one star to be enough to move on, so that being slow does not hold me back.
9. As a learner, I want to replay what I passed without moving back on the Path, so that practice costs nothing.
10. As a learner, I want rhythm mixed in with the rest, so that I do not face 32 lessons in a row.
11. As a learner, I want what is not due yet to be faded, so that I see at a glance what suits me now.
12. As a learner, I want a faded item to name the one thing to learn first, so that the advice is short enough to follow.
13. As a learner, I want the advice to reach across exercises when that is where the gap is, so that I find gaps outside the topic I am in.
14. As a learner who already knows music, I want to open a faded item with one press and no warning to dismiss, so that I am not slowed down.
15. As a learner who already knows music, I want what I pass out of turn to count, so that the Path skips it later.
16. As a learner, I want nothing I have passed to be faded, so that my progress is not questioned.
17. As a learner who opened a faded item, I want it to work exactly like any other, so that scoring and sound are the same.
18. As a learner who has just passed a Level, I want the main button to lead to the next step of the Path, so that I can go on without returning home.
19. As a learner who has just passed a lesson, I want the result to offer the next step beside running it again, so that rhythm leads on like the rest.
20. As a learner, I want that button to name the other exercise when the Path changes to it, so that the change does not surprise me.
21. As a learner who has passed everything, I want to be told that the Path is finished, so that I am not sent back to the start.
22. As a learner from before this feature, I want my stars, points and best BPM kept and counted, so that the Path starts where I really am.
23. As a learner from before this feature who skipped something early, I want `Học tiếp` to offer the first gap while everything else still opens, so that gaps are filled without holding me back.
24. As a learner, I want the four cards of the home page to stay, so that I can still choose for myself.
25. As a learner using a screen reader, I want the advice of a faded item read out, so that fading is not the only sign.
26. As a learner with weak eyesight, I want the text of a faded item to stay readable, so that fading does not hide what it is.
27. As a learner, I want Back to leave what I opened from `Học tiếp` the way it does elsewhere, so that I do not get lost.

Rhythm for beginners:

28. As a new learner, I want lessons for one hand alone, so that I learn to keep a Beat before I coordinate two hands.
29. As a new learner, I want one new kind of note at a time, so that each lesson is a small step.
30. As a new learner, I want a page that shows the new sign, says how long it lasts and how to count it, so that I can read what I tap.
31. As a new learner, I want to hear the rhythm on that page before I tap, so that I know what to aim for.
32. As a learner, I want to open that page again while the lesson is stopped, so that I can check something I forgot.
33. As a learner, I want lessons I made or imported to have no such page and no advice, so that they work as before.
34. As a learner, I want a lesson to count as passed at any BPM, so that I can slow it down until I get it right.
35. As a learner, I want a two-hand lesson to count only when I play both hands, so that I am ready for what follows.
36. As a learner, I want practising one hand of a two-hand lesson to keep its own best BPM as now, so that I can prepare.
37. As a learner, I want the ✓ to keep meaning the lesson's own BPM, so that speed stays something to aim for.
38. As a new learner, I want to be told once to calibrate before my first lesson, so that I am not marked wrong because of my device.
39. As a learner, I want to skip that reminder, so that I can just try.
40. As a learner who has calibrated or already passed a lesson, I want no reminder, so that I am not told what I know.
41. As a learner who finished or gave up calibrating from the reminder, I want to land in the lesson I was opening, so that I do not have to find it again.

Maintaining it:

42. As a maintainer, I want the order of the Path in one place in `core`, so that changing it is one edit.
43. As a maintainer, I want a test to fail when a Level or Built-in lesson is left out of the Path, so that none is forgotten.

## Implementation Decisions

The Path:

- It is a new module in `core`: one ordered list of stages, whose items are a Level of an exercise or a Built-in lesson. It is the only place that knows the order.
- What it says is worked out from the progress already stored for each exercise and for the lessons. Passing is not stored a second time, so old progress counts from the first start.
- A Level is passed once it has a star. Replaying it leaves it passed.
- A Built-in lesson is passed once it has a best BPM, whatever that BPM is, with both hands. A lesson for one hand is passed the same way or with that hand chosen. The scoring itself, 80% of the notes within 40 ms, does not change.
- The next item is the first one on the Path that is not passed. When all are passed there is none.
- An item is early when it is not passed itself and either an earlier stage has something not passed, or something before it on the Path in the same exercise is not passed. So exercises that share a stage do not hold each other back. For Rhythm practice "before" follows the Path, not the order of the lesson list.
- The advice of an early item names the first item on the Path that makes it early.
- The rows of Levels and of lessons, as `core` returns them, gain the advice as optional text. The screens fade a row that has one and work nothing out themselves, as `CODING_STANDARDS.md` asks. Imported lessons are not on the Path and never have advice.
- The bridge offers the next item as what to open and the text of the button. The app decides only which screen that is.
- Opening from `Học tiếp` goes through the same start as a press in the list. For a lesson it also chooses its own BPM, as picking it does, and both hands.
- The page of a passed Level takes its main button from the Path: the next Level of the same exercise when it is not early, else the next item. The result of a passed Run gains the same button for the next item. With `Lặp bài` on nothing changes: the lesson goes on until it is stopped.
- Fading never disables a press, and there is no dialog about it.
- The home page keeps its cards. `Học tiếp` is the one filled button there; when the Path is finished a short line takes its place.
- The lesson list of Rhythm practice says at its top how many Built-in lessons are passed, such as `Đã qua 6/32 bài`. The cards of the home page show no progress and name no lesson.
- The buttons of the result stay in view at the bottom while the bars scroll. After a failed Run `Chạy lại` stays the main button.

Rhythm for beginners:

- Four Built-in lessons are added in a group of their own, `Một tay`, before the other two: quarter notes; half and whole notes; quarter rests; eighth notes. The first two are for the right hand, the last two for the left; the other hand has only rests. They are in 4/4, four bars at most, and stay under five fingers like the others.
- The first of them becomes the first Built-in lesson, which is what a new learner finds chosen.
- If an imported lesson already has the name of a new one, it is given another name when the lessons are loaded, together with its progress, so that it can still be opened and does not count for the Path.
- Every lesson of `Một tay` and `Từng kiểu nhịp` has a page that explains it: the notes with their Counts under them, a few sentences, and `Nghe thử`, which plays the lesson. So do the long lessons that bring a sign or meter not seen before: 2/4, 6/8, eighth rests, dotted eighths and ties.
- The page is built like those of the other exercises. It opens by itself the first time the lesson is opened, also when Rhythm practice is entered with that lesson already chosen, and again with a `?` button while the lesson is stopped. Which pages were seen is stored with the learner's progress.
- `Bắt đầu` on that page closes it and runs the lesson at once, with its count-in. Back leads to the stopped lesson.
- The reminder to calibrate comes when the first Built-in lesson is opened, before its page, once, unless the device is calibrated or any lesson was passed. It offers calibrating and skipping; both lead on to the lesson. That it was shown is kept with the delay, which belongs to the device and stays out of the backup.

Words:

- `GLOSSARY.md` already has **Path** (lộ trình); it is widened to cover Built-in lessons, and so are **Step** and **Early** once lessons are on the Path. **Built-in lesson** gets its third group. **Level** stays true: any of them may still be opened at any time. `docs/exercises.md` gains the Path, the new lessons, the pages and the reminder.

## Testing Decisions

- A good test gives stored progress and presses, and looks at what comes out: the next item, the advice, what is on screen. It does not look at how the list is kept.
- Three seams, all existing, following the split in `README.md`:
  - `core`, through public functions. The Path: the next item for no progress, some, out of turn and all; the advice within an exercise and across exercises; nothing passed is early; exercises of one stage do not hold each other back; every Level and Built-in lesson is on the Path exactly once; progress from before this feature and junk. The lessons: a best BPM of one hand does not pass a two-hand lesson; any BPM passes; the new lessons are valid and need one hand; an imported lesson with a taken name keeps its progress; every lesson that should have a page has one.
  - `ffi`, only what exists in the bridge: the next item and the advice reach the objects Kotlin uses.
  - Compose screens with a trainer that asks the same questions every time: `Học tiếp` opens the right screen and item; an early item shows its advice and still opens; the button after a pass leads to another exercise; the page of a lesson opens once; the reminder comes once, can be skipped, and leads to the lesson.
- Prior art: the tests of the Built-in lessons, of best BPM and of loading old progress and junk in `core`; the screen tests of Theory, Ear training and Note reading.
- The home page, the faded rows and the pages of lessons are looked at on the emulator, on the smallest height the app supports. The sound and the effect of calibrating need a real phone.

## Out of Scope

- Locking anything so that it cannot be opened.
- Changing how taps are scored, the 40 ms or the 80%.
- Changing the notes of the 28 lessons there are, or their order in the list.
- A test that places a learner on the Path, and marking something as known without passing it.
- Changing what the Levels ask, their pages, points or stars.
- Reminders to practise, streaks and other rewards.
- The web app, which is deprecated.

## Further Notes

- Agreed with the user: advice instead of locks; one Path across the exercises; one star is enough; Rhythm practice is on the Path, mixed in, with one-hand lessons and pages; a lesson is passed at 80% with both hands at any BPM; one reminder to calibrate that can be skipped; which lessons go in which stage.
- Agreed with the user after the design: the count of passed lessons, the buttons of the result that stay in view, and `Bắt đầu` that runs the lesson. The screens are drawn in `docs/design/mobile-path.png`. Later the user took progress off the cards of the home page and moved that count to the top of the lesson list; the drawing still shows it on the cards.
- Worked out while writing, not discussed one by one: which hand each new lesson is for; pages for the long lessons with 2/4, 6/8, eighth rests, dotted eighths and ties; the buttons after a pass; the line when the Path is finished.
- This is more than one ticket. The Path over the five exercises with Levels works without the rhythm part, and the pages, the one-hand lessons and the reminder are useful without the Path. Lessons join the Path last.
- It builds on the pages that explain the Levels of Note reading, which are on `learning-path`. All three tickets are merged into that shared branch, and it goes into `develop` once they are done.
- Scales and keys 1 comes after Note reading 6 because it asks about notes with ♯ and ♭.
