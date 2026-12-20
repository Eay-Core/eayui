use bytemuck::{Pod, Zeroable};
use cosmic_text::CacheKey;
use std::collections::HashMap;

/// Initial width and height of the GPU glyph atlas textures in pixels.
pub const ATLAS_INITIAL_SIZE: u32 = 2048;
/// Initial edge length of the RGBA colour glyph atlas. Colour emoji are small, so it is a
/// quarter of the monochrome atlas's size; a full atlas is cleared and repacked.
pub const COLOUR_ATLAS_INITIAL_SIZE: u32 = 1024;
/// Padding in pixels between adjacent glyphs in the atlas to prevent bilinear bleeding.
const GLYPH_PADDING: u32 = 1;

/// Per-glyph instance uploaded to the GPU text render pass.
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct GlyphInstance {
    /// Physical pixel destination rect: `[x, y, width, height]`.
    pub rect: [f32; 4],
    /// Normalized UV rect in the atlas texture: `[u_min, v_min, u_max, v_max]`.
    pub uv_rect: [f32; 4],
    /// RGBA color in linear/theme space.
    pub color: [f32; 4],
    /// 2D transform `[pivot_x, pivot_y, scale, rotate_rad]` in logical coordinates.
    pub transform: [f32; 4],
    /// Logical rounded clip rect `[x, y, w, h]` (`w <= 0` = disabled).
    pub clip_rect: [f32; 4],
    /// Logical rounded clip radii `[tl, tr, br, bl]`.
    pub clip_radii: [f32; 4],
    /// `1.0` when the UV rect addresses the RGBA colour atlas (colour emoji, drawn with
    /// their own pixels); `0.0` for a monochrome glyph tinted by `color`.
    pub color_glyph: f32,
}

/// Cached placement and metrics of a rasterized glyph in the atlas.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GlyphEntry {
    /// X origin inside the atlas texture in pixels.
    pub atlas_x: u32,
    /// Y origin inside the atlas texture in pixels.
    pub atlas_y: u32,
    /// Rasterized bitmap width in pixels.
    pub width: u32,
    /// Rasterized bitmap height in pixels.
    pub height: u32,
    /// Horizontal bearing from pen position in pixels.
    pub left: i32,
    /// Vertical bearing from baseline in pixels.
    pub top: i32,
}

/// CPU-side shelf-packed glyph atlas. Monochrome atlases store one R8 coverage byte per
/// texel; colour atlases store straight-alpha RGBA8 per texel.
pub struct GlyphAtlas {
    /// Square texture edge length in pixels.
    pub size: u32,
    /// Row-major texel bytes (`size * size * channels`).
    pub data: Vec<u8>,
    /// True when `data` has been modified since the last GPU upload.
    pub dirty: bool,
    /// Bytes per texel: `1` for coverage (R8), `4` for colour (RGBA8).
    pub channels: u32,
    cursor_x: u32,
    cursor_y: u32,
    row_height: u32,
    entries: HashMap<CacheKey, Option<GlyphEntry>>,
}

impl Default for GlyphAtlas {
    fn default() -> Self {
        Self::new(ATLAS_INITIAL_SIZE)
    }
}

impl GlyphAtlas {
    /// Creates an empty square monochrome (R8) [`GlyphAtlas`] of at least 64×64 pixels.
    pub fn new(size: u32) -> Self {
        Self::with_channels(size, 1)
    }

    /// Creates an empty square colour (RGBA8) [`GlyphAtlas`] of at least 64×64 pixels.
    pub fn new_colour(size: u32) -> Self {
        Self::with_channels(size, 4)
    }

    fn with_channels(size: u32, channels: u32) -> Self {
        let size = size.max(64);
        Self {
            size,
            data: vec![0; (size * size * channels) as usize],
            dirty: true,
            channels,
            cursor_x: GLYPH_PADDING,
            cursor_y: GLYPH_PADDING,
            row_height: 0,
            entries: HashMap::new(),
        }
    }

    /// Looks up a previously inserted glyph by its `cosmic-text` [`CacheKey`].
    pub fn lookup(&self, key: CacheKey) -> Option<Option<GlyphEntry>> {
        self.entries.get(&key).copied()
    }

