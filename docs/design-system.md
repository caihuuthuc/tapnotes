# TapNotes Design System (mobile)

Source of truth for the Android app; its colours are in `Zones.kt`. The web app has its own part below, Web.

The drawings are `docs/design/*.figcraft`, each page with a picture beside it. To read or change one, follow `.claude/skills/draw-tapnotes-design/SKILL.md`.

## Principles

1. **White page, black notes.** Like printed music; colour only for actions and the sounding note.
2. **Big targets, big numbers.** The user taps by feel, eyes on the beat. Everything glanceable at arm's length.
3. **Color = timing.** Blue is steady, lighter blue is a beat, violet is the downbeat. Never reuse these for decoration.
4. **Vietnamese first.** Copy is Vietnamese, short, imperative ("Chạm theo tiếng click").

## Tokens

### Primitive color

| Token | Hex | Used as |
|---|---|---|
| `white` | `#FFFFFF` | app background, text on filled buttons |
| `grey-100` | `#F1F2F4` | round menu button, inputs, separators |
| `grey-400` | `#C4C7CC` | outlines |
| `grey-700` | `#5F6368` | secondary text |
| `ink-900` | `#111111` | notes and primary text |
| `blue-pastel` | `#E3EFFF` | left hand's half, a marked piano key or place on the neck, the bar of a piece that is due |
| `pink-pastel` | `#FFE5EF` | right hand's half |
| `blue-500` | `#126FF0` | idle panel, primary action, chosen chip, active pip, on the web a piano key held down (`ink-900` finger 4.6:1) |
| `blue-700` | `#0A64E0` | sounding note, dot on a marked piano key |
| `violet-600` | `#7C3AED` | sounding note on the downbeat |
| `red-500` | `#D93A3A` | stop action |
| `red-700` | `#C62828` | error text |
| `green-700` | `#1B7F3B` | results: note on time |
| `orange-700` | `#B85000` | results: early note |
| `magenta-700` | `#B0216B` | results: late note |
| `grey-600` | `#70757A` | results: missed note |
| `grey-500` | `#8A8F94` | staff lines; clefs, notes and ledger lines are `#111111` |

### Semantic color

| Token | → | Note |
|---|---|---|
| `bg` | white | |
| `surface-bar` | grey-100 | |
| `text` | ink-900 | |
| `text-muted` | grey-700 | 6.0:1 on `bg` |
| `text-error` | red-700 | 5.6:1 on `bg` |
| `action-primary` | blue-500 | Chạy, a chosen chip (white text 4.6:1) |
| `action-danger` | red-500 | Dừng (white text 4.6:1) |
| `beat-idle` | blue-500 | |
| `beat-flash` | blue-700 | sounding note |
| `beat-downbeat` | violet-600 | sounding note on beat 1 |
| `pip-off` | grey-400 | outlines |

### Type (sp, system sans)

| Role | Size | Weight | Use |
|---|---|---|---|
| `display` | 96 | Black | current beat number |
| `title` | 28 | Bold | "TapNotes" on Home |
| `prompt` | 22 | Regular | hint / error line |
| `button` | 20 | Regular | Chạy / Dừng |
| `value` | 18 | Regular | BPM readout |
| `caption` | 16 | Regular | stats, latency |

### Spacing (dp)

`4 · 8 · 10 · 12 · 20` — 8 bar vertical padding, 10 panel vertical gap, 12 gap between elements, 20 screen horizontal margin.

### Shape (dp)

| Token | Radius | Use |
|---|---|---|
| `radius-panel` | 20 | beat panel |
| `radius-pip` | 6 | beat pip |
| Buttons | M3 default (full pill) | |

### Size (dp)

Pip 28 · primary button width 200 · BPM stepper uses M3 `OutlinedButton`.

### Motion

The bar being played glides to the middle in 0.5 s, ease-in-out; off when the system removes animations. A sounding note flips color at once: a fade would hide timing error.

## Components

Of the Android app.

