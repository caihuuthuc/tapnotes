# TapNotes Design System (mobile)

Source of truth: the hard-coded values in `android/app/src/main/java/io/tapnotes/app/MainActivity.kt`.
The generated `ui/theme/*` files (Purple80, Pink80, dynamic color) are Android Studio template defaults and are **not used** by the screen. This system replaces them.

## Principles

1. **Dark stage, one loud panel.** Dark chrome recedes; the beat panel is the only large saturated area.
2. **Big targets, big numbers.** The user taps by feel, eyes on the beat. Everything glanceable at arm's length.
3. **Color = timing.** Blue is steady, lighter blue is a beat, violet is the downbeat. Never reuse these for decoration.
4. **Vietnamese first.** Copy is Vietnamese, short, imperative ("Chạm theo tiếng click").

## Tokens

### Primitive color

| Token | Hex | Used as |
|---|---|---|
| `ink-900` | `#1C1D22` | app background |
| `ink-800` | `#26282E` | top/bottom bars |
| `ink-600` | `#55575C` | inactive beat pip |
| `ink-300` | `#B0B3B8` | secondary text |
| `white` | `#FFFFFF` | primary text |
| `blue-500` | `#1677FF` | idle panel, primary action, active pip |
| `blue-300` | `#5AA0FF` | beat flash (beats 2-4) |
| `violet-300` | `#B98CFF` | downbeat flash (beat 1) |
| `red-500` | `#D93A3A` | stop action |
| `red-300` | `#FF6B6B` | error text |

### Semantic color

| Token | → | Note |
|---|---|---|
| `bg` | ink-900 | |
| `surface-bar` | ink-800 | |
| `text` | white | |
| `text-muted` | ink-300 | 8.0:1 on `bg` |
| `text-error` | red-300 | 6.1:1 on `bg` |
| `action-primary` | blue-500 | Chạy |
| `action-danger` | red-500 | Dừng (white text 4.6:1) |
| `beat-idle` | blue-500 | |
| `beat-flash` | blue-300 | first 100 ms of a beat |
| `beat-downbeat` | violet-300 | first 100 ms of beat 1 |
| `pip-on` / `pip-off` | blue-500 / ink-600 | |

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

## Known gaps in the current UI (fix when adopting)

- **Contrast.** White on `blue-500` is 4.1:1 (OK only for large text). White on `blue-300` is 2.7:1 and white on `violet-300` is 2.6:1 — both fail even large-text 3:1. Use `ink-900` text on flash states (≈6.6:1 on violet-300).
- **Color-only state.** Beat state is shown by color alone; the number and "Phách n / 4" already carry it, keep them.
- **Touch targets.** Stepper buttons use M3 defaults (40 dp high). Raise to 48 dp.
- **Theme file unused.** `TapNotesTheme` still ships purple/dynamic color; wire in the tokens below and force dark.

## Compose mapping

```kotlin
object TapColors {
    val Bg = Color(0xFF1C1D22);        val Bar = Color(0xFF26282E)
    val Text = Color.White;            val TextMuted = Color(0xFFB0B3B8)
    val Blue = Color(0xFF1677FF);      val BlueFlash = Color(0xFF5AA0FF)
    val Downbeat = Color(0xFFB98CFF);  val PipOff = Color(0xFF55575C)
    val Danger = Color(0xFFD93A3A);    val Error = Color(0xFFFF6B6B)
}
```

`darkColorScheme(primary = Blue, background = Bg, surface = Bar, onSurface = Text, error = Error, tertiary = Downbeat)` with `dynamicColor = false`.

## Cross-platform

Desktop (`desktop/`) and the launcher icon (`docs/images/tapnotes-icon.*`) are not covered here. Align their palette to these tokens in a follow-up.
