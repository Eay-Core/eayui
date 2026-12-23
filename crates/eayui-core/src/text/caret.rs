//! Caret geometry for editable text: where each character boundary sits after
//! shaping (wrapping included), and which boundary a pointer position hits.
//!
//! Right-to-left glyphs put a character's logical start on its right edge, so the
//! caret walks right-to-left through Arabic and Hebrew runs (#177). Results are
//! cached per hard line (`\n`-separated), so editing one line of a long field only
//! shapes that line again (#183).

use super::{FontFamily, FontWeight, TextEngine, text_attrs};
use cosmic_text::{Buffer, Metrics, Wrap};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// Maximum number of cached hard lines before the line cache is cleared.
const MAX_CARET_LINE_ENTRIES: usize = 8192;
/// Maximum number of cached whole-text results before the cache is cleared.
const MAX_CARET_TEXT_ENTRIES: usize = 64;

/// Position of one character boundary, relative to the text node origin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CaretStop {
    /// Horizontal offset in logical pixels.
    pub x: f32,
    /// Top of the visual line in logical pixels.
    pub top: f32,
    /// Visual line height in logical pixels.
    pub height: f32,
}

/// One shaped hard line: stops relative to the line's own top, plus its height.
#[derive(Debug, Clone)]
pub(crate) struct LineStops {
    stops: Vec<CaretStop>,
    height: f32,
}

/// Cache key for one hard line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct CaretLineKey {
    text: u64,
    len: usize,
    size_tenths: u32,
    max_w_px: Option<u32>,
    one_line: bool,
    line_height_px: u32,
    weight: FontWeight,
    family: FontFamily,
}

/// Cache key for a whole text (every hard line joined).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct CaretTextKey {
    text: u64,
    len: usize,
    size_tenths: u32,
    max_w_px: Option<u32>,
    one_line: bool,
    line_height_px: u32,
    weight: FontWeight,
    family: FontFamily,
}

