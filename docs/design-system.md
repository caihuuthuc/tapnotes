# TapNotes Design System (mobile)

Source of truth for the web app: the tokens in `web/style.css`.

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
| `blue-pastel` | `#E3EFFF` | left hand's half |
| `pink-pastel` | `#FFE5EF` | right hand's half |
| `blue-500` | `#1677FF` | idle panel, primary action, active pip |
| `blue-700` | `#0A64E0` | sounding note |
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
| `action-primary` | blue-500 | Chạy |
| `action-danger` | red-500 | Dừng (white text 4.6:1) |
| `beat-idle` | blue-500 | |
| `beat-flash` | blue-700 | sounding note |
| `beat-downbeat` | violet-600 | sounding note on beat 1 |
| `pip-off` | grey-400 | outlines |

### Type (sp, system sans)

| Role | Size | Weight | Use |
|---|---|---|---|
| `display` | 96 | Black | current beat number |
| `title` | 22 | Bold | "TapNotes" in top bar |
| `headline` | 24 | SemiBold | "Phách 2 / 4" |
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

The web and Android apps share these.

| Component | Spec |
|---|---|
| **Home** | the first page: two equal cards, "Luyện nhịp" and "Đọc nốt", 2 dp blue border, radius 20; side by side, stacked in portrait (web). Each has a picture, a line on what it is, and where the learner is. On Android, Back on another page leads here. |
| **Zones** | two equal halves, the two tap targets: left `blue-pastel`, right `pink-pastel`, no divider. The hand not practised has its notes at opacity .3. |
| **Rows** | one row per bar, all the same size: the one before (opacity .55), current (1), then two more (.75, .39). Geometry in `core/src/view.rs`. |
| **Menu button** | 48 dp white circle, top left. |
| **Start** | Android: faint ▶ in a 128 dp circle at the centre, Back stops. Web: a "Chạy" / "Dừng" button next to the menu button. |
| **Results** | the verdict (green when passed), then the bars of each practised hand, notes coloured by grade (a beam or tie too when its notes share one, else `ink-900`), the offset in ms (or "bỏ") under those not on time; then "Chạy lại" and "Đóng". Column at most 600 dp. |
| **Time signature** | two digits, 25 bold, line height 23, `ink-900`, no background; right of the run button (web) or the menu button (Android), on every lesson, also while it runs. Takes no taps. Read out as "Nhịp 6/8". |
| **Count-in** | 3, 2, 1 at 160 sp on a 70% white veil; in 6/8 6 to 1, with 5, 4, 2 and 1 in regular weight, `grey-700`; while looping, the last verdict with it. |
| **Drawer** | at most 360 dp: "‹ Trang chủ", tempo stepper with the note BPM counts (quarter, or dotted quarter in 6/8), hand choice (Trái / Phải / Hai tay), loop, clicks only, latency, lessons with the best tempo passed, "Thêm bài". |
| **Reading levels** | full screen: "‹ Trang chủ", then eight cards, four in a row (two in portrait, web), radius 16; the current one has a 2 dp blue border. Each: number, title, what is in it, and "Chưa học", "Đang học 7/20" or its stars. |
| **Reading** | "‹ Các bậc", level, one progress bar of 20 points, one note on its staff, message, seven name buttons up to 96 dp high with 26 sp text (four and three in portrait, web). From level 6, a row ♭ / Thường / ♯ above them. After a miss the right name turns green with ✓, the pressed one red with ✗. A passed level shows its stars and the mean time per note. |

## Cross-platform

Desktop (`desktop/`) and the launcher icon (`docs/images/tapnotes-icon.*`) are not covered here. Align their palette to these tokens in a follow-up.
