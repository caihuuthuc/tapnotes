//! A Lecture, one thought at a time.

use leptos::prelude::*;
use crate::icon::{self, icon};
use tapnotes_core::lecture::{Example, Instrument, Lecture, Passage, Place, Section};
use crate::audio::Speaker;
use crate::picture::picture;

fn pictures(speaker: Speaker, place: Place, example: Example) -> impl IntoView {
    let many = example.drawings().iter().filter(|d| d.is_instrument()).count() > 1;
    let count = example.drawings().len();
    let staves = example.drawings().iter().take_while(|d| !d.is_instrument()).count();
    let instruments = &example.drawings()[staves..];
    let take_turns = instruments.iter().any(|d| !d.is_instrument());
    let one_staff_to_many = staves == 1 && instruments.len() > 1;
    // The staves and what plays them, on a wide screen.
    let side_by_side = staves > 0 && !instruments.is_empty() && !take_turns && !one_staff_to_many;
    let six_strings = StoredValue::new(example.open_strings());
    let example = StoredValue::new(example);
    let shown = move |i: usize| {
        let down = Memo::new(move |_| speaker.lit(place).into_iter().filter(|l| l.0 == i).map(|l| l.1).collect());
        let tap = Callback::new(move |key| example.with_value(|e| speaker.key(place, e, i, key)));
        example.with_value(|e| {
            let drawing = &e.drawings()[i];
            if let Some(places) = six_strings.get_value() {
                return crate::picture::six_strings(places, down, tap).into_any();
            }
            let scale = match (many, drawing.is_keyboard()) {
                (true, true) => 1.24,
                (true, false) if drawing.is_instrument() => 1.6,
                _ => 1.9,
            };
            picture(drawing, scale, down, tap).into_any()
        })
    };
    view! {
        <div class="pictures" class:apart=side_by_side class:long={staves > 2} style=format!("--rows:{}", if staves > 2 { staves.div_ceil(2) } else { staves })>
            <div>{(0..staves).map(shown).collect_view()}</div>
            <div>{(staves..count).map(shown).collect_view()}</div>
        </div>
    }
}

fn passage(speaker: Speaker, place: Place, p: Passage, fingers: bool, tab: bool) -> impl IntoView {
    let example = p.with_tab().filter(|_| tab).unwrap_or_else(|| p.example());
    let shown = if let Some(run) = p.white_run() {
        crate::picture::aligned(speaker, place, example.clone(), run, fingers).into_any()
    } else {
        pictures(speaker, place, example.clone()).into_any()
    };
    view! { <div class="example">{shown}{speaker.button(place, example)}</div> }
}

fn section(speaker: Speaker, i: usize, section: Section) -> impl IntoView {
    let place = Place::Section(i);
    let example = if let Some(scale) = section.scale {
        view! {
            {passage(speaker, place, scale, false, false)}
            <p class="tip"><strong>"Ghi nhớ"</strong>"Mi–Fa và Si–Đô là hai cặp phím trắng không có phím đen xen giữa."</p>
        }.into_any()
    } else if !section.comparison.is_empty() {
        let pairs = section.comparison.into_iter().enumerate().map(|(j, (title, text, example))| {
            let at = Place::Example(j);
            view! {
                <div class="example">
                    <h3>{title}</h3><p>{text}</p>
                    {pictures(speaker, at, example.clone())}{speaker.button(at, example)}
                </div>
            }
        }).collect_view();
        view! { <div class="pair">{pairs}</div> }.into_any()
    } else {
        view! {
            <div class="example">
                {pictures(speaker, place, section.example.clone())}
                {speaker.button(place, section.example)}
            </div>
        }.into_any()
    };
    view! { <p>{section.text}</p>{example} }
}

/// `tab` is whether the learner asked for it, as long as the Lecture is open.
fn guide(speaker: Speaker, passages: Vec<Passage>, tab: RwSignal<bool>) -> impl IntoView {
    let count = passages.len();
    let passages = StoredValue::new(passages);
    let at = RwSignal::new(0);
    let go = move |to: usize| {
        speaker.stop();
        at.set(to);
    };
    view! {
        <div class="guide">
            {move || {
                let i = at.get();
                let p = passages.with_value(|p| p[i].clone());
                view! {
                    <div class="label">{format!("Đoạn {} / {count} · {}", i+1,p.how())}</div>
                    <p>{p.text()}</p>
                    {p.with_tab().map(|_| view! {
                        <button class="tab" aria-pressed=move || tab.get().to_string() on:click=move |_| tab.update(|t| *t = !*t)>
                            {move || if tab.get() { "Ẩn tab" } else { "Xem kèm tab" }}
                        </button>
                    })}
                    {move || passage(speaker, Place::Passage(i), p.clone(), true, tab.get())}
                }
            }}
            <div class="row">
                <button disabled=move || at.get()==0 on:click=move |_| go(at.get_untracked()-1)>{icon(icon::BACK)}"Đoạn trước"</button>
                <button class="primary" disabled=move || at.get()+1==count on:click=move |_| go(at.get_untracked()+1)>"Đoạn sau"{icon(icon::NEXT)}</button>
            </div>
        </div>
    }
}

