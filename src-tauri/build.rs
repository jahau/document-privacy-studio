fn main() {
    // Declaring the app's commands makes each one need an explicit permission
    // in capabilities/main.json (`allow-open-document`, ...).
    let manifest = tauri_build::AppManifest::new().commands(&[
        "open_document",
        "current_report",
        "save_report",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("failed to run tauri-build");
}
