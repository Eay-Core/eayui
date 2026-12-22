//! Glyph lookup, rasterization, growth-aware insertion, and large-glyph downsampling
//! into the monochrome (R8) or colour (RGBA) atlas (#182).

use super::TextEngine;
use super::atlas::{CachedPlacement, GlyphAtlas, GlyphEntry, GlyphInstance};
use cosmic_text::{CacheKey, SwashContent};

/// Largest physical font size rasterized 1:1 into the atlas; larger glyphs are shaped
/// at this size and scaled smoothly by linear filtering on the GPU (#182).
pub(super) const MAX_RASTER_FONT_SIZE: f32 = 512.0;

/// Result of looking up or rasterizing one glyph into the monochrome or colour atlas.
pub(super) struct PlacedGlyph {
    pub(super) entry: GlyphEntry,
    pub(super) color_glyph: bool,
    pub(super) display_size: Option<(u32, u32)>,
    /// Combined UV scale factor (`old_size / new_size`) if the target atlas grew.
    pub(super) uv_scale: Option<f32>,
}

/// Rescales already-emitted glyph UVs when an atlas doubles in size mid-frame (#182).
pub(super) fn rescale_glyph_uvs(glyphs: &mut [GlyphInstance], is_colour: bool, factor: f32) {
    for g in glyphs {
        if (g.color_glyph > 0.5) == is_colour {
            g.uv_rect[0] *= factor;
            g.uv_rect[1] *= factor;
            g.uv_rect[2] *= factor;
            g.uv_rect[3] *= factor;
        }
    }
}

/// Downsamples an oversized `src_w × src_h` bitmap (`channels` bytes per pixel) so its
/// longest edge is at most `max_dim`, returning `(dst_w, dst_h, pixels)`.
fn downsample_bitmap(
    src: &[u8],
    src_w: u32,
    src_h: u32,
    channels: usize,
    max_dim: u32,
) -> (u32, u32, Vec<u8>) {
    let max_dim = max_dim.max(1);
    let longest = src_w.max(src_h).max(1);
    let dst_w = ((u64::from(src_w) * u64::from(max_dim)) / u64::from(longest)).max(1) as u32;
    let dst_h = ((u64::from(src_h) * u64::from(max_dim)) / u64::from(longest)).max(1) as u32;
    let mut dst = vec![0u8; (dst_w * dst_h) as usize * channels];
    let src_stride = src_w as usize * channels;
    for y in 0..dst_h {
        let sy0 = (u64::from(y) * u64::from(src_h) / u64::from(dst_h)) as u32;
        let sy1 = ((u64::from(y + 1) * u64::from(src_h)).div_ceil(u64::from(dst_h)))
            .clamp(u64::from(sy0 + 1), u64::from(src_h)) as u32;
        for x in 0..dst_w {
            let sx0 = (u64::from(x) * u64::from(src_w) / u64::from(dst_w)) as u32;
            let sx1 = ((u64::from(x + 1) * u64::from(src_w)).div_ceil(u64::from(dst_w)))
                .clamp(u64::from(sx0 + 1), u64::from(src_w)) as u32;
            let count = (sx1 - sx0) * (sy1 - sy0);
            let mut acc = [0u64; 4];
            for sy in sy0..sy1 {
                let row_off = sy as usize * src_stride;
                for sx in sx0..sx1 {
                    let off = row_off + sx as usize * channels;
                    for c in 0..channels {
                        acc[c] += u64::from(src[off + c]);
                    }
                }
            }
            let dst_off = (y * dst_w + x) as usize * channels;
            for c in 0..channels {
                dst[dst_off + c] = (acc[c] / u64::from(count.max(1))) as u8;
            }
        }
    }
    (dst_w, dst_h, dst)
}

fn insert_maybe_downsampled(
    atlas: &mut GlyphAtlas,
    key: CacheKey,
    width: u32,
    height: u32,
    left: i32,
    top: i32,
    pixels: &[u8],
) -> (Option<CachedPlacement>, Option<f32>) {
    let max_dim = atlas.max_glyph_dim();
    if width > max_dim || height > max_dim {
        let (dw, dh, small) =
            downsample_bitmap(pixels, width, height, atlas.channels as usize, max_dim);
        let display_size = Some((width, height));
        let (entry, uv_scale) =
            atlas.insert_with_growth(key, dw, dh, left, top, &small, display_size);
        return (
            entry.map(|entry| CachedPlacement {
                entry,
                display_size,
            }),
            uv_scale,
        );
    }
    let (entry, uv_scale) = atlas.insert_with_growth(key, width, height, left, top, pixels, None);
    (
        entry.map(|entry| CachedPlacement {
            entry,
            display_size: None,
        }),
        uv_scale,
    )
}

