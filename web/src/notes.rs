//! One hand's rhythm: one row per bar, no staff and no pitch. The bar being played is in the middle.

use leptos::prelude::*;
use tapnotes_core::clock::TICKS_PER_QUARTER;
use tapnotes_core::lesson::{Hand, Lesson};
use tapnotes_core::timeline::onsets;

const WIDTH: f64 = 300.0;
const ROW: f64 = 60.0;
/// Note heads sit this far below the top of their row.
const HEAD_Y: f64 = 45.0;
const STEM: f64 = 35.0;
/// The next bar starts to glide in this long before its first beat, so that it is halfway on the beat.
const LEAD_SECS: f64 = 0.25;
/// Height of the view: the current bar in the middle, the two after it below.
const VIEW: f64 = 216.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glyph {
    pub start: u32,
    pub ticks: u32,
    pub rest: bool,
    pub bar: u32,
    pub x: f64,
}

pub fn layout(lesson: &Lesson, hand: Hand) -> Vec<Glyph> {
    let bar_ticks = lesson.bar_ticks();
    onsets(lesson.hand(hand))
        .into_iter()
        .map(|(start, pitch, ticks)| Glyph {
            start,
            ticks,
            rest: pitch.is_none(),
            bar: start / bar_ticks,
            x: 14.0 + (start % bar_ticks) as f64 / bar_ticks as f64 * (WIDTH - 28.0),
        })
        .collect()
}

/// The bar to show in the middle. `tick` is what is being heard, `None` when nothing is.
pub fn current_bar(tick: Option<f64>, bpm: f64, bar_ticks: u32, bars: u32) -> u32 {
    let Some(tick) = tick else { return 0 };
    let lead = LEAD_SECS * bpm / 60.0 * TICKS_PER_QUARTER as f64;
    (((tick + lead) / bar_ticks as f64) as u32).min(bars.saturating_sub(1))
}

/// How a bar is shown. `y` is its middle, from the middle of the view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub y: f64,
    pub scale: f64,
    pub opacity: f64,
}

/// `place` is 0 for the current bar, 1 for the next one and -1 for the one before.
pub fn look(place: i64) -> Look {
    let (y, scale, opacity) = match place {
        ..=-2 => (-84.0, 0.6, 0.0),
        -1 => (-48.0, 0.6, 0.55),
        0 => (0.0, 1.0, 1.0),
        1 => (51.0, 0.7, 0.75),
        2 => (90.0, 0.6, 0.39),
        3.. => (126.0, 0.6, 0.0),
    };
    Look { y, scale, opacity }
}

fn flags(ticks: u32) -> u32 {
    match ticks {
        3 => 2,
        6 | 9 => 1,
        _ => 0,
    }
}

fn dotted(ticks: u32) -> bool {
    matches!(ticks, 36 | 18 | 9)
}

fn dot(cx: f64, cy: f64, r: f64) -> AnyView {
    view! { <circle cx=cx cy=cy r=r fill="currentColor" /> }.into_any()
}

fn line(x1: f64, y1: f64, x2: f64, y2: f64, width: f64) -> AnyView {
    view! { <line x1=x1 y1=y1 x2=x2 y2=y2 stroke="currentColor" stroke-width=width /> }.into_any()
}

fn block(x: f64, y: f64) -> AnyView {
    view! { <rect x=x y=y width="14" height="5" fill="currentColor" /> }.into_any()
}

fn rest_shape(g: Glyph, x: f64, cy: f64) -> Vec<AnyView> {
    let mut out = Vec::new();
    match g.ticks {
        48.. => out.push(block(x - 7.0, cy - 10.0)),
        24..48 => out.push(block(x - 7.0, cy - 5.0)),
        12..24 => {
            let points = format!(
                "{},{} {},{} {},{} {},{}",
                x - 2.0, cy - 12.0, x + 3.0, cy - 5.0, x - 3.0, cy + 2.0, x + 3.0, cy + 9.0,
            );
            out.push(
                view! { <polyline points=points fill="none" stroke="currentColor" stroke-width="2.5" /> }
                    .into_any(),
            );
        }
        _ => {
            out.push(dot(x - 2.0, cy - 4.0, 2.5));
            out.push(line(x + 4.0, cy - 8.0, x - 2.0, cy + 10.0, 2.0));
            // A sixteenth rest has a second hook.
            if g.ticks == 3 {
                out.push(dot(x - 4.0, cy + 2.0, 2.5));
            }
        }
    }
    if dotted(g.ticks) {
        out.push(dot(x + 11.0, cy - 8.0, 2.0));
    }
    out
}