fn hash_text(s: &str) -> u64 {
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

impl TextEngine {
    /// One [`CaretStop`] per char boundary (`chars + 1` entries) for `content`
    /// laid out like the renderer does (`max_width` = wrap width).
    pub fn caret_stops(
        &mut self,
        content: &str,
        font_size: f32,
        weight: FontWeight,
        family: FontFamily,
        max_width: Option<f32>,
    ) -> Vec<CaretStop> {
        self.caret_stops_in(content, font_size, weight, family, max_width, false)
    }

    /// Like [`Self::caret_stops`]; with `one_line` the text never wraps at `max_width`.
    pub(crate) fn caret_stops_in(
        &mut self,
        content: &str,
        font_size: f32,
        weight: FontWeight,
        family: FontFamily,
        max_width: Option<f32>,
        one_line: bool,
    ) -> Vec<CaretStop> {
        let size = font_size.max(1.0);
        let line_height = (size * self.line_height).ceil();
        let family = self.resolve_family(family);
        let max_w_px = max_width.map(|w| w.max(1.0).to_bits());
        let text_key = CaretTextKey {
            text: hash_text(content),
            len: content.len(),
            size_tenths: (size * 10.0) as u32,
            max_w_px,
            one_line,
            line_height_px: line_height.to_bits(),
            weight,
            family,
        };
        if let Some(hit) = self.caret_text_cache.get(&text_key) {
            return hit.clone();
        }

        let mut stops = Vec::with_capacity(content.chars().count() + 1);
        let mut top = 0.0f32;
        for line in content.split('\n') {
            let key = CaretLineKey {
                text: hash_text(line),
                len: line.len(),
                size_tenths: text_key.size_tenths,
                max_w_px,
                one_line,
                line_height_px: text_key.line_height_px,
                weight,
                family,
            };
            let shaped = match self.caret_line_cache.get(&key) {
                Some(hit) => hit.clone(),
                None => {
                    let shaped = self.shape_line_stops(
                        line,
                        size,
                        line_height,
                        weight,
                        family,
                        max_width,
                        one_line,
                    );
                    if self.caret_line_cache.len() >= MAX_CARET_LINE_ENTRIES {
                        self.caret_line_cache.clear();
                    }
                    self.caret_line_cache.insert(key, shaped.clone());
                    shaped
                }
            };
            // Every hard line keeps all its stops: the one after a line's last char
            // and the next line's first stop sit on either side of the `\n`.
            stops.extend(shaped.stops.iter().map(|s| CaretStop {
                x: s.x,
                top: s.top + top,
                height: s.height,
            }));
            top += shaped.height;
        }

        if self.caret_text_cache.len() >= MAX_CARET_TEXT_ENTRIES {
            self.caret_text_cache.clear();
        }
        self.caret_text_cache.insert(text_key, stops.clone());
        stops
    }

    /// Shapes one hard line (no `\n`) and returns its caret stops.
    #[allow(clippy::too_many_arguments)]
    fn shape_line_stops(
        &mut self,
        line: &str,
        size: f32,
        line_height: f32,
        weight: FontWeight,
        family: FontFamily,
        max_width: Option<f32>,
        one_line: bool,
    ) -> LineStops {
        let mut buffer = Buffer::new(&mut self.font_system, Metrics::new(size, line_height));
        let wrap = if max_width.is_some() && !one_line {
            Wrap::WordOrGlyph
        } else {
            Wrap::None
        };
        buffer.set_wrap(&mut self.font_system, wrap);
        buffer.set_size(&mut self.font_system, max_width.map(|w| w.max(1.0)), None);
        super::emoji::set_shaped_text(
            &mut self.font_system,
            &mut buffer,
            line,
            text_attrs(weight, family),
        );
        buffer.shape_until_scroll(&mut self.font_system, false);

        // Byte offset -> char index.
        let mut char_of_byte = vec![0usize; line.len() + 1];
        let mut n_chars = 0;
        for (i, (b, _)) in line.char_indices().enumerate() {
            char_of_byte[b] = i;
            n_chars = i + 1;
        }
        char_of_byte[line.len()] = n_chars;

        let mut stops: Vec<Option<CaretStop>> = vec![None; n_chars + 1];
        let mut height = 0.0f32;
        let mut rtl_line = false;
        for run in buffer.layout_runs() {
            let at = |x: f32| CaretStop {
                x,
                top: run.line_top,
                height: run.line_height,
            };
            height = height.max(run.line_top + run.line_height);
            rtl_line |= run.rtl;
            if run.glyphs.is_empty() {
                stops[0].get_or_insert(at(if run.rtl { run.line_w } else { 0.0 }));
            }
            for g in run.glyphs {
                let (cs, ce) = (char_of_byte[g.start], char_of_byte[g.end]);
                // Logical start / end edges: RTL glyphs begin on their right edge.
                let (x_start, x_end) = if g.level.is_rtl() {
                    (g.x + g.w, g.x)
                } else {
                    (g.x, g.x + g.w)
                };
                // A glyph start wins (so a wrapped line's first char sits at its new line).
                stops[cs] = Some(at(x_start));
                let span = (ce - cs).max(1) as f32;
                // Chars inside a ligature / cluster share the glyph width evenly.
                for (k, stop) in stops.iter_mut().enumerate().take(ce).skip(cs + 1) {
                    let f = (k - cs) as f32 / span;
                    stop.get_or_insert(at(x_start + (x_end - x_start) * f));
                }
                stops[ce].get_or_insert(at(x_end));
            }
        }
        let height = if height > 0.0 { height } else { line_height };
        let mut last = CaretStop {
            x: 0.0,
            top: 0.0,
            height: line_height,
        };
        // Unfilled boundaries (e.g. inside a cluster cosmic-text merged) follow the
        // previous stop; an RTL line with no glyphs starts at its right edge.
        if rtl_line && stops[0].is_none() {
            last.x = 0.0;
        }
        let stops = stops
            .into_iter()
            .map(|s| {
                last = s.unwrap_or(last);
                last
            })
            .collect();
        LineStops { stops, height }
    }

    /// Drops every cached caret position (font, line height or face changed).
    pub(crate) fn clear_caret_caches(&mut self) {
        self.caret_line_cache.clear();
        self.caret_text_cache.clear();
    }

    /// Number of hard lines shaped since the caches were created (tests, benchmarks).
    #[cfg(test)]
    pub(crate) fn caret_lines_shaped(&self) -> usize {
        self.caret_line_cache.len()
    }
}

/// Char boundary nearest to `(x, y)` (relative to the text origin): the closest
/// line first, then the closest x on it.
#[must_use]
pub fn caret_index_at(stops: &[CaretStop], x: f32, y: f32) -> usize {
    let line_dist = |s: &CaretStop| {
        if y < s.top {
            s.top - y
        } else if y > s.top + s.height {
            y - s.top - s.height
        } else {
            0.0
        }
    };
    let best_line = stops.iter().map(line_dist).fold(f32::INFINITY, f32::min);
    stops
        .iter()
        .enumerate()
        .filter(|(_, s)| (line_dist(s) - best_line).abs() < 0.5)
        .min_by(|a, b| (a.1.x - x).abs().total_cmp(&(b.1.x - x).abs()))
        .map_or(0, |(i, _)| i)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stops_grow_left_to_right_and_hit_back() {
        let mut te = TextEngine::new();
        let stops = te.caret_stops(
            "hello world",
            14.0,
            FontWeight::Regular,
            FontFamily::Sans,
            None,
        );
        assert_eq!(stops.len(), 12);
        assert!(stops.windows(2).all(|w| w[1].x > w[0].x), "{stops:?}");
        for (i, s) in stops.iter().enumerate() {
            assert_eq!(caret_index_at(&stops, s.x + 0.5, s.top + 1.0), i);
        }
    }

    #[test]
    fn newline_moves_following_chars_to_the_next_line() {
        let mut te = TextEngine::new();
        let stops = te.caret_stops("ab\ncd", 14.0, FontWeight::Regular, FontFamily::Sans, None);
        assert_eq!(stops.len(), 6);
        assert!(stops[3].top > stops[0].top);
        assert_eq!(stops[3].x, 0.0);
        assert_eq!(caret_index_at(&stops, 999.0, stops[3].top + 1.0), 5);
    }

    #[test]
    fn trailing_newline_puts_the_caret_on_a_new_measured_line() {
        let mut te = TextEngine::new();
        let stops = te.caret_stops("ab\n", 14.0, FontWeight::Regular, FontFamily::Sans, None);
        assert_eq!(stops.len(), 4);
        assert!(stops[3].top > stops[0].top, "{stops:?}");
        assert_eq!(stops[3].x, 0.0);
        let (_, one) =
            te.measure_text_styled("ab", 14.0, FontWeight::Regular, FontFamily::Sans, None);
        let (_, two) =
            te.measure_text_styled("ab\n", 14.0, FontWeight::Regular, FontFamily::Sans, None);
        assert!(
            two > one,
            "the empty last line must take height ({one} vs {two})"
        );
    }

    #[test]
    fn rtl_caret_starts_at_the_right_edge_and_ends_at_the_left() {
        let mut te = TextEngine::new();
        let text = "مرحبا";
        let stops = te.caret_stops(text, 16.0, FontWeight::Regular, FontFamily::Sans, None);
        let (w, _) =
            te.measure_text_styled(text, 16.0, FontWeight::Regular, FontFamily::Sans, None);
        assert_eq!(stops.len(), text.chars().count() + 1);
        assert!(
            (stops[0].x - w).abs() < 1.5,
            "first stop {} should sit at the right edge {w}",
            stops[0].x
        );
        assert!(stops.last().unwrap().x.abs() < 1.5, "{stops:?}");
        assert!(
            stops.windows(2).all(|p| p[1].x <= p[0].x + 1e-3)
                && stops[0].x > stops.last().unwrap().x + 1.0,
            "RTL stops walk right to left: {stops:?}"
        );
        // Clicking the right half of the first letter places the caret before it.
        assert_eq!(caret_index_at(&stops, stops[0].x - 0.5, 2.0), 0);
    }

    #[test]
    fn mixed_ltr_and_rtl_stops_cover_every_boundary() {
        let mut te = TextEngine::new();
        let text = "ab مرحبا cd";
        let stops = te.caret_stops(text, 16.0, FontWeight::Regular, FontFamily::Sans, None);
        assert_eq!(stops.len(), text.chars().count() + 1);
        assert!(
            stops[1].x > stops[0].x,
            "Latin part still runs left to right"
        );
        // The Arabic word runs right to left between the Latin words.
        assert!(stops[7].x < stops[3].x, "{stops:?}");
    }

    #[test]
    fn unchanged_lines_are_not_shaped_again_after_an_edit() {
        let mut te = TextEngine::new();
        let before = "alpha\nbravo\ncharlie";
        te.caret_stops(before, 14.0, FontWeight::Regular, FontFamily::Sans, None);
        let shaped = te.caret_lines_shaped();
        assert_eq!(shaped, 3);
        // Editing only the middle line shapes exactly one new line.
        te.caret_stops(
            "alpha\nbravo!\ncharlie",
            14.0,
            FontWeight::Regular,
            FontFamily::Sans,
            None,
        );
        assert_eq!(te.caret_lines_shaped(), shaped + 1);
        // Asking again shapes nothing.
        te.caret_stops(
            "alpha\nbravo!\ncharlie",
            14.0,
            FontWeight::Regular,
            FontFamily::Sans,
            None,
        );
        assert_eq!(te.caret_lines_shaped(), shaped + 1);
    }
}
