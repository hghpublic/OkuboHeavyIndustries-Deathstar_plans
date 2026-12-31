#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([640.0, 400.0])
            .with_min_inner_size([384.0, 240.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Deathstar Plans",
        options,
        Box::new(|_creation_context| Ok(Box::new(deathstar_plans::DeathstarPlansApp::default()))),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {}
