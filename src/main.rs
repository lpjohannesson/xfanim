mod canvas;
mod canvas_texture;
mod renderer;
mod scene;
mod shape_operator;
mod tracer;

use std::error::Error;

use eframe::CreationContext;
use eframe::egui::{self, Image, ImageSource, PointerButton, Pos2, Rect, containers::Window};
use linesweeper::BinaryOp;

use crate::canvas::Canvas;
use crate::canvas_texture::CanvasTexture;
use crate::renderer::Renderer;
use crate::scene::{FilledShape, Scene};
use crate::shape_operator::ShapeOperator;
use crate::tracer::Tracer;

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
    stroke_canvas: Canvas,
    stroke_canvas_texture: CanvasTexture,
    render_canvas: Canvas,
    render_canvas_texture: CanvasTexture,
    scene: Scene,
    selected_color: u32,
}

impl eframe::App for XFAnimApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.place(
                Rect::from_points(&[Pos2::new(0.0, 0.0), Pos2::new(640.0, 480.0)]),
                Image::new(ImageSource::Texture(self.render_canvas_texture.texture)),
            );
            let draw_panel = ui.place(
                Rect::from_points(&[Pos2::new(0.0, 0.0), Pos2::new(640.0, 480.0)]),
                Image::new(ImageSource::Texture(self.stroke_canvas_texture.texture)),
            );
            ui.input(|i| {
                if !draw_panel.contains_pointer() {
                    return;
                }
                if i.pointer.button_released(PointerButton::Primary) {
                    self.apply_stroke().unwrap();
                } else if i.pointer.button_down(PointerButton::Primary)
                    && let Some(pos) = i.pointer.interact_pos()
                {
                    Renderer::draw_stroke(&mut self.stroke_canvas, pos).unwrap();
                    self.stroke_canvas_texture.update(&self.stroke_canvas);
                }
            });
            ui.heading("XFAnimRS");
            Window::new("Palette").show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    for shape in self.scene.shapes.iter_mut() {
                        ui.color_edit_button_rgba_premultiplied(&mut shape.color);
                    }
                });
                if ui.button("Add color").clicked() {
                    self.scene.shapes.push(FilledShape::create());
                }
            });
        });
    }
}

impl XFAnimApp {
    pub fn new(cc: &CreationContext<'_>) -> XFAnimApp {
        let size = (640, 480);

        let stroke_canvas = Canvas::create(size).unwrap();
        let stroke_canvas_texture = CanvasTexture::create(&cc.egui_ctx, &stroke_canvas);

        let render_canvas = Canvas::create(size).unwrap();
        let render_canvas_texture = CanvasTexture::create(&cc.egui_ctx, &render_canvas);

        let scene = Scene::create();
        XFAnimApp {
            stroke_canvas,
            stroke_canvas_texture,
            scene,
            render_canvas,
            render_canvas_texture,
            selected_color: 0,
        }
    }

    fn apply_stroke(&mut self) -> Result<(), Box<dyn Error>> {
        let shape = &mut self.scene.shapes[0];
        shape.shape = ShapeOperator::apply_op(
            &shape.shape,
            &Tracer::trace_stroke(&self.stroke_canvas)?,
            BinaryOp::Union,
        )?;

        Renderer::clear(&mut self.stroke_canvas)?;
        self.stroke_canvas_texture.update(&self.stroke_canvas);

        Renderer::render_scene(&self.scene, &mut self.render_canvas)?;
        self.render_canvas_texture.update(&self.render_canvas);

        Ok(())
    }
}
