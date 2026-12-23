fn main() {
    // Only our own Rust code calls the plugin, so no commands are exposed.
    tauri_plugin::Builder::new(&[]).android_path("android").build();
}