#[component]
pub fn LectureView(
    instrument: Instrument,
    lecture: Lecture,
    number: String,
    next: Option<&'static str>,
    volume: RwSignal<f32>,
    on_home: Callback<()>,
    on_finish: Callback<()>,
) -> impl IntoView {
    let speaker = Speaker::new(volume);
    let at = RwSignal::new(0usize);
    let expanded = RwSignal::new(false);
    let tab = RwSignal::new(false);
    let go = move |i| {
        speaker.stop();
        expanded.set(false);
        at.set(i);
        window().scroll_to_with_x_and_y(0.0,0.0);
    };
    let labels = StoredValue::new(lecture.sections.iter().map(|s| s.title)
        .chain([instrument.guide_title(),"Tóm tắt"]).collect::<Vec<_>>());
    let total = labels.with_value(Vec::len);
    let links = labels.with_value(|items| items.iter().copied().enumerate().map(|(i,s)| view! {
        <button aria-current=move || if at.get()==i { "step" } else { "false" } class:past=move || { at.get() > i } on:click=move |_| go(i)>
            <span>{move || (at.get()>i).then(|| icon(icon::CHECK))}</span>{s}
        </button>
    }).collect_view());
    let title = lecture.title;
    let part = lecture.part;
    let lecture = StoredValue::new(lecture);
    let content = move || {
        let i = at.get();
        let heading = labels.with_value(|l| l[i]);
        let body = lecture.with_value(|l| {
            if let Some(s) = l.sections.get(i) {
                section(speaker,i,s.clone()).into_any()
            } else if i == total-2 {
                guide(speaker,l.guide.clone(),tab).into_any()
            } else {
                view! {
                    <ul class="summary">{l.summary.into_iter().map(|text| view! { <li>{icon(icon::CHECK)}{text}</li> }).collect_view()}</ul>
                    {l.sections.iter().find(|s| s.scale.is_some()).map(|s| view! {
                        <div class="steps">
                            <h3>"Các bước của gam Đô trưởng"</h3>
                            {pictures(speaker,Place::Section(i),s.example.clone())}
                            <p>"1 là một cung, ½ là nửa cung."</p>
                        </div>
                    })}
                    <div class="row">
                        <button on:click=move |_| go(total-2)>{icon(icon::BACK)}"Tập đàn lại"</button>
                        <button class="primary" on:click=move |_| on_finish.run(())>
                            {if next.is_some() { "Xong bài, sang bài tiếp" } else { "Đã học xong" }}{icon(icon::ARROW)}
                        </button>
                    </div>
                }.into_any()
            }
        });
        view! {
            <div class="label">{format!("{number} · {heading}")}</div>
            <h1>{title}</h1>
            {body}
            {(i+1<total).then(|| view! {
                <div class="navigation">
                    <button class="back" on:click=move |_| if i == 0 { on_home.run(()) } else { go(i-1) }>
                        {icon(icon::BACK)}"Quay lại"
                    </button>
                    <button class="forward" on:click=move |_| go(i+1)>"Tiếp theo"{icon(icon::ARROW)}</button>
                </div>
            })}
        }
    };
    view! {
        <main class="page columns">
            <aside>
                <button class="catalog" on:click=move |_| on_home.run(())>{icon(icon::BACK)}"Mục lục"</button>
                <h2>{part.to_string()}</h2>
                <button class="toggle" aria-expanded=move || expanded.get().to_string() on:click=move |_| expanded.update(|v| *v = !*v)>
                    <span>{icon(icon::LIST)}"Mục lục bài học"</span>
                    <span>{move || format!("{} / {total}", at.get()+1)}
                        {move || icon(if expanded.get() { icon::UP } else { icon::DOWN })}
                    </span>
                </button>
                <nav class="toc" class:expanded=move || expanded.get() aria-label="Trong bài này">
                    {links}
                </nav>
            </aside>
            <article>{content}</article>
            {speaker.notice()}
        </main>
    }
}
