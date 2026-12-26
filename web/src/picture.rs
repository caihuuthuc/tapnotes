//! Drawings of `tapnotes_core::view` as SVG.

use std::collections::BTreeSet;

use leptos::prelude::*;
use crate::audio::Speaker;
use tapnotes_core::lecture::{Example, Place};
use tapnotes_core::view::{Drawing, Spot, Shape};

fn element(shape: &Shape, down: Memo<BTreeSet<Spot>>, tap: Callback<Spot>) -> AnyView {
    match shape {
        Shape::Fill { d, x, y } => {
            view! { <path d=d.clone() transform=format!("translate({x} {y})") fill="currentColor" /> }
                .into_any()
        }
        Shape::Stroke { d, x, y, width } => view! {
            <path d=d.clone() transform=format!("translate({x} {y})") fill="none" stroke="currentColor"
                stroke-width=*width stroke-linecap="round" stroke-linejoin="round" />
        }
        .into_any(),
        &Shape::Line { x1, y1, x2, y2, width } => {
            view! { <line x1=x1 y1=y1 x2=x2 y2=y2 stroke="currentColor" stroke-width=width /> }.into_any()
        }
        &Shape::StaffLine { x1, x2, y, width } => {
            view! { <line class="staff-line" x1=x1 y1=y x2=x2 y2=y stroke-width=width /> }.into_any()
        }
        &Shape::Rect { x, y, w, h } => view! { <rect x=x y=y width=w height=h fill="currentColor" /> }.into_any(),
        &Shape::Dot { cx, cy, r } => view! { <circle cx=cx cy=cy r=r fill="currentColor" /> }.into_any(),
        &Shape::PianoKey { x, y, w, h, black, on, .. } => {
            let key = shape.spot().expect("a piano key is a key");
            let is_down = move || down.with(|d| d.contains(&key));
            view! { <rect class="key" class:black=black class:on=on class:down=is_down x=x y=y width=w height=h
                role="button" tabindex="0" aria-label=key.name()
                on:click=move |_| tap.run(key)
                on:keydown=move |e| if matches!(e.key().as_str(), "Enter" | " ") { e.prevent_default(); tap.run(key); }
            /> }.into_any()
        }
        &Shape::Fret { x, y, w, h, on, at } => {
            let key = shape.spot().expect("a place on the neck is a key");
            let is_down = move || down.with(|d| d.contains(&key));
            view! { <g class="place" class:on=on class:open=at.fret == 0 class:down=is_down role="button" tabindex="0" aria-label=key.name()
                on:click=move |_| tap.run(key)
                on:keydown=move |e| if matches!(e.key().as_str(), "Enter" | " ") { e.prevent_default(); tap.run(key); }>
                <rect x=x y=y width=w height=h fill="transparent"/>
                <circle cx=x + w / 2.0 cy=y + h / 2.0 r=w.min(h) * 0.46/>
            </g> }.into_any()
        }
        &Shape::Mark { cx, cy, r } => view! { <circle class="mark" cx=cx cy=cy r=r /> }.into_any(),
        Shape::Text { x, y, size, text } => view! {
            <text x=*x y=*y font-size=*size text-anchor="middle" fill="currentColor">{text.clone()}</text>
        }
        .into_any(),
    }
}

