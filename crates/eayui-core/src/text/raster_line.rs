//! One line of text as pixels, for pictures that are not drawn by the GPU.

use super::{TextEngine, text_attrs};
use crate::element::{FontFamily, FontWeight};
use cosmic_text::{Buffer, Color, Metrics, Wrap};

/// A line of text in pixels.
pub(crate) struct RasterLine {
    pub(crate) width: i32,
    pub(crate) height: i32,
    /// Position and coverage of each pixel that is not empty.
    pub(crate) pixels: Vec<(i32, i32, f32)>,
}

impl TextEngine {
    /// Draws `text` at `size` pixels.
    pub(crate) fn raster_line(&mut self, text: &str, size: f32, weight: FontWeight) -> RasterLine {
        let height = (size * self.line_height).ceil();
        let fonts = &mut self.font_system;
        let mut buffer = Buffer::new(fonts, Metrics::new(size, height));
        buffer.set_wrap(fonts, Wrap::None);
        buffer.set_size(fonts, None, None);
        let attrs = text_attrs(weight, FontFamily::Sans);
        super::emoji::set_shaped_text(fonts, &mut buffer, text, attrs);
        buffer.shape_until_scroll(fonts, false);
        let width = buffer
            .layout_runs()
            .map(|run| run.line_w)
            .fold(0.0, f32::max);
        let mut pixels = Vec::new();
        let black = Color::rgb(0, 0, 0);
        buffer.draw(fonts, &mut self.swash_cache, black, |x, y, _, _, color| {
            if color.a() > 0 {
                pixels.push((x, y, f32::from(color.a()) / 255.0));
            }
        });
        RasterLine {
            width: width.ceil() as i32,
            height: height as i32,
            pixels,
        }
    }
}
