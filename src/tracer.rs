use std::error::Error;

use kurbo::BezPath;
use vtracer::{ColorImage, Config, ir::PathCmd};

use crate::canvas::Canvas;

pub struct Tracer {}

impl Tracer {
    fn vtracer_to_kurbo_point(point: &vtracer::PointF64) -> kurbo::Point {
        kurbo::Point {
            x: point.x,
            y: point.y,
        }
    }

    pub fn trace_stroke(canvas: &Canvas) -> Result<BezPath, Box<dyn Error>> {
        let stroke_image = ColorImage {
            pixels: canvas.image_data.clone(),
            width: canvas.size.0,
            height: canvas.size.1,
        };

        let doc = Config::default().build()?.run(&stroke_image)?;
        let mut stroke_shape = kurbo::BezPath::new();

        for shape in doc.shapes.iter() {
            for path in shape.path.subpaths.iter() {
                for cmd in path.commands.iter() {
                    match cmd {
                        PathCmd::MoveTo(p) => stroke_shape.move_to(Self::vtracer_to_kurbo_point(p)),
                        PathCmd::LineTo(p) => stroke_shape.line_to(Self::vtracer_to_kurbo_point(p)),
                        PathCmd::CubicTo(p1, p2, p3) => stroke_shape.curve_to(
                            Self::vtracer_to_kurbo_point(p1),
                            Self::vtracer_to_kurbo_point(p2),
                            Self::vtracer_to_kurbo_point(p3),
                        ),
                        PathCmd::Close => stroke_shape.close_path(),
                    }
                }
            }
        }

        Ok(stroke_shape)
    }
}
