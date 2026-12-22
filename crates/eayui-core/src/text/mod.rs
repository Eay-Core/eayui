mod atlas;
mod caret;
mod emoji;
mod fonts;
mod glyph_raster;
#[cfg(test)]
mod tests;

pub use atlas::{
    ATLAS_INITIAL_SIZE, COLOUR_ATLAS_INITIAL_SIZE, GlyphAtlas, GlyphEntry, GlyphInstance,
};
pub use caret::{CaretStop, caret_index_at};
pub use fonts::FontRegistry;

use crate::element::{FontFamily, FontWeight};
use cosmic_text::{Attrs, Buffer, Family, FontSystem, Metrics, SwashCache, Weight, Wrap};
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
        FontFamily::Named(name) => Family::Name(name),
    };
    Attrs::new().family(fam).weight(to_cosmic_weight(weight))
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
    /// Byte offset in the source text of the cluster this glyph draws.
    byte: u32,
    /// Whether `uv_rect` addresses the colour atlas.
    color_glyph: bool,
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
    /// Shelf-packed R8 alpha atlas for monochrome glyphs.
    pub atlas: GlyphAtlas,
    /// Shelf-packed RGBA atlas for colour glyphs (emoji).
    pub colour_atlas: GlyphAtlas,
    /// Set to `true` if a glyph could not fit in the atlas during this frame and needs compaction.
    pub atlas_overflowed: bool,
    scratch_alpha: Vec<u8>,
    measure_cache: HashMap<MeasureCacheKey, (f32, f32)>,
    /// Bumped whenever a change alters measurements of existing strings (see `layout_epoch`).
    layout_epoch: u64,
    shape_cache: HashMap<ShapeCacheKey, Vec<CachedGlyph>>,
    /// Caret stops per hard line, so editing one line reshapes only that line (#183).
    caret_line_cache: HashMap<caret::CaretLineKey, caret::LineStops>,
    /// Whole-text caret stops, so an idle focused field does no shaping work (#183).
    caret_text_cache: HashMap<caret::CaretTextKey, Vec<caret::CaretStop>>,
    line_height: f32,
    ui_family: FontFamily,
    /// Source byte offset of each glyph appended by the last `shape_text_styled_into`.
    last_glyph_bytes: Vec<u32>,
    /// Family names registered through [`FontRegistry::register`].
    custom_families: Vec<&'static str>,
}

