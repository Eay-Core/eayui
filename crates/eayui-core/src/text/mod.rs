mod atlas;
mod caret;
mod emoji;
mod fonts;
mod glyph_raster;
mod line_fit;
#[cfg(any(target_os = "linux", test))]
mod raster_line;
pub(crate) mod rich;
mod shaping;
#[cfg(test)]
mod tests;

pub use atlas::{
    ATLAS_DEFAULT_MAX_SIZE, ATLAS_INITIAL_SIZE, AtlasDirtyRect, AtlasSyncState, AtlasUpload,
    COLOUR_ATLAS_DEFAULT_MAX_SIZE, COLOUR_ATLAS_INITIAL_SIZE, GlyphAtlas, GlyphEntry,
    GlyphInstance,
};
pub use caret::{CaretStop, caret_index_at};
pub use fonts::FontRegistry;
pub(crate) use line_fit::FitSpec;
pub use line_fit::{TextAlign, TextCut, TextLayout};
#[cfg(any(target_os = "linux", test))]
pub(crate) use raster_line::RasterLine;
pub use rich::TextSpan;
pub(crate) use rich::slice_rich_spans;

use crate::element::{FontFamily, FontWeight};
use cosmic_text::{
    Attrs, Buffer, CacheKeyFlags, Family, FontSystem, Metrics, Style, SwashCache, Weight, Wrap,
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
        FontFamily::Sans => Family::Name("Geist"),
        FontFamily::Mono => Family::Name("JetBrains Mono"),
        FontFamily::Named(name) => Family::Name(name),
    };
    Attrs::new().family(fam).weight(to_cosmic_weight(weight))
}

