//! Rich-text paragraphs with mixed per-span styles and clickable links (#254).

use cosmic_text::{Attrs, Buffer, Metrics, Shaping, Wrap};

use super::{TextEngine, TextLayout, glyph_raster, italic_attrs, text_attrs};
use crate::element::{Action, ActionId, FontFamily, FontWeight};
use crate::text::GlyphInstance;
use crate::theme::Rgba;

/// One styled span inside a rich-text paragraph (`rich_text` / `Rich(...)` in `ui!`) (#254).
#[derive(Debug, Clone, PartialEq)]
pub struct TextSpan {
    /// UTF-8 text of this span.
    pub text: String,
    /// Optional foreground colour override (inherits the paragraph colour when `None`).
    pub color: Option<Rgba>,
    /// Optional font weight override.
    pub weight: Option<FontWeight>,
    /// Optional font family override.
    pub family: Option<FontFamily>,
    /// Optional font size override in logical pixels (inherits the paragraph size when `None`).
    pub size: Option<f32>,
    /// Optional italic override (`None` inherits the paragraph's `italic` flag).
    pub italic: Option<bool>,
    /// Draws an underline beneath this span's glyphs.
    pub underline: bool,
    /// Draws a strikethrough across this span's glyphs.
    pub strikethrough: bool,
    /// Optional click action (e.g. a clickable link).
    pub on_click: Option<ActionId>,
}

impl TextSpan {
    /// Creates a plain span inheriting all paragraph defaults.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            color: None,
            weight: None,
            family: None,
            size: None,
            italic: None,
            underline: false,
            strikethrough: false,
            on_click: None,
        }
    }

    /// Creates an underlined, coloured link span that dispatches `action` on click.
    pub fn link(text: impl Into<String>, color: Rgba, action: impl Into<Action>) -> Self {
        Self::new(text).color(color).underline().on_click(action)
    }

    /// Sets the span's foreground colour.
    #[must_use]
    pub fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }

    /// Sets the span's font weight.
    #[must_use]
    pub fn weight(mut self, weight: FontWeight) -> Self {
        self.weight = Some(weight);
        self
    }

    /// Shorthand for `.weight(FontWeight::Bold)`.
    #[must_use]
    pub fn bold(self) -> Self {
        self.weight(FontWeight::Bold)
    }

    /// Sets the span's font family.
    #[must_use]
    pub fn family(mut self, family: FontFamily) -> Self {
        self.family = Some(family);
        self
    }

    /// Sets the span's font size in logical pixels.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }

    /// Renders this span in italic.
    #[must_use]
    pub fn italic(mut self) -> Self {
        self.italic = Some(true);
        self
    }

    /// Draws an underline beneath this span.
    #[must_use]
    pub fn underline(mut self) -> Self {
        self.underline = true;
        self
    }

    /// Draws a strikethrough across this span.
    #[must_use]
    pub fn strikethrough(mut self) -> Self {
        self.strikethrough = true;
        self
    }

    /// Dispatches `action` when this span is clicked.
    #[must_use]
    pub fn on_click(mut self, action: impl Into<Action>) -> Self {
        self.on_click = Some(action.into().id());
        self
    }
}

/// Cumulative end-byte offsets for `spans` (in the concatenated text).
fn span_end_bytes(spans: &[TextSpan]) -> Vec<usize> {
    let mut ends = Vec::with_capacity(spans.len());
    let mut acc = 0;
    for s in spans {
        acc += s.text.len();
        ends.push(acc);
    }
    ends
}

/// Maps a byte offset inside the concatenated span text to its span index.
fn span_index_for_byte(ends: &[usize], byte: usize) -> usize {
    let i = ends.partition_point(|&end| end <= byte);
    i.min(ends.len().saturating_sub(1))
}

