//! One hand's rhythm: one row per bar, no staff and no pitch. The bar being played is in the middle.

use leptos::prelude::*;
use tapnotes_core::clock::TICKS_PER_QUARTER;
use tapnotes_core::lesson::{Hand, Item, Lesson};
use tapnotes_core::notation::{beam_groups, elements};

const WIDTH: f64 = 300.0;
const ROW: f64 = 60.0;
/// Note heads sit this far below the top of their row.
const HEAD_Y: f64 = 45.0;
const STEM: f64 = 35.0;
/// From the middle of a head to its stem.
const STEM_DX: f64 = 5.6;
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
    elements(lesson.hand(hand))
        .into_iter()
        .map(|el| Glyph {
            start: el.tick,
            ticks: el.ticks,
            rest: el.pitch.is_none(),
            bar: el.tick / bar_ticks,
            x: 14.0 + (el.tick % bar_ticks) as f64 / bar_ticks as f64 * (WIDTH - 28.0),
        })
        .collect()
}

/// Notes joined by a beam, as `beam_groups` of the hand finds them.
#[derive(Clone, Debug, PartialEq)]
pub struct Beam {
    pub bar: u32,
    /// The pitched notes of the group; with two or more they lose their flags.
    pub notes: Vec<usize>,
    /// `(x1, x2, below)`: from stem to stem, `below` under the stem tips.
    pub lines: Vec<(f64, f64, f64)>,
    /// Where the "3" of a triplet stands.
    pub triplet: Option<f64>,
}

