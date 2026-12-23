use std::error::Error;

use kurbo::BezPath;
use linesweeper::{BinaryOp, binary_op};

pub struct ShapeOperator {}

impl ShapeOperator {
    pub fn apply_op(
        shape1: &BezPath,
        shape2: &BezPath,
        op: BinaryOp,
    ) -> Result<BezPath, Box<dyn Error>> {
        let op_result = binary_op(shape1, shape2, linesweeper::FillRule::EvenOdd, op)?;
        let mut result = BezPath::new();

        for path in op_result.contours().into_iter() {
            for path_el in path.path.iter() {
                result.push(path_el);
            }
        }

        Ok(result)
    }
}
