use std::error::Error;

use eframe::egui::{ColorImage, Context, TextureOptions, load::SizedTexture, vec2};

pub struct Canvas {
    pub size: (usize, usize),
    pub image_data: Vec<u8>,
}

impl Canvas {
    pub fn create(size: (usize, usize)) -> Result<Canvas, Box<dyn Error>> {
        let image_data = vec![0_u8; size.0 * size.1 * 4];
        Ok(Canvas { size, image_data })
    }

    pub fn get_texture(&self, context: &Context) -> SizedTexture {
        let image =
            ColorImage::from_rgba_premultiplied([self.size.0, self.size.1], &self.image_data);
        let handle = context.load_texture("canvas", image, TextureOptions::default());
        SizedTexture::new(handle.id(), vec2(self.size.0 as f32, self.size.1 as f32))
    }
}
