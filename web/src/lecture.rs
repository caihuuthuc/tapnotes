//! A Lecture, one thought at a time.

use leptos::prelude::*;
use crate::icon::{self, icon};
use tapnotes_core::lecture::{Lecture, Passage, Section, keyboard_of};
use tapnotes_core::view::Drawing;
use crate::audio::{Place, Speaker};
use crate::picture::picture;

fn pictures(speaker: Speaker, place: Place, drawings: Vec<Drawing>) -> impl IntoView {
    let many = drawings.iter().filter(|d| d.is_keyboard()).count() > 1;
    let drawings = StoredValue::new(drawings);
    let shown = move |i: usize| {
        let down = Memo::new(move |_| {
            let held = speaker.held(place);
            // A tapped key is down where it was tapped; what is played, on the keyboard that fits it.
            let here = speaker.tapped(place).or_else(|| drawings.with_value(|d| keyboard_of(d, &held))) == Some(i);
            if here { held.keys } else { Default::default() }
        });
        drawings.with_value(|d| picture(speaker, place, i, &d[i], if many && d[i].is_keyboard() { 1.24 } else { 1.9 }, down))
    };
    view! { <div class="pictures">{(0..drawings.with_value(Vec::len)).map(shown).collect_view()}</div> }
}

fn passage(speaker: Speaker, place: Place, p: Passage, fingers: bool) -> impl IntoView {
    let example = if let Some(run) = p.white_run() {
        crate::picture::aligned(speaker, place, run, fingers).into_any()
    } else {
        let drawings = std::iter::once(p.staff()).chain(p.keyboards()).collect();
        pictures(speaker, place, drawings).into_any()
    };
    view! { <div class="example">{example}{speaker.button(place, p.sound())}</div> }
}

fn section(speaker: Speaker, i: usize, section: Section) -> impl IntoView {
    let place = Place::Section(i);
    let example = if let Some(scale) = section.scale {
        view! {
            {passage(speaker, place, scale, false)}
            <p class="tip"><strong>"Ghi nhớ"</strong>"Mi–Fa và Si–Đô là hai cặp phím trắng không có phím đen xen giữa."</p>
        }.into_any()
    } else if !section.comparison.is_empty() {
        let pairs = section.comparison.into_iter().zip(section.drawings).enumerate().map(|(j, ((title, text, sound), d))| {
            let at = Place::Example(j);
            view! {
                <div class="example">
                    <h3>{title}</h3><p>{text}</p>
                    {pictures(speaker, at, vec![d])}{speaker.button(at,sound)}
                </div>
            }
        }).collect_view();
        view! { <div class="pair">{pairs}</div> }.into_any()
    } else {
        view! {
            <div class="example">
                {pictures(speaker, place, section.drawings)}
                {section.sound.map(|s| speaker.button(place,s))}
            </div>
        }.into_any()
    };
    view! { <p>{section.text}</p>{example} }
}

fn guide(speaker: Speaker, passages: Vec<Passage>) -> impl IntoView {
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
                    <div class="label">{format!("Đoạn {} / {count} · {}", i+1,p.hand_name())}</div>
                    <p>{p.text}</p>
                    {passage(speaker, Place::Passage(i), p, true)}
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
    lecture: Lecture,
    number: String,
    next: Option<&'static str>,
    on_home: Callback<()>,
    on_finish: Callback<()>,
) -> impl IntoView {
    let speaker = Speaker::new();
    let at = RwSignal::new(0usize);
    let expanded = RwSignal::new(false);
    let go = move |i| {
        speaker.stop();
        expanded.set(false);
        at.set(i);
        window().scroll_to_with_x_and_y(0.0,0.0);
    };
    let labels = StoredValue::new(lecture.sections.iter().map(|s| s.title)
        .chain(["Hướng dẫn tập đàn","Tóm tắt"]).collect::<Vec<_>>());
    let total = labels.with_value(Vec::len);
    let links = labels.with_value(|items| items.iter().copied().enumerate().map(|(i,s)| view! {
        <button aria-current=move || if at.get()==i { "step" } else { "false" } on:click=move |_| go(i)>{s}</button>
    }).collect_view());
    let title = lecture.title;
    let lecture = StoredValue::new(lecture);
    let content = move || {
        let i = at.get();
        let heading = labels.with_value(|l| l[i]);
        let body = lecture.with_value(|l| {
            if let Some(s) = l.sections.get(i) {
                section(speaker,i,s.clone()).into_any()
            } else if i == total-2 {
                guide(speaker,l.guide.clone()).into_any()
            } else {
                view! {
                    <ul class="summary">{l.summary.into_iter().map(|text| view! { <li>{icon(icon::CHECK)}{text}</li> }).collect_view()}</ul>
                    {l.sections.iter().find(|s| s.scale.is_some()).map(|s| view! {
                        <div class="steps">
                            <h3>"Các bước của gam Đô trưởng"</h3>
                            {pictures(speaker,Place::Section(i),s.drawings.clone())}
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
            <div class="label">{format!("Mục {:02} / {total:02}",i+1)}</div>
            <h2>{heading}</h2>
            {body}
            {(i+1<total).then(|| view! {
                <button class="forward" on:click=move |_| go(i+1)>
                    {labels.with_value(|l| format!("Tiếp theo · {}",l[i+1]))}{icon(icon::ARROW)}
                </button>
            })}
        }
    };
    view! {
        <main class="page columns">
            <aside>
                <div class="label">{number}</div>
                <h1>{title}</h1>
                <button class="toggle" aria-expanded=move || expanded.get().to_string() on:click=move |_| expanded.update(|v| *v = !*v)>
                    <span>{icon(icon::LIST)}"Mục lục bài học"</span>
                    <span>{move || format!("{} / {total}", at.get()+1)}
                        {move || icon(if expanded.get() { icon::UP } else { icon::DOWN })}
                    </span>
                </button>
                <nav class="toc" class:expanded=move || expanded.get() aria-label="Trong bài này">
                    <div class="label">"Trong bài này"</div>
                    {links}
                </nav>
                <button class="catalog" on:click=move |_| on_home.run(())>{icon(icon::BACK)}"Giáo trình"</button>
            </aside>
            <article>{content}</article>
            {speaker.notice()}
        </main>
    }
}
