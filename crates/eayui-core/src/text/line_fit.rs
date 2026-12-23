//! Line-level text layout for `Text` nodes: horizontal alignment and the `max_lines`
//! ellipsis (#189).

use std::borrow::Cow;

use cosmic_text::Align;

use unicode_segmentation::UnicodeSegmentation;

use super::{CaretStop, TextEngine};
use crate::element::{FontFamily, FontWeight, NodeKind, UiNode};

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

/// Which part of a text gives way to `…` when it passes [`TextLayout::max_lines`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum TextCut {
    /// Keeps the beginning: `meeting-recor…`.
    #[default]
    End,
    /// Keeps both ends and the file extension: `meeting…final.mp4`.
    Middle,
    /// Keeps the end: `…ing-final.mp4`.
    Start,
}

/// Style, alignment and line limit of a `Text` node.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TextLayout {
    /// Horizontal alignment of each line.
    pub align: TextAlign,
    /// Maximum visible lines. Text past the limit is cut and shows `…`, see [`Self::cut`].
    pub max_lines: Option<u32>,
    /// Where text past [`Self::max_lines`] is cut. Rich text is always cut at the end.
    pub cut: TextCut,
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

/// Font settings and width of a text that may be cut.
#[derive(Clone, Copy)]
pub(crate) struct FitSpec {
    pub size: f32,
    pub weight: FontWeight,
    pub family: FontFamily,
    pub width: f32,
    pub layout: TextLayout,
}

/// What stays of a text that was cut: the bytes before `head` and from `tail` on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Kept {
    head: usize,
    tail: usize,
}

