use kurbo::BezPath;

pub struct FilledShape {
    pub shape: BezPath,
    pub color: [f32; 4],
}

impl FilledShape {
    pub fn create() -> FilledShape {
        FilledShape {
            shape: BezPath::new(),
            color: [0.0, 0.0, 0.0, 1.0],
        }
    }
}

pub struct Scene {
    pub shapes: Vec<FilledShape>,
}

impl Scene {
    pub fn create() -> Scene {
        Scene {
            shapes: vec![FilledShape::create()],
        }
    }
}