    /// Number of glyph keys cached in the atlas.
    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }

    /// Clears all packed glyphs so the atlas can be freshly repacked on the next frame.
    pub fn clear(&mut self) {
        self.data.fill(0);
        self.cursor_x = GLYPH_PADDING;
        self.cursor_y = GLYPH_PADDING;
        self.row_height = 0;
        self.entries.clear();
        self.dirty = true;
    }

    /// Allocates space for a glyph bitmap and copies its pixels into the atlas.
    ///
    /// `pixels` holds `width * height * channels` bytes: one coverage byte per pixel for a
    /// monochrome atlas, or straight-alpha RGBA for a colour atlas.
    /// Returns `None` if the glyph has zero dimensions or the atlas is full.
    pub fn insert(
        &mut self,
        key: CacheKey,
        width: u32,
        height: u32,
        left: i32,
        top: i32,
        pixels: &[u8],
    ) -> Option<GlyphEntry> {
        if let Some(existing) = self.entries.get(&key) {
            return *existing;
        }

        let channels = self.channels as usize;
        if width == 0 || height == 0 || pixels.len() < (width * height) as usize * channels {
            self.entries.insert(key, None);
            return None;
        }

        if width + GLYPH_PADDING * 2 > self.size || height + GLYPH_PADDING * 2 > self.size {
            self.entries.insert(key, None);
            return None;
        }

        if self.cursor_x + width + GLYPH_PADDING > self.size {
            self.cursor_x = GLYPH_PADDING;
            self.cursor_y = self
                .cursor_y
                .saturating_add(self.row_height + GLYPH_PADDING);
            self.row_height = 0;
        }

        if self.cursor_y + height + GLYPH_PADDING > self.size {
            // Atlas full: do not cache as permanently empty; return None for this frame.
            return None;
        }

        let atlas_x = self.cursor_x;
        let atlas_y = self.cursor_y;
        let row_bytes = width as usize * channels;
        let stride = self.size as usize * channels;

        for row in 0..height as usize {
            let src_start = row * row_bytes;
            let src_end = src_start + row_bytes;
            let dst_start = (atlas_y as usize + row) * stride + atlas_x as usize * channels;
            let dst_end = dst_start + row_bytes;
            self.data[dst_start..dst_end].copy_from_slice(&pixels[src_start..src_end]);
        }

        self.cursor_x += width + GLYPH_PADDING;
        self.row_height = self.row_height.max(height);
        self.dirty = true;

        let entry = GlyphEntry {
            atlas_x,
            atlas_y,
            width,
            height,
            left,
            top,
        };
        self.entries.insert(key, Some(entry));
        Some(entry)
    }

    /// Computes normalized `[u_min, v_min, u_max, v_max]` texture coordinates for `entry`.
    pub fn uv_rect(&self, entry: GlyphEntry) -> [f32; 4] {
        let inv = 1.0 / self.size as f32;
        [
            entry.atlas_x as f32 * inv,
            entry.atlas_y as f32 * inv,
            (entry.atlas_x + entry.width) as f32 * inv,
            (entry.atlas_y + entry.height) as f32 * inv,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmic_text::SubpixelBin;

    fn key(id: u16) -> CacheKey {
        CacheKey {
            font_id: cosmic_text::fontdb::ID::dummy(),
            glyph_id: id,
            font_size_bits: 16.0f32.to_bits(),
            x_bin: SubpixelBin::Zero,
            y_bin: SubpixelBin::Zero,
            flags: cosmic_text::CacheKeyFlags::empty(),
        }
    }

    #[test]
    fn colour_atlas_should_store_four_bytes_per_texel_in_place() {
        let mut atlas = GlyphAtlas::new_colour(64);
        assert_eq!(atlas.data.len(), 64 * 64 * 4);

        // A 2×2 glyph: red, green / blue, white (straight alpha).
        let pixels = [
            255, 0, 0, 255, 0, 255, 0, 128, //
            0, 0, 255, 64, 255, 255, 255, 0,
        ];
        let entry = atlas
            .insert(key(7), 2, 2, 0, 2, &pixels)
            .expect("glyph should fit");

        let stride = 64 * 4;
        let row0 = (entry.atlas_y as usize) * stride + entry.atlas_x as usize * 4;
        let row1 = row0 + stride;
        assert_eq!(&atlas.data[row0..row0 + 8], &pixels[..8]);
        assert_eq!(&atlas.data[row1..row1 + 8], &pixels[8..]);
    }

    #[test]
    fn colour_atlas_should_reject_monochrome_sized_pixels() {
        let mut atlas = GlyphAtlas::new_colour(64);
        // Four coverage bytes are not enough for a 2×2 RGBA glyph.
        assert!(atlas.insert(key(8), 2, 2, 0, 0, &[255; 4]).is_none());
    }
}
