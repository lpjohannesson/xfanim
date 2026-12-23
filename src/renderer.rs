use std::{error::Error, f64::consts::PI};

use cairo::{Antialias, Context, Format, ImageSurface, Operator};
use eframe::egui;

use crate::canvas::Canvas;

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
}
