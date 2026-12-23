use std::{error::Error, f64::consts::PI};

use cairo::{Antialias, Context, Format, ImageSurface, Operator};

use crate::canvas::Canvas;

pub struct Renderer {}

impl Renderer {
    pub fn render(canvas: &mut Canvas) -> Result<(), Box<dyn Error>> {
        unsafe {
            let surface = ImageSurface::create_for_data_unsafe(
                canvas.image_data.as_mut_ptr(),
                Format::ARgb32,
                canvas.size.0 as i32,
                canvas.size.1 as i32,
                canvas.size.0 as i32 * 4,
            )?;

            let cr = Context::new(&surface)?;
            cr.set_operator(Operator::Source);
            cr.set_antialias(Antialias::None);

            cr.set_source_rgba(1.0, 1.0, 1.0, 1.0);
            cr.paint()?;

            cr.set_source_rgba(0.0, 0.0, 0.0, 0.0);
            cr.arc(20.0, 20.0, 10.0, 0.0, 2.0 * PI);
            cr.fill()?;
        }
        Ok(())
    }
}
