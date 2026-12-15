//! Caret geometry for editable text: where each character boundary sits after
//! shaping (wrapping included), and which boundary a pointer position hits.

use super::{TextEngine, text_attrs};
use crate::element::{FontFamily, FontWeight};
use cosmic_text::{Buffer, Metrics, Shaping, Wrap};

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
        let size = font_size.max(1.0);
        let line_height = (size * self.line_height).ceil();
        let family = self.resolve_family(family);
        let mut buffer = Buffer::new(&mut self.font_system, Metrics::new(size, line_height));
        let wrap = if max_width.is_some() {
            Wrap::WordOrGlyph
        } else {
            Wrap::None
        };
        buffer.set_wrap(&mut self.font_system, wrap);
        buffer.set_size(&mut self.font_system, max_width.map(|w| w.max(1.0)), None);
        buffer.set_text(
            &mut self.font_system,
            content,
            text_attrs(weight, family),
            Shaping::Advanced,
        );
        buffer.shape_until_scroll(&mut self.font_system, false);

        // Byte offset -> char index, and the byte offset where each `\n` line starts.
        let mut char_of_byte = vec![0usize; content.len() + 1];
        let mut n_chars = 0;
        for (i, (b, _)) in content.char_indices().enumerate() {
            char_of_byte[b] = i;
            n_chars = i + 1;
        }
        char_of_byte[content.len()] = n_chars;
        let mut line_starts = vec![0usize];
        line_starts.extend(content.match_indices('\n').map(|(b, _)| b + 1));

        let mut stops: Vec<Option<CaretStop>> = vec![None; n_chars + 1];
        for run in buffer.layout_runs() {
            let base = line_starts.get(run.line_i).copied().unwrap_or(0);
            let at = |x: f32| CaretStop {
                x,
                top: run.line_top,
                height: run.line_height,
            };
            if run.glyphs.is_empty() {
                stops[char_of_byte[base]].get_or_insert(at(0.0));
            }
            for g in run.glyphs {
                let (cs, ce) = (char_of_byte[base + g.start], char_of_byte[base + g.end]);
                // A glyph start wins (so a wrapped line's first char sits at its new line).
                stops[cs] = Some(at(g.x));
                let span = (ce - cs).max(1) as f32;
                // Chars inside a ligature / cluster share the glyph width evenly.
                for (k, stop) in stops.iter_mut().enumerate().take(ce).skip(cs + 1) {
                    stop.get_or_insert(at(g.x + g.w * (k - cs) as f32 / span));
                }
                stops[ce].get_or_insert(at(g.x + g.w));
            }
        }
        // cosmic-text lays out no run for an empty last line: put the caret after a
        // trailing newline at the start of a fresh line below.
        if content.ends_with('\n') {
            let top = buffer
                .layout_runs()
                .map(|r| r.line_top)
                .fold(-line_height, f32::max)
                + line_height;
            stops[n_chars] = Some(CaretStop {
                x: 0.0,
                top,
                height: line_height,
            });
        }
        let mut last = CaretStop {
            x: 0.0,
            top: 0.0,
            height: line_height,
        };
        stops
            .into_iter()
            .map(|s| {
                last = s.unwrap_or(last);
                last
            })
            .collect()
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
}