/// `attrs` in italic: the italic face of the family, or its upright one slanted when it has none.
/// Asking for a style that is not there would leave the text without any glyphs.
fn italic_attrs(font_system: &FontSystem, attrs: Attrs<'static>) -> Attrs<'static> {
    let has_italic = font_system.db().faces().any(|face| {
        face.style == Style::Italic
            && matches!(attrs.family, Family::Name(name) if face.families.iter().any(|f| f.0 == name))
    });
    if has_italic {
        attrs.style(Style::Italic)
    } else {
        attrs.cache_key_flags(CacheKeyFlags::FAKE_ITALIC)
    }
}

/// Maximum number of cached text measurement entries before clearing.
const MAX_MEASURE_CACHE_ENTRIES: usize = 4096;
/// Maximum number of cached shaped glyph runs before clearing.
const MAX_SHAPE_CACHE_ENTRIES: usize = 2048;
/// Shaped words that no text asked for during this many frames are forgotten.
const WORD_CACHE_FRAMES: u64 = 240;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct MeasureCacheKey {
    text_hash: u64,
    text_len: usize,
    size_tenths: u32,
    max_w_px: Option<u32>,
    weight: FontWeight,
    family: FontFamily,
    italic: bool,
    spacing_hundredths: i32,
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
    align: TextAlign,
    italic: bool,
    spacing_hundredths: i32,
    one_line: bool,
}

#[derive(Debug, Clone, Copy)]
struct CachedGlyph {
    key: cosmic_text::CacheKey,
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
    consecutive_overflows: u8,
    scratch_alpha: Vec<u8>,
    frame: u64,
    measure_cache: HashMap<MeasureCacheKey, (f32, f32)>,
    /// Bumped whenever a change alters measurements of existing strings (see `layout_epoch`).
    layout_epoch: u64,
    /// Shaped text with the last [`Self::frame`] that drew it.
    shape_cache: HashMap<ShapeCacheKey, (u64, Vec<CachedGlyph>)>,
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
    /// Shaping cache `(hits, misses)` since [`Self::prepare_frame`].
    #[cfg(feature = "devtools")]
    pub(crate) shape_lookups: (u32, u32),
}

impl Default for TextEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Fonts compiled into every build: Geist (UI) and JetBrains Mono (code, symbols,
/// box drawing). Noto Sans Arabic (RTL) comes with the `arabic-font` feature, and
/// WASM gets Noto Color Emoji with `color-emoji`, since browsers provide no system fonts.
pub(crate) fn bundled_font_db() -> cosmic_text::fontdb::Database {
    let mut db = cosmic_text::fontdb::Database::new();
    db.load_font_data(include_bytes!("../../assets/Geist-Regular.ttf").to_vec());
    db.load_font_data(include_bytes!("../../assets/Geist-Medium.ttf").to_vec());
    db.load_font_data(include_bytes!("../../assets/Geist-SemiBold.ttf").to_vec());
    db.load_font_data(include_bytes!("../../assets/Geist-Bold.ttf").to_vec());
    db.load_font_data(include_bytes!("../../assets/JetBrainsMono-Regular.ttf").to_vec());
    // Fallback for Arabic (RTL demos); symbols & box drawing come from JetBrains Mono.
    #[cfg(feature = "arabic-font")]
    db.load_font_data(include_bytes!("../../assets/NotoSansArabic-Regular.ttf").to_vec());
    // WASM has no system emoji font; emoji runs are routed here by `emoji.rs`.
    #[cfg(all(target_arch = "wasm32", feature = "color-emoji"))]
    db.load_font_data(eayui_emoji_font::NOTO_COLOR_EMOJI.to_vec());
    db
}

impl TextEngine {
    /// Initializes a new [`TextEngine`] with bundled Geist font weights and an empty atlas.
    ///
    /// On native targets the `system-fonts` feature (on by default) also loads the installed
    /// fonts, which lets CJK and emoji fall back to a system face. With ~800 faces on macOS
    /// that takes about 15 ms, or 250 ms when the font files are not in the disk cache yet.
    /// WASM builds only have the bundled fonts; apps supply CJK fonts with `FontRegistry`.
    pub fn new() -> Self {
        // `mut` is unused when this target never loads system fonts.
        #[cfg_attr(
            not(all(not(target_arch = "wasm32"), feature = "system-fonts")),
            allow(unused_mut)
        )]
        let mut db = bundled_font_db();
        #[cfg(all(not(target_arch = "wasm32"), feature = "system-fonts"))]
        db.load_system_fonts();
        // `fontdb` does not know where iOS and Android keep their fonts.
        // shortcut: no Chinese; iOS has only PingFang in a private outline format (`hvgl`), so apps
        // register their own font until `swash` can read it.
        #[cfg(all(target_os = "ios", feature = "system-fonts"))]
        {
            // The simulator runs on the Mac's file system, with iOS under this folder.
            let root = std::env::var("SIMULATOR_ROOT").unwrap_or_default();
            for dir in ["Core", "CoreAddition", "LanguageSupport", "UnicodeSupport"] {
                db.load_fonts_dir(format!("{root}/System/Library/Fonts/{dir}"));
            }
        }
        #[cfg(all(target_os = "android", feature = "system-fonts"))]
        db.load_fonts_dir("/system/fonts");
        Self::from_db(db)
    }

    /// Initializes a [`TextEngine`] using only the bundled fonts (Geist, JetBrains Mono,
    /// and optional Noto Sans Arabic / Noto Color Emoji), skipping OS system font scanning.
    ///
    /// Useful for deterministic cross-platform rendering tests where installed OS fonts
    /// must not alter fallback glyph selection.
    #[must_use]
    pub fn new_bundled() -> Self {
        Self::from_db(bundled_font_db())
    }

    fn from_db(mut db: cosmic_text::fontdb::Database) -> Self {
        db.set_sans_serif_family("Geist");
        db.set_monospace_family("JetBrains Mono");
        let font_system = FontSystem::new_with_locale_and_db("en-US".to_string(), db);
        Self {
            font_system,
            swash_cache: SwashCache::new(),
            atlas: GlyphAtlas::default(),
            colour_atlas: GlyphAtlas::new_colour(COLOUR_ATLAS_INITIAL_SIZE),
            atlas_overflowed: false,
            consecutive_overflows: 0,
            scratch_alpha: Vec::new(),
            frame: 0,
            measure_cache: HashMap::new(),
            layout_epoch: 0,
            shape_cache: HashMap::new(),
            caret_line_cache: HashMap::new(),
            caret_text_cache: HashMap::new(),
            line_height: crate::theme::FONT_DEFAULT.line_height,
            ui_family: crate::theme::FONT_DEFAULT.ui_family,
            last_glyph_bytes: Vec::new(),
            custom_families: Vec::new(),
            #[cfg(feature = "devtools")]
            shape_lookups: (0, 0),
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

    /// Frees everything that can be computed again.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn drop_caches(&mut self) {
        self.measure_cache = HashMap::new();
        self.shape_cache = HashMap::new();
        self.caret_line_cache = HashMap::new();
        self.caret_text_cache = HashMap::new();
        self.swash_cache = SwashCache::new();
        self.font_system.shape_run_cache = cosmic_text::ShapeRunCache::default();
    }

    /// Changes whenever measurements of existing text may differ, so retained layout trees
    /// know to re-measure every text leaf.
    pub(crate) fn layout_epoch(&self) -> u64 {
        self.layout_epoch
    }

    /// Maps the generic sans tier onto the theme's UI face. Unregistered `Named`
    /// families fall back to the bundled sans (Geist) so unknown names render predictably.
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

    /// Caps how large the glyph atlases may grow based on the active GPU's texture limit (#182).
    pub fn set_max_atlas_size(&mut self, max_texture_dim: u32) {
        self.atlas
            .set_max_size(max_texture_dim.min(ATLAS_DEFAULT_MAX_SIZE));
        self.colour_atlas
            .set_max_size(max_texture_dim.min(COLOUR_ATLAS_DEFAULT_MAX_SIZE));
    }

    /// True when the previous frame overflowed and another pass should evict/repack (#182).
    /// Caps consecutive retries so a pathological frame never pins the GPU at 100%.
    #[must_use]
    pub(crate) fn needs_overflow_retry(&self) -> bool {
        self.atlas_overflowed && self.consecutive_overflows < 2
    }

    /// Compacts the glyph atlas (LRU eviction first, full clear only as fallback) and
    /// advances the recency clock for the new frame (#182).
    pub fn prepare_frame(&mut self) {
        #[cfg(feature = "devtools")]
        {
            self.shape_lookups = (0, 0);
        }
        if self.atlas_overflowed {
            let drawn = self.shape_cache.values().filter(|run| run.0 == self.frame);
            for glyph in drawn.flat_map(|run| &run.1) {
                if glyph.color_glyph {
                    self.colour_atlas.touch(glyph.key);
                } else {
                    self.atlas.touch(glyph.key);
                }
            }
            let evicted = self.atlas.evict_unused() + self.colour_atlas.evict_unused();
            if evicted == 0 {
                self.atlas.clear();
                self.colour_atlas.clear();
            }
            self.shape_cache.clear();
            self.atlas_overflowed = false;
            self.consecutive_overflows = self.consecutive_overflows.saturating_add(1);
        } else {
            self.consecutive_overflows = 0;
        }
        self.frame += 1;
        if self.frame.is_multiple_of(WORD_CACHE_FRAMES) {
            self.font_system.shape_run_cache.trim(0);
        }
        self.atlas.advance_frame();
        self.colour_atlas.advance_frame();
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
        self.measure_text_with_style(content, font_size, weight, family, max_width, false, 0.0)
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
            italic: false,
            spacing_hundredths: 0,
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
}
