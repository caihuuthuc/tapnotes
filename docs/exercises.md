# Exercises

How each exercise works, how it is scored and what its levels ask. Labels are given as the app shows them, in Vietnamese. All exercises are in the Android app; the web app has Lectures instead.

On top of the home page the learner chooses `Piano` or `Guitar`; the choice is remembered on the device. Each has its own exercises and its own Path, and what is passed for one is kept while the other is chosen. What follows is about the piano, up to [The guitar](#the-guitar).

The home page of the piano has two groups: `Thực hành` (Practice), with rhythm practice, note reading, sight-reading and ear training, and `Nhạc lý` (music theory), with intervals, scales and keys, and chords. Back leads from an exercise to its group, also when `Học tiếp` opened it, and from there to the home page.

## The Path (`Lộ trình`)

One order leads a beginner through the built-in lessons of Rhythm practice and the levels of the other exercises below; sight-reading is not on it. The filled button `Học tiếp` on the home page names the first of them not passed yet and opens it: a level with the points it had, a lesson at its own BPM and with both hands chosen. When everything is passed, a line says so instead.

| Stage | Rhythm practice | Then, in this order |
|---|---|---|
| 1 | `Một tay` 1–4 | Note reading 1–4 |
| 2 | `Từng kiểu nhịp` 1–3 | Intervals 1–2, Ear training 1 |
| 3 | `Từng kiểu nhịp` 4–6, `Bài dài` 1–2 | Note reading 5–6 |
| 4 | `Từng kiểu nhịp` 7–8, `Bài dài` 3–4 | Scales and keys 1 |
| 5 | `Từng kiểu nhịp` 9–10, `Bài dài` 5–8 | Intervals 3–7, Ear training 2–7 |
| 6 | `Từng kiểu nhịp` 11–12, `Bài dài` 9–12 | Note reading 7–8, Scales and keys 2–7 |
| 7 | `Bài dài` 13–16 | Chords 1–7, Ear training 8–10 |

The numbers of the lessons count within their group, in the order of the lesson list. Imported lessons are not on the Path.

**Passed**: for a level one star is enough. A lesson needs one passed run at any BPM with both hands; a lesson for one hand also counts with that hand alone chosen. What was passed out of turn counts, and so do stars and best BPM from before there was a Path.

**Early**: a level or lesson not passed yet is early when something in an earlier stage, or something before it on the Path in the same exercise, is not passed. Exercises of the same stage do not hold each other back. What is early is faded in its list and names the first thing to learn, such as `Nên học trước: Đọc nốt cấp 6`. The Path only advises: it opens with one press and works like any other.

**After a pass** of a level the main button leads to the next level of the same exercise, or, when that is early or there is none, to the next one on the Path, with the name of the other exercise. When all are passed, the last level of an exercise has no such button. The result of a passed run of a built-in lesson offers the first thing on the Path not passed yet beside `Chạy lại`: `Bài sau` and a lesson, a level with the name of its exercise, or `Hai tay` and the same lesson when it was passed with one hand of two.

## Rhythm practice (`Thực hành`, `Luyện nhịp`)

Choose a lesson, set the BPM, press `Chạy` (Run) and tap along. On Android, while it is stopped, touch the middle of the screen (the ▶ sign) to run it; stop it with the button or the Back gesture.

The left half of the screen is the left hand, the right half is the right hand. After each run the score is shown with every note coloured: green is right (off by at most 40 ms), orange is early, magenta is late, grey is missed. Notes that were not right have their error in ms underneath (negative is early). Imported lessons are stored on the device in use.

**Built-in lessons**: 32, in three groups.

- `Một tay` (one hand), four bars each, the other hand only rests: quarter notes, then half and whole notes for the right hand; quarter rests, then eighth notes for the left. A new learner finds the first of them chosen.
- `Từng kiểu nhịp`: twelve short ones for both hands, one rhythm each.
- `Bài dài`: sixteen longer ones that mix them.

An imported lesson that had the name of a built-in one before the app did is given another, such as `Móc đơn, tay trái (2)`, and keeps its progress.

**The page of a lesson** (Android): every lesson of the first two groups has a page with its notes, their Counts underneath (`và` is the "and" between two numbers), a few sentences, and `Nghe thử`, which plays the lesson at its own BPM. So do the first long ones with something new: 2/4, 6/8, eighth rests, dotted eighths and ties. It opens by itself the first time the lesson is opened, and again with `?` while the lesson is stopped. `Bắt đầu` runs the lesson at once, with its count-in; Back leads to the stopped lesson. Which pages were seen is part of the progress.

**The reminder to calibrate** (Android) comes once, when the first built-in lesson is opened, before its page. `Hiệu chỉnh` and `Bỏ qua` both lead on to the lesson. It stays away when the device is calibrated or any lesson was passed. That it was shown belongs to the device, like the delay, and is not in the backup.

**One hand at a time**: choose `Trái` (Left) or `Phải` (Right) in the drawer; `Hai tay` (Both hands) is the default. Only the chosen hand is scored; the other still sounds but its notes are faded, and taps on that side do not count. When the lesson has no notes for the chosen hand, the Android app says that it cannot be scored and what to choose instead.

**Passing**: at least 80% of the notes tapped right, where every extra tap counts as one more missed note. The top of the lesson list says how many built-in lessons are passed, such as `Đã qua 6/32 bài` (see The Path). The list shows the highest BPM passed, separately for `Trái`, `Phải` and `Hai tay`, with a ✓ when it is at or above the lesson's own BPM. Progress is stored on the device in use.

**Click only**: turn on `Chỉ có click` in the drawer and the notes neither sound nor light up, so you have to read the rhythm yourself. Progress is shared with the normal mode.

**Ties**: a tied note is not tapped again, only counted through. Tapping on it counts as an extra tap. In the desktop app, select a note and press `Dấu nối` (Tie) to tie it to the note just before it.

**Repeat**: turn on `Lặp bài` in the drawer and the lesson starts again until you stop it. The count-in shows the result of the previous run; when you stop, the result of the last complete run is shown.

The latency line in the result tells how far the ms can be trusted:

- `Độ trễ ước lượng` (estimated latency): taken from the browser. It leaves out touch latency and may be wrong with Bluetooth headphones.
- `Độ trễ đã hiệu chỉnh` (calibrated latency): measured with the `Hiệu chỉnh tay` (Calibrate by hand) button in the drawer.
- `Chưa hiệu chỉnh` (not calibrated): the browser reports nothing; calibrating by hand is advised.

## Note reading (`Thực hành`, `Đọc nốt`)

Choose `Thực hành` on the home page, then `Đọc nốt` and one of eight levels: the first five notes, the whole staff (treble, bass), ledger lines, sharps and flats, key signatures of up to four signs. Every level is open from the start. Each level has a page that explains it, which opens by itself the first time and again with the `?` button (the clock stops while it is open). Each time a note is shown, press its name; the app plays the note and says at once whether you were right. From level 6, choose `♭ Giáng` (flat), `Thường` (natural) or `♯ Thăng` (sharp) before pressing the name. A right answer gives a point, a wrong one takes a point, and 20 points pass the level. A mean under 3 seconds per note earns two stars, under 1.5 seconds three stars; only the time of right answers counts. Notes you just got wrong come up more often.

## Sight-reading (`Thực hành`, `Thị tấu`)

Android only. Read a piece from both staves, pitch and duration together, and play it on your own instrument or in your head, at your own pace or along with the clicks. The app listens to nothing and gives no score, and nothing here counts for the Path.

Choose `Thực hành` on the home page, then `Thị tấu` and a piece. The list has the Songs, easy ones first, then the imported pieces under `Bài đã thêm`, each with its meter and number of bars; the one read last is marked `Đọc gần nhất`. `Thêm bài` imports a `.tapnotes` file, which is then also in the list of Rhythm practice. The built-in lessons are not in this list, and the Songs are not in that of Rhythm practice.

**Songs**: ten familiar tunes free of copyright, with the melody in the right hand and a simple left hand. From easy to hard: `Kìa con bướm vàng`, `Twinkle Twinkle Little Star`, `Khúc hoan ca`, `Jingle Bells`, `Inh lả ơi`, `Lý cây xanh`, `Đêm thánh vô cùng`, `Bắc kim thang`, `Cò lả` and `Trống cơm`. Where each comes from is noted beside it in `core/src/songs.rs`. An imported piece with the name of a Song is given another, such as `Khúc hoan ca (2)`.

**The staves**: the whole piece, to scroll through. A lesson has no key signature: ♯ and ♭ stand before the notes, hold for the rest of their bar, and ♮ cancels them. `Trái`, `Phải` and `Hai tay` choose what is shown; one hand alone is larger. `Tên nốt` writes the names under the notes, but not again under a tied one; they are hidden at first. The hands and the names are remembered, apart from the hand chosen in Rhythm practice.

**Read-through**: `Chạy` counts in and then plays only a click on every count, so that you keep going instead of stopping to correct; `Nghe mẫu` does the same and also plays the notes of the hands shown, to compare with what you played. In both the bar that is due is marked as a whole, never a single note. The sheet gets smaller so that two lines always fit, and moves on by one line at a time: the next bar is in view before it begins. A piece opens at its own BPM; `−` and `+` change it, from 40 to 200, until the piece is closed. The mark follows the calibrated latency of Rhythm practice. The `■` button and Back stop it, and it stops by itself at the end, without a result. The screen stays on meanwhile, and leaving the app stops the sound.

## Intervals (`Nhạc lý`, `Quãng`)

Choose `Nhạc lý` on the home page, then a topic. Each question shows two notes side by side, the lower one first; press the name of the interval. Seven levels: counting up to 5 in the treble clef, counting up to 8 in both clefs, seconds and thirds, fourths and fifths, sixths and sevenths, all of them with natural notes, all of them with ♯ and ♭. Each level has a page that explains it, which opens by itself the first time and again with the `?` button (the clock stops while it is open). After an answer the two notes are played one after the other; after a wrong answer a keyboard with both notes marked is shown too. Points work as in note reading. Two stars need a mean under 5 seconds per question at levels 1–2 and under 8 seconds from level 3; three stars need under 2.5 and 4 seconds. As in note reading, only the time of right answers counts.

## Scales and keys (`Nhạc lý`, `Gam và giọng`)

Choose `Nhạc lý` on the home page, then `Gam và giọng`. Every level asks in both the treble and the bass clef. Keys are written with their international symbols, such as Mi♭ trưởng (E♭) and Đô thứ (Cm). After an answer you hear the two notes, or the whole scale of the key. The explanation page has a keyboard that marks `1` (whole step) and `½` (half step) between the notes of the scale. Points work as in Intervals. Two stars need a mean under 5 seconds per question at levels 1–4, 8 seconds at levels 5–6 and 10 seconds at level 7; three stars need half that time. The seven levels:

1. whether two neighbouring notes are a half or a whole step apart
2. the degree, I to VII, of a note in a major key
3. which major key a signature of 0–2 signs is
4. the same with 3–4 signs
5. the relative minor of a major key
6. which minor key a signature of 0–4 signs is
7. major, natural minor or harmonic minor scale

## Chords (`Nhạc lý`, `Hợp âm`)

Choose `Nhạc lý` on the home page, then `Hợp âm`. Every level asks in both the treble and the bass clef. In a minor key the chord on V is major, with its middle note raised a half step. Chord names come with their symbols, such as La thứ (Am), Si giảm (B°), Đô tăng (C+) and Sol bảy (G7). After an answer you hear the notes one by one and then the whole chord; after a wrong answer a keyboard with the number of half steps between the notes is shown too. Points work as in Intervals. Two stars need a mean under 8 seconds per question at levels 1–4, 5 seconds at level 5 and 10 seconds at levels 6–7; three stars need half that time. The seven levels:

1. major or minor
2. diminished and augmented added
3. the names of the seven chords without signs
4. root position, first or second inversion
5. a triad or a dominant seventh
6. degree I, IV or V in a major key
7. degree I, IV or V in a minor key

## Ear training (`Thực hành`, `Luyện tai`)

Choose `Thực hành` on the home page, then `Luyện tai` and a level. Each question plays two notes or a chord by itself; press its name. `Nghe lại` (Listen again) replays it as often as you like without losing points. After an answer the staff is shown, and a chord is played note by note and then together. After a wrong answer you hear your answer and then the right one; touch either staff to hear it again. The explanation pages and the points work as in Intervals. The clock starts when the first playing ends: a mean under 5 seconds earns two stars, under 2.5 seconds three stars. If the device cannot play sound, the app says so and takes no points. The ten levels:

1. whether the second note is higher, lower or the same
2. major third, perfect fifth and octave
3. thirds
4. seconds
5. fourths and fifths; the augmented fourth and the diminished fifth sound the same, so they share one answer
6. sixths and sevenths
7. every interval, rising, falling or together
8. major or minor chords
9. diminished and augmented chords added
10. a triad or a dominant seventh

## The guitar

Android only. Choose `Guitar` on the home page. It has three exercises: `Nốt trên cần đàn`, `Thế bấm` and `Quạt dây`. All are for standard tuning and frets 0 to 12. Notes are written as guitar music is, an octave above what sounds, and the app plays them as a plucked string. Rhythm practice, music theory and ear training are not repeated here: they stand under `Piano`.

**The Path of the guitar** works as the one of the piano. `Học tiếp` names its next step, what is early is faded and opens all the same, and nothing on it counts for the piano.

| Stage | In this order |
|---|---|
| 1 | Places on the neck 1–2, Chord shapes 1, Strumming 1–2 |
| 2 | Places on the neck 3, Chord shapes 2, Strumming 3–4 |
| 3 | Places on the neck 4–6, Chord shapes 3, Strumming 5–6 |
| 4 | Places on the neck 7, Chord shapes 4, Strumming 7–9 |
| 5 | Places on the neck 8, Chord shapes 5, Strumming 10–11 |
| 6 | Places on the neck 9–11, Chord shapes 6–7, Strumming 12 |

### Places on the neck (`Nốt trên cần đàn`)

Three kinds of question come equally often: name a written note, press the place of a written note on the neck, and name a place that is marked on the neck. Where a level has the note in two places, either is right, unless the question tells the string. After an answer the note is plucked, and the neck shows its place; after a wrong one the place pressed is marked ✗ and the right one has to be pressed to go on. Each level has a page that explains it, and points work as in note reading. Two stars need a mean under 5 seconds per note at levels 1–7 and under 8 seconds at levels 8–11; three stars need half that time. The eleven levels:

1. string 1, open to fret 3
2. string 2
3. string 3, with strings 1 and 2
4. string 4
5. string 5
6. string 6
7. all six strings in first position, frets 0 to 3
8. sharps and flats in first position; the two names of a place share a button
9. fifth position: strings 1 to 3, frets 5 to 8
10. fifth position on all six strings
11. all six strings, frets 5 to 12

### Chord shapes (`Thế bấm`)

Half of the questions show a chord diagram to name, the others a chord to pick the diagram of, out of four. In a diagram string 6 is on the left; a number is the finger, a ring an open string, × a string that is not struck. After an answer the chord is strummed and the diagrams have their names. Points work as in note reading; two stars need a mean under 5 seconds, three stars under 2.5. The seven levels:

1. Em, E, Am and A
2. C, G, D and Dm
3. the eight of levels 1 and 2
4. E7, A7, D7, G7, B7 and C7
5. F, over four strings and with a barre, Fm, B♭ and Bm
6. the same barre shapes moved along the neck
7. all of them

### Strumming (`Quạt dây`)

Twelve patterns, each four bars long with chords that change. Choose one, set the BPM with `−` and `+` and press ▶. Tap anywhere on the screen with one hand, once for each stroke; ↓ is a stroke down, ↑ one up. The app cannot tell which way a real hand goes, so only the time of the strokes is scored. It is a Run like those of Rhythm practice, with the same count-in, colours, result and 80% to pass, and a pattern passed at its own BPM or faster has a ✓ in the list. The result shows the arrow of each stroke under its offset. `Chỉ có click` leaves the chords out; the switch is the one of Rhythm practice. The page of the list has `Hiệu chỉnh tay`, whose result is shared with Rhythm practice, and so is the reminder to calibrate: it comes once, before the first pattern or the first built-in lesson, and stays away when the device is calibrated or something of that exercise was passed.
