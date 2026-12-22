//! Line-level text layout for `Text` nodes: horizontal alignment and the `max_lines`
//! ellipsis (#189).

use std::borrow::Cow;

use cosmic_text::Align;

use super::TextEngine;
use crate::element::{FontFamily, FontWeight};

/// Horizontal alignment of each line of a `Text` node within its box.
///
/// `Start` and `End` follow the reading direction: in right-to-left text `Start` sits on the
/// right edge. `Justify` stretches the spaces of every wrapped line; the last line of a
/// paragraph stays at `Start`, as in CSS.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum TextAlign {
    /// Aligns to the start edge (left in LTR text, right in RTL text).
    #[default]
    Start,
    /// Centres each line in the box.
    Center,
    /// Aligns to the end edge (right in LTR text, left in RTL text).
    End,
    /// Stretches the spaces of each wrapped line to fill the box.
    Justify,
}

/// Style, alignment and line limit of a `Text` node.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TextLayout {
    /// Horizontal alignment of each line.
    pub align: TextAlign,
    /// Maximum visible lines. Text past the limit is cut and its last visible line ends with `…`.
    pub max_lines: Option<u32>,
    /// Italic style (uses a registered italic face, or a synthetic slant when none is registered).
    pub italic: bool,
    /// Draws a horizontal underline beneath each visual line.
    pub underline: bool,
    /// Draws a horizontal strikethrough line across each visual line.
    pub strikethrough: bool,
    /// Extra horizontal spacing between consecutive glyphs in logical pixels (`0.0` = default).
    pub letter_spacing: f32,
}

impl TextAlign {
    /// Cosmic-text alignment for this value. `None` keeps the shaper's default, which already
    /// follows the paragraph direction for `Start`.
    pub(crate) fn line_align(self) -> Option<Align> {
        match self {
            Self::Start => None,
            Self::Center => Some(Align::Center),
            // cosmic's `Right` is the logical end, so it flips with RTL text like `End` should.
            Self::End => Some(Align::Right),
            Self::Justify => Some(Align::Justified),
        }
    }
}

/// Font settings and width for one line-count probe.
#[derive(Clone, Copy)]
struct Probe {
    size: f32,
    weight: FontWeight,
    family: FontFamily,
    width: f32,
    line_height: f32,
}

impl TextEngine {
    /// Returns `content` cut to at most `max_lines` lines when wrapped at `max_width`. The last
    /// visible line ends with `…`. Returns `content` unchanged when it already fits.
    pub fn fit_to_lines<'a>(
        &mut self,
        content: &'a str,
        font_size: f32,
        weight: FontWeight,
        family: FontFamily,
        max_width: f32,
        max_lines: u32,
    ) -> Cow<'a, str> {
        let max_lines = max_lines.max(1);
        let size = font_size.max(1.0);
        let probe = Probe {
            size,
            weight,
            family,
            width: max_width,
            line_height: (size * self.line_height).ceil(),
        };
        if self.wrapped_lines(content, probe) <= max_lines {
            return Cow::Borrowed(content);
        }

        // Largest prefix (cut at a char boundary) whose text plus `…` still fits. Prefix
        // length is monotone in fit, so a binary search finds it in O(log n) probes.
        let starts: Vec<usize> = content.char_indices().map(|(i, _)| i).collect();
        let (mut lo, mut hi) = (0, starts.len());
        while lo + 1 < hi {
            let mid = (lo + hi) / 2;
            let shown = with_ellipsis(&content[..starts[mid]]);
            if self.wrapped_lines(&shown, probe) <= max_lines {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        Cow::Owned(with_ellipsis(&content[..starts[lo]]))
    }

    /// Number of wrapped lines `text` takes at the probe's width.
    fn wrapped_lines(&mut self, text: &str, probe: Probe) -> u32 {
        let (_, height) = self.measure_text_styled(
            text,
            probe.size,
            probe.weight,
            probe.family,
            Some(probe.width),
        );
        (height / probe.line_height).round() as u32
    }
}

/// `prefix` without trailing whitespace, followed by an ellipsis.
fn with_ellipsis(prefix: &str) -> String {
    format!("{}…", prefix.trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_keeps_the_shaper_default_and_other_values_map_to_cosmic() {
        assert_eq!(TextAlign::Start.line_align(), None);
        assert_eq!(TextAlign::Center.line_align(), Some(Align::Center));
        assert_eq!(TextAlign::End.line_align(), Some(Align::Right));
        assert_eq!(TextAlign::Justify.line_align(), Some(Align::Justified));
    }

    #[test]
    fn text_that_fits_is_returned_unchanged() {
        let mut engine = TextEngine::new();
        let shown = engine.fit_to_lines(
            "short",
            14.0,
            FontWeight::Regular,
            FontFamily::Sans,
            400.0,
            2,
        );
        assert!(matches!(shown, Cow::Borrowed("short")));
    }

    #[test]
    fn long_text_is_cut_to_the_line_limit_with_an_ellipsis() {
        let mut engine = TextEngine::new();
        let content = "one two three four five six seven eight nine ten eleven twelve";
        let shown = engine.fit_to_lines(
            content,
            14.0,
            FontWeight::Regular,
            FontFamily::Sans,
            120.0,
            2,
        );
        let shown = shown.into_owned();
        assert!(
            shown.ends_with('…'),
            "cut text ends with an ellipsis: {shown:?}"
        );
        assert!(content.starts_with(shown.trim_end_matches('…').trim_end()));
        assert!(shown.len() < content.len());
        let lines = engine.wrapped_lines(
            &shown,
            Probe {
                size: 14.0,
                weight: FontWeight::Regular,
                family: FontFamily::Sans,
                width: 120.0,
                line_height: (14.0 * engine.line_height).ceil(),
            },
        );
        assert!(lines <= 2, "{shown:?} wraps to {lines} lines");
    }
}
