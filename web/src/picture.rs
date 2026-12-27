//! Drawings of `tapnotes_core::view` as SVG.

use std::collections::BTreeSet;

use leptos::prelude::*;
use crate::audio::Speaker;
use tapnotes_core::lecture::{Example, Place, StringPlace};
use tapnotes_core::view::{Drawing, Spot, Shape};

/// A place on the neck, with what is seen of it and pressed as `children`.
fn place(key: Spot, on: bool, open: bool, down: Memo<BTreeSet<Spot>>, tap: Callback<Spot>, children: impl IntoView + 'static) -> impl IntoView {
    view! {
        <g class="place" class:on=on class:open=open class:down=move || down.with(|d| d.contains(&key))
            role="button" tabindex="0" aria-label=key.name()
            on:click=move |_| tap.run(key)
            on:keydown=move |e| if matches!(e.key().as_str(), "Enter" | " ") { e.prevent_default(); tap.run(key); }>
            {children}
        </g>
    }
}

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
            place(key, on, at.fret == 0, down, tap, view! {
                <rect x=x y=y width=w height=h fill="transparent"/>
                <circle cx=x + w / 2.0 cy=y + h / 2.0 r=w.min(h) * 0.46/>
            }).into_any()
        }
        &Shape::Mark { cx, cy, r } => view! { <circle class="mark" cx=cx cy=cy r=r /> }.into_any(),
        Shape::Text { x, y, size, text } => view! {
            <text x=*x y=*y font-size=*size text-anchor="middle" fill="currentColor">{text.clone()}</text>
        }
        .into_any(),
    }
}

/// The six open strings close up, with the head of the guitar. The strings and places lie on `headstock.svg`: its posts,
/// nut and frets are where the numbers here say.
pub fn six_strings(places: Vec<StringPlace>, down: Memo<BTreeSet<Spot>>, tap: Callback<Spot>) -> impl IntoView {
    let places = StoredValue::new(places);
    let sounding = Memo::new(move |_| down.with(|lit| places.with_value(|all| all.iter().find(|p| lit.contains(&p.spot)).map(|p| p.string))));
    // The arrow stays at the string that sounded last: every note ends a little before the next.
    let pointed = RwSignal::new(1);
    Effect::new(move |_| if let Some(string) = sounding.get() { pointed.set(string) });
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
            <g class="wire" class:lit=move || sounding.get()==Some(string) fill="none" stroke-linecap="round">
                <path d=d.clone() stroke="#4d2b19" stroke-width=width+1.4 transform="translate(0 1)"/>
                <path class="metal" d=d stroke="#fff2d8" stroke-width=width/>
            </g>
        }
    }).collect_view();
    let targets = places.with_value(|places| places.iter().map(|&StringPlace { string, fret, spot }| {
        let open = fret == 0;
        let (x, w) = if open { (390, 74) } else { (464 + 134 * i32::from(fret - 1), 134) };
        place(spot, open, open, down, tap, view! {
            <rect x=x y=y(string)-12 width=w height="24" fill="transparent"/>
            {open.then(|| view! { <path d=wire(string) fill="none" stroke="transparent" stroke-width="22" stroke-linecap="round"/> })}
            {(!open).then(|| view! { <circle cx=x+67 cy=y(string) r="11"/> })}
        })
    }).collect_view());
    let buttons = places.with_value(|places| places.iter().filter(|p| p.fret == 0).map(|&StringPlace { string, spot, .. }| view! {
        <button class:lit=move || pointed.get()==string aria-label=spot.name() on:click=move |_| tap.run(spot)>
            {format!("{string} · {}", spot.note())}
        </button>
    }).collect_view());
    view! {
        <div class="six-strings">
            <svg viewBox="0 0 1000 390">
                <g inner_html=include_str!("headstock.svg")/>
                {wires}
                <g class="string-label" pointer-events="none">
                    <rect x="548" y="28" width="122" height="48" rx="12" stroke="var(--red)" stroke-width="3" fill="var(--white)"/>
                    <text x="609" y="60" text-anchor="middle" font-size="25" font-weight="700" fill="var(--red)">
                        {move || format!("Dây {}",pointed.get())}
                    </text>
                    <path d=move || format!("M562 76L504 {}m1-14-1 14 14-4",y(pointed.get())-3)
                        stroke="var(--red)" stroke-width="3" fill="none"/>
                </g>
                {targets}
            </svg>
            <div class="string-buttons">{buttons}</div>
        </div>
    }
}

/// The wood of a neck around its strings: where it ends, and from where to where the nut and the frets cross it.
struct Wood {
    left: f64,
    right: f64,
    top: f64,
    bottom: f64,
}

impl Wood {
    fn of(drawing: &Drawing) -> Option<Wood> {
        const AROUND: f64 = 8.0;
        if !drawing.is_instrument() || drawing.is_keyboard() || drawing.is_diagram() {
            return None;
        }
        let mut wood = Wood { left: f64::MAX, right: 0.0, top: f64::MAX, bottom: 0.0 };
        for shape in &drawing.shapes {
            match *shape {
                Shape::StaffLine { x1, y, .. } => {
                    wood.left = wood.left.min(x1);
                    wood.top = wood.top.min(y - AROUND);
                    wood.bottom = wood.bottom.max(y + AROUND);
                }
                // The last fret ends the board.
                Shape::Line { x1, width, .. } => wood.right = wood.right.max(x1 + width / 2.0),
                _ => {}
            }
        }
        Some(wood)
    }

    fn view(&self) -> impl IntoView + use<> {
        let Wood { left, right, top, bottom } = *self;
        view! {
            <path d=format!("M{left} {top}H5Q0 {top} 0 {}V{}Q0 {bottom} 5 {bottom}H{left}Z", top + 5.0, bottom - 5.0) fill="#efbd80"/>
            <rect x=left y=top width=right-left height=bottom-top fill="#593425"/>
        }
    }

    /// `shape`, across all of the wood if it is the nut or a fret.
    fn across(&self, shape: &Shape) -> Shape {
        match *shape {
            Shape::Line { x1, x2, width, .. } => Shape::Line { x1, y1: self.top, x2, y2: self.bottom, width },
            _ => shape.clone(),
        }
    }
}

/// `drawing` with every unit `scale` pixels wide, or smaller where there is no room for it. The keys
/// `down` are shown pressed; one that is pressed goes to `tap`.
pub fn picture(drawing: &Drawing, scale: f64, down: Memo<BTreeSet<Spot>>, tap: Callback<Spot>) -> impl IntoView + use<> {
    let wood = Wood::of(drawing);
    let shape = |s: &Shape| element(&wood.as_ref().map_or_else(|| s.clone(), |w| w.across(s)), down, tap);
    view! {
        <svg class:neck=wood.is_some() viewBox=format!("0 0 {} {}", drawing.width, drawing.height)
            style=format!("--w:{}px; --h:{}px", drawing.width * scale, drawing.height) class:piano=drawing.is_keyboard()
            class:diagram=drawing.is_diagram()>
            {wood.as_ref().map(Wood::view)}
            {drawing.shapes.iter().map(shape).collect_view()}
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
