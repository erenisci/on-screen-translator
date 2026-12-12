fn main() {
    // app.manifest declares per-monitor DPI awareness at process start
    // (ADR-0004 depends on physical pixels being what Windows hands us).
    let windows = tauri_build::WindowsAttributes::new().app_manifest(include_str!("app.manifest"));
    tauri_build::try_build(tauri_build::Attributes::new().windows_attributes(windows))
        .expect("failed to run tauri-build");
}
