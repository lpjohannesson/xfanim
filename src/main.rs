mod canvas;
mod canvas_texture;
mod renderer;
mod scene {
    pub mod node;
    pub mod scene;
}
mod shape_operator;
mod tracer;

use std::error::Error;

use eframe::CreationContext;
use eframe::egui::{self, Image, ImageSource, PointerButton, Pos2, Rect, containers::Window};
use eframe::egui::{Button, Label, Ui};
use egui_ltreeview::{Action, NodeConfig, TreeView, TreeViewBuilder};
use kurbo::BezPath;
use linesweeper::BinaryOp;
use uuid::Uuid;

use crate::canvas::Canvas;
use crate::canvas_texture::CanvasTexture;
use crate::renderer::Renderer;
use crate::scene::node::Node;
use crate::scene::scene::{FilledShape, Scene};
use crate::shape_operator::ShapeOperator;
use crate::tracer::Tracer;

fn main() -> eframe::Result {
    let size = (1280, 720);
    eframe::run_native(
        "XFAnimRS",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([size.0 as f32, size.1 as f32]),
            ..Default::default()
        },
        Box::new(|cc| Ok(Box::new(XFAnimApp::new(cc, size)))),
    )
}

struct XFAnimApp<'a> {
    stroke_canvas: Canvas,
    stroke_canvas_texture: CanvasTexture,
    render_canvas: Canvas,
    render_canvas_texture: CanvasTexture,
    scene: Scene<'a>,
    selected_color: usize,
    last_pen_pos: Option<Pos2>,
    erasing: bool,
    drawing_behind: bool,
}

impl<'a> eframe::App for XFAnimApp<'a> {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let mut update_scene = false;

        let window_size = ui.available_size();
        let window_size = (window_size.x as usize, window_size.y as usize);

        if window_size != self.render_canvas.size {
            self.render_canvas = Canvas::create(window_size).unwrap();
            self.render_canvas_texture = CanvasTexture::create(ui.ctx(), &self.render_canvas);

            self.stroke_canvas = Canvas::create(window_size).unwrap();
            self.stroke_canvas_texture = CanvasTexture::create(ui.ctx(), &self.stroke_canvas);

            update_scene = true;
        }

        let window_rect = Rect::from_points(&[
            Pos2::new(0.0, 0.0),
            Pos2::new(window_size.0 as f32, window_size.1 as f32),
        ]);

        egui::CentralPanel::default().show(ui, |ui| {
            ui.place(
                window_rect,
                Image::new(ImageSource::Texture(self.render_canvas_texture.texture)),
            );
            let draw_panel = ui.place(
                window_rect,
                Image::new(ImageSource::Texture(self.stroke_canvas_texture.texture)),
            );
            ui.input(|i| {
                if !draw_panel.contains_pointer() {
                    return;
                }

                if self.last_pen_pos == None {
                    if i.pointer.button_pressed(PointerButton::Primary) {
                        self.last_pen_pos = i.pointer.interact_pos();
                    } else {
                        return;
                    }
                }

                if i.pointer.button_released(PointerButton::Primary) {
                    self.apply_stroke(self.erasing, self.drawing_behind)
                        .unwrap();
                    update_scene = true;
                } else if i.pointer.button_down(PointerButton::Primary)
                    && let Some(pos) = i.pointer.interact_pos()
                    && let Some(last_pos) = self.last_pen_pos
                {
                    Renderer::draw_stroke(&mut self.stroke_canvas, pos, last_pos).unwrap();
                    self.stroke_canvas_texture.update(&self.stroke_canvas);

                    self.last_pen_pos = Some(pos);
                }
            });
            ui.heading("XFAnimRS");
            Window::new("Palette").show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    for (i, shape) in self.scene.shapes.iter_mut().enumerate() {
                        ui.vertical(|ui| {
                            if ui
                                .color_edit_button_rgba_premultiplied(&mut shape.color)
                                .changed()
                            {
                                update_scene = true;
                            }
                            if ui
                                .add(Button::new("Select").selected(i == self.selected_color))
                                .clicked()
                            {
                                self.selected_color = i;
                            }
                        });
                    }
                });
                if ui.button("Add color").clicked() {
                    self.scene.shapes.push(FilledShape::create());
                }
            });

            Window::new("Tools").show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    if ui.button("Clear").clicked() {
                        for shape in self.scene.shapes.iter_mut() {
                            shape.shape = BezPath::new();
                        }
                        update_scene = true;
                    }
                    if ui
                        .add(Button::new("Erase").selected(self.erasing))
                        .clicked()
                    {
                        self.erasing = !self.erasing;
                    }
                    if ui
                        .add(Button::new("Draw behind").selected(self.drawing_behind))
                        .clicked()
                    {
                        self.drawing_behind = !self.drawing_behind;
                    }
                });
            });

            Window::new("Scene").show(ui.ctx(), |ui| {
                for action in TreeView::new(ui.make_persistent_id("Scene tree"))
                    .show(ui, |builder| {
                        Self::show_node_ui(&self.scene.root_node, builder);
                    })
                    .1
                {
                    match action {
                        Action::SetSelected(nodes) => {}
                        _ => {}
                    }
                }
            });
        });

        if update_scene {
            Renderer::render_scene(&self.scene, &mut self.render_canvas).unwrap();
            self.render_canvas_texture.update(&self.render_canvas);
        }
    }
}