impl Kept {
    fn show(self, content: &str) -> String {
        format!("{}…{}", &content[..self.head], &content[self.tail..])
    }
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
        let spec = FitSpec {
            size: font_size,
            weight,
            family,
            width: max_width,
            layout: TextLayout {
                max_lines: Some(max_lines),
                ..TextLayout::default()
            },
        };
        self.fit_text(content, spec)
    }

    /// Returns `content` as it is drawn: cut as its layout says, or unchanged when it fits.
    pub(crate) fn fit_text<'a>(&mut self, content: &'a str, spec: FitSpec) -> Cow<'a, str> {
        match self.find_cut(content, spec) {
            Some(kept) => Cow::Owned(kept.show(content)),
            None => Cow::Borrowed(content),
        }
    }

    /// The largest part of `content` that fits with `…`, or `None` when all of it fits.
    fn find_cut(&mut self, content: &str, spec: FitSpec) -> Option<Kept> {
        let max_lines = spec.layout.max_lines?.max(1);
        if self.wrapped_lines(content, spec) <= max_lines {
            return None;
        }
        // Cut between graphemes, so emoji and combined characters stay whole.
        let mut bounds: Vec<usize> = content.grapheme_indices(true).map(|(i, _)| i).collect();
        bounds.push(content.len());
        let total = bounds.len() - 1;
        let extension = extension_graphemes(content);
        let keep = |count: usize| {
            let tail = match spec.layout.cut {
                TextCut::End => 0,
                TextCut::Middle => (count / 2).max(extension).min(count),
                TextCut::Start => count,
            };
            let (head, tail) = (bounds[count - tail], bounds[total - tail]);
            Kept {
                head: content[..head].trim_end().len(),
                tail: content.len() - content[tail..].trim_start().len(),
            }
        };
        // Keeping one more grapheme only adds to the shown text, so a binary search finds the
        // most that fits in O(log n) probes.
        let (mut lo, mut hi) = (0, total);
        while lo + 1 < hi {
            let mid = (lo + hi) / 2;
            if self.wrapped_lines(&keep(mid).show(content), spec) <= max_lines {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        Some(keep(lo))
    }

    /// Caret stops of a text node, one per char boundary of its full text. Characters hidden
    /// by a cut sit at the `…`.
    pub(crate) fn node_caret_stops(&mut self, node: &UiNode) -> Vec<CaretStop> {
        let NodeKind::Text {
            content,
            font_size,
            weight,
            family,
            ..
        } = &node.kind
        else {
            return Vec::new();
        };
        let (size, weight, family) = (*font_size, *weight, *family);
        let width = node.computed_bounds.width;
        let max_width = (!node.style.no_wrap && width > 0.0).then_some(width + 1.0);
        let kept = max_width.and_then(|width| {
            let layout = node.style.text_layout;
            let spec = FitSpec {
                size,
                weight,
                family,
                width,
                layout,
            };
            self.find_cut(content, spec)
        });
        let Some(kept) = kept else {
            return self.caret_stops(content, size, weight, family, max_width);
        };
        let shown = self.caret_stops(&kept.show(content), size, weight, family, max_width);
        let head = content[..kept.head].chars().count();
        let hidden = content[kept.head..kept.tail].chars().count();
        let mut stops = shown[..head].to_vec();
        stops.extend(std::iter::repeat_n(shown[head], hidden));
        stops.extend_from_slice(&shown[head + 1..]);
        stops
    }

    /// Number of wrapped lines `text` takes at the width of `spec`.
    fn wrapped_lines(&mut self, text: &str, spec: FitSpec) -> u32 {
        let size = spec.size.max(1.0);
        let (_, height) = self.measure_text_with_style(
            text,
            size,
            spec.weight,
            spec.family,
            Some(spec.width),
            spec.layout.italic,
            spec.layout.letter_spacing,
        );
        (height / (size * self.line_height).ceil()).round() as u32
    }
}

/// Graphemes in the file extension of `name` with its dot, or 0 without one.
fn extension_graphemes(name: &str) -> usize {
    let file = name.rsplit(['/', '\\']).next().unwrap_or(name);
    match file.rsplit_once('.') {
        Some((stem, ext))
            if !stem.is_empty()
                && (1..=8).contains(&ext.len())
                && ext.bytes().all(|b| b.is_ascii_alphanumeric()) =>
        {
            ext.len() + 1
        }
        _ => 0,
    }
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
        assert!(engine.wrapped_lines(&shown, spec(120.0, 2, TextCut::End)) <= 2);
    }

    fn spec(width: f32, max_lines: u32, cut: TextCut) -> FitSpec {
        FitSpec {
            size: 14.0,
            weight: FontWeight::Regular,
            family: FontFamily::Sans,
            width,
            layout: TextLayout {
                max_lines: Some(max_lines),
                cut,
                ..TextLayout::default()
            },
        }
    }

    #[test]
    fn a_file_name_cut_in_the_middle_keeps_its_start_and_extension() {
        let mut engine = TextEngine::new();
        let name = "meeting-recording-2026-12-23-final.mp4";
        let mut last = 0;
        for width in [60.0, 90.0, 140.0, 200.0] {
            let shown = engine.fit_text(name, spec(width, 1, TextCut::Middle));
            let (head, tail) = shown.split_once('…').expect("cut");
            assert!(name.starts_with(head) && !head.is_empty(), "{shown}");
            assert!(name.ends_with(tail) && tail.ends_with(".mp4"), "{shown}");
            assert!(shown.len() > last, "a wider box shows more: {shown}");
            last = shown.len();
            assert_eq!(
                engine.wrapped_lines(&shown, spec(width, 1, TextCut::End)),
                1
            );
        }
        assert_eq!(engine.fit_text(name, spec(900.0, 1, TextCut::Middle)), name);
        let start = engine.fit_text(name, spec(120.0, 1, TextCut::Start));
        assert!(
            start.starts_with('…') && start.ends_with("final.mp4"),
            "{start}"
        );
    }

    #[test]
    fn a_cut_never_splits_an_emoji_or_a_combined_character() {
        let mut engine = TextEngine::new();
        for unit in ["👩‍👩‍👧", "e\u{301}", "🇮🇩", "مرحبا "] {
            let text = unit.repeat(30);
            for cut in [TextCut::End, TextCut::Middle, TextCut::Start] {
                for width in [40.0, 77.0, 130.0] {
                    let shown = engine.fit_text(&text, spec(width, 1, cut));
                    let whole: Vec<&str> = text.graphemes(true).collect();
                    assert!(shown.contains('…'), "{shown}");
                    for g in shown.split('…').flat_map(|part| part.graphemes(true)) {
                        assert!(whole.contains(&g), "{g:?} is not a whole character");
                    }
                }
            }
        }
    }

    #[test]
    fn extensions_are_found_in_names_and_paths() {
        assert_eq!(extension_graphemes("a.mp4"), 4);
        assert_eq!(extension_graphemes("/usr/x.y/readme"), 0);
        assert_eq!(extension_graphemes("C:\\dir\\photo.jpeg"), 5);
        assert_eq!(extension_graphemes(".gitignore"), 0);
        assert_eq!(extension_graphemes("End of a sentence. More"), 0);
    }

    #[test]
    fn caret_stops_cover_the_full_text_of_a_cut_node() {
        let mut arena = crate::UiArena::default();
        let name = "meeting-recording-2026-12-23-final.mp4";
        let color = crate::EayTheme::dark().colors.text;
        let node = crate::text(&mut arena, name, color, 14.0);
        crate::text_cut(&mut arena, node, TextCut::Middle);
        arena.nodes[node].computed_bounds.width = 140.0;
        let mut engine = TextEngine::new();
        let stops = engine.node_caret_stops(&arena.nodes[node]);
        assert_eq!(stops.len(), name.chars().count() + 1);
        assert!(stops.windows(2).all(|w| w[0].x <= w[1].x));
        assert!(stops.last().is_some_and(|s| s.x > 100.0 && s.x <= 141.0));
    }
}