| Component | Spec |
|---|---|
| **Home** | the first page: on top "TapNotes", the chips "Piano" and "Guitar", the chosen one remembered, and the only filled button, "Học tiếp", a thin line and the next step of the Path ("Đọc nốt · Cấp 1 · Khoá Sol", "Luyện nhịp · Nốt đen, tay phải"), 19 bold, one line cut with "…"; from 150% text size "TapNotes" makes room for it; when the Path is finished "✓ Bạn đã qua hết lộ trình. Luyện lại phần nào cũng được." in `green-700` instead. Below, two equal cards, "Thực hành" ("Nhịp, đọc nốt, thị tấu, luyện tai") and "Nhạc lý" ("Quãng, gam, hợp âm"), 2 dp blue border, radius 20, 12 dp apart, in one row at most 960 dp wide. Each has a picture and a line on what it is; where the learner is stands in "Học tiếp" and on the pages behind the cards. On Android all of the text on the cards shows: with large text the picture shrinks to 48 dp, then each card grows as high as it needs and the row scrolls. On Android, Back on "Thực hành" and "Nhạc lý" leads here. With "Guitar" chosen the button names the next step of its own Path, and the cards are "Nốt trên cần đàn" ("Đọc nốt và tìm chỗ bấm"), "Thế bấm" ("Hình thế bấm và tên hợp âm") and "Quạt dây" ("Gõ kiểu quạt lên xuống"); Back on each leads here. |
| **Practice** | Android: "‹ Trang chủ", "Thực hành", then the cards "Luyện nhịp", "Đọc nốt", "Thị tấu" and "Luyện tai", as on Home. Back on each of the four leads here, also when "Học tiếp" opened it. |
| **Zones** | two equal halves, the two tap targets: left `blue-pastel`, right `pink-pastel`, no divider. The hand not practised has its notes at opacity .3. |
| **Rows** | one row per bar, all the same size: the one before (opacity .55), current (1), then two more (.75, .39). Geometry in `core/src/view.rs`. |
| **Menu button** | 48 dp white circle, top left. |
| **Page button** | Android: "?" in a 48 dp white circle, top right ("Xem lại giải thích"), only while nothing runs or is shown over the zones, and only on a lesson with a page. |
| **Lesson page** | Android, as Explanation page: "‹ Luyện nhịp" and the lesson; on the left a box, radius 16, for each hand that plays, the right hand (`pink-pastel`) above the left (`blue-pastel`), its name in 14 SemiBold and up to two bars across its width. Under them one row of Counts, inside the box when there is one hand: on a beat bold, `ink-900`; between them ("và", "e", "a", "la", "li", and 2, 3, 5, 6 of 6/8) regular, `grey-700`. On the right the text, "Nghe thử" and "Bắt đầu". With large text each half scrolls. |
| **Reminder to calibrate** | Android, full screen, centred: "Đo độ trễ của máy trước nhé?" 24 SemiBold, two lines on why, the filled "Hiệu chỉnh" and "Bỏ qua", and in `text-muted` where to find it later. Back skips it. |
| **Notice** | Android: at the bottom centre over both zones, before and during a run that cannot be scored: `text` on white, radius 16. Taps go through it. |
| **Start** | Android: ▶, 32 dp in `ink-900`, on a white 64 dp disc at the centre; a tap counts within 128 dp. Back stops. |
| **Results** | the verdict (green when passed), then the bars of each practised hand, notes coloured by grade (a beam or tie too when its notes share one, else `ink-900`), the offset in ms (or "bỏ") under those not on time; then "Chạy lại" and "Đóng". On Android these two stay in view at the bottom, under a line, while the rest scrolls; after a passed run on the Path the filled button names the next step ("Bài sau · Móc đơn, tay trái", "Đọc nốt · Cấp 1 · Khoá Sol") and "Chạy lại" is outlined; a long name wraps. Column at most 600 dp. |
| **Time signature** | two digits, 25 bold, line height 23, `ink-900`, no background, the same size whatever the text size (Android); right of the menu button, on every lesson, also while it runs. Takes no taps. Read out as "Nhịp 6/8". |
| **Count-in** | 3, 2, 1 at 160 dp, whatever the text size, on a 70% white veil; in 6/8 6 to 1, with 5, 4, 2 and 1 in regular weight, `grey-700`; while looping, the last verdict with it. |
| **Drawer** | at most 360 dp: "‹ Thực hành", tempo stepper with the note BPM counts (quarter, or dotted quarter in 6/8), hand choice (Trái / Phải / Hai tay), loop, clicks only, latency, lessons with the best tempo passed, "Thêm bài". On Android "Đã qua 6/32 bài" stands above the lessons, and one whose turn has not come is `text-muted` with "Nên học trước: …" under its name, 12 SemiBold. With large text the buttons go on to the next line and none is cut. |
| **Levels** | Đọc nốt, Luyện tai, each topic of Nhạc lý and, for the guitar, Nốt trên cần đàn and Thế bấm, full screen: back ("‹ Thực hành", "‹ Nhạc lý" or, for the guitar, "‹ Trang chủ") and the title, then a card for each level, four in a row, five for the ten of Luyện tai, three rows for the eleven of Nốt trên cần đàn, radius 16; the current one has a 2 dp blue border. Each: number, title, what is in it, and "Chưa học", "Đang học 7/20" or its stars. On Android a level whose turn has not come is faded by colour, not by opacity: `surface-bar`, `text-muted` (5.4:1), no border unless it is the current one; what is in it is cut to one line, the points move to the top right corner ("3/20") and "Nên học trước: Đọc nốt cấp 6" stands at the bottom, never cut. It is pressed like the others. With large text the cards grow and the list scrolls. |
| **Reading** | "‹ Các cấp", level, one progress bar of 20 points and (Android) a round 48 dp "?" for the page of the level ("Xem lại giải thích"), one note on its staff, message, seven name buttons up to 96 dp high with 26 sp text. From level 6, a row ♭ / Thường / ♯ above them. After a miss the right name turns green with ✓, the pressed one red with ✗. A passed level shows its stars and the mean time per note; its filled button names the next level ("Cấp 5 · Dòng kẻ phụ"), with the exercise before it when that changes ("Quãng · Cấp 1 · Đếm tới 5"), or a lesson ("Luyện nhịp · Nốt đen, hai tay cùng lúc"); a long name wraps. On Android, with large text the message stops at 28 dp and the names at 32 dp, their buttons stay at least 48 dp high, and from 150% the progress bar makes room for the staff. |
| **Topics** | "‹ Trang chủ", "Nhạc lý", then one card as on Home for each topic there is ("Quãng", "Gam và giọng", "Hợp âm"), with where the learner is below ("Đang ở cấp 4/7"), side by side, each at most 360 dp wide. |
| **Pieces** | Android: "‹ Thực hành", "Thị tấu", then one list, at most 720 dp wide: "Bài hát" and, when there are any, "Bài đã thêm", each 14 SemiBold `text-muted`, with a row of at least 48 dp for each piece: its name 18, on the right "4/4 · 8 ô nhịp" in `text-muted`. The piece read last is `blue-500` bold with "Đọc gần nhất" under it. At the end "Thêm bài". |
| **Sheet** | Android: "‹ Thị tấu", the piece, 20 bold, one line cut with "…", the outlined "Nghe mẫu" and the filled "Chạy". Under it scroll the chips "Trái", "Phải", "Hai tay" and "Tên nốt" with the tempo stepper ("♩ = 100" between "−" and "+"), wrapped with large text, then the whole piece, on white, as wide as the screen: the treble staff above the bass staff, clefs on every line, the time signature on the first, whole bars only. The lines of a staff are 10 dp apart with both hands and 15 dp with one; a bar too wide for the screen makes the whole piece smaller. Names of notes stand in one row under each staff. Geometry in `core/src/sheet.rs`. |
| **Read-through** | Android, while "Chạy" or "Nghe mẫu" sounds: no bar on top; on the left, 64 dp wide, a 56 dp round "■" ("Dừng") and under it the count-in, 56 dp high whatever the text size, weighted as in Count-in. Beside it the same lines of music, scaled down until any two that follow each other fit, centred. The bar that is due, the first one during the count-in, is `blue-pastel` from the top to the bottom of its line; no note changes colour. Its line stands on top and glides there in 0.5 s, but for the last lines, which stay where the piece ends. It cannot be scrolled by hand. Read out as "Đang ở ô nhịp 5". |
| **Theory question** | as Reading; notes side by side, the lower first; one button per answer, intervals from narrow to wide, keys by their signature: none, sharps, flats. Up to 8 answers: one row, 72 dp high; 9 or 14: two rows of 52 dp. A button for a key or a chord has its symbol under the name, 15 sp ("Rê", "D"); more than five answers in a row are 15 sp too, but for numbers. With large text the text grows by at most 40% and the buttons of a row grow with it, so none is cut (Android). The notes of a chord stand one above the other, signs that would touch in two columns before them. A scale is eight notes on a staff as wide as the row, with no keyboard beside it. The buttons and the staff stay in place from question to answer. |
| **Neck question** | Android, "Nốt trên cần đàn", as Theory question: the written note on the left third, the neck on the right two thirds, each in its place also while the other is not shown. The neck has string 1 on top, the names of the open strings before the nut and the numbers of the frets below; a place that is on is a disc (`blue-pastel`, an open string a white ring) with the name of the note, one pressed wrongly has ✗. When a place is asked for, every place takes a tap, an open string left of the nut, and there are no answer buttons. Read out as "Dây 2, ngăn 1". Geometry in `core/src/view/neck.rs`. |
| **Chord shape question** | Android, "Thế bấm": a chord diagram without its name over four to eight name buttons, or four diagrams side by side as buttons, radius 16, 1 dp `outline`; after an answer all have their names, the right one a 4 dp `green-700` border, the one pressed wrongly `red-700`. Read out as the frets of its strings, "× 3 2 0 1 0". |
| **Strumming patterns** | Android: "‹ Trang chủ", "Quạt dây", then a list at most 720 dp wide: "Đã qua 3/12 kiểu" with the outlined "Hiệu chỉnh tay", and a row for each pattern: its name 18, its meter and strokes ("4/4 · ↓ ↓↑ –↑ ↓↑"), and its BPM, or the badge of a lesson once it is passed. One whose turn has not come is `text-muted` with "Nên học trước: …" under its name. |
| **Strumming** | Android: one zone over the whole screen, `pink-pastel`, with the Rows of the pattern, an arrow under each note. While stopped, a white bar on top: "‹ Quạt dây", the pattern, "Chỉ có click" and the tempo stepper; ▶ in the middle; a Notice on how to tap. Count-in and Results as in Rhythm practice, but one column, "Quạt dây", with the arrow of each stroke under its offset. |
| **Ear question** | Android. As Theory question, but no staff: an 88 dp `blue-500` circle with a white loudspeaker, under it "Nghe lại", or "Đang phát…" while it sounds. It plays by itself; neither the screen nor its labels tell what. After an answer the staff takes its place on a 240 dp card, `green-700` border, "✓ Đúng là: 5 đúng"; after a wrong one a card before it, `red-700`, "✗ Bạn chọn: 4 đúng", from the same first note or root. A tap on a card plays it. A chord sounds together while it is asked for; after the answer its notes come one by one, then together. |
| **No sound** | instead of an ear question: "Máy không phát được tiếng" in `red-700`, a line that the points are kept, and "Thử lại". No answer buttons. |
| **Explanation page** | "‹ Các cấp" and the level; on the left two labelled examples on a staff and the keyboard for the first (in "Hợp âm" two or three chords; in "Gam và giọng" from level 2 one scale, its degrees I to VII underneath, and its keyboard; in "Đọc nốt", Android, two to five notes of the level on one staff, their names underneath, and the same notes on the keyboard; in "Nốt trên cần đàn" the notes on a staff over their places on the neck; in "Thế bấm" the chord diagrams with their names, two in a row), on the right two or three sentences, "Nghe thử" and "Bắt đầu". Opens by itself the first time and from "?", while the clock stands still. |
| **Keyboard** | (of two notes) two octaves from C, only to look at: white keys and `ink-900` ones, the two notes' keys `blue-pastel` with a `blue-700` dot, their names underneath, and above it "Sol đến Si: 4 nửa cung" in 14 sp `text-muted`. On the explanation page and after a wrong answer (right of the staff, below it in portrait), never while a question is open. |
| **Keyboard of a reading level** | the notes of the page marked and named, above it "Các nốt này trên phím đàn". White keys next to each other have small names, each right under its key. |
| **Keyboard of a chord** | the keys of all its notes marked and named; above it the semitones from each to the next, "4 + 3 nửa cung". |
| **Keyboard of a scale** | the same keys with all eight notes marked; underneath, between neighbours, "1", "½" or "1½" (cung), and above "Rê trưởng (D): 1 1 ½ 1 1 1 ½ cung". On the explanation pages of "Gam và giọng". |

