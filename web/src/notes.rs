//! One hand's rhythm: one row per bar, no staff and no pitch.

use leptos::prelude::*;
use tapnotes_core::lesson::{Hand, Lesson};
use tapnotes_core::timeline::onsets;

const WIDTH: f64 = 300.0;
const ROW: f64 = 60.0;
/// Note heads sit this far below the top of their row.
const HEAD_Y: f64 = 45.0;
const STEM: f64 = 35.0;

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

fn draw(glyphs: Vec<Glyph>, tick: Signal<Option<f64>>) -> Vec<AnyView> {
    let mut out = Vec::new();
    for (i, &g) in glyphs.iter().enumerate() {
        let top = g.bar as f64 * ROW;
        let sounding = move || {
            !g.rest
                && tick.get().is_some_and(|t| t >= g.start as f64 && t < (g.start + g.ticks) as f64)
        };
        let shape = if g.rest {
            rest_shape(g, g.x, top + HEAD_Y - 15.0)
        } else {
            note_shape(g, g.x, top + HEAD_Y)
        };
        let downbeat = g.x == 14.0;
        out.push(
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
            let y = top + HEAD_Y - STEM;
            out.push(line(x1, y, x2, y, 4.0));
            out.push(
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
) -> impl IntoView {
    view! {
        <svg class="notes" role="img"
            aria-label=match hand { Hand::Left => "Tay trái", Hand::Right => "Tay phải" }
            viewBox=move || format!("0 0 {WIDTH} {}", lesson.with(|l| l.bars as f64 * ROW))
            preserveAspectRatio="xMidYMid meet">
            {move || draw(lesson.with(|l| layout(l, hand)), tick)}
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
}
