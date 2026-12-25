fn main() {
    // The icon of the exe, its window and the tray.
    embed_resource::compile("cheatsheet.rc", embed_resource::NONE).manifest_optional().unwrap();
}