## Stars

The mean time per question must be under the limit. First guesses, to be tuned after trying.

| Exercise | Level | ★★ | ★★★ |
|---|---|---|---|
| Đọc nốt | all | 3 s | 1.5 s |
| Quãng | 1–2 | 5 s | 2.5 s |
| Quãng | 3–7 | 8 s | 4 s |
| Gam và giọng | 1–4 | 5 s | 2.5 s |
| Gam và giọng | 5–6 | 8 s | 4 s |
| Gam và giọng | 7 | 10 s | 5 s |
| Hợp âm | 1–4 | 8 s | 4 s |
| Hợp âm | 5 | 5 s | 2.5 s |
| Hợp âm | 6–7 | 10 s | 5 s |
| Luyện tai | 1–10 | 5 s | 2.5 s |
| Nốt trên cần đàn | 1–7 | 5 s | 2.5 s |
| Nốt trên cần đàn | 8–11 | 8 s | 4 s |
| Thế bấm | all | 5 s | 2.5 s |

## Cheatsheet (Windows)

`cheatsheet/`, drawn in `desktop-cheatsheet.png`. It has colours of its own, after Notion; they are in `cheatsheet/src/look.rs`.

| Token | Hex | Use |
|---|---|---|
| ink / muted | `#1A1A1A` / `#5D5B54` | notes and text / labels and explanations |
| line | `#787671` | lines of the staff, a switch that is off |
| border / canvas | `#E5E3DF` / `#F6F5F4` | outlines, the line under the tabs / behind what is not chosen |
| accent on tint | `#5645D4` on `#E6E0F5` | what is chosen |
| failure on tint | `#A02E6D` on `#FDE0EC` | a notice that something went wrong |
| landmark on tint | `#793400` on `#FFE8D4` | landmark notes, and a notice |