impl<'a> NodeConfig<Uuid> for &Node {
    fn id(&self) -> &Uuid {
        &self.id
    }
    fn is_dir(&self) -> bool {
        true
    }
    fn default_open(&self) -> bool {
        true
    }
    fn label(&mut self, ui: &mut Ui) {
        ui.add(Label::new(&self.name).selectable(false));
    }
}

impl XFAnimApp<'_> {
    pub fn new<'a>(cc: &CreationContext<'_>, size: (usize, usize)) -> XFAnimApp<'a> {
        let stroke_canvas = Canvas::create(size).unwrap();
        let stroke_canvas_texture = CanvasTexture::create(&cc.egui_ctx, &stroke_canvas);

        let mut render_canvas = Canvas::create(size).unwrap();
        let mut render_canvas_texture = CanvasTexture::create(&cc.egui_ctx, &render_canvas);

        let scene = Scene::create();
        Renderer::render_scene(&scene, &mut render_canvas).unwrap();
        render_canvas_texture.update(&render_canvas);

        XFAnimApp {
            stroke_canvas,
            stroke_canvas_texture,
            scene,
            render_canvas,
            render_canvas_texture,
            selected_color: 0,
            last_pen_pos: None,
            erasing: false,
            drawing_behind: false,
        }
    }
}

impl<'a> XFAnimApp<'a> {
    fn show_node_ui(node: &Node, builder: &mut TreeViewBuilder<Uuid>) {
        builder.node(node);
        builder.close_dir_in(node.children.len());
        for child in node.children.iter() {
            Self::show_node_ui(child, builder);
        }
    }

    fn end_apply_stroke(&mut self) -> Result<(), Box<dyn Error>> {
        Renderer::clear(&mut self.stroke_canvas)?;
        self.stroke_canvas_texture.update(&self.stroke_canvas);
        self.last_pen_pos = None;
        Ok(())
    }

    fn apply_stroke(&mut self, erasing: bool, drawing_behind: bool) -> Result<(), Box<dyn Error>> {
        let mut stroke_shape = Tracer::trace_stroke(&self.stroke_canvas)?;

        if erasing {
            for other_shape in self.scene.shapes.iter_mut() {
                other_shape.shape = ShapeOperator::apply_op(
                    &other_shape.shape,
                    &stroke_shape,
                    BinaryOp::Difference,
                )?;
            }
            self.end_apply_stroke()?;
            return Ok(());
        }

        if drawing_behind {
            for other_shape in self.scene.shapes.iter() {
                stroke_shape = ShapeOperator::apply_op(
                    &stroke_shape,
                    &other_shape.shape,
                    BinaryOp::Difference,
                )?;
            }
        } else {
            for other_shape in self.scene.shapes.iter_mut() {
                other_shape.shape = ShapeOperator::apply_op(
                    &other_shape.shape,
                    &stroke_shape,
                    BinaryOp::Difference,
                )?;
            }
        }

        let shape = &mut self.scene.shapes[self.selected_color];
        shape.shape = ShapeOperator::apply_op(&shape.shape, &stroke_shape, BinaryOp::Union)?;
        self.end_apply_stroke()?;

        Ok(())
    }
}