impl TextEngine {
    /// Shapes single-line `content` at logical coordinates `(x, y)` with `scale_factor` and
    /// appends rasterized `GlyphInstance`s into `out`.
    #[allow(clippy::too_many_arguments)]
    pub fn shape_line_into(
        &mut self,
        content: &str,
        x: f32,
        y: f32,
        font_size: f32,
        scale_factor: f32,
        color: [f32; 4],
        out: &mut Vec<GlyphInstance>,
    ) {
        self.shape_text_into(content, x, y, None, font_size, scale_factor, color, out);
    }

    /// Shapes `content` at logical coordinates `(x, y)` with optional `max_width` wrapping and
    /// `scale_factor`, appending rasterized `GlyphInstance`s into `out`.
    #[allow(clippy::too_many_arguments)]
    pub fn shape_text_into(
        &mut self,
        content: &str,
        x: f32,
        y: f32,
        max_width: Option<f32>,
        font_size: f32,
        scale_factor: f32,
        color: [f32; 4],
        out: &mut Vec<GlyphInstance>,
    ) {
        self.shape_text_weighted_into(
            content,
            x,
            y,
            max_width,
            font_size,
            crate::element::FontWeight::Regular,
            scale_factor,
            color,
            out,
        );
    }

    /// Shapes `content` at logical coordinates `(x, y)` with explicit `weight`, optional
    /// `max_width` wrapping, and `scale_factor`, appending rasterized `GlyphInstance`s into `out`.
    #[allow(clippy::too_many_arguments)]
    pub fn shape_text_weighted_into(
        &mut self,
        content: &str,
        x: f32,
        y: f32,
        max_width: Option<f32>,
        font_size: f32,
        weight: crate::element::FontWeight,
        scale_factor: f32,
        color: [f32; 4],
        out: &mut Vec<GlyphInstance>,
    ) {
        self.shape_text_styled_into(
            content,
            x,
            y,
            max_width,
            font_size,
            weight,
            crate::element::FontFamily::Sans,
            scale_factor,
            color,
            out,
        );
    }

    /// Returns the atlas placement of `key` and whether it lives in the colour atlas,
    /// rasterizing it on first use. `None` means the glyph draws nothing, or the atlas is full.
    pub(super) fn glyph_placement(&mut self, key: CacheKey) -> Option<PlacedGlyph> {
        if let Some(cached) = self.atlas.lookup_and_touch(key) {
            return cached.map(|p| PlacedGlyph {
                entry: p.entry,
                color_glyph: false,
                display_size: p.display_size,
                uv_scale: None,
            });
        }
        if let Some(cached) = self.colour_atlas.lookup_and_touch(key) {
            return cached.map(|p| PlacedGlyph {
                entry: p.entry,
                color_glyph: true,
                display_size: p.display_size,
                uv_scale: None,
            });
        }
        let placed = self.rasterize_and_insert(key);
        let cached = self.atlas.lookup(key).is_some() || self.colour_atlas.lookup(key).is_some();
        if placed.is_none() && !cached {
            self.atlas_overflowed = true;
        }
        placed
    }

    fn rasterize_and_insert(&mut self, key: CacheKey) -> Option<PlacedGlyph> {
        let image = self
            .swash_cache
            .get_image_uncached(&mut self.font_system, key)?;

        let width = image.placement.width;
        let height = image.placement.height;
        let (left, top) = (image.placement.left, image.placement.top);
        if width == 0 || height == 0 {
            let _ = self.atlas.insert(key, 0, 0, 0, 0, &[]);
            return None;
        }

        match image.content {
            SwashContent::Mask => {
                let (placed, uv_scale) = insert_maybe_downsampled(
                    &mut self.atlas,
                    key,
                    width,
                    height,
                    left,
                    top,
                    &image.data,
                );
                placed.map(|p| PlacedGlyph {
                    entry: p.entry,
                    color_glyph: false,
                    display_size: p.display_size,
                    uv_scale,
                })
            }
            SwashContent::SubpixelMask => {
                self.scratch_alpha.clear();
                self.scratch_alpha.reserve((width * height) as usize);
                for rgb in image.data.as_chunks::<3>().0 {
                    let avg = ((rgb[0] as u16 + rgb[1] as u16 + rgb[2] as u16) / 3) as u8;
                    self.scratch_alpha.push(avg);
                }
                let (placed, uv_scale) = insert_maybe_downsampled(
                    &mut self.atlas,
                    key,
                    width,
                    height,
                    left,
                    top,
                    &self.scratch_alpha,
                );
                placed.map(|p| PlacedGlyph {
                    entry: p.entry,
                    color_glyph: false,
                    display_size: p.display_size,
                    uv_scale,
                })
            }
            // Colour bitmaps and layered outlines (emoji) keep their own RGBA pixels.
            SwashContent::Color => {
                let (placed, uv_scale) = insert_maybe_downsampled(
                    &mut self.colour_atlas,
                    key,
                    width,
                    height,
                    left,
                    top,
                    &image.data,
                );
                placed.map(|p| PlacedGlyph {
                    entry: p.entry,
                    color_glyph: true,
                    display_size: p.display_size,
                    uv_scale,
                })
            }
        }
    }
}