Corners: 8 for buttons, 10 for notices, 12 for cards. Segoe UI, Semibold for what stands out; 12 is the smallest text, 11 under narrow keys.

| Component | Spec |
|---|---|
| **Window** | "TapNotes · Bảng tra", 480 × 760 at first, at least 480 × 420, white, above other windows; at the right of the main screen until it is moved. It has no title bar: dragging any place moves it, the outer 5 px resize it. |
| **Language** | Vietnamese at first. This table gives the Vietnamese texts; the English ones stand beside them in the code and leave the layout as it is. English names notes with letters ("C", "E♭") and intervals with "P1" to "P8". |
| **Tabs** | "Nốt", "Quãng", "Gam", "Giọng", "Hợp âm", "Guitar": 14, `muted`, 44 high; the open one Semibold `ink` with a 2 px line under it. The keys 1 to 6 open them from left to right. The page below scrolls. |
| **Nốt** | the hint and the switch "Hiện hết tên", off at first; the treble staff from Đô giữa to La, the bass staff from Mi to Đô giữa, each in a card; then what is said about the note, and the keyboard. A name has its symbol under it, "C4", 12 in `muted`, on the staves and on the keyboard. Landmarks are `landmark`, their names and keys on its tint; the note looked up is `accent` on `tint` from top to bottom, on both staves when it is Đô giữa. Pointing shows a note for as long as it lasts, a click keeps it. The card says "La" with "A4" beside it, "Trên Sol một bậc", "Khe 2, khoá Sol", or "Chưa chọn nốt nào." on `canvas`. |
| **Choices** | rows of buttons as wide as each other, 38 high and 6 apart, under a label of 12 in `muted`: on `canvas`; the chosen one Semibold `accent` on `tint` with an `accent` outline; one that does not go with the other choices `#A4A097` on white, outlined, and cannot be clicked. The seven names with ♭ ♮ ♯ beside them stand first; a name is never faded, it takes the sign that goes with it. The text of a row is 2 smaller when one of its buttons has no room for it. |
| **Keyboard** | above the keys of a tab, all 88 of a real piano, 23 high, only to look at: the notes shown are `accent`, Đô giữa is on the landmark tint with "C4" under it, and a `tint` area widens from the part that is shown down to the keys below. |
| **Quãng** | "Nốt dưới", then the 14 intervals in two rows; a card with "Khoá Sol" / "Khoá Fa", 34 high, the two notes with names and symbols on the staff, and right of it "Mi♭ lên Sol" 20 Semibold, "Quãng 3 trưởng", "4 nửa cung" and "Nghe"; the keyboard with both names and symbols. |
| **Gam** | "Nốt chủ", "Loại gam", the name of the scale 20 Semibold with "Nghe" at the right; a card with the choice of staff and the eight notes under their key signature, names, symbols and degrees below, the raised VII `accent`; the keyboard with "1", "½" or "1½" between the notes, and in words what VII is raised from. |
| **Giọng** | "Hoá biểu", 4♭ to 4♯; a card with the signature on the staff, "Hai dấu giáng" and "Si♭, Mi♭"; then a card for the major key and one for the minor, side by side: name 17 Semibold with its symbol, a button of 38 for each of I, IV and V, and "Song song: Sol thứ" or "Bậc VII nâng: Fa♯". A chord opens in "Hợp âm". |
| **Hợp âm** | "Nốt gốc", "Loại hợp âm", "Thể"; a card as in "Quãng" with the notes over each other, their names right of the staff from high to low, the root `accent`, and "La thứ (Am)", "Đảo 1, Đô thấp nhất", "4 + 5 nửa cung" and "Nghe"; the keyboard with the names and symbols. |
| **Guitar** | "Nốt, hoặc nốt gốc", "Tra gì" ("Một nốt" and the five kinds of chords), and for a note "Quãng tám" with its symbols, "E3" to "E6"; the title 20 Semibold with "Nghe" at the right. For a note, a card with the note on the treble staff and all its places in words, "Dây 2, ngăn 5", then the neck, frets 0 to 12, each of these places a disc on `tint` with an `accent` edge and the name, an open string a white ring. For a chord, its notes in words and two to four chord diagrams in one row, those nearest to the head first, under "Có dây buông", "Chặn ngăn 5" or "Ngăn 3"; the root has the `accent` edge. |
| **Mẹo nhớ** | the last row of every tab, folded; what each line is about is Semibold. |
| **Nghe** | the only filled button: white on `accent`, 120 × 40, with ▶. It plays what the tab shows: two notes one after the other, a scale upwards, a chord note by note and then together; in "Guitar" plucked, the note or the first diagram strummed. Nothing plays by itself; another choice, another tab or hiding the window stops it, a second press starts it anew. |
| **Menu** | the button with three lines, left of the pin, 34 × 38 without a fill. It opens a white card with lines of 38: "Trợ giúp", "Giới thiệu", and the other language in its own name, "English" or "Tiếng Việt". |
| **Trợ giúp**, **Giới thiệu** | take the place of the tab, none of which is then underlined; a tab, "Đóng" or Esc closes them. The help has three parts, "Phím tắt", "Cửa sổ" and "Tra cứu", laid out like the memory aids. The other says the name, "Phiên bản 0.1.0" and what the Cheatsheet is. |
| **✕** | at the far right, 34 × 38 without a fill; it hides the window. Its tooltip is "Ẩn". |
| **Pin** | between the menu and ✕, 36 × 38: `accent` on `tint` when the window stays above others, else outlined. Its tooltip is "Luôn nằm trên cùng". |
| **Notice** | on top of the page while another program holds the hot key: "Ctrl+Alt+N đang được chương trình khác dùng." in `landmark` Semibold, "Mở bảng tra bằng biểu tượng ở khay hệ thống." under it. In `failure` after "Nghe" could not play, until something else is chosen: "Máy không phát được tiếng.", "Kiểm tra loa hoặc tai nghe rồi bấm Nghe lại." |
| **Tray** | the icon of the app; a click shows the window, a right click opens "Hiện", "Trợ giúp", "Giới thiệu" and "Thoát". |