/// Close-up for the six open strings. Other examples need their original labels and fret ranges.
pub fn six_strings(drawing: &Drawing, down: Memo<BTreeSet<Spot>>, tap: Callback<Spot>) -> Option<AnyView> {
    let mut places = Vec::new();
    for shape in &drawing.shapes {
        if let Shape::Fret { at, on, .. } = shape {
            if *on != (at.fret == 0) || at.fret > 4 { return None; }
            places.push((at.string, at.fret, shape.spot()?));
        }
    }
    if places.len() != 6 * 5 { return None; }

    let selected = RwSignal::new(1);
    let play = move |string, key| {
        selected.set(string);
        tap.run(key);
    };
    let places = StoredValue::new(places);
    let active = Memo::new(move |_| down.with(|lit| places.with_value(|places| {
        places.iter().find(|(_, _, key)| lit.contains(key)).map_or_else(|| selected.get(), |p| p.0)
    })));
    let y = |string: u8| 140 + 24 * (string as i32 - 1);
    let wire = move |string: u8| {
        let x = 329 - 97 * i32::from((string - 1).min(6 - string));
        let post = if string <= 3 { 111 } else { 289 };
        format!("M{x} {post}Q{} {} 454 {}", x + 40, y(string), y(string))
    };
    let wires = (1u8..=6).map(|string| {
        let d = format!("{}H1000", wire(string));
        let width = 1.7 + f32::from(string) * 0.48;
        view! {
            <g class="wire" class:lit=move || active.get()==string fill="none" stroke-linecap="round">
                <path d=d.clone() stroke="#4d2b19" stroke-width=width+1.4 transform="translate(0 1)"/>
                <path class="metal" d=d stroke="#fff2d8" stroke-width=width/>
            </g>
        }
    }).collect_view();
    let targets = places.with_value(|places| places.iter().map(|&(string, fret, key)| {
        let open = fret == 0;
        let x = if open { 390 } else { 464 + 134 * i32::from(fret - 1) };
        let w = if open { 74 } else { 134 };
        view! {
            <g class="place" class:open=open class:on=open class:down=move || down.with(|d| d.contains(&key))
                role="button" tabindex="0" aria-label=key.name()
                on:click=move |_| play(string, key)
                on:keydown=move |e| if matches!(e.key().as_str(), "Enter" | " ") {
                    e.prevent_default();
                    play(string, key);
                }>
                <rect x=x y=y(string)-12 width=w height="24" fill="transparent"/>
                {open.then(|| view! { <path d=wire(string) fill="none" stroke="transparent" stroke-width="22" stroke-linecap="round"/> })}
                {(!open).then(|| view! { <circle cx=x+67 cy=y(string) r="11"/> })}
            </g>
        }
    }).collect_view());
    let buttons = places.with_value(|places| places.iter().filter(|p| p.1 == 0).map(|&(string, _, key)| {
        let name = key.name();
        let note = name.rsplit(": ").next().unwrap();
        let label = format!("{string} · {note}");
        view! {
            <button class:lit=move || active.get()==string aria-label=name on:click=move |_| play(string, key)>
                {label}
            </button>
        }
    }).collect_view());
    Some(view! {
        <div class="six-strings">
            <svg viewBox="0 0 1000 390">
                <g inner_html=include_str!("headstock.svg")/>
                {wires}
                <g class="string-label" pointer-events="none">
                    <rect x="548" y="28" width="122" height="48" rx="12" stroke="var(--red)" stroke-width="3" fill="var(--white)"/>
                    <text x="609" y="60" text-anchor="middle" font-size="25" font-weight="700" fill="var(--red)">
                        {move || format!("Dây {}",active.get())}
                    </text>
                    <path d=move || format!("M562 76L504 {}m1-14-1 14 14-4",y(active.get())-3)
                        stroke="var(--red)" stroke-width="3" fill="none"/>
                </g>
                {targets}
            </svg>
            <div class="string-buttons">{buttons}</div>
        </div>
    }.into_any())
}

/// Follow the actual string positions so the wood never moves the playable frets.
fn fretboard(drawing: &Drawing) -> Option<impl IntoView + use<>> {
    if !drawing.is_instrument() || drawing.is_keyboard() || drawing.is_diagram() {
        return None;
    }
    let mut strings = drawing.shapes.iter().filter_map(|shape| match *shape {
        Shape::StaffLine { x1, x2, y, .. } => Some((x1, x2, y)),
        _ => None,
    });
    let (left, right, top) = strings.next()?;
    let (_, _, bottom) = strings.next_back()?;
    Some(view! {
        <rect x="0" y=top-8.0 width=left height=bottom-top+16.0 rx="5" fill="#efbd80"/>
        <rect x=left y=top-8.0 width=right-left height=bottom-top+16.0 fill="#593425"/>
    })
}

/// `drawing` with every unit `scale` pixels wide, or smaller where there is no room for it. The keys
/// `down` are shown pressed; one that is pressed goes to `tap`.
pub fn picture(drawing: &Drawing, scale: f64, down: Memo<BTreeSet<Spot>>, tap: Callback<Spot>) -> impl IntoView + use<> {
    let board = fretboard(drawing);
    let neck = board.is_some();
    view! {
        <svg class:neck=neck viewBox=format!("0 0 {} {}", drawing.width, drawing.height)
            style=format!("--w:{}px; --h:{}px", drawing.width * scale, drawing.height) class:piano=drawing.is_keyboard()
            class:diagram=drawing.is_diagram()>
            {board}
            {drawing.shapes.iter().map(|s| element(s, down, tap)).collect_view()}
        </svg>
    }
}

