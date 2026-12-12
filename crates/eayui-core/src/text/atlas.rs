use bytemuck::{Pod, Zeroable};
use cosmic_text::CacheKey;
use std::collections::HashMap;

/// Initial width and height of the GPU glyph atlas texture in pixels.
pub const ATLAS_INITIAL_SIZE: u32 = 2048;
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

/// CPU-side shelf-packed R8 alpha atlas for rasterized glyphs.
pub struct GlyphAtlas {
    /// Square texture edge length in pixels.
    pub size: u32,
    /// Row-major R8 alpha coverage bytes (`size * size`).
    pub data: Vec<u8>,
    /// True when `data` has been modified since the last GPU upload.
    pub dirty: bool,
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
    /// Creates an empty square [`GlyphAtlas`] of at least 64×64 pixels.
    pub fn new(size: u32) -> Self {
        let size = size.max(64);
        Self {
            size,
            data: vec![0; (size * size) as usize],
            dirty: true,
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

    /// Allocates space for a glyph bitmap and copies its alpha coverage into the atlas.
    /// Returns `None` if the glyph has zero dimensions or the atlas is full.
    pub fn insert(
        &mut self,
        key: CacheKey,
        width: u32,
        height: u32,
        left: i32,
        top: i32,
        alpha_pixels: &[u8],
    ) -> Option<GlyphEntry> {
        if let Some(existing) = self.entries.get(&key) {
            return *existing;
        }

        if width == 0 || height == 0 || alpha_pixels.len() < (width * height) as usize {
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

        for row in 0..height {
            let src_start = (row * width) as usize;
            let src_end = src_start + width as usize;
            let dst_start = ((atlas_y + row) * self.size + atlas_x) as usize;
            let dst_end = dst_start + width as usize;
            self.data[dst_start..dst_end].copy_from_slice(&alpha_pixels[src_start..src_end]);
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
