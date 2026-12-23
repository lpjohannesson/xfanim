use std::{error::Error, f64::consts::PI};

use cairo::{Antialias, Context, Format, ImageSurface, Operator};
use eframe::egui;
use kurbo::PathEl;

use crate::{canvas::Canvas, scene::Scene};

pub struct Renderer {}

impl Renderer {
    fn create_cr(canvas: &mut Canvas) -> Result<Context, Box<dyn Error>> {
        unsafe {
            let surface = ImageSurface::create_for_data_unsafe(
                canvas.image_data.as_mut_ptr(),
                Format::ARgb32,
                canvas.size.0 as i32,
                canvas.size.1 as i32,
                canvas.size.0 as i32 * 4,
            )?;

            Ok(Context::new(&surface)?)
        }
    }

    pub fn draw_stroke(canvas: &mut Canvas, pos: egui::Pos2) -> Result<(), Box<dyn Error>> {
        let cr = Renderer::create_cr(canvas)?;
        cr.set_operator(Operator::Source);
        cr.set_antialias(Antialias::None);

        cr.set_source_rgba(1.0, 1.0, 1.0, 1.0);
        cr.arc(pos.x as f64, pos.y as f64, 10.0, 0.0, 2.0 * PI);
        cr.fill()?;
        Ok(())
    }

    pub fn clear(canvas: &mut Canvas) -> Result<(), Box<dyn Error>> {
        let cr = Renderer::create_cr(canvas)?;
        cr.set_source_rgba(0.0, 0.0, 0.0, 0.0);
        cr.set_operator(Operator::Clear);
        cr.paint()?;

        Ok(())
    }

    pub fn render_scene(scene: &Scene, canvas: &mut Canvas) -> Result<(), Box<dyn Error>> {
        let cr = Renderer::create_cr(canvas)?;
        cr.set_source_rgba(0.0, 0.0, 0.0, 0.0);
        cr.set_operator(Operator::Clear);
        cr.paint()?;

        cr.set_operator(Operator::Source);
        cr.set_antialias(Antialias::Default);

        for path_el in scene.shape.iter() {
            match path_el {
                PathEl::MoveTo(p) => cr.move_to(p.x, p.y),
                PathEl::LineTo(p) => cr.line_to(p.x, p.y),
                PathEl::CurveTo(p1, p2, p3) => cr.curve_to(p1.x, p1.y, p2.x, p2.y, p3.x, p3.y),
                PathEl::ClosePath => cr.close_path(),
                _ => {}
            }
        }

        cr.set_source_rgba(1.0, 1.0, 1.0, 1.0);
        cr.fill_preserve()?;
        cr.set_source_rgba(0.75, 0.75, 0.75, 0.75);
        cr.set_line_width(2.0);
        cr.stroke()?;
        Ok(())
    }
}
