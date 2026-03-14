use rust_raytracing::render::RenderTarget;
use rust_raytracing::{RGBColor, ViewXY};

pub struct CanvasTarget<'a> {
    buffer: &'a mut Vec<u32>,
    width: usize,
    height: usize,
}

impl<'a> CanvasTarget<'a> {
    pub fn new(buffer: &'a mut Vec<u32>, width: usize, height: usize) -> Self {
        CanvasTarget {
            buffer,
            width,
            height,
        }
    }
}

impl RenderTarget for CanvasTarget<'_> {
    fn set_pixel(&mut self, xy: &ViewXY, color: &RGBColor) {
        let x = xy.x();
        let y = xy.y();
        if x < self.width && y < self.height {
            let rgb: [u8; 3] = color.into();
            self.buffer[y * self.width + x] =
                (rgb[0] as u32) << 16 | (rgb[1] as u32) << 8 | rgb[2] as u32;
        }
    }
}
