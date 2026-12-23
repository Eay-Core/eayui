//! Line-level text layout for `Text` nodes: horizontal alignment and the `max_lines`
//! ellipsis (#189).

use std::borrow::Cow;

use cosmic_text::Align;

use unicode_bidi::{Direction, get_base_direction};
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
        let mark = self.direction_mark(content);
        let (head, tail) = (&content[..self.head], &content[self.tail..]);
        format!("{mark}{head}…{tail}")
    }

    /// An invisible mark for the front of the cut text, when the part that is left would read in
    /// the other direction than the whole and so jump to the other side.
    fn direction_mark(self, content: &str) -> &'static str {
        let (head, tail) = (&content[..self.head], &content[self.tail..]);
        let is_rtl = |text| get_base_direction(text) == Direction::Rtl;
        let rtl = is_rtl(content);
        // The first letter decides, and `…` has no direction (`Mixed`).
        if get_base_direction(head) != Direction::Mixed || is_rtl(tail) == rtl {
            ""
        } else if rtl {
            "\u{200f}"
        } else {
            "\u{200e}"
        }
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
        let content = self.without_trailing_breaks(content, spec);
        match self.find_cut(content, spec) {
            Some(kept) => Cow::Owned(kept.show(content)),
            None => Cow::Borrowed(content),
        }
    }

    /// `content` without the line breaks at its end when it does not fit with them: cutting would
    /// drop text to make room for an empty line.
    fn without_trailing_breaks<'a>(&mut self, content: &'a str, spec: FitSpec) -> &'a str {
        if self.fits(content, spec) {
            content
        } else {
            content.trim_end_matches(['\n', '\r'])
        }
    }

    /// Whether `text` stays within the line limit of `spec`.
    fn fits(&mut self, text: &str, spec: FitSpec) -> bool {
        match spec.layout.max_lines {
            None => true,
            _ if text.is_empty() => true,
            // Painted without wrapping, so letter spacing counts too.
            Some(0 | 1) => {
                let (width, lines) = self.measured_lines(text, spec, None);
                lines <= 1 && width <= spec.width.ceil()
            }
            Some(max) => self.measured_lines(text, spec, Some(spec.width)).1 <= max,
        }
    }

    /// The largest part of `content` that fits with `…`, or `None` when all of it fits.
    fn find_cut(&mut self, content: &str, spec: FitSpec) -> Option<Kept> {
        if self.fits(content, spec) {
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
            if self.fits(&keep(mid).show(content), spec) {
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
        let layout = node.style.text_layout;
        let limited = width > 0.0 || layout.max_lines.is_some();
        let max_width = (!node.style.no_wrap && limited).then_some(width + 1.0);
        let one_line = layout.max_lines == Some(1);
        let mut visible = content.as_str();
        let kept = max_width.and_then(|width| {
            let spec = FitSpec {
                size,
                weight,
                family,
                width,
                layout,
            };
            visible = self.without_trailing_breaks(content, spec);
            self.find_cut(visible, spec)
        });
        let mut stops = match kept {
            None => self.caret_stops_in(visible, size, weight, family, max_width, one_line),
            Some(kept) => {
                let shown = kept.show(visible);
                let shown = self.caret_stops_in(&shown, size, weight, family, max_width, one_line);
                let shown = &shown[usize::from(!kept.direction_mark(visible).is_empty())..];
                let head = visible[..kept.head].chars().count();
                let hidden = visible[kept.head..kept.tail].chars().count();
                let mut stops = shown[..head].to_vec();
                stops.extend(std::iter::repeat_n(shown[head], hidden));
                stops.extend_from_slice(&shown[head + 1..]);
                stops
            }
        };
        let breaks = content.len() - visible.len();
        stops.extend(stops.last().copied().into_iter().cycle().take(breaks));
        stops
    }

    /// Width and number of lines of `text`, wrapped at `max_width`.
    fn measured_lines(&mut self, text: &str, spec: FitSpec, max_width: Option<f32>) -> (f32, u32) {
        let size = spec.size.max(1.0);
        let (width, height) = self.measure_text_with_style(
            text,
            size,
            spec.weight,
            spec.family,
            max_width,
            spec.layout.italic,
            spec.layout.letter_spacing,
        );
        let lines = (height / (size * self.line_height).ceil()).round() as u32;
        (width, lines)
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
        assert!(engine.fits(&shown, spec(120.0, 2, TextCut::End)));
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
            assert!(engine.fits(&shown, spec(width, 1, TextCut::End)));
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
    fn letter_spacing_counts_as_width() {
        let mut engine = TextEngine::new();
        let name = "meeting-recording-2026-12-23-final.mp4";
        let mut wide = spec(200.0, 1, TextCut::Middle);
        let plain = engine.fit_text(name, wide).into_owned();
        wide.layout.letter_spacing = 2.0;
        let spaced = engine.fit_text(name, wide).into_owned();
        assert!(spaced.len() < plain.len(), "{spaced} / {plain}");
        assert!(engine.measured_lines(&spaced, wide, None).0 <= 200.0);

        // Tighter text needs less than its unspaced width, which must not cut it.
        let mut tight = spec(0.0, 1, TextCut::End);
        tight.layout.letter_spacing = -0.5;
        let title = "Dashboard overview";
        tight.width = engine.measured_lines(title, tight, None).0;
        assert_eq!(engine.fit_text(title, tight), title);
    }

    #[test]
    fn a_cut_keeps_the_reading_direction_of_the_whole_text() {
        let mut engine = TextEngine::new();
        for (text, mark) in [
            ("/home/user/files/المستندات-المستندات", '\u{200e}'),
            ("تقرير الاجتماع final-version-2026.mp4", '\u{200f}'),
        ] {
            let shown = engine.fit_text(text, spec(90.0, 1, TextCut::Start));
            assert!(shown.starts_with(mark), "{shown:?}");
            let bare = shown.trim_start_matches(mark);
            assert!(bare.starts_with('…'), "{shown:?}");
            // Direction moves the kerning around `…`, so allow a pixel.
            let one_line = spec(90.0, 1, TextCut::Start);
            let (with, _) = engine.measured_lines(&shown, one_line, None);
            let (without, _) = engine.measured_lines(bare, one_line, None);
            assert!((with - without).abs() <= 1.0, "the mark is invisible");
            // The end of the text says the direction by itself.
            let end = engine.fit_text(text, spec(90.0, 1, TextCut::End));
            assert!(!end.starts_with(mark), "{end:?}");
        }
    }

    #[test]
    fn a_line_break_at_the_end_does_not_hide_the_text() {
        let mut engine = TextEngine::new();
        for cut in [TextCut::End, TextCut::Middle, TextCut::Start] {
            let line = "fix crash on open\r\n";
            assert_eq!(
                engine.fit_text(line, spec(800.0, 1, cut)),
                "fix crash on open"
            );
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

    /// A title in a box that is only wide enough because of its negative letter spacing.
    fn cut_tight(engine: &mut TextEngine) -> UiNode {
        let mut arena = crate::UiArena::default();
        let title = "Dashboard overview";
        let node = crate::text(&mut arena, title, crate::EayTheme::dark().colors.text, 14.0);
        let node = &mut arena.nodes[node];
        let mut tight = spec(0.0, 1, TextCut::End);
        tight.layout.letter_spacing = -0.5;
        node.style.text_layout = tight.layout;
        node.computed_bounds.width = engine.measured_lines(title, tight, None).0;
        node.clone()
    }

    #[test]
    fn nothing_is_drawn_for_empty_text() {
        let mut engine = TextEngine::new();
        for text in ["", "\n"] {
            assert_eq!(engine.fit_text(text, spec(1.0, 1, TextCut::End)), "");
        }
    }

    #[test]
    fn caret_stops_cover_the_full_text_of_a_cut_node() {
        let mut arena = crate::UiArena::default();
        let name = "meeting-recording-2026-12-23-final.mp4";
        let color = crate::EayTheme::dark().colors.text;
        let mut cut_node = |content: &str, cut, width| {
            let node = crate::text(&mut arena, content, color, 14.0);
            crate::text_cut(&mut arena, node, cut);
            arena.nodes[node].computed_bounds.width = width;
            node
        };
        let node = cut_node(name, TextCut::Middle, 140.0);
        let others = [
            ("fix crash on open\n\n", TextCut::Middle, 80.0),
            ("fix crash on open\n", TextCut::Start, 800.0),
            ("تقرير الاجتماع final-version.mp4", TextCut::Start, 90.0),
            (name, TextCut::Middle, 0.0),
        ]
        .map(|(content, cut, width)| (content, cut_node(content, cut, width)));
        let mut engine = TextEngine::new();
        let tight = cut_tight(&mut engine);
        let stops = engine.node_caret_stops(&tight);
        assert!(
            stops.iter().all(|stop| stop.top == 0.0),
            "painted on one line"
        );
        for (content, node) in others {
            let stops = engine.node_caret_stops(&arena.nodes[node]);
            assert_eq!(stops.len(), content.chars().count() + 1, "{content:?}");
        }
        let stops = engine.node_caret_stops(&arena.nodes[node]);
        assert_eq!(stops.len(), name.chars().count() + 1);
        assert!(stops.windows(2).all(|w| w[0].x <= w[1].x));
        assert!(stops.last().is_some_and(|s| s.x > 100.0 && s.x <= 141.0));
    }
}
