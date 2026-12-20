//! Glyph lookup and rasterization into the monochrome (R8) or colour (RGBA) atlas.

use super::TextEngine;
use super::atlas::GlyphEntry;
use cosmic_text::{CacheKey, SwashContent};

impl TextEngine {
    /// Returns the atlas placement of `key` and whether it lives in the colour atlas,
    /// rasterizing it on first use. `None` means the glyph draws nothing, or the atlas is full.
    pub(super) fn glyph_placement(&mut self, key: CacheKey) -> Option<(GlyphEntry, bool)> {
        if let Some(cached) = self.atlas.lookup(key) {
            return cached.map(|entry| (entry, false));
        }
        if let Some(cached) = self.colour_atlas.lookup(key) {
            return cached.map(|entry| (entry, true));
        }
        let placed = self.rasterize_and_insert(key);
        let cached = self.atlas.lookup(key).is_some() || self.colour_atlas.lookup(key).is_some();
        if placed.is_none() && !cached {
            self.atlas_overflowed = true;
        }
        placed
    }

    fn rasterize_and_insert(&mut self, key: CacheKey) -> Option<(GlyphEntry, bool)> {
        let image = self
            .swash_cache
            .get_image_uncached(&mut self.font_system, key)?;

        let width = image.placement.width;
        let height = image.placement.height;
        let (left, top) = (image.placement.left, image.placement.top);
        if width == 0 || height == 0 {
            return self.atlas.insert(key, 0, 0, 0, 0, &[]).map(|e| (e, false));
        }

        match image.content {
            SwashContent::Mask => self
                .atlas
                .insert(key, width, height, left, top, &image.data)
                .map(|e| (e, false)),
            SwashContent::SubpixelMask => {
                self.scratch_alpha.clear();
                self.scratch_alpha.reserve((width * height) as usize);
                for rgb in image.data.as_chunks::<3>().0 {
                    let avg = ((rgb[0] as u16 + rgb[1] as u16 + rgb[2] as u16) / 3) as u8;
                    self.scratch_alpha.push(avg);
                }
                self.atlas
                    .insert(key, width, height, left, top, &self.scratch_alpha)
                    .map(|e| (e, false))
            }
            // Colour bitmaps and layered outlines (emoji) keep their own RGBA pixels.
            SwashContent::Color => self
                .colour_atlas
                .insert(key, width, height, left, top, &image.data)
                .map(|e| (e, true)),
        }
    }
}
