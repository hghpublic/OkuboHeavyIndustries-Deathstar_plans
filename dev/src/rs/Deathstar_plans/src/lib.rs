#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;
#[cfg(target_arch = "wasm32")]
use web_time::Instant;

pub mod animation;
pub mod assets;
pub mod deathstar;
pub mod display;
pub mod renderer;

use animation::Animation;
use display::{DISPLAY_HEIGHT, DISPLAY_WIDTH, DisplayBuffer};

pub struct DeathstarPlansApp {
    animation: Animation,
    display: DisplayBuffer,
    started_at: Instant,
    texture: Option<eframe::egui::TextureHandle>,
    uploaded_revision: Option<u64>,
    wireframe: bool,
}

impl Default for DeathstarPlansApp {
    fn default() -> Self {
        let mut display = DisplayBuffer::default();
        display.enable_vector_capture();
        Self {
            animation: Animation::new(),
            display,
            started_at: Instant::now(),
            texture: None,
            uploaded_revision: None,
            wireframe: true,
        }
    }
}

impl eframe::App for DeathstarPlansApp {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        let repaint_after = self
            .animation
            .update(self.started_at.elapsed(), &mut self.display);
        ui.ctx().request_repaint_after(repaint_after);

        if self.uploaded_revision != Some(self.display.revision()) {
            let image = self.display.to_color_image();
            if let Some(texture) = &mut self.texture {
                texture.set(image, eframe::egui::TextureOptions::NEAREST);
            } else {
                self.texture = Some(ui.ctx().load_texture(
                    "deathstar-display",
                    image,
                    eframe::egui::TextureOptions::NEAREST,
                ));
            }
            self.uploaded_revision = Some(self.display.revision());
        }

        eframe::egui::CentralPanel::default().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.heading("Deathstar Plans");
                ui.checkbox(&mut self.wireframe, "Smooth wireframe");
                ui.add_space(12.0);

                let available = ui.available_size();
                let commands = self.display.vector_commands().filter(|_| self.wireframe);
                let fit_scale =
                    (available.x / DISPLAY_WIDTH as f32).min(available.y / DISPLAY_HEIGHT as f32);
                let scale = if commands.is_some() {
                    fit_scale.max(0.01)
                } else {
                    fit_scale.floor().max(1.0)
                };
                let size =
                    eframe::egui::vec2(DISPLAY_WIDTH as f32 * scale, DISPLAY_HEIGHT as f32 * scale);

                if let Some(commands) = commands {
                    let (rect, _) = ui.allocate_exact_size(size, eframe::egui::Sense::hover());
                    renderer::paint_wireframe(ui.painter(), rect, scale, commands);
                } else if let Some(texture) = &self.texture {
                    ui.add(
                        eframe::egui::Image::new(texture)
                            .fit_to_exact_size(size)
                            .texture_options(eframe::egui::TextureOptions::NEAREST),
                    );
                }
            });
        });
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::prelude::*;

    use super::DeathstarPlansApp;

    #[wasm_bindgen]
    pub struct WebApp {
        runner: eframe::WebRunner,
    }

    #[wasm_bindgen]
    impl WebApp {
        #[wasm_bindgen(constructor)]
        pub fn new() -> Self {
            Self {
                runner: eframe::WebRunner::new(),
            }
        }

        pub async fn start(&self, canvas: web_sys::HtmlCanvasElement) -> Result<(), JsValue> {
            self.runner
                .start(
                    canvas,
                    eframe::WebOptions::default(),
                    Box::new(|_| Ok(Box::new(DeathstarPlansApp::default()))),
                )
                .await
        }
    }
}