impl Default for TextEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Fonts compiled into every build: Inter (UI), JetBrains Mono (code, symbols,
/// box drawing) and Noto Sans Arabic (RTL). WASM also gets Noto Color Emoji, since
/// browsers provide no system fonts.
pub(crate) fn bundled_font_db() -> cosmic_text::fontdb::Database {
    let mut db = cosmic_text::fontdb::Database::new();
    db.load_font_data(include_bytes!("../../assets/Inter-Regular.ttf").to_vec());
    db.load_font_data(include_bytes!("../../assets/Inter-Medium.ttf").to_vec());
    db.load_font_data(include_bytes!("../../assets/Inter-SemiBold.ttf").to_vec());
    db.load_font_data(include_bytes!("../../assets/Inter-Bold.ttf").to_vec());
    db.load_font_data(include_bytes!("../../assets/JetBrainsMono-Regular.ttf").to_vec());
    // Fallback for Arabic (RTL demos); symbols & box drawing come from JetBrains Mono.
    db.load_font_data(include_bytes!("../../assets/NotoSansArabic-Regular.ttf").to_vec());
    // WASM has no system emoji font; emoji runs are routed here by `emoji.rs`.
    #[cfg(target_arch = "wasm32")]
    db.load_font_data(include_bytes!("../../assets/NotoColorEmoji.ttf").to_vec());
    db
}

impl TextEngine {
    /// Initializes a new [`TextEngine`] with bundled Inter font weights and an empty atlas.
    ///
    /// On native targets the engine also loads the system's installed fonts (about 15 ms
    /// on macOS with ~800 faces), which lets CJK and emoji fall back to a system face.
    /// WASM builds only have the bundled fonts; apps supply CJK fonts with `FontRegistry`.
    pub fn new() -> Self {
        let mut db = bundled_font_db();
        #[cfg(not(target_arch = "wasm32"))]
        db.load_system_fonts();
        db.set_sans_serif_family("Inter");
        db.set_monospace_family("JetBrains Mono");
        let font_system = FontSystem::new_with_locale_and_db("en-US".to_string(), db);
        Self {
            font_system,
            swash_cache: SwashCache::new(),
            atlas: GlyphAtlas::default(),
            colour_atlas: GlyphAtlas::new_colour(COLOUR_ATLAS_INITIAL_SIZE),
            atlas_overflowed: false,
            scratch_alpha: Vec::new(),
            measure_cache: HashMap::new(),
            layout_epoch: 0,
            shape_cache: HashMap::new(),
            caret_line_cache: HashMap::new(),
            caret_text_cache: HashMap::new(),
            line_height: crate::theme::FONT_DEFAULT.line_height,
            ui_family: crate::theme::FONT_DEFAULT.ui_family,
            last_glyph_bytes: Vec::new(),
            custom_families: Vec::new(),
        }
    }

    /// Source byte offset of each glyph the last `shape_*_into` call appended, in
    /// order (for per-range colouring, see [`crate::BoxStyle::text_runs`]).
    pub fn last_glyph_bytes(&self) -> &[u32] {
        &self.last_glyph_bytes
    }

    /// Applies the theme's [`FontTokens`](crate::FontTokens) (line height and UI face).
    /// Runners call this every frame; caches are only flushed when a token changes.
    pub fn apply_font_tokens(&mut self, font: &crate::FontTokens) {
        let lh = font.line_height.clamp(0.8, 3.0);
        if (lh - self.line_height).abs() > f32::EPSILON || font.ui_family != self.ui_family {
            self.line_height = lh;
            self.ui_family = font.ui_family;
            self.measure_cache.clear();
            self.shape_cache.clear();
            self.clear_caret_caches();
            self.layout_epoch = self.layout_epoch.wrapping_add(1);
        }
    }

    /// Changes whenever measurements of existing text may differ, so retained layout trees
    /// know to re-measure every text leaf.
    pub(crate) fn layout_epoch(&self) -> u64 {
        self.layout_epoch
    }

    /// Maps the generic sans tier onto the theme's UI face. Unregistered `Named`
    /// families fall back to the bundled sans (Inter) so unknown names render predictably.
    fn resolve_family(&self, family: FontFamily) -> FontFamily {
        let family = if family == FontFamily::Sans {
            self.ui_family
        } else {
            family
        };
        match family {
            FontFamily::Named(name) if !self.custom_families.contains(&name) => FontFamily::Sans,
            other => other,
        }
    }

    /// Compacts the glyph atlas and invalidates shaped glyph UVs if the previous frame overflowed.
    pub fn prepare_frame(&mut self) {
        if self.atlas_overflowed {
            self.atlas.clear();
            self.colour_atlas.clear();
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
        let family = self.resolve_family(family);
        let size = font_size.max(1.0);
        let line_height = (size * self.line_height).ceil();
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
        emoji::set_shaped_text(
            &mut self.font_system,
            &mut buffer,
            content,
            text_attrs(weight, family),
        );
        buffer.shape_until_scroll(&mut self.font_system, false);

        let mut max_w: f32 = 0.0;
        let mut line_count: usize = 0;
        for run in buffer.layout_runs() {
            max_w = max_w.max(run.line_w);
            line_count += 1;
        }
        // The empty line after a trailing newline gets no layout run but takes space.
        line_count += usize::from(content.ends_with('\n'));
        let lines = line_count.max(1) as f32;
        let measured = (max_w.ceil().max(4.0), lines * line_height);
        if self.measure_cache.len() >= MAX_MEASURE_CACHE_ENTRIES {
            self.measure_cache.clear();
        }
        self.measure_cache.insert(cache_key, measured);
        measured
    }

    /// Measures CSS `min-content` logical dimensions for `content` by wrapping only at word
    /// boundaries (`Wrap::Word`), ensuring short labels like `"Sm"` or `"Focused"` are never
    /// crushed mid-word by Flexbox shrink calculations.
    pub fn measure_min_content_styled(
        &mut self,
        content: &str,
        font_size: f32,
        weight: FontWeight,
        family: FontFamily,
    ) -> (f32, f32) {
        let family = self.resolve_family(family);
        let size = font_size.max(1.0);
        let line_height = (size * self.line_height).ceil();
        if content.is_empty() {
            return (4.0, line_height);
        }
        let cache_key = MeasureCacheKey {
            text_hash: hash_text(content),
            text_len: content.len(),
            size_tenths: (size * 10.0).round() as u32,
            max_w_px: Some(0),
            weight,
            family,
        };
        if let Some(&cached) = self.measure_cache.get(&cache_key) {
            return cached;
        }
        let metrics = Metrics::new(size, line_height);
        let mut buffer = Buffer::new(&mut self.font_system, metrics);
        buffer.set_wrap(&mut self.font_system, Wrap::Word);
        buffer.set_size(&mut self.font_system, Some(1.0), None);
        emoji::set_shaped_text(
            &mut self.font_system,
            &mut buffer,
            content,
            text_attrs(weight, family),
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
        self.last_glyph_bytes.clear();
        if content.is_empty() {
            return;
        }
        let family = self.resolve_family(family);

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
                self.last_glyph_bytes.push(g.byte);
                out.push(GlyphInstance {
                    rect: [origin_x + g.rel_x, origin_y + g.rel_y, g.width, g.height],
                    uv_rect: g.uv_rect,
                    color,
                    transform: [0.0, 0.0, 1.0, 0.0],
                    clip_rect: [0.0; 4],
                    clip_radii: [0.0; 4],
                    color_glyph: f32::from(g.color_glyph),
                });
            }
            return;
        }

        let phys_font_size = (font_size * scale).max(1.0);
        let phys_line_height = (phys_font_size * self.line_height).ceil();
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
        emoji::set_shaped_text(
            &mut self.font_system,
            &mut buffer,
            content,
            text_attrs(weight, family),
        );
        buffer.shape_until_scroll(&mut self.font_system, false);

        let mut cached_glyphs = Vec::new();
        let mut run_overflowed = false;
        for run in buffer.layout_runs() {
            let line_y = run.line_y;
            for glyph in run.glyphs.iter() {
                let physical_glyph = glyph.physical((0.0, line_y), 1.0);
                let key = physical_glyph.cache_key;

                if let Some((entry, color_glyph)) = self.glyph_placement(key) {
                    let rel_x = (physical_glyph.x + entry.left) as f32;
                    let rel_y = (physical_glyph.y - entry.top) as f32;
                    let width = entry.width as f32;
                    let height = entry.height as f32;
                    let atlas = if color_glyph {
                        &self.colour_atlas
                    } else {
                        &self.atlas
                    };
                    let uv_rect = atlas.uv_rect(entry);
                    cached_glyphs.push(CachedGlyph {
                        rel_x,
                        rel_y,
                        width,
                        height,
                        uv_rect,
                        byte: glyph.start as u32,
                        color_glyph,
                    });
                    self.last_glyph_bytes.push(glyph.start as u32);
                    out.push(GlyphInstance {
                        rect: [origin_x + rel_x, origin_y + rel_y, width, height],
                        uv_rect,
                        color,
                        transform: [0.0, 0.0, 1.0, 0.0],
                        clip_rect: [0.0; 4],
                        clip_radii: [0.0; 4],
                        color_glyph: f32::from(color_glyph),
                    });
                } else if self.atlas.lookup(key).is_none()
                    && self.colour_atlas.lookup(key).is_none()
                {
                    // Not packed and not cached as empty: the atlas is full.
                    run_overflowed = true;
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
}
