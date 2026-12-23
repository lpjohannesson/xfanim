use kurbo::BezPath;

pub struct Scene {
    pub shape: BezPath,
}

impl Scene {
    pub fn create() -> Scene {
        Scene {
            shape: BezPath::new(),
        }
    }
}
