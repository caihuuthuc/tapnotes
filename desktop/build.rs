fn main() {
    // Puts the app icon into tapnotes.exe.
    embed_resource::compile("tapnotes.rc", embed_resource::NONE).manifest_optional().unwrap();
}
