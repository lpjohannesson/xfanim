use std::error::Error;

pub struct Canvas {
    pub size: (usize, usize),
    pub image_data: Vec<u8>,
}

impl Canvas {
    pub fn create(size: (usize, usize)) -> Result<Canvas, Box<dyn Error>> {
        let image_data = vec![0_u8; size.0 * size.1 * 4];
        Ok(Canvas { size, image_data })
    }
}
