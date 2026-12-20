use crate::BORDER_W;
use eayui_core::{
    ActionId, CursorStyle, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_mono,
};

mod mark;
mod parts;
use mark::emoji_mark;
#[allow(unused_imports)]
pub(crate) use parts::*;

/// Filter category for [`EmojiPicker`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EmojiCategory {
    /// All symbols and reactions.
    #[default]
    All,
    /// Expressive reactions and favorites.
    Reactions,
    /// Status and workflow markers.
    Status,
    /// Technical & UI marks.
    Symbols,
    /// Arrows and directional badges.
    Arrows,
    /// Geometric shapes and tokens.
    Shapes,
}

/// Colour accent tone preset for [`EmojiPicker`] tiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EmojiTone {
    /// Per-item curated semantic palette.
    #[default]
    Vibrant,
    /// Warm amber/gold monochrome tone.
    Warm,
    /// Cool ocean blue tone.
    Ocean,
    /// Emerald green tone.
    Emerald,
    /// Rose magenta tone.
    Rose,
}

/// A single GPU-safe crisp symbol/reaction entry in [`EMOJI_CATALOG`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmojiItem {
    /// Unicode glyph (used for text insertion). Colour emoji render as text; symbols the
    /// bundled fonts lack render as GPU icons/shapes.
    pub glyph: &'static str,
    /// Shortcode identifier (e.g. `":star:"`).
    pub shortcode: &'static str,
    /// Human-readable label.
    pub label: &'static str,
    /// Category bucket.
    pub category: EmojiCategory,
    /// Default vibrant RGB colour `(r, g, b)`.
    pub rgb: (u8, u8, u8),
}

