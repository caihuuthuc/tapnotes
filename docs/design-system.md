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

No easing. State flips instantly and is driven by the audio clock, not animation: flash for `bpm × 0.02` ticks (≈100 ms) at each beat start. Do not animate the panel color; a fade would hide timing error.

## Components

| Component | Spec |
|---|---|
| **Top bar** | `surface-bar`, padding 20 × 8, row: title · [– BPM +] · latency caption. |
| **Beat panel** | fills remaining space, radius 20, fill by beat state, centered `display` number over `headline` label. Whole tap area (not only the panel) is the touch target. |
| **Beat pips** | 4 × 28 dp squares, gap 12; `pip-on` up to current beat, else `pip-off`. |
| **Hint / error line** | `prompt`, white; error swaps to `text-error`. One line, replaces hint. |
| **Stats line** | `caption`, `text-muted`. Signed ms (`+12 ms`), `–` when empty. |
| **Primary button** | 200 dp wide, `button` text. Idle `action-primary` "▶  Chạy"; running `action-danger` "■  Dừng". |
| **Stepper** | M3 outlined button "–" / "+" around `value` text; step 5, range 40-200 BPM. |

Layout: top bar → tap area (weight 1) → bottom bar; safe-drawing insets on the root; edge-to-edge.

## Cross-platform

Desktop (`desktop/`) and the launcher icon (`docs/images/tapnotes-icon.*`) are not covered here. Align their palette to these tokens in a follow-up.