/// Truncates `spans` to at most `max_bytes` (on a UTF-8 char boundary), optionally appending `…`.
pub(crate) fn slice_rich_spans(
    spans: &[TextSpan],
    max_bytes: usize,
    ellipsis: bool,
) -> Vec<TextSpan> {
    let mut out = Vec::new();
    let mut remaining = max_bytes;
    for span in spans {
        if remaining == 0 {
            break;
        }
        if span.text.len() <= remaining {
            out.push(span.clone());
            remaining -= span.text.len();
        } else {
            let mut cut = remaining;
            while cut > 0 && !span.text.is_char_boundary(cut) {
                cut -= 1;
            }
            let mut s = span.clone();
            s.text = span.text[..cut].trim_end().to_owned();
            out.push(s);
            break;
        }
    }
    if ellipsis {
        if let Some(last) = out.last_mut() {
            let trimmed = last.text.trim_end().to_owned();
            last.text = format!("{trimmed}…");
        } else if let Some(first) = spans.first() {
            let mut s = first.clone();
            s.text = "…".to_owned();
            out.push(s);
        }
    }
    out
}

impl TextEngine {
    /// Builds a shaped `cosmic_text::Buffer` for `spans` at the given scale.
    fn build_rich_buffer(
        &mut self,
        spans: &[TextSpan],
        default_size: f32,
        max_width: Option<f32>,
        scale: f32,
        layout: TextLayout,
    ) -> Buffer {
        let base_size = (default_size.max(1.0) * scale).max(1.0);
        let base_lh = (base_size * self.line_height).ceil();
        let mut buffer = Buffer::new(&mut self.font_system, Metrics::new(base_size, base_lh));
        buffer.set_wrap(
            &mut self.font_system,
            // One line is cut to its width with the letter spacing, which wrapping does not count.
            if max_width.is_some() && layout.max_lines != Some(1) {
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
        let default_fam = self.resolve_family(FontFamily::Sans);
        let default_attrs = if layout.italic {
            italic_attrs(
                &self.font_system,
                text_attrs(FontWeight::Regular, default_fam),
            )
        } else {
            text_attrs(FontWeight::Regular, default_fam)
        };
        let rich: Vec<(&str, Attrs<'static>)> = spans
            .iter()
            .map(|s| {
                let weight = s.weight.unwrap_or(FontWeight::Regular);
                let fam = self.resolve_family(s.family.unwrap_or(FontFamily::Sans));
                let mut attrs = text_attrs(weight, fam);
                if s.italic.unwrap_or(layout.italic) {
                    attrs = italic_attrs(&self.font_system, attrs);
                }
                if let Some(sz) = s.size {
                    let ps = (sz.max(1.0) * scale).max(1.0);
                    let plh = (ps * self.line_height).ceil();
                    attrs = attrs.metrics(Metrics::new(ps, plh));
                }
                (s.text.as_str(), attrs)
            })
            .collect();
        buffer.set_rich_text(
            &mut self.font_system,
            rich,
            default_attrs,
            Shaping::Advanced,
        );
        if let Some(line_align) = layout.align.line_align() {
            for line in &mut buffer.lines {
                line.set_align(Some(line_align));
            }
        }
        buffer.shape_until_scroll(&mut self.font_system, false);
        buffer
    }

    /// Measures logical `(width, height)` for a rich-text paragraph.
    pub fn measure_rich_text(
        &mut self,
        spans: &[TextSpan],
        default_size: f32,
        max_width: Option<f32>,
        layout: TextLayout,
    ) -> (f32, f32) {
        let base_lh = self.line_height_for(default_size);
        if spans.iter().all(|s| s.text.is_empty()) {
            return (4.0, base_lh);
        }
        let buffer = self.build_rich_buffer(spans, default_size, max_width, 1.0, layout);
        let mut max_w: f32 = 0.0;
        let mut total_h: f32 = 0.0;
        let mut lines: usize = 0;
        for run in buffer.layout_runs() {
            let extra = if layout.letter_spacing != 0.0 {
                run.glyphs.len().saturating_sub(1) as f32 * layout.letter_spacing
            } else {
                0.0
            };
            max_w = max_w.max((run.line_w + extra).max(0.0));
            total_h = total_h.max(run.line_top + run.line_height);
            lines += 1;
        }
        let h = if lines == 0 {
            base_lh
        } else {
            total_h.max(lines as f32 * base_lh)
        };
        (max_w.ceil().max(4.0), h.ceil())
    }

    /// Cuts `spans` to at most `max_lines` wrapped lines at `max_width`, appending `…` when cut.
    pub fn fit_rich_to_lines(
        &mut self,
        spans: &[TextSpan],
        default_size: f32,
        max_width: f32,
        max_lines: u32,
        layout: TextLayout,
    ) -> Vec<TextSpan> {
        let max_lines = max_lines.max(1);
        let layout = TextLayout {
            max_lines: Some(max_lines),
            ..layout
        };
        let fits = |engine: &mut Self, sp: &[TextSpan]| -> bool {
            if sp.iter().all(|s| s.text.is_empty()) {
                return true;
            }
            let width = Some(max_width);
            let buf = engine.build_rich_buffer(sp, default_size, width, 1.0, layout);
            if max_lines > 1 {
                return buf.layout_runs().count() <= max_lines as usize;
            }
            buf.layout_runs().count() <= 1
                && engine.measure_rich_text(sp, default_size, width, layout).0 <= max_width.ceil()
        };
        if fits(self, spans) {
            return spans.to_vec();
        }
        let total: String = spans.iter().map(|s| s.text.as_str()).collect();
        let starts: Vec<usize> = total.char_indices().map(|(i, _)| i).collect();
        let (mut lo, mut hi) = (0, starts.len());
        while lo + 1 < hi {
            let mid = (lo + hi) / 2;
            let candidate = slice_rich_spans(spans, starts[mid], true);
            if fits(self, &candidate) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        slice_rich_spans(spans, starts[lo], true)
    }

    /// Shapes a rich-text paragraph into `out`, returning the span index of each appended glyph.
    #[allow(clippy::too_many_arguments)]
    pub fn shape_rich_text_into(
        &mut self,
        spans: &[TextSpan],
        x: f32,
        y: f32,
        max_width: Option<f32>,
        default_size: f32,
        default_color: Rgba,
        scale_factor: f32,
        layout: TextLayout,
        opacity: f32,
        out: &mut Vec<GlyphInstance>,
    ) -> Vec<usize> {
        self.last_glyph_bytes.clear();
        let mut glyph_spans = Vec::new();
        if spans.iter().all(|s| s.text.is_empty()) {
            return glyph_spans;
        }
        let scale = scale_factor.max(0.1);
        let origin_x = (x * scale).round();
        let origin_y = (y * scale).round();
        let ends = span_end_bytes(spans);
        let buffer = self.build_rich_buffer(spans, default_size, max_width, scale, layout);
        let phys_spacing = layout.letter_spacing * scale;

        // Track cumulative byte offset of each hard line in `buffer.lines`.
        let mut line_byte_offsets = Vec::with_capacity(buffer.lines.len());
        let mut acc = 0usize;
        for (i, line) in buffer.lines.iter().enumerate() {
            line_byte_offsets.push(acc);
            acc += line.text().len();
            if i + 1 < buffer.lines.len() {
                acc += 1; // '\n'
            }
        }

        for run in buffer.layout_runs() {
            let line_base = line_byte_offsets.get(run.line_i).copied().unwrap_or(0);
            let line_y = run.line_y;
            let extra_w = run.glyphs.len().saturating_sub(1) as f32 * phys_spacing;
            let align_shift = match layout.align {
                super::TextAlign::Center => -extra_w * 0.5,
                super::TextAlign::End => -extra_w,
                super::TextAlign::Start | super::TextAlign::Justify => 0.0,
            };
            for (glyph_idx, glyph) in run.glyphs.iter().enumerate() {
                let physical_glyph = glyph.physical((0.0, line_y), 1.0);
                let key = physical_glyph.cache_key;
                if let Some(placed) = self.glyph_placement(key) {
                    if let Some(factor) = placed.uv_scale {
                        glyph_raster::rescale_glyph_uvs(out, placed.color_glyph, factor);
                        self.shape_cache.clear();
                    }
                    let entry = placed.entry;
                    let spacing_x = glyph_idx as f32 * phys_spacing + align_shift;
                    let rel_x = (physical_glyph.x + entry.left) as f32 + spacing_x;
                    let rel_y = (physical_glyph.y - entry.top) as f32;
                    let (draw_w, draw_h) =
                        placed.display_size.unwrap_or((entry.width, entry.height));
                    let atlas = if placed.color_glyph {
                        &self.colour_atlas
                    } else {
                        &self.atlas
                    };
                    let uv_rect = atlas.uv_rect(entry);
                    let byte = line_base + glyph.start;
                    let span_idx = span_index_for_byte(&ends, byte);
                    let c = spans[span_idx].color.unwrap_or(default_color);
                    let color = c.with_alpha(c.a * opacity).to_array();
                    self.last_glyph_bytes.push(byte as u32);
                    glyph_spans.push(span_idx);
                    out.push(GlyphInstance {
                        rect: [
                            origin_x + rel_x,
                            origin_y + rel_y,
                            draw_w as f32,
                            draw_h as f32,
                        ],
                        uv_rect,
                        color,
                        transform: crate::element::transform::TRANSFORM_IDENTITY,
                        clip_rect: [0.0; 4],
                        clip_radii: [0.0; 4],
                        color_glyph: f32::from(placed.color_glyph),
                    });
                }
            }
        }
        glyph_spans
    }

    /// Maps a local point `(rel_x, rel_y)` inside a rich-text paragraph to the hit span index.
    pub fn rich_span_at(
        &mut self,
        spans: &[TextSpan],
        default_size: f32,
        max_width: Option<f32>,
        layout: TextLayout,
        rel_x: f32,
        rel_y: f32,
    ) -> Option<usize> {
        if spans.is_empty() {
            return None;
        }
        let buffer = self.build_rich_buffer(spans, default_size, max_width, 1.0, layout);
        let cursor = buffer.hit(rel_x, rel_y)?;
        let mut byte = 0usize;
        for (i, line) in buffer.lines.iter().enumerate() {
            if i == cursor.line {
                byte += cursor.index;
                break;
            }
            byte += line.text().len() + 1;
        }
        let ends = span_end_bytes(spans);
        if ends.last().copied().unwrap_or(0) == 0 {
            return None;
        }
        Some(span_index_for_byte(&ends, byte))
    }
}

/// Hit-tests clickable link spans inside rich-text nodes at logical `(x, y)` (#254).
pub(crate) fn hit_test_rich_link(
    arena: &crate::element::UiArena,
    text_engine: &mut TextEngine,
    x: f32,
    y: f32,
) -> Option<ActionId> {
    for node in arena.nodes.iter().rev() {
        let Some(spans) = &node.style.rich_spans else {
            continue;
        };
        if !spans.iter().any(|s| s.on_click.is_some()) {
            continue;
        }
        let b = node.computed_bounds;
        if !b.contains(x, y) {
            continue;
        }
        if let Some(clip) = node.clip_rect
            && !clip.contains(x, y)
        {
            continue;
        }
        let crate::element::NodeKind::Text { font_size, .. } = &node.kind else {
            continue;
        };
        let max_width = (!node.style.no_wrap && b.width > 0.0).then_some(b.width + 1.0);
        let layout = node.style.text_layout;
        let shown: std::borrow::Cow<'_, [TextSpan]> = match (layout.max_lines, max_width) {
            (Some(lines), Some(width)) => std::borrow::Cow::Owned(
                text_engine.fit_rich_to_lines(spans, *font_size, width, lines, layout),
            ),
            _ => std::borrow::Cow::Borrowed(spans.as_slice()),
        };
        if let Some(idx) =
            text_engine.rich_span_at(&shown, *font_size, max_width, layout, x - b.x, y - b.y)
            && let Some(action) = shown.get(idx).and_then(|s| s.on_click)
        {
            return Some(action);
        }
    }
    None
}
