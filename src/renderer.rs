use std::error::Error;

use cairo::{Antialias, Context, Format, ImageSurface, LineCap, Operator};
use eframe::egui::Pos2;
use kurbo::PathEl;

use crate::{canvas::Canvas, scene::scene::Scene};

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

    fn set_color(cr: &Context, color: &[f32; 4]) {
        cr.set_source_rgba(
            color[2] as f64,
            color[1] as f64,
            color[0] as f64,
            color[3] as f64,
        );
    }

    pub fn draw_stroke(
        canvas: &mut Canvas,
        pos: Pos2,
        last_pos: Pos2,
    ) -> Result<(), Box<dyn Error>> {
        let cr = Self::create_cr(canvas)?;
        Self::set_color(&cr, &[0.0, 0.0, 0.0, 1.0]);
        cr.set_operator(Operator::Source);
        cr.set_antialias(Antialias::None);

        cr.set_line_cap(LineCap::Round);
        cr.set_line_width(5.0);
        cr.move_to(last_pos.x as f64, last_pos.y as f64);
        cr.line_to(pos.x as f64, pos.y as f64);
        cr.stroke()?;
        Ok(())
    }

    pub fn clear(canvas: &mut Canvas) -> Result<(), Box<dyn Error>> {
        let cr = Self::create_cr(canvas)?;
        Self::set_color(&cr, &[0.0, 0.0, 0.0, 0.0]);
        cr.set_operator(Operator::Clear);
        cr.paint()?;

        Ok(())
    }

    pub fn render_scene(scene: &Scene, canvas: &mut Canvas) -> Result<(), Box<dyn Error>> {
        let cr = Self::create_cr(canvas)?;
        Self::set_color(&cr, &[1.0, 1.0, 1.0, 1.0]);
        cr.set_operator(Operator::Source);
        cr.paint()?;

        cr.set_operator(Operator::Source);
        cr.set_antialias(Antialias::Default);

        for shape in scene.shapes.iter() {
            for path_el in shape.shape.iter() {
                match path_el {
                    PathEl::MoveTo(p) => cr.move_to(p.x, p.y),
                    PathEl::LineTo(p) => cr.line_to(p.x, p.y),
                    PathEl::CurveTo(p1, p2, p3) => cr.curve_to(p1.x, p1.y, p2.x, p2.y, p3.x, p3.y),
                    PathEl::ClosePath => cr.close_path(),
                    _ => {}
                }
            }
            Self::set_color(&cr, &shape.color);
            cr.fill()?;
        }

        Ok(())
    }
}
