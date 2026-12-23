mod app;
mod audio;
mod drawer;
mod home;
mod levels;
mod library;
mod notes;
mod reading;
mod results;
mod theory;
mod timing;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}