/// A short run, with a column shared by the note, its finger and the white key.
pub fn aligned(speaker: Speaker, place: Place, example: Example, run: Vec<(tapnotes_core::lesson::Pitch,u8)>, fingers: bool) -> impl IntoView {
    let n = run.len().max(7);
    let example = StoredValue::new(example);
    let lit = move |key: Spot| speaker.lit(place).iter().any(|l| l.1 == key);
    let notes = run.iter().enumerate().map(|(i,(p,finger))| {
        let x = 40 + i*80;
        let y = 120 - i*10;
        let played = Spot::piano(*p);
        let stem = if i<6 { x+12 } else { x-12 };
        let end = if i<6 { y-64 } else { y+64 };
        let label = finger.to_string();
        view! {
            <g class:highlight=move || lit(played)>
                {(i==0).then(|| view! { <path d="M18 120H62" stroke="currentColor" stroke-width="2"/> })}
                <ellipse cx=x cy=y rx="14" ry="9" transform=format!("rotate(-20 {x} {y})") fill="currentColor"/>
                <line x1=stem y1=y x2=stem y2=end stroke="currentColor" stroke-width="3"/>
                <path class="pointer" d=format!("M{x} {}v{}m-7 -6l7 7 7 -7",y+15,149-y)
                    stroke="currentColor" stroke-width="2" fill="none"/>
                {fingers.then(|| view! { <text x=x y="190" text-anchor="middle" font-size="24">{label}</text> })}
            </g>
        }
    }).collect_view();
    let key = |index: usize, black: bool| {
        let pitch = tapnotes_core::lesson::Pitch::from_diatonic(28+index as i32, i8::from(black));
        let id = Spot::piano(pitch);
        let label = if black { String::new() } else if fingers {
            run.get(index).map(|p| p.1.to_string()).unwrap_or_default()
        } else { pitch.name_vi().trim_end_matches(char::is_numeric).to_owned() };
        view! {
            <button class="note" class:black=black class:marked=fingers && !black && index<run.len()
                class:down=move || lit(id)
                aria-label=pitch.name_vi() style=format!("--pos:{index}") on:click=move |_| example.with_value(|e| speaker.key(place, e, 0, id))>{label}</button>
        }
    };
    view! {
        <div class="aligned" style=format!("--w:{}px", n*80+128)>
            <div class="muted">"Bấm từng phím để nghe. Phím đầu là Đô giữa."</div>
            <svg viewBox=format!("-64 -22 {} 228",n*80+128) aria-hidden="true">
                {(0..5).map(|i| view! { <line x1="-60" x2=n*80 y1=20+i*20 y2=20+i*20 class="staff-line" stroke-width="1.7"/> }).collect_view()}
                <path transform="translate(-59 -16) scale(1.08)" d="M20.281 103.367C1.281 92.292 18.381 68.296 37.381 79.371C58.281 92.292 44.981 116.287 24.081 114.442C3.181 112.596 -8.219 90.446 6.981 68.296C16.481 53.529 46.881 35.071 37.381 12.921C24.081 22.15 22.181 38.762 25.981 57.221L39.281 121.825C44.981 151.358 6.981 145.821 10.781 127.362C12.681 116.287 27.881 119.979 25.981 129.208C25.031 134.746 20.281 136.591 16.481 134.746C24.081 143.975 40.231 140.283 36.431 121.825L23.131 57.221C18.381 35.071 16.481 12.921 35.481 0C56.381 25.842 37.381 51.683 20.281 66.45C-6.319 88.6 6.981 110.75 24.081 111.673C44.981 112.596 48.781 86.754 29.781 85.831C20.281 84.908 12.681 94.137 21.231 101.89L20.281 103.367Z" fill="currentColor"/>
                {notes}
            </svg>
            <div class="manual">
                <div style=format!("--keys:{n};--share:{}",(n*80) as f64/(n*80+128) as f64)>
                    {(0..n).map(|j| key(j,false)).collect_view()}
                    {[0,1,3,4,5].map(|j| key(j,true)).collect_view()}
                </div>
            </div>
        </div>
    }
}