/// Curated catalog of GPU-safe reaction and symbol glyphs, followed by colour emoji.
pub const EMOJI_CATALOG: &[EmojiItem] = &[
    EmojiItem {
        glyph: "★",
        shortcode: ":star:",
        label: "Star",
        category: EmojiCategory::Reactions,
        rgb: (245, 158, 11),
    },
    EmojiItem {
        glyph: "♥",
        shortcode: ":heart:",
        label: "Heart",
        category: EmojiCategory::Reactions,
        rgb: (244, 63, 94),
    },
    EmojiItem {
        glyph: "✦",
        shortcode: ":spark:",
        label: "Sparkle",
        category: EmojiCategory::Reactions,
        rgb: (168, 85, 247),
    },
    EmojiItem {
        glyph: "♪",
        shortcode: ":music:",
        label: "Note",
        category: EmojiCategory::Reactions,
        rgb: (59, 130, 246),
    },
    EmojiItem {
        glyph: "☀",
        shortcode: ":sun:",
        label: "Sunny",
        category: EmojiCategory::Reactions,
        rgb: (251, 191, 36),
    },
    EmojiItem {
        glyph: "☆",
        shortcode: ":fav:",
        label: "Outline Star",
        category: EmojiCategory::Reactions,
        rgb: (234, 179, 8),
    },
    EmojiItem {
        glyph: "✓",
        shortcode: ":check:",
        label: "Verified",
        category: EmojiCategory::Status,
        rgb: (16, 185, 129),
    },
    EmojiItem {
        glyph: "✕",
        shortcode: ":cross:",
        label: "Dismiss",
        category: EmojiCategory::Status,
        rgb: (239, 68, 68),
    },
    EmojiItem {
        glyph: "!",
        shortcode: ":alert:",
        label: "Alert",
        category: EmojiCategory::Status,
        rgb: (249, 115, 22),
    },
    EmojiItem {
        glyph: "?",
        shortcode: ":help:",
        label: "Question",
        category: EmojiCategory::Status,
        rgb: (56, 189, 248),
    },
    EmojiItem {
        glyph: "+",
        shortcode: ":plus:",
        label: "Add",
        category: EmojiCategory::Status,
        rgb: (34, 197, 94),
    },
    EmojiItem {
        glyph: "•",
        shortcode: ":live:",
        label: "Live Dot",
        category: EmojiCategory::Status,
        rgb: (16, 185, 129),
    },
    EmojiItem {
        glyph: "⌘",
        shortcode: ":cmd:",
        label: "Command",
        category: EmojiCategory::Symbols,
        rgb: (99, 102, 241),
    },
    EmojiItem {
        glyph: "∞",
        shortcode: ":inf:",
        label: "Infinity",
        category: EmojiCategory::Symbols,
        rgb: (14, 165, 233),
    },
    EmojiItem {
        glyph: "§",
        shortcode: ":sec:",
        label: "Section",
        category: EmojiCategory::Symbols,
        rgb: (148, 163, 184),
    },
    EmojiItem {
        glyph: "±",
        shortcode: ":delta:",
        label: "Plus Minus",
        category: EmojiCategory::Symbols,
        rgb: (245, 158, 11),
    },
    EmojiItem {
        glyph: "≈",
        shortcode: ":approx:",
        label: "Approx",
        category: EmojiCategory::Symbols,
        rgb: (139, 92, 246),
    },
    EmojiItem {
        glyph: "#",
        shortcode: ":tag:",
        label: "Hashtag",
        category: EmojiCategory::Symbols,
        rgb: (16, 185, 129),
    },
    EmojiItem {
        glyph: "→",
        shortcode: ":right:",
        label: "Arrow Right",
        category: EmojiCategory::Arrows,
        rgb: (59, 130, 246),
    },
    EmojiItem {
        glyph: "←",
        shortcode: ":left:",
        label: "Arrow Left",
        category: EmojiCategory::Arrows,
        rgb: (59, 130, 246),
    },
    EmojiItem {
        glyph: "↑",
        shortcode: ":up:",
        label: "Trend Up",
        category: EmojiCategory::Arrows,
        rgb: (16, 185, 129),
    },
    EmojiItem {
        glyph: "↓",
        shortcode: ":down:",
        label: "Trend Down",
        category: EmojiCategory::Arrows,
        rgb: (239, 68, 68),
    },
    EmojiItem {
        glyph: "↗",
        shortcode: ":ext:",
        label: "External",
        category: EmojiCategory::Arrows,
        rgb: (168, 85, 247),
    },
    EmojiItem {
        glyph: "↔",
        shortcode: ":swap:",
        label: "Swap",
        category: EmojiCategory::Arrows,
        rgb: (245, 158, 11),
    },
    EmojiItem {
        glyph: "◆",
        shortcode: ":diamond:",
        label: "Diamond",
        category: EmojiCategory::Shapes,
        rgb: (236, 72, 153),
    },
    EmojiItem {
        glyph: "▲",
        shortcode: ":tri:",
        label: "Triangle",
        category: EmojiCategory::Shapes,
        rgb: (245, 158, 11),
    },
    EmojiItem {
        glyph: "●",
        shortcode: ":dot:",
        label: "Circle",
        category: EmojiCategory::Shapes,
        rgb: (59, 130, 246),
    },
    EmojiItem {
        glyph: "■",
        shortcode: ":sq:",
        label: "Square",
        category: EmojiCategory::Shapes,
        rgb: (16, 185, 129),
    },
    EmojiItem {
        glyph: "○",
        shortcode: ":ring:",
        label: "Ring",
        category: EmojiCategory::Shapes,
        rgb: (148, 163, 184),
    },
    EmojiItem {
        glyph: "◇",
        shortcode: ":prism:",
        label: "Prism",
        category: EmojiCategory::Shapes,
        rgb: (139, 92, 246),
    },
    // Colour emoji: drawn from the colour glyph atlas, so `rgb` is only the tile accent.
    EmojiItem {
        glyph: "😀",
        shortcode: ":smile:",
        label: "Smile",
        category: EmojiCategory::Reactions,
        rgb: (245, 158, 11),
    },
    EmojiItem {
        glyph: "👍",
        shortcode: ":thumbs_up:",
        label: "Thumbs up",
        category: EmojiCategory::Reactions,
        rgb: (16, 185, 129),
    },
    EmojiItem {
        glyph: "🎉",
        shortcode: ":party:",
        label: "Party",
        category: EmojiCategory::Reactions,
        rgb: (236, 72, 153),
    },
    EmojiItem {
        glyph: "🔥",
        shortcode: ":fire:",
        label: "Fire",
        category: EmojiCategory::Reactions,
        rgb: (239, 68, 68),
    },
    EmojiItem {
        glyph: "🚀",
        shortcode: ":rocket:",
        label: "Rocket",
        category: EmojiCategory::Reactions,
        rgb: (59, 130, 246),
    },
    EmojiItem {
        glyph: "👀",
        shortcode: ":eyes:",
        label: "Eyes",
        category: EmojiCategory::Reactions,
        rgb: (139, 92, 246),
    },
    EmojiItem {
        glyph: "✅",
        shortcode: ":done:",
        label: "Done",
        category: EmojiCategory::Status,
        rgb: (16, 185, 129),
    },
    EmojiItem {
        glyph: "🟢",
        shortcode: ":green:",
        label: "Green",
        category: EmojiCategory::Status,
        rgb: (16, 185, 129),
    },
    EmojiItem {
        glyph: "🌙",
        shortcode: ":moon:",
        label: "Moon",
        category: EmojiCategory::Symbols,
        rgb: (99, 102, 241),
    },
    EmojiItem {
        glyph: "💡",
        shortcode: ":idea:",
        label: "Idea",
        category: EmojiCategory::Symbols,
        rgb: (245, 158, 11),
    },
];

