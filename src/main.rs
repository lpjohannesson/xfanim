mod canvas;
mod canvas_texture;
mod renderer;

use eframe::CreationContext;
use eframe::egui::{self, Image, ImageSource, PointerButton, Pos2, Rect};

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
            ui.input(|i| {
                if i.pointer.button_released(PointerButton::Primary) {
                    Renderer::clear(&mut self.canvas).unwrap();
                    self.canvas_texture.update(&self.canvas);
                } else if i.pointer.button_down(PointerButton::Primary)
                    && let Some(pos) = i.pointer.interact_pos()
                {
                    Renderer::draw_stroke(&mut self.canvas, pos).unwrap();
                    self.canvas_texture.update(&self.canvas);
                }
            });
            ui.place(
                Rect::from_points(&[Pos2::new(0.0, 0.0), Pos2::new(640.0, 480.0)]),
                Image::new(ImageSource::Texture(self.canvas_texture.texture)),
            );
            ui.heading("XFAnimRS");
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
