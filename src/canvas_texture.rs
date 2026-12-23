use eframe::egui::{ColorImage, Context, TextureHandle, TextureOptions, load::SizedTexture, vec2};

use crate::canvas::Canvas;

pub struct CanvasTexture {
    pub texture: SizedTexture,
    handle: TextureHandle,
}

impl CanvasTexture {
    pub fn create(context: &Context, canvas: &Canvas) -> CanvasTexture {
        let image = CanvasTexture::create_image(&canvas);
        let handle = context.load_texture("canvas", image, TextureOptions::default());
        let texture = SizedTexture::new(
            handle.id(),
            vec2(canvas.size.0 as f32, canvas.size.1 as f32),
        );
        CanvasTexture { texture, handle }
    }

    fn create_image(canvas: &Canvas) -> ColorImage {
        ColorImage::from_rgba_premultiplied([canvas.size.0, canvas.size.1], &canvas.image_data)
    }

    pub fn update(&mut self, canvas: &Canvas) {
        let image = CanvasTexture::create_image(&canvas);
        self.handle.set(image, TextureOptions::NEAREST);
    }
}
