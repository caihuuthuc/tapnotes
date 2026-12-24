# Exercises

How each exercise works, how it is scored and what its levels ask. Labels are given as the app shows them, in Vietnamese. The web app is deprecated and has only rhythm practice, note reading and intervals; the keyboard keys below are for the web app on a computer.

## Rhythm practice (`Luyện nhịp`)

Choose a lesson, set the BPM, press `Chạy` (Run) and tap along. On Android, while it is stopped, touch the middle of the screen (the ▶ sign) to run it; stop it with the button or the Back gesture.

The left half of the screen is the left hand, the right half is the right hand; on a computer use the `F` and `J` keys. After each run the score is shown with every note coloured: green is right (off by at most 40 ms), orange is early, magenta is late, grey is missed. Notes that were not right have their error in ms underneath (negative is early). Imported lessons are stored on the device in use.

**One hand at a time**: choose `Trái` (Left) or `Phải` (Right) in the drawer; `Hai tay` (Both hands) is the default. Only the chosen hand is scored; the other still sounds but its notes are faded, and taps on that side do not count.

**Passing**: at least 80% of the notes tapped right, where every extra tap counts as one more missed note. The lesson list shows the highest BPM passed, separately for `Trái`, `Phải` and `Hai tay`, with a ✓ when it is at or above the lesson's own BPM. Progress is stored on the device in use.

**Click only**: turn on `Chỉ có click` in the drawer and the notes neither sound nor light up, so you have to read the rhythm yourself. Progress is shared with the normal mode.

**Ties**: a tied note is not tapped again, only counted through. Tapping on it counts as an extra tap. In the desktop app, select a note and press `Dấu nối` (Tie) to tie it to the note just before it.

**Repeat**: turn on `Lặp bài` in the drawer and the lesson starts again until you stop it. The count-in shows the result of the previous run; when you stop, the result of the last complete run is shown.

The latency line in the result tells how far the ms can be trusted:

- `Độ trễ ước lượng` (estimated latency): taken from the browser. It leaves out touch latency and may be wrong with Bluetooth headphones.
- `Độ trễ đã hiệu chỉnh` (calibrated latency): measured with the `Hiệu chỉnh tay` (Calibrate by hand) button in the drawer.
- `Chưa hiệu chỉnh` (not calibrated): the browser reports nothing; calibrating by hand is advised.

## Note reading (`Đọc nốt`)

Choose `Đọc nốt` on the home page, then one of eight levels: the first five notes, the whole staff (treble, bass), ledger lines, sharps and flats, key signatures of up to four signs. Every level is open from the start. Each level has a page that explains it, which opens by itself the first time and again with the `?` button (the clock stops while it is open). Each time a note is shown, press its name; the app plays the note and says at once whether you were right. From level 6, choose `♭ Giáng` (flat), `Thường` (natural) or `♯ Thăng` (sharp) before pressing the name. A right answer gives a point, a wrong one takes a point, and 20 points pass the level. A mean under 3 seconds per note earns two stars, under 1.5 seconds three stars. Notes you just got wrong come up more often. On a computer: keys `1` to `7` for Đô to Si (C to B), and the up and down arrows to change the sign.

## Intervals (`Nhạc lý`, `Quãng`)

Choose `Nhạc lý` on the home page, then a topic. Each question shows two notes side by side, the lower one first; press the name of the interval. Seven levels: counting up to 5 in the treble clef, counting up to 8 in both clefs, seconds and thirds, fourths and fifths, sixths and sevenths, all of them with natural notes, all of them with ♯ and ♭. Each level has a page that explains it, which opens by itself the first time and again with the `?` button (the clock stops while it is open). After an answer the two notes are played one after the other; after a wrong answer a keyboard with both notes marked is shown too. Points work as in note reading. Two stars need a mean under 5 seconds per question at levels 1–2 and under 8 seconds from level 3; three stars need under 2.5 and 4 seconds. On a computer: number keys press the answers in order, except at the two levels with 14 answers.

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

## Ear training (`Luyện tai`)

Choose `Luyện tai` on the home page, then a level. Each question plays two notes or a chord by itself; press its name. `Nghe lại` (Listen again) replays it as often as you like without losing points. After an answer the staff is shown, and a chord is played note by note and then together. After a wrong answer you hear your answer and then the right one; touch either staff to hear it again. The explanation pages and the points work as in Intervals. The clock starts when the first playing ends: a mean under 5 seconds earns two stars, under 2.5 seconds three stars. If the device cannot play sound, the app says so and takes no points. The ten levels:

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