fn note_shape(g: Glyph, x: f64, cy: f64) -> Vec<AnyView> {
    let rx = if g.ticks >= 48 { 7.0 } else { 6.0 };
    let fill = if g.ticks >= 24 { "none" } else { "currentColor" };
    let mut out = vec![
        view! {
            <ellipse cx=x cy=cy rx=rx ry="4.5" transform=format!("rotate(-20 {x} {cy})")
                fill=fill stroke="currentColor" stroke-width="2" />
        }
        .into_any(),
    ];
    if dotted(g.ticks) {
        out.push(dot(x + 11.0, cy, 2.0));
    }
    if g.ticks < 48 {
        let sx = x + 5.5;
        let tip = cy - STEM;
        out.push(line(sx, cy, sx, tip, 1.5));
        for f in 0..flags(g.ticks) {
            let d = format!("M{sx},{} q8,6 5,16", tip + f as f64 * 6.0);
            out.push(
                view! { <path d=d fill="none" stroke="currentColor" stroke-width="2" /> }.into_any(),
            );
        }
    }
    out
}

/// The shapes of each bar, in the coordinates of one row.
fn draw(glyphs: Vec<Glyph>, bars: u32, tick: Signal<Option<f64>>) -> Vec<Vec<AnyView>> {
    let mut out: Vec<Vec<AnyView>> = (0..bars).map(|_| Vec::new()).collect();
    for (i, &g) in glyphs.iter().enumerate() {
        let bar = &mut out[g.bar as usize];
        let sounding = move || {
            !g.rest
                && tick.get().is_some_and(|t| t >= g.start as f64 && t < (g.start + g.ticks) as f64)
        };
        let shape = if g.rest {
            rest_shape(g, g.x, HEAD_Y - 15.0)
        } else {
            note_shape(g, g.x, HEAD_Y)
        };
        let downbeat = g.x == 14.0;
        bar.push(
            view! {
                <g class="note" class:on=sounding class:down=move || downbeat && sounding()>
                    {shape}
                </g>
            }
            .into_any(),
        );
        // The last third of a triplet: one beam over the beat and a "3", rests included.
        if g.ticks == 4 && g.start % 12 == 8 {
            let (x1, x2) = (glyphs[i - 2].x + 5.5, g.x + 5.5);
            let y = HEAD_Y - STEM;
            bar.push(line(x1, y, x2, y, 4.0));
            bar.push(
                view! {
                    <text x=(x1 + x2) / 2.0 y=y - 3.0 font-size="12" text-anchor="middle"
                        fill="currentColor">"3"</text>
                }
                .into_any(),
            );
        }
    }
    out
}

#[component]
pub fn NotesView(
    lesson: Memo<Lesson>,
    hand: Hand,
    #[prop(into)] tick: Signal<Option<f64>>,
    #[prop(into)] bpm: Signal<u32>,
) -> impl IntoView {
    let current = Memo::new(move |_| {
        let (bar_ticks, bars) = lesson.with(|l| (l.bar_ticks(), l.bars as u32));
        current_bar(tick.get(), bpm.get() as f64, bar_ticks, bars)
    });
    // Rebuilt only for another lesson: a new bar only moves what is there, so that CSS can glide it.
    let rows = move || {
        lesson
            .with(|l| draw(layout(l, hand), l.bars as u32, tick))
            .into_iter()
            .enumerate()
            .map(|(n, shapes)| {
                let style = move || {
                    let l = look(n as i64 - current.get() as i64);
                    format!(
                        "transform: translate({}px, {}px) scale({}); opacity: {}",
                        WIDTH / 2.0 * (1.0 - l.scale),
                        l.y - ROW / 2.0 * l.scale,
                        l.scale,
                        l.opacity,
                    )
                };
                view! { <g class="bar-row" style=style>{shapes}</g> }
            })
            .collect_view()
    };
    view! {
        <svg class="notes" role="img"
            aria-label=match hand { Hand::Left => "Tay trái", Hand::Right => "Tay phải" }
            viewBox=format!("0 {} {WIDTH} {VIEW}", -VIEW / 2.0)
            preserveAspectRatio="xMidYMid meet">
            {rows}
        </svg>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tapnotes_core::builtins;

    #[test]
    fn layout_places_notes_by_time_within_each_bar() {
        let lesson = &builtins::all()[0];
        let g = layout(lesson, Hand::Right);
        assert_eq!(g.len(), onsets(&lesson.right).len());
        let second_bar = g.iter().find(|n| n.bar == 1).unwrap();
        assert_eq!(second_bar.x, g[0].x);
        assert!(g.windows(2).all(|w| w[0].bar < w[1].bar || w[0].x < w[1].x));
    }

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
}
