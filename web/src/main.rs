mod app;
mod audio;
mod drawer;
mod library;
mod notes;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}