/// Returns indices into [`EMOJI_CATALOG`] matching `category` and case-insensitive `query`.
#[must_use]
pub fn filter_emoji_catalog(category: EmojiCategory, query: &str) -> Vec<usize> {
    let q = query.trim().to_ascii_lowercase();
    EMOJI_CATALOG
        .iter()
        .enumerate()
        .filter(|(_, item)| {
            (category == EmojiCategory::All || item.category == category)
                && (q.is_empty()
                    || item.label.to_ascii_lowercase().contains(&q)
                    || item.shortcode.to_ascii_lowercase().contains(&q))
        })
        .map(|(idx, _)| idx)
        .collect()
}

/// Visual overrides for [`EmojiPicker`].
#[derive(Debug, Clone, Copy, Default)]
pub struct EmojiPickerStyle {
    /// Background surface override.
    pub bg: Option<Rgba>,
    /// Border colour override.
    pub border: Option<Rgba>,
    /// Corner radius override.
    pub radius: Option<f32>,
}

/// Resolved visual tokens for [`EmojiPicker`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedEmojiPickerStyle {
    /// Surface background.
    pub bg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Corner radius.
    pub radius: f32,
}

/// Resolves theme tokens for [`EmojiPicker`].
#[must_use]
pub fn resolve_emoji_picker_style(
    theme: &EayTheme,
    style: EmojiPickerStyle,
) -> ResolvedEmojiPickerStyle {
    ResolvedEmojiPickerStyle {
        bg: style.bg.unwrap_or(theme.colors.surface),
        border: style.border.unwrap_or(theme.colors.border),
        radius: style.radius.unwrap_or(theme.radius.lg),
    }
}

/// Categorized, searchable GPU symbol and reaction picker with recent bar and tone selector.
pub struct EmojiPicker<'a> {
    query: &'a str,
    category: EmojiCategory,
    tone: EmojiTone,
    selected_idx: Option<usize>,
    recent: &'a [usize],
    search_focused: bool,
    on_search_click: Option<ActionId>,
    on_category_base: Option<ActionId>,
    on_tone_base: Option<ActionId>,
    on_pick_base: Option<ActionId>,
    style: EmojiPickerStyle,
}