## Web

The web app follows the page Current of `docs/design/web.figcraft`, exported to `web-current.png`: the course, a piano Lecture and a guitar Lecture on a computer. Its other pages keep the previous designs for comparison. A page is at most 1280 px wide, or 1640 px on a screen from 1500 px on: there the staves stand left of the instrument, so that nothing has to be scrolled to but where there are more than six pictures, and Nghe thử stays at the bottom of the screen. The paper is #FBF8F1, the ink #2D2134, the accent #AF391F and the sounding key #FFAF71. Headings use Lora where it is installed, else Cambria or Georgia, body text Segoe UI or the system sans serif. Controls pair SVG icons with labels.

| Screen | Drawing and behaviour |
|---|---|
| **Header** | The TapNotes octopus and name return to the course. Beside them stand the choice of instrument and a count and bar of finished Lectures, one stroke for each; the count and bar are left out at 850 px and below. |
| **Instrument** | A list in the header, "Piano cơ bản" and "Guitar cơ bản". The browser remembers the choice. Each has its own course, count and bar. |
| **Lectures** | A dark panel opens the first unfinished Lecture. Select a part to see its numbered Lectures. Under the title of each stands what it is about. At 850 px and below, the Lectures fold out under their part, one part at a time, and pressing the open part folds it in. Each part shows how many are finished. Every Lecture can be opened. |
| **Lecture** | The left column lists the sections, Piano or Guitar guide and summary. A ring and bold text mark the current item. The right column shows one item and a link to the next. At 850 px and below, the contents fold above the title. The summary lists three takeaways. Its last button records completion and opens the next Lecture or returns to the course. |
| **Examples** | "Nghe thử" plays an example and becomes "Dừng"; one sounds at a time. Beside it a bar shows how far it is, then come the speed (0,5×, 0,75×, 1×, 1,25×), repeat and the volume. Speed and repeat apply to the open Lecture, the volume to all of them, and the browser remembers it. Changing either restarts the current example. Each piano key can be heard separately. On short ascending runs from middle C, each note stands above its key. The sounding note points to it. Lecture 8 gives the two steps separate players. |
| **Piano guide** | Shows hand, passage number, instructions, staff, fingers and keyboard. Previous and next stop playback before changing passages. The guide asks for no microphone and keeps no score. |
| **Guitar guide** | Works as the Piano guide, with a neck in place of the keyboard, or strokes and chord diagrams for strummed chords. "Xem kèm tab" adds tab under the staff until the Lecture is closed; in the Lecture on tab it always shows. |
| **Neck and chord diagram** | The neck lies with its head on the left and string 1 on top, on wood that the nut and the frets cross from edge to edge and the last fret ends. A chord diagram stands, string 6 on the left. A place to press is a rose circle with its finger or note, an open string a white one, × a string left out, a thick bar a barre. Any of them can be heard, and turns #FFAF71 while it sounds. On a phone two diagrams share a row. |
| **Six open strings** | The first example of the guitar course shows the head of the guitar close up, wood and metal, strings 1 to 6 from the top. The string that sounds turns #FF6335; when nothing sounds, none is. A label with an arrow and the rose one of six buttons ("1 · Mi") name the string that sounded last, string 1 at first. A string, a place on it or a button can be pressed to hear it. |
| **Notice** | Audio failures appear at the bottom and storage failures at the top. |

## Cross-platform

Android, desktop and web share the octopus drummer. Android places a 260 px mascot on a 432 px transparent foreground over paper (#FBF8F1). TapNotes and Cheatsheet use `desktop/assets/icon-256.png` for their windows and `docs/images/tapnotes-octopus.ico` for Windows resources, including the Cheatsheet tray icon.

The approved source is `docs/design/tapnotes-mascot.png`. Run `scripts/update-icons.ps1` after replacing it. CI uses `-Check` to compare the generated assets. Update the mascot image in the affected FigCraft frames and export their previews with `scripts/export-design.ps1`.
