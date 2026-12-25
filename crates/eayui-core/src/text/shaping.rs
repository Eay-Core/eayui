//! Text shaping and styled measurement with italic and letter-spacing support (#253).

use cosmic_text::{Buffer, Metrics, Wrap};

use super::{
    CachedGlyph, MAX_MEASURE_CACHE_ENTRIES, MAX_SHAPE_CACHE_ENTRIES, MeasureCacheKey,
    ShapeCacheKey, TextAlign, TextEngine, TextLayout, emoji, glyph_raster, hash_text, italic_attrs,
    text_attrs,
};
use crate::element::{FontFamily, FontWeight};
use crate::text::GlyphInstance;

impl TextEngine {
    /// Returns the logical line height for `font_size`.
    pub fn line_height_for(&self, font_size: f32) -> f32 {
        (font_size.max(1.0) * self.line_height).ceil()
    }

    /// Measures logical width and height for `content` with explicit `weight`, `family`,
    /// `italic`, and `letter_spacing` (in logical pixels).
    #[allow(clippy::too_many_arguments)]
    pub fn measure_text_with_style(
        &mut self,
        content: &str,
        font_size: f32,
        weight: FontWeight,
        family: FontFamily,
        max_width: Option<f32>,
        italic: bool,
        letter_spacing: f32,
    ) -> (f32, f32) {
        let family = self.resolve_family(family);
        let size = font_size.max(1.0);
        let line_height = (size * self.line_height).ceil();
        if content.is_empty() {
            return (4.0, line_height);
        }

        let spacing_hundredths = (letter_spacing * 100.0).round() as i32;
        let cache_key = MeasureCacheKey {
            text_hash: hash_text(content),
            text_len: content.len(),
            size_tenths: (size * 10.0).round() as u32,
            max_w_px: max_width.map(|w| w.max(1.0).round() as u32),
            weight,
            family,
            italic,
            spacing_hundredths,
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
        let attrs = if italic {
            italic_attrs(&self.font_system, text_attrs(weight, family))
        } else {
            text_attrs(weight, family)
        };
        emoji::set_shaped_text(&mut self.font_system, &mut buffer, content, attrs);
        buffer.shape_until_scroll(&mut self.font_system, false);

        let mut max_w: f32 = 0.0;
        let mut line_count: usize = 0;
        for run in buffer.layout_runs() {
            let extra = if letter_spacing != 0.0 {
                run.glyphs.len().saturating_sub(1) as f32 * letter_spacing
            } else {
                0.0
            };
            max_w = max_w.max((run.line_w + extra).max(0.0));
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

    /// Shapes `content` with explicit `weight` and `family` into `out`, start-aligned.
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
        self.shape_text_aligned_into(
            content,
            x,
            y,
            max_width,
            font_size,
            weight,
            family,
            scale_factor,
            TextAlign::Start,
            color,
            out,
        );
    }

    /// Shapes `content` like [`Self::shape_text_styled_into`], aligning each line to `align`
    /// within `max_width` (alignment has no effect without a width).
    #[allow(clippy::too_many_arguments)]
    pub fn shape_text_aligned_into(
        &mut self,
        content: &str,
        x: f32,
        y: f32,
        max_width: Option<f32>,
        font_size: f32,
        weight: FontWeight,
        family: FontFamily,
        scale_factor: f32,
        align: TextAlign,
        color: [f32; 4],
        out: &mut Vec<GlyphInstance>,
    ) {
        self.shape_text_with_layout_into(
            content,
            x,
            y,
            max_width,
            font_size,
            weight,
            family,
            scale_factor,
            TextLayout {
                align,
                ..TextLayout::default()
            },
            color,
            out,
        );
    }

    /// Shapes `content` with full [`TextLayout`] options (`align`, `italic`, `letter_spacing`).
    #[allow(clippy::too_many_arguments)]
    pub fn shape_text_with_layout_into(
        &mut self,
        content: &str,
        x: f32,
        y: f32,
        max_width: Option<f32>,
        font_size: f32,
        weight: FontWeight,
        family: FontFamily,
        scale_factor: f32,
        layout: TextLayout,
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
        let spacing_hundredths = (layout.letter_spacing * 100.0).round() as i32;
        // Already cut to its width with the letter spacing, which wrapping here would not count.
        let one_line = layout.max_lines == Some(1);

        let cache_key = ShapeCacheKey {
            text_hash: hash_text(content),
            text_len: content.len(),
            size_tenths: (font_size.max(1.0) * 10.0).round() as u32,
            max_w_px: max_width.map(|w| w.max(1.0).round() as u32),
            scale_hundredths: (scale * 100.0).round() as u32,
            weight,
            family,
            align: layout.align,
            italic: layout.italic,
            spacing_hundredths,
            one_line,
        };

        if let Some(cached) = self.shape_cache.get(&cache_key) {
            #[cfg(feature = "devtools")]
            {
                self.shape_lookups.0 += 1;
            }
            out.reserve(cached.len());
            for g in cached {
                if g.color_glyph {
                    self.colour_atlas.touch(g.key);
                } else {
                    self.atlas.touch(g.key);
                }
                self.last_glyph_bytes.push(g.byte);
                out.push(GlyphInstance {
                    rect: [origin_x + g.rel_x, origin_y + g.rel_y, g.width, g.height],
                    uv_rect: g.uv_rect,
                    color,
                    transform: crate::element::transform::TRANSFORM_IDENTITY,
                    clip_rect: [0.0; 4],
                    clip_radii: [0.0; 4],
                    color_glyph: f32::from(g.color_glyph),
                });
            }
            return;
        }
        #[cfg(feature = "devtools")]
        {
            self.shape_lookups.1 += 1;
        }

        let phys_font_size = (font_size * scale).max(1.0);
        let (raster_font_size, glyph_scale) = if phys_font_size > glyph_raster::MAX_RASTER_FONT_SIZE
        {
            (
                glyph_raster::MAX_RASTER_FONT_SIZE,
                phys_font_size / glyph_raster::MAX_RASTER_FONT_SIZE,
            )
        } else {
            (phys_font_size, 1.0)
        };
        let phys_line_height = (raster_font_size * self.line_height).ceil();
        let metrics = Metrics::new(raster_font_size, phys_line_height);

        let mut buffer = Buffer::new(&mut self.font_system, metrics);
        buffer.set_wrap(
            &mut self.font_system,
            if max_width.is_some() && !one_line {
                Wrap::WordOrGlyph
            } else {
                Wrap::None
            },
        );
        buffer.set_size(
            &mut self.font_system,
            max_width.map(|w| (w * scale / glyph_scale).max(1.0)),
            None,
        );
        let attrs = if layout.italic {
            italic_attrs(&self.font_system, text_attrs(weight, family))
        } else {
            text_attrs(weight, family)
        };
        emoji::set_shaped_text(&mut self.font_system, &mut buffer, content, attrs);
        if let Some(line_align) = layout.align.line_align() {
            for line in &mut buffer.lines {
                line.set_align(Some(line_align));
            }
        }
        buffer.shape_until_scroll(&mut self.font_system, false);

        let phys_spacing = layout.letter_spacing * scale;
        let mut cached_glyphs: Vec<CachedGlyph> = Vec::new();
        let mut run_overflowed = false;
        for run in buffer.layout_runs() {
            let line_y = run.line_y;
            let extra_w = run.glyphs.len().saturating_sub(1) as f32 * phys_spacing;
            let align_shift = match layout.align {
                TextAlign::Center => -extra_w * 0.5,
                TextAlign::End => -extra_w,
                TextAlign::Start | TextAlign::Justify => 0.0,
            };
            for (glyph_idx, glyph) in run.glyphs.iter().enumerate() {
                let physical_glyph = glyph.physical((0.0, line_y), 1.0);
                let key = physical_glyph.cache_key;

                if let Some(placed) = self.glyph_placement(key) {
                    if let Some(factor) = placed.uv_scale {
                        glyph_raster::rescale_glyph_uvs(out, placed.color_glyph, factor);
                        for cg in &mut cached_glyphs {
                            if cg.color_glyph == placed.color_glyph {
                                for u in &mut cg.uv_rect {
                                    *u *= factor;
                                }
                            }
                        }
                        self.shape_cache.clear();
                    }
                    let entry = placed.entry;
                    let spacing_x = glyph_idx as f32 * phys_spacing + align_shift;
                    let rel_x = (physical_glyph.x + entry.left) as f32 * glyph_scale + spacing_x;
                    let rel_y = (physical_glyph.y - entry.top) as f32 * glyph_scale;
                    let (draw_w, draw_h) =
                        placed.display_size.unwrap_or((entry.width, entry.height));
                    let width = draw_w as f32 * glyph_scale;
                    let height = draw_h as f32 * glyph_scale;
                    let atlas = if placed.color_glyph {
                        &self.colour_atlas
                    } else {
                        &self.atlas
                    };
                    let uv_rect = atlas.uv_rect(entry);
                    cached_glyphs.push(CachedGlyph {
                        key,
                        rel_x,
                        rel_y,
                        width,
                        height,
                        uv_rect,
                        byte: glyph.start as u32,
                        color_glyph: placed.color_glyph,
                    });
                    self.last_glyph_bytes.push(glyph.start as u32);
                    out.push(GlyphInstance {
                        rect: [origin_x + rel_x, origin_y + rel_y, width, height],
                        uv_rect,
                        color,
                        transform: crate::element::transform::TRANSFORM_IDENTITY,
                        clip_rect: [0.0; 4],
                        clip_radii: [0.0; 4],
                        color_glyph: f32::from(placed.color_glyph),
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
