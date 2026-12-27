mod app;
mod audio;
mod home;
mod icon;
mod lecture;
mod picture;
mod storage;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}
