//! The slide-out panel: tempo and lessons.

use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen_futures::JsFuture;
use web_sys::HtmlInputElement;

use crate::app::State;
use crate::audio;
use crate::library;
use crate::timing::{Source, choose_latency};

const SAVE_FAILED: &str = "Không lưu được bài trên máy này";

#[component]
pub fn Drawer(state: State, on_calibrate: Callback<()>) -> impl IntoView {
    let State { library, lesson_name, lesson, bpm, drawer_open, manual_ms } = state;
    let error = RwSignal::new(None::<String>);

    let save = move || {
        let stored = library.with_untracked(|l| l.to_stored());
        if !library::set("tapnotes.lessons", &stored) {
            error.set(Some(SAVE_FAILED.to_string()));
        }
    };

    // Another tab may have changed the lessons: start from what is stored, not from our copy.
    let reload = move || {
        if let Some(stored) = library::get("tapnotes.lessons") {
            library.set(library::Library::load(Some(&stored)));
        }
    };

    let step = move |up| bpm.update(|b| *b = library::step_bpm(*b, up));
    let typed = move |ev| {
        let input = event_target::<HtmlInputElement>(&ev);
        if let Some(v) = library::parse_bpm(&input.value()) {
            bpm.set(v);
        }
        input.set_value(&bpm.get_untracked().to_string());
    };

    let pick = move |name: String| {
        if let Some(tempo) = library.with_untracked(|l| l.find(&name).map(|l| l.tempo)) {
            lesson_name.set(name);
            bpm.set(tempo as u32);
            drawer_open.set(false);
        }
    };
    let delete = move |name: String| {
        let ask = format!("Xoá bài \"{name}\"?");
        if window().confirm_with_message(&ask).unwrap_or(false) {
            error.set(None);
            reload();
            library.update(|l| l.remove(&name));
            save();
        }
    };
    let add = move |ev| {
        let input = event_target::<HtmlInputElement>(&ev);
        let Some(file) = input.files().and_then(|f| f.get(0)) else { return };
        // So that picking the same file again fires `change` again.
        input.set_value("");
        spawn_local(async move {
            let Some(text) = JsFuture::from(file.text()).await.ok().and_then(|t| t.as_string())
            else {
                error.set(Some("Không đọc được file".to_string()));
                return;
            };
            error.set(None);
            reload();
            match library.try_update(|l| l.import(&text)) {
                Some(Ok(_)) => save(),
                Some(Err(e)) => error.set(Some(e.to_string())),
                None => {}
            }
        });
    };

    let delay = move || {
        // The browser's figure is not reactive, so read it again each time the drawer opens.
        drawer_open.track();
        if let Some(ms) = manual_ms.get() {
            return format!("{ms} ms (hiệu chỉnh tay)");
        }
        let Some((output, base)) = audio::context_latency() else {
            return "tự động, đo khi chạy".to_string();
        };
        let auto = choose_latency(None, output, base);
        match auto.source {
            Source::Unknown => "chưa hiệu chỉnh".to_string(),
            _ => format!("{} ms, tự động (ước lượng)", auto.ms.round()),
        }
    };
    let reset = move |_| {
        library::set("tapnotes.latency_ms", "");
        manual_ms.set(None);
    };

    let row = move |name: String, deletable: bool| {
        let (current, picked, deleted) = (name.clone(), name.clone(), name.clone());
        view! {
            <li class:on=move || lesson.with(|l| l.name == current)>
                <button class="pick" on:click=move |_| pick(picked.clone())>{name}</button>
                {deletable.then(|| view! {
                    <button class="delete" on:click=move |_| delete(deleted.clone())>"Xoá"</button>
                })}
            </li>
        }
    };
    let rows = move || {
        library.with(|l| {
            let builtins = l.builtins.iter().map(|x| (x.name.clone(), false));
            let imported = l.imported.iter().map(|x| (x.name.clone(), true));
            builtins.chain(imported).map(|(n, d)| row(n, d)).collect_view()
        })
    };

    view! {
        <div class="scrim" hidden=move || !drawer_open.get() on:click=move |_| drawer_open.set(false)></div>
        <aside class="drawer" class:open=move || drawer_open.get() inert=move || !drawer_open.get()>
            <div class="row">
                <span class="label">"BPM"</span>
                <button class="step" aria-label="Giảm nhịp độ" on:click=move |_| step(false)>"−"</button>
                <input class="value" inputmode="numeric" aria-label="Nhịp độ"
                    prop:value=move || bpm.get().to_string() on:change=typed />
                <button class="step" aria-label="Tăng nhịp độ" on:click=move |_| step(true)>"+"</button>
            </div>
            <p>"Độ trễ: " {delay}</p>
            <div class="row">
                <button class="step" on:click=move |_| on_calibrate.run(())>"Hiệu chỉnh tay"</button>
                <button class="step" on:click=reset>"Đặt lại"</button>
            </div>
            <ul class="lessons">{rows}</ul>
            <label class="add">
                "Thêm bài"
                // No `accept`: iOS greys out every file for an extension it does not know.
                <input type="file" on:change=add />
            </label>
            {move || error.get().map(|e| view! { <p class="error" role="alert">{e}</p> })}
        </aside>
    }
}
