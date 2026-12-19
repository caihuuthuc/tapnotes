# Scrolling Bars Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The web note view shows the bar being played large in the middle, the next bars smaller and dimmer, and glides between them.

**Architecture:** `web/src/notes.rs` keeps drawing SVG, one `<g class="bar-row">` per bar in local coordinates (0..60). Only each group's CSS `transform` and `opacity` change when the current bar changes, so CSS transitions do the motion and no element is rebuilt.

**Tech Stack:** Rust, Leptos 0.8 CSR, SVG, CSS.

**Spec:** `docs/superpowers/specs/2026-12-19-scrolling-bars-design.md`

## Global Constraints

- Web only. No change to `core`, `desktop`, scoring, timing or audio.
- Size / opacity: previous 0.6 / 0.55, current 1.0 / 1.0, next 0.7 / 0.75, the one after 0.6 / 0.39, all others opacity 0.
- Motion: 0.5 s, starting 0.25 s before the new bar's first beat.
- Idle, count-in and after the run (`tick == None`): bar 1 in the middle.
- `prefers-reduced-motion: reduce`: no transition.
- No new dependency, no setting.
- Comments and commit messages in English.

## Review Focus

- A one-bar lesson: the single bar sits in the middle and never moves.
- The last bar, and the ticks after the last note: it stays in the middle, nothing scrolls to an empty screen.
- 200 BPM with 2 beats per bar (0.6 s per bar): the glide still finishes before the next one starts.
- Choosing another lesson while one is shown: the new lesson appears at bar 1 without sliding.
- A phone in landscape: the current bar and the next two fit without clipping.

---

### Task 1: Scrolling bar view

**Files:**
- Modify: `web/src/notes.rs` (also its tests)
- Modify: `web/src/app.rs:294-295`
- Modify: `web/style.css` (after the `.note.on.down` rule)

**Interfaces:**
- Consumes: `layout(&Lesson, Hand) -> Vec<Glyph>`, `Glyph.bar`, `Lesson::bar_ticks()`, `state.bpm` and `run.tick` in `app.rs`.
- Produces:
  - `pub fn current_bar(tick: Option<f64>, bpm: f64, bar_ticks: u32, bars: u32) -> u32`
  - `pub struct Look { pub y: f64, pub scale: f64, pub opacity: f64 }`, `pub fn look(place: i64) -> Look` where `place = bar - current` and `y` is the bar's middle relative to the middle of the view
  - `NotesView` takes one more prop: `#[prop(into)] bpm: Signal<f64>`

- [ ] **Step 1: Write the failing tests** in `web/src/notes.rs`

```rust
    #[test]
    fn the_next_bar_moves_in_a_quarter_second_early() {
        // 120 BPM: 24 ticks a second, so 0.25 s is 6 ticks. A 4/4 bar is 48 ticks.
        assert_eq!(current_bar(None, 120.0, 48, 4), 0);
        assert_eq!(current_bar(Some(41.9), 120.0, 48, 4), 0);
        assert_eq!(current_bar(Some(42.0), 120.0, 48, 4), 1);
    }

    #[test]
    fn the_last_bar_stays_in_the_middle() {
        assert_eq!(current_bar(Some(1000.0), 120.0, 48, 4), 3);
        assert_eq!(current_bar(Some(47.0), 200.0, 48, 1), 0);
    }

    #[test]
    fn bars_shrink_and_dim_away_from_the_current_one() {
        let sizes = |p| (look(p).scale, look(p).opacity);
        assert_eq!(sizes(-1), (0.6, 0.55));
        assert_eq!(sizes(0), (1.0, 1.0));
        assert_eq!(sizes(1), (0.7, 0.75));
        assert_eq!(sizes(2), (0.6, 0.39));
        assert_eq!((look(-2).opacity, look(3).opacity), (0.0, 0.0));
        assert_eq!(look(0).y, 0.0);
        // Top to bottom without overlap: each middle is at least two half heights further.
        for p in -2..3 {
            let (a, b) = (look(p), look(p + 1));
            assert!(b.y - a.y >= (a.scale + b.scale) * ROW / 2.0, "places {p} and {}", p + 1);
        }
    }
```

- [ ] **Step 2: Run** `cargo test -p tapnotes-web`. Expected: compile errors, `current_bar` and `look` not found.

- [ ] **Step 3: Implement `current_bar` and `look`** in `web/src/notes.rs`

Lead in ticks is `0.25 * bpm / 60.0 * TICKS_PER_QUARTER`. Bar is `(tick + lead) / bar_ticks`, rounded down and capped at `bars - 1`. Middles by place: -2 → -84, -1 → -48, 0 → 0, 1 → 51, 2 → 90, 3 → 126; places below -2 use the -2 look and above 3 the 3 look.

- [ ] **Step 4: Run** `cargo test -p tapnotes-web`. Expected: all pass, 22 or more.

- [ ] **Step 5: Draw by bar**

In `draw`, shapes of bar `n` go into `<g class="bar-row">` with `top = 0.0`. Its reactive `style` is `transform: translate({150*(1-s)}px, {y - 30*s}px) scale({s}); opacity: {o}` from `look(n - current)`, where `current` is a `Memo` of `current_bar` in `NotesView`. `draw` must stay independent of `current`, or the groups are rebuilt and nothing glides. The `viewBox` becomes `"0 -108 300 216"` for every lesson. The note classes, the downbeat rule and the triplet beam stay as they are (a triplet never crosses a bar).

In `web/src/app.rs`, pass `bpm=state.bpm` to both `NotesView`s.

In `web/style.css`:

```css
/* The bar being played glides to the middle: halfway after 0.25 s. */
.bar-row { transition: transform 0.5s ease-in-out, opacity 0.5s ease-in-out; }
@media (prefers-reduced-motion: reduce) { .bar-row { transition: none; } }
```

- [ ] **Step 6: Run** `cargo test --workspace` and `trunk build --release --config web/Trunk.toml`. Expected: all pass, `success`.

- [ ] **Step 7: Check in the browser** at 390x844 and 844x390: idle shows bar 1 in the middle with two smaller bars below; during a run of a multi-bar lesson the next bar glides up before its first beat; the sounding note still lights; the last bar stays; switching lesson does not slide.

- [ ] **Step 8: Commit**

```bash
git add web/src/notes.rs web/src/app.rs web/style.css docs/superpowers/specs/2026-12-19-scrolling-bars-design.md docs/superpowers/plans/2026-12-19-tapnotes-scrolling-bars.md
git commit -m "Scroll the web note view bar by bar"
```