pub fn beams(items: &[Item], glyphs: &[Glyph]) -> Vec<Beam> {
    let els = elements(items);
    beam_groups(items)
        .into_iter()
        .map(|g| {
            let notes: Vec<usize> = g.iter().copied().filter(|&i| !glyphs[i].rest).collect();
            let stem = |i: usize| glyphs[i].x + STEM_DX;
            let mut lines = Vec::new();
            if notes.len() >= 2 {
                lines.push((stem(notes[0]), stem(notes[notes.len() - 1]), 0.0));
                // Second beam between sixteenths, a stub for a sixteenth next to a longer note.
                let short = |i: usize| glyphs[i].ticks <= 3;
                for (k, &i) in notes.iter().enumerate().filter(|&(_, &i)| short(i)) {
                    let next = notes.get(k + 1).copied().filter(|&j| short(j));
                    let prev = k.checked_sub(1).map(|k| notes[k]).filter(|&j| short(j));
                    match (prev, next) {
                        (_, Some(j)) => lines.push((stem(i), stem(j), 8.0)),
                        (None, None) => {
                            let dir = if k == 0 { 1.0 } else { -1.0 };
                            lines.push((stem(i), stem(i) + dir * 10.0, 8.0));
                        }
                        _ => {}
                    }
                }
            }
            let (first, last) = (g[0], g[g.len() - 1]);
            Beam {
                bar: glyphs[first].bar,
                notes,
                lines,
                triplet: els[first].dur.is_none().then(|| (glyphs[first].x + glyphs[last].x) / 2.0),
            }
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

// Heads and flags are the outlines of desktop/src/draw/glyph.rs, one unit being a tenth of a staff space.
const HEAD: &str = "M-6.3,1.8C-6.3,-4.5 6.3,-8.5 6.3,-1.8C6.3,4.5 -6.3,8.5 -6.3,1.8Z";
const HALF_HOLE: &str = "M-5,3.1C-3.7,5.6 6.3,-0.6 5,-3.1C3.7,-5.6 -6.3,0.6 -5,3.1Z";
const WHOLE: &str = "M-8.5,0a8.5,5.2 0 1,0 17,0a8.5,5.2 0 1,0 -17,0Z\
    M-4,-1C-5,-6.2 3,-4.1 4,1C5,6.2 -3,4.1 -4,-1Z";
const FLAG: &str = "M-0.7,0L0.7,0C1.5,8 14,10 7,23L6,22.6C10,12 3.5,11 -0.7,7Z";
const DOUBLE_FLAG: &str = "M-0.7,0L0.7,0C1.5,6 12,7 9,17C11,21 9,25 7,28L6,27.6C11,18 3.5,17 -0.7,14L-0.7,8\
    C1,11 5,12 8,15.5C8,10 3,9 -0.7,6Z";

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
    view! { <rect x=x y=y width="12" height="5" fill="currentColor" /> }.into_any()
}

fn shape(d: String, x: f64, y: f64) -> AnyView {
    let at = format!("translate({x} {y})");
    view! { <path d=d transform=at fill="currentColor" fill-rule="evenodd" /> }.into_any()
}

fn stroke(d: &'static str, x: f64, y: f64, width: f64) -> AnyView {
    let at = format!("translate({x} {y})");
    view! {
        <path d=d transform=at fill="none" stroke="currentColor" stroke-width=width
            stroke-linecap="round" stroke-linejoin="round" />
    }
    .into_any()
}

fn rest_shape(g: Glyph, x: f64, cy: f64) -> Vec<AnyView> {
    let mut out = Vec::new();
    match g.ticks {
        // A whole rest hangs, a half rest sits.
        48.. => out.push(block(x - 6.0, cy - 10.0)),
        24..48 => out.push(block(x - 6.0, cy - 5.0)),
        12..24 => out.push(stroke(
            "M-2.5,-14L3.5,-6Q-1,-2 4,5Q-5,2 -1,13",
            x, cy, 2.6,
        )),
        _ => {
            // One hook for an eighth, two for a sixteenth.
            out.push(dot(x - 3.0, cy - 5.0, 2.6));
            out.push(stroke("M-3,-3Q1,-1 5,-7L-1,13", x, cy, 1.6));
            if g.ticks == 3 {
                out.push(dot(x - 5.0, cy + 3.0, 2.6));
                out.push(stroke("M-5,5Q-1,7 2.6,1", x, cy, 1.6));
            }
        }
    }
    if dotted(g.ticks) {
        out.push(dot(x + 13.0, cy - 5.0, 1.8));
    }
    out
}

fn note_shape(g: Glyph, x: f64, cy: f64, flagged: bool) -> Vec<AnyView> {
    let head = match g.ticks {
        48.. => WHOLE.to_string(),
        24..48 => format!("{HEAD}{HALF_HOLE}"),
        _ => HEAD.to_string(),
    };
    let mut out = vec![shape(head, x, cy)];
    if dotted(g.ticks) {
        out.push(dot(x + 13.0, cy, 1.8));
    }
    if g.ticks < 48 {
        let (sx, tip) = (x + STEM_DX, cy - STEM);
        out.push(line(sx, cy - 1.6, sx, tip, 1.4));
        let flag = match g.ticks {
            3 => Some(DOUBLE_FLAG),
            // A triplet note is written as an eighth.
            4 | 6 | 9 => Some(FLAG),
            _ => None,
        };
        if let Some(d) = flag.filter(|_| flagged) {
            out.push(shape(d.to_string(), sx, tip));
        }
    }
    out
}

/// The shapes of each bar, in the coordinates of one row.
fn draw(glyphs: Vec<Glyph>, beams: Vec<Beam>, bars: u32, tick: Signal<Option<f64>>) -> Vec<Vec<AnyView>> {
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
            let beamed = beams.iter().any(|b| b.notes.len() >= 2 && b.notes.contains(&i));
            note_shape(g, g.x, HEAD_Y, !beamed)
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
    }
    for beam in beams {
        let bar = &mut out[beam.bar as usize];
        let tip = HEAD_Y - STEM;
        for (x1, x2, below) in beam.lines {
            bar.push(line(x1, tip + below, x2, tip + below, 5.0));
        }
        if let Some(x) = beam.triplet {
            bar.push(
                view! {
                    <text x=x y=tip - 5.0 font-size="14" text-anchor="middle" fill="currentColor">"3"</text>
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
            .with(|l| {
                let glyphs = layout(l, hand);
                let beams = beams(l.hand(hand), &glyphs);
                draw(glyphs, beams, l.bars as u32, tick)
            })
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
    use tapnotes_core::timeline::onsets;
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
    fn short_notes_of_a_beat_share_a_beam() {
        use tapnotes_core::lesson::{Duration::*, Element, Item, Pitch, Step};
        let note = |dur| Item::Single { dur, elem: Element::Note(Pitch { step: Step::C, octave: 4, alter: 0 }) };
        let mut lesson = builtins::all()[0].clone();
        // Beat 1: eighth, two sixteenths. Beat 2: a triplet with one rest. Then a lone eighth.
        let c = Element::Note(Pitch { step: Step::C, octave: 4, alter: 0 });
        lesson.right = vec![
            note(Eighth), note(Sixteenth), note(Sixteenth),
            Item::Triplet([c, Element::Rest, c]),
            note(Eighth), Item::Single { dur: Eighth, elem: Element::Rest },
        ];
        let glyphs = layout(&lesson, Hand::Right);
        let g = beams(&lesson.right, &glyphs);
        assert_eq!(g.len(), 2);
        assert_eq!((g[0].notes.clone(), g[0].triplet), (vec![0, 1, 2], None));
        let x = |i: usize| glyphs[i].x + STEM_DX;
        // One long beam, and a second one between the two sixteenths.
        assert_eq!(g[0].lines, vec![(x(0), x(2), 0.0), (x(1), x(2), 8.0)]);
        assert_eq!((g[1].notes.clone(), g[1].lines.clone()), (vec![3, 5], vec![(x(3), x(5), 0.0)]));
        assert_eq!(g[1].triplet, Some((glyphs[3].x + glyphs[5].x) / 2.0));
    }

    #[test]
    fn a_lone_sixteenth_beside_a_longer_note_gets_a_stub() {
        use tapnotes_core::lesson::{Duration::*, Element, Item, Pitch, Step};
        let note = |dur| Item::Single { dur, elem: Element::Note(Pitch { step: Step::C, octave: 4, alter: 0 }) };
        let mut lesson = builtins::all()[0].clone();
        lesson.right = vec![note(DottedEighth), note(Sixteenth)];
        let glyphs = layout(&lesson, Hand::Right);
        let g = beams(&lesson.right, &glyphs);
        let x = glyphs[1].x + STEM_DX;
        assert_eq!(g[0].lines[1], (x, x - 10.0, 8.0));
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
