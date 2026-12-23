mod canvas;
mod canvas_texture;
mod renderer;

use eframe::CreationContext;
use eframe::egui::{self, ImageSource};

use crate::canvas::Canvas;
use crate::canvas_texture::CanvasTexture;
use crate::renderer::Renderer;

fn main() -> eframe::Result {
    eframe::run_native(
        "XFAnimRS",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([640.0, 480.0]),
            ..Default::default()
        },
        Box::new(|cc| Ok(Box::new(XFAnimApp::new(cc)))),
    )
}

struct XFAnimApp {
    canvas: Canvas,
    canvas_texture: CanvasTexture,
}

impl eframe::App for XFAnimApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("XFAnimRS");
            ui.image(ImageSource::Texture(self.canvas_texture.texture));
            ui.input(|i| {
                if let Some(pos) = i.pointer.hover_pos() {
                    Renderer::draw_stroke(&mut self.canvas, pos).unwrap();
                    self.canvas_texture.update(&self.canvas);
                }
            })
        });
    }
}

impl XFAnimApp {
    pub fn new(cc: &CreationContext<'_>) -> XFAnimApp {
        let canvas = Canvas::create((640, 480)).unwrap();
        let canvas_texture = CanvasTexture::create(&cc.egui_ctx, &canvas);
        XFAnimApp {
            canvas,
            canvas_texture,
        }
    }
}
