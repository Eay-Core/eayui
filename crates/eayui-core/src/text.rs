use crate::element::{FontFamily, FontWeight};
use bytemuck::{Pod, Zeroable};
use cosmic_text::{
    Attrs, Buffer, CacheKey, Family, FontSystem, Metrics, Shaping, SwashCache, SwashContent,
    Weight, Wrap,
};
use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

fn to_cosmic_weight(weight: FontWeight) -> Weight {
    match weight {
        FontWeight::Regular => Weight::NORMAL,
        FontWeight::Medium => Weight::MEDIUM,
        FontWeight::SemiBold => Weight::SEMIBOLD,
        FontWeight::Bold => Weight::BOLD,
    }
}

fn text_attrs(weight: FontWeight, family: FontFamily) -> Attrs<'static> {
    let fam = match family {
        FontFamily::Sans => Family::Name("Inter"),
        FontFamily::Mono => Family::Name("JetBrains Mono"),
    };
    Attrs::new().family(fam).weight(to_cosmic_weight(weight))
}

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

/// Maximum number of cached text measurement entries before clearing.
const MAX_MEASURE_CACHE_ENTRIES: usize = 4096;
/// Maximum number of cached shaped glyph runs before clearing.
const MAX_SHAPE_CACHE_ENTRIES: usize = 2048;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct MeasureCacheKey {
    text_hash: u64,
    text_len: usize,
    size_tenths: u32,
    max_w_px: Option<u32>,
    weight: FontWeight,
    family: FontFamily,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct ShapeCacheKey {
    text_hash: u64,
    text_len: usize,
    size_tenths: u32,
    max_w_px: Option<u32>,
    scale_hundredths: u32,
    weight: FontWeight,
    family: FontFamily,
}

#[derive(Debug, Clone, Copy)]
struct CachedGlyph {
    rel_x: f32,
    rel_y: f32,
    width: f32,
    height: f32,
    uv_rect: [f32; 4],
}

fn hash_text(s: &str) -> u64 {
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

/// Manages `cosmic-text` font shaping, glyph rasterization, and the CPU-side glyph atlas.
pub struct TextEngine {
    /// Loaded `cosmic-text` system fonts.
    pub font_system: FontSystem,
    /// CPU glyph rasterizer cache.
    pub swash_cache: SwashCache,
    /// Shelf-packed R8 alpha atlas.
    pub atlas: GlyphAtlas,
    /// Set to `true` if a glyph could not fit in the atlas during this frame and needs compaction.
    pub atlas_overflowed: bool,
    scratch_alpha: Vec<u8>,
    measure_cache: HashMap<MeasureCacheKey, (f32, f32)>,
    shape_cache: HashMap<ShapeCacheKey, Vec<CachedGlyph>>,
}

impl Default for TextEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl TextEngine {
    /// Initializes a new [`TextEngine`] with bundled Inter font weights and an empty atlas.
    pub fn new() -> Self {
        let mut db = cosmic_text::fontdb::Database::new();
        db.load_font_data(include_bytes!("../assets/Inter-Regular.ttf").to_vec());
        db.load_font_data(include_bytes!("../assets/Inter-Medium.ttf").to_vec());
        db.load_font_data(include_bytes!("../assets/Inter-SemiBold.ttf").to_vec());
        db.load_font_data(include_bytes!("../assets/Inter-Bold.ttf").to_vec());
        db.load_font_data(include_bytes!("../assets/JetBrainsMono-Regular.ttf").to_vec());
        #[cfg(not(target_arch = "wasm32"))]
        db.load_system_fonts();
        db.set_sans_serif_family("Inter");
        db.set_monospace_family("JetBrains Mono");
        let font_system = FontSystem::new_with_locale_and_db("en-US".to_string(), db);
        Self {
            font_system,
            swash_cache: SwashCache::new(),
            atlas: GlyphAtlas::default(),
            atlas_overflowed: false,
            scratch_alpha: Vec::new(),
            measure_cache: HashMap::new(),
            shape_cache: HashMap::new(),
        }
    }

    /// Compacts the glyph atlas and invalidates shaped glyph UVs if the previous frame overflowed.
    pub fn prepare_frame(&mut self) {
        if self.atlas_overflowed {
            self.atlas.clear();
            self.shape_cache.clear();
            self.atlas_overflowed = false;
        }
    }

    /// Measures single-line logical width and height for `content` at `font_size`.
    pub fn measure_single_line(&mut self, content: &str, font_size: f32) -> (f32, f32) {
        self.measure_text(content, font_size, None)
    }

    /// Measures logical width and height for `content` at `font_size`, wrapping at `max_width`
    /// when `Some(width)` is provided.
    pub fn measure_text(
        &mut self,
        content: &str,
        font_size: f32,
        max_width: Option<f32>,
    ) -> (f32, f32) {
        self.measure_text_weighted(content, font_size, FontWeight::Regular, max_width)
    }

    /// Measures logical width and height for `content` at `font_size` and `weight`,
    /// wrapping at `max_width` when `Some(width)` is provided.
    pub fn measure_text_weighted(
        &mut self,
        content: &str,
        font_size: f32,
        weight: FontWeight,
        max_width: Option<f32>,
    ) -> (f32, f32) {
        self.measure_text_styled(content, font_size, weight, FontFamily::Sans, max_width)
    }

    /// Measures logical width and height for `content` with explicit `weight` and `family`.
    pub fn measure_text_styled(
        &mut self,
        content: &str,
        font_size: f32,
        weight: FontWeight,
        family: FontFamily,
        max_width: Option<f32>,
    ) -> (f32, f32) {
        let size = font_size.max(1.0);
        let line_height = (size * 1.35).ceil();
        if content.is_empty() {
            return (4.0, line_height);
        }

        let cache_key = MeasureCacheKey {
            text_hash: hash_text(content),
            text_len: content.len(),
            size_tenths: (size * 10.0).round() as u32,
            max_w_px: max_width.map(|w| w.max(1.0).round() as u32),
            weight,
            family,
        };
        if let Some(&cached) = self.measure_cache.get(&cache_key) {
            return cached;
        }

        let metrics = Metrics::new(size, line_height);
        let mut buffer = Buffer::new(&mut self.font_system, metrics);
        buffer.set_wrap(
            &mut self.font_system,
            if max_width.is_some() {
                Wrap::WordOrGlyph
            } else {
                Wrap::None
            },
        );
        buffer.set_size(&mut self.font_system, max_width.map(|w| w.max(1.0)), None);
        buffer.set_text(
            &mut self.font_system,
            content,
            text_attrs(weight, family),
            Shaping::Advanced,
        );
        buffer.shape_until_scroll(&mut self.font_system, false);

        let mut max_w: f32 = 0.0;
        let mut line_count: usize = 0;
        for run in buffer.layout_runs() {
            max_w = max_w.max(run.line_w);
            line_count += 1;
        }
        let lines = line_count.max(1) as f32;
        let measured = (max_w.ceil().max(4.0), lines * line_height);
        if self.measure_cache.len() >= MAX_MEASURE_CACHE_ENTRIES {
            self.measure_cache.clear();
        }
        self.measure_cache.insert(cache_key, measured);
        measured
    }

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
            FontWeight::Regular,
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
        weight: FontWeight,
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
            FontFamily::Sans,
            scale_factor,
            color,
            out,
        );
    }

    /// Shapes `content` with explicit `weight` and `family` into `out`.
    #[allow(clippy::too_many_arguments)]
    pub fn shape_text_styled_into(
        &mut self,
        content: &str,
        x: f32,
        y: f32,
        max_width: Option<f32>,
        font_size: f32,
        weight: FontWeight,
        family: FontFamily,
        scale_factor: f32,
        color: [f32; 4],
        out: &mut Vec<GlyphInstance>,
    ) {
        if content.is_empty() {
            return;
        }

        let scale = scale_factor.max(0.1);
        let origin_x = (x * scale).round();
        let origin_y = (y * scale).round();

        let cache_key = ShapeCacheKey {
            text_hash: hash_text(content),
            text_len: content.len(),
            size_tenths: (font_size.max(1.0) * 10.0).round() as u32,
            max_w_px: max_width.map(|w| w.max(1.0).round() as u32),
            scale_hundredths: (scale * 100.0).round() as u32,
            weight,
            family,
        };

        if let Some(cached) = self.shape_cache.get(&cache_key) {
            out.reserve(cached.len());
            for g in cached {
                out.push(GlyphInstance {
                    rect: [origin_x + g.rel_x, origin_y + g.rel_y, g.width, g.height],
                    uv_rect: g.uv_rect,
                    color,
                });
            }
            return;
        }

        let phys_font_size = (font_size * scale).max(1.0);
        let phys_line_height = (phys_font_size * 1.35).ceil();
        let metrics = Metrics::new(phys_font_size, phys_line_height);

        let mut buffer = Buffer::new(&mut self.font_system, metrics);
        buffer.set_wrap(
            &mut self.font_system,
            if max_width.is_some() {
                Wrap::WordOrGlyph
            } else {
                Wrap::None
            },
        );
        buffer.set_size(
            &mut self.font_system,
            max_width.map(|w| (w * scale).max(1.0)),
            None,
        );
        buffer.set_text(
            &mut self.font_system,
            content,
            text_attrs(weight, family),
            Shaping::Advanced,
        );
        buffer.shape_until_scroll(&mut self.font_system, false);

        let mut cached_glyphs = Vec::new();
        let mut run_overflowed = false;
        for run in buffer.layout_runs() {
            let line_y = run.line_y;
            for glyph in run.glyphs.iter() {
                let physical_glyph = glyph.physical((0.0, line_y), 1.0);
                let key = physical_glyph.cache_key;

                let entry = match self.atlas.lookup(key) {
                    Some(cached) => cached,
                    None => {
                        let inserted = self.rasterize_and_insert(key);
                        if inserted.is_none() && self.atlas.lookup(key).is_none() {
                            run_overflowed = true;
                            self.atlas_overflowed = true;
                        }
                        inserted
                    }
                };

                if let Some(entry) = entry {
                    let rel_x = (physical_glyph.x + entry.left) as f32;
                    let rel_y = (physical_glyph.y - entry.top) as f32;
                    let width = entry.width as f32;
                    let height = entry.height as f32;
                    let uv_rect = self.atlas.uv_rect(entry);
                    cached_glyphs.push(CachedGlyph {
                        rel_x,
                        rel_y,
                        width,
                        height,
                        uv_rect,
                    });
                    out.push(GlyphInstance {
                        rect: [origin_x + rel_x, origin_y + rel_y, width, height],
                        uv_rect,
                        color,
                    });
                }
            }
        }

        if !run_overflowed {
            if self.shape_cache.len() >= MAX_SHAPE_CACHE_ENTRIES {
                self.shape_cache.clear();
            }
            self.shape_cache.insert(cache_key, cached_glyphs);
        }
    }

    fn rasterize_and_insert(&mut self, key: CacheKey) -> Option<GlyphEntry> {
        let image = self
            .swash_cache
            .get_image_uncached(&mut self.font_system, key)?;

        let width = image.placement.width;
        let height = image.placement.height;
        if width == 0 || height == 0 {
            return self.atlas.insert(key, 0, 0, 0, 0, &[]);
        }

        match image.content {
            SwashContent::Mask => self.atlas.insert(
                key,
                width,
                height,
                image.placement.left,
                image.placement.top,
                &image.data,
            ),
            SwashContent::SubpixelMask => {
                self.scratch_alpha.clear();
                self.scratch_alpha.reserve((width * height) as usize);
                for rgb in image.data.as_chunks::<3>().0 {
                    let avg = ((rgb[0] as u16 + rgb[1] as u16 + rgb[2] as u16) / 3) as u8;
                    self.scratch_alpha.push(avg);
                }
                self.atlas.insert(
                    key,
                    width,
                    height,
                    image.placement.left,
                    image.placement.top,
                    &self.scratch_alpha,
                )
            }
            SwashContent::Color => {
                self.scratch_alpha.clear();
                self.scratch_alpha.reserve((width * height) as usize);
                for rgba in image.data.as_chunks::<4>().0 {
                    self.scratch_alpha.push(rgba[3]);
                }
                self.atlas.insert(
                    key,
                    width,
                    height,
                    image.placement.left,
                    image.placement.top,
                    &self.scratch_alpha,
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmic_text::{FontSystem, SubpixelBin};

    fn dummy_key(id: u16) -> CacheKey {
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
    fn glyph_atlas_should_insert_lookup_and_avoid_duplicate_packing() {
        let mut atlas = GlyphAtlas::new(64);
        let key = dummy_key(1);
        let pixels = vec![255u8; 8 * 10];

        let first = atlas
            .insert(key, 8, 10, 1, 9, &pixels)
            .expect("first glyph should fit");
        let second = atlas
            .insert(key, 8, 10, 1, 9, &pixels)
            .expect("cached glyph should be returned");

        assert_eq!(first, second);
        assert_eq!(atlas.entry_count(), 1);
        assert_eq!(atlas.lookup(key), Some(Some(first)));
    }

    #[test]
    fn glyph_atlas_should_wrap_to_next_shelf_and_compute_valid_uvs() {
        let mut atlas = GlyphAtlas::new(64);
        let pixels = vec![180u8; 30 * 12];

        let a = atlas.insert(dummy_key(1), 30, 12, 0, 10, &pixels).unwrap();
        let b = atlas.insert(dummy_key(2), 30, 12, 0, 10, &pixels).unwrap();
        let c = atlas.insert(dummy_key(3), 30, 12, 0, 10, &pixels).unwrap();

        assert_eq!(a.atlas_y, b.atlas_y);
        assert!(c.atlas_y > a.atlas_y);

        let uv = atlas.uv_rect(a);
        assert!(uv[0] >= 0.0 && uv[1] >= 0.0 && uv[2] <= 1.0 && uv[3] <= 1.0);
        assert!(uv[2] > uv[0] && uv[3] > uv[1]);
    }

    #[test]
    fn text_engine_should_measure_wider_for_longer_strings() {
        let _ = FontSystem::new();
        let mut engine = TextEngine::new();
        let (short_w, short_h) = engine.measure_single_line("Hi", 14.0);
        let (long_w, long_h) = engine.measure_single_line("Hello, EayUI GPU text!", 14.0);

        assert!(long_w > short_w);
        assert_eq!(short_h, long_h);
    }

    #[test]
    fn text_engine_should_wrap_and_grow_height_when_constrained() {
        let mut engine = TextEngine::new();
        let sample =
            "All AI Agent ActionPlans require explicit confirmation prior to disk mutation.";
        let (single_w, single_h) = engine.measure_text(sample, 13.0, None);
        let (wrapped_w, wrapped_h) = engine.measure_text(sample, 13.0, Some(140.0));

        assert!(wrapped_w <= 141.0);
        assert!(single_w > wrapped_w);
        assert!(wrapped_h > single_h);
    }
}
