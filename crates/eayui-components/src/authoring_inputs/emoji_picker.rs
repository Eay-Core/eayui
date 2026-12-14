use crate::BORDER_W;
use eayui_core::{
    ActionId, CursorStyle, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_mono,
    text_semibold,
};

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
    /// Crisp Unicode glyph present in Inter/JetBrains Mono (zero missing-glyph boxes in WASM).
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

/// Curated catalog of 30 GPU-safe crisp reaction and symbol glyphs.
pub const EMOJI_CATALOG: &[EmojiItem] = &[
    EmojiItem { glyph: "★", shortcode: ":star:", label: "Star", category: EmojiCategory::Reactions, rgb: (245, 158, 11) },
    EmojiItem { glyph: "♥", shortcode: ":heart:", label: "Heart", category: EmojiCategory::Reactions, rgb: (244, 63, 94) },
    EmojiItem { glyph: "✦", shortcode: ":spark:", label: "Sparkle", category: EmojiCategory::Reactions, rgb: (168, 85, 247) },
    EmojiItem { glyph: "♪", shortcode: ":music:", label: "Note", category: EmojiCategory::Reactions, rgb: (59, 130, 246) },
    EmojiItem { glyph: "☀", shortcode: ":sun:", label: "Sunny", category: EmojiCategory::Reactions, rgb: (251, 191, 36) },
    EmojiItem { glyph: "☆", shortcode: ":fav:", label: "Outline Star", category: EmojiCategory::Reactions, rgb: (234, 179, 8) },
    EmojiItem { glyph: "✓", shortcode: ":check:", label: "Verified", category: EmojiCategory::Status, rgb: (16, 185, 129) },
    EmojiItem { glyph: "✕", shortcode: ":cross:", label: "Dismiss", category: EmojiCategory::Status, rgb: (239, 68, 68) },
    EmojiItem { glyph: "!", shortcode: ":alert:", label: "Alert", category: EmojiCategory::Status, rgb: (249, 115, 22) },
    EmojiItem { glyph: "?", shortcode: ":help:", label: "Question", category: EmojiCategory::Status, rgb: (56, 189, 248) },
    EmojiItem { glyph: "+", shortcode: ":plus:", label: "Add", category: EmojiCategory::Status, rgb: (34, 197, 94) },
    EmojiItem { glyph: "•", shortcode: ":live:", label: "Live Dot", category: EmojiCategory::Status, rgb: (16, 185, 129) },
    EmojiItem { glyph: "⌘", shortcode: ":cmd:", label: "Command", category: EmojiCategory::Symbols, rgb: (99, 102, 241) },
    EmojiItem { glyph: "∞", shortcode: ":inf:", label: "Infinity", category: EmojiCategory::Symbols, rgb: (14, 165, 233) },
    EmojiItem { glyph: "§", shortcode: ":sec:", label: "Section", category: EmojiCategory::Symbols, rgb: (148, 163, 184) },
    EmojiItem { glyph: "±", shortcode: ":delta:", label: "Plus Minus", category: EmojiCategory::Symbols, rgb: (245, 158, 11) },
    EmojiItem { glyph: "≈", shortcode: ":approx:", label: "Approx", category: EmojiCategory::Symbols, rgb: (139, 92, 246) },
    EmojiItem { glyph: "#", shortcode: ":tag:", label: "Hashtag", category: EmojiCategory::Symbols, rgb: (16, 185, 129) },
    EmojiItem { glyph: "→", shortcode: ":right:", label: "Arrow Right", category: EmojiCategory::Arrows, rgb: (59, 130, 246) },
    EmojiItem { glyph: "←", shortcode: ":left:", label: "Arrow Left", category: EmojiCategory::Arrows, rgb: (59, 130, 246) },
    EmojiItem { glyph: "↑", shortcode: ":up:", label: "Trend Up", category: EmojiCategory::Arrows, rgb: (16, 185, 129) },
    EmojiItem { glyph: "↓", shortcode: ":down:", label: "Trend Down", category: EmojiCategory::Arrows, rgb: (239, 68, 68) },
    EmojiItem { glyph: "↗", shortcode: ":ext:", label: "External", category: EmojiCategory::Arrows, rgb: (168, 85, 247) },
    EmojiItem { glyph: "↔", shortcode: ":swap:", label: "Swap", category: EmojiCategory::Arrows, rgb: (245, 158, 11) },
    EmojiItem { glyph: "◆", shortcode: ":diamond:", label: "Diamond", category: EmojiCategory::Shapes, rgb: (236, 72, 153) },
    EmojiItem { glyph: "▲", shortcode: ":tri:", label: "Triangle", category: EmojiCategory::Shapes, rgb: (245, 158, 11) },
    EmojiItem { glyph: "●", shortcode: ":dot:", label: "Circle", category: EmojiCategory::Shapes, rgb: (59, 130, 246) },
    EmojiItem { glyph: "■", shortcode: ":sq:", label: "Square", category: EmojiCategory::Shapes, rgb: (16, 185, 129) },
    EmojiItem { glyph: "○", shortcode: ":ring:", label: "Ring", category: EmojiCategory::Shapes, rgb: (148, 163, 184) },
    EmojiItem { glyph: "◇", shortcode: ":prism:", label: "Prism", category: EmojiCategory::Shapes, rgb: (139, 92, 246) },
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

impl<'a> EmojiPicker<'a> {
    /// Creates a new [`EmojiPicker`].
    pub fn new(query: &'a str) -> Self {
        Self {
            query,
            category: EmojiCategory::All,
            tone: EmojiTone::Vibrant,
            selected_idx: Some(0),
            recent: &[0, 1, 2, 6],
            search_focused: false,
            on_search_click: None,
            on_category_base: None,
            on_tone_base: None,
            on_pick_base: None,
            style: EmojiPickerStyle::default(),
        }
    }

    /// Sets the active category filter.
    pub fn category(mut self, cat: EmojiCategory) -> Self {
        self.category = cat;
        self
    }

    /// Sets the colour tone preset.
    pub fn tone(mut self, tone: EmojiTone) -> Self {
        self.tone = tone;
        self
    }

    /// Sets the currently selected catalog index.
    pub fn selected(mut self, idx: Option<usize>) -> Self {
        self.selected_idx = idx;
        self
    }

    /// Sets recently picked catalog indices.
    pub fn recent(mut self, recent: &'a [usize]) -> Self {
        self.recent = recent;
        self
    }

    /// Marks the search field as focused.
    pub fn search_focused(mut self, focused: bool) -> Self {
        self.search_focused = focused;
        self
    }

    /// Action dispatched when clicking the search field.
    pub fn on_search_click(mut self, action: ActionId) -> Self {
        self.on_search_click = Some(action);
        self
    }

    /// Base [`ActionId`] for category tabs (`0..6`).
    pub fn on_category_base(mut self, base: ActionId) -> Self {
        self.on_category_base = Some(base);
        self
    }

    /// Base [`ActionId`] for tone swatches (`0..5`).
    pub fn on_tone_base(mut self, base: ActionId) -> Self {
        self.on_tone_base = Some(base);
        self
    }

    /// Base [`ActionId`] for picking catalog item `i` (`base + i`).
    pub fn on_pick_base(mut self, base: ActionId) -> Self {
        self.on_pick_base = Some(base);
        self
    }

    /// Applies style overrides.
    pub fn style(mut self, style: EmojiPickerStyle) -> Self {
        self.style = style;
        self
    }

    /// Builds the reaction & symbol picker into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let s = resolve_emoji_picker_style(theme, self.style);
        if self.search_focused {
            arena.set_text_capture(true);
        }

        let item_color = |item: &EmojiItem| match self.tone {
            EmojiTone::Vibrant => Rgba::rgba8(item.rgb.0, item.rgb.1, item.rgb.2, 255),
            EmojiTone::Warm => Rgba::rgba8(245, 158, 11, 255),
            EmojiTone::Ocean => Rgba::rgba8(56, 189, 248, 255),
            EmojiTone::Emerald => Rgba::rgba8(16, 185, 129, 255),
            EmojiTone::Rose => Rgba::rgba8(244, 63, 94, 255),
        };

        // Search bar + tone swatches
        let mut search = div()
            .row()
            .grow(1.0)
            .h(30.0)
            .px(10.0)
            .items_center()
            .rounded(theme.radius.sm)
            .bg(c.canvas)
            .border(
                if self.search_focused { 1.5 } else { BORDER_W },
                if self.search_focused { c.accent } else { s.border },
            )
            .cursor(CursorStyle::Text)
            .child(text(
                arena,
                if self.query.is_empty() {
                    if self.search_focused { "|".to_string() } else { "Search reactions & symbols...".to_string() }
                } else if self.search_focused {
                    format!("{}|", self.query)
                } else {
                    self.query.to_string()
                },
                if self.query.is_empty() && !self.search_focused { c.text_muted } else { c.text },
                11.5,
            ));
        if let Some(act) = self.on_search_click {
            search = search.on_click(act);
        }

        let tones = [
            (EmojiTone::Vibrant, c.accent),
            (EmojiTone::Warm, Rgba::rgba8(245, 158, 11, 255)),
            (EmojiTone::Ocean, Rgba::rgba8(56, 189, 248, 255)),
            (EmojiTone::Emerald, Rgba::rgba8(16, 185, 129, 255)),
            (EmojiTone::Rose, Rgba::rgba8(244, 63, 94, 255)),
        ];
        let mut tone_dots = Vec::new();
        for (idx, (t, col)) in tones.iter().enumerate() {
            let sel = *t == self.tone;
            let mut dot = div()
                .w(16.0)
                .h(16.0)
                .rounded(theme.radius.full)
                .bg(*col)
                .border(if sel { 2.0 } else { BORDER_W }, if sel { c.text } else { s.border });
            if let Some(base) = self.on_tone_base {
                dot = dot.on_click(base + idx as ActionId);
            }
            tone_dots.push(dot.build(arena));
        }

        let top = div()
            .row()
            .w_full()
            .items_center()
            .gap(8.0)
            .px(10.0)
            .py(8.0)
            .border(BORDER_W, s.border)
            .child(search.build(arena))
            .child(div().row().items_center().gap(4.0).children(tone_dots).build(arena))
            .build(arena);

        // Category tabs
        let cats = [
            ("All", EmojiCategory::All),
            ("React", EmojiCategory::Reactions),
            ("Status", EmojiCategory::Status),
            ("Tech", EmojiCategory::Symbols),
            ("Arrows", EmojiCategory::Arrows),
            ("Shapes", EmojiCategory::Shapes),
        ];
        let mut cat_tabs = Vec::new();
        for (idx, (lbl, cat)) in cats.iter().enumerate() {
            let sel = *cat == self.category;
            let mut b = div()
                .px(8.0)
                .py(4.0)
                .rounded(theme.radius.sm)
                .bg(if sel { c.accent.with_alpha(0.16) } else { Rgba::rgba8(0, 0, 0, 0) })
                .hover_bg(c.hover)
                .child(text_medium(arena, *lbl, if sel { c.accent } else { c.text_muted }, 10.5));
            if let Some(base) = self.on_category_base {
                b = b.on_click(base + idx as ActionId);
            }
            cat_tabs.push(b.build(arena));
        }

        // Recent bar
        let mut recent_tiles = Vec::new();
        for &ridx in self.recent.iter().take(6) {
            if let Some(item) = EMOJI_CATALOG.get(ridx) {
                let col = item_color(item);
                let mut t = div()
                    .w(28.0)
                    .h(26.0)
                    .row()
                    .items_center()
                    .justify_center()
                    .rounded(theme.radius.sm)
                    .bg(col.with_alpha(0.14))
                    .hover_bg(col.with_alpha(0.24))
                    .child(text_semibold(arena, item.glyph, col, 13.5));
                if let Some(base) = self.on_pick_base {
                    t = t.on_click(base + ridx as ActionId);
                }
                recent_tiles.push(t.build(arena));
            }
        }

        // Main symbol grid
        let filtered = filter_emoji_catalog(self.category, self.query);
        let mut tiles = Vec::new();
        for idx in &filtered {
            let item = &EMOJI_CATALOG[*idx];
            let col = item_color(item);
            let sel = self.selected_idx == Some(*idx);
            let mut tile = div()
                .w(46.0)
                .h(44.0)
                .col()
                .items_center()
                .justify_center()
                .gap(2.0)
                .rounded(theme.radius.md)
                .bg(if sel { col.with_alpha(0.22) } else { c.canvas })
                .hover_bg(col.with_alpha(0.16))
                .border(if sel { 1.5 } else { BORDER_W }, if sel { col } else { s.border.with_alpha(0.55) })
                .child(text_semibold(arena, item.glyph, col, 16.0))
                .child(text_mono(arena, item.shortcode, c.text_muted, 8.0));
            if let Some(base) = self.on_pick_base {
                tile = tile.on_click(base + *idx as ActionId);
            }
            tiles.push(tile.build(arena));
        }

        let grid = if tiles.is_empty() {
            div()
                .w_full()
                .py(24.0)
                .row()
                .justify_center()
                .child(text(arena, "No matching symbols found", c.text_muted, 12.0))
                .build(arena)
        } else {
            div().row().w_full().wrap().gap(6.0).children(tiles).build(arena)
        };

        // Preview footer
        let footer = if let Some(idx) = self.selected_idx
            && let Some(item) = EMOJI_CATALOG.get(idx)
        {
            let col = item_color(item);
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .px(12.0)
                .py(8.0)
                .bg(c.canvas)
                .border(BORDER_W, s.border)
                .child(
                    div()
                        .row()
                        .items_center()
                        .gap(8.0)
                        .child(
                            div()
                                .w(26.0)
                                .h(26.0)
                                .row()
                                .items_center()
                                .justify_center()
                                .rounded(theme.radius.sm)
                                .bg(col.with_alpha(0.18))
                                .child(text_semibold(arena, item.glyph, col, 14.5))
                                .build(arena),
                        )
                        .child(text_medium(arena, item.label, c.text, 12.0))
                        .build(arena),
                )
                .child(text_mono(arena, item.shortcode, col, 11.0))
                .build(arena)
        } else {
            div()
                .row()
                .w_full()
                .px(12.0)
                .py(8.0)
                .bg(c.canvas)
                .border(BORDER_W, s.border)
                .child(text_mono(arena, "Pick a reaction or symbol", c.text_muted, 10.5))
                .build(arena)
        };

        div()
            .col()
            .w(360.0)
            .clip()
            .rounded(s.radius)
            .border(BORDER_W, s.border)
            .bg(s.bg)
            .child(top)
            .child(
                div()
                    .row()
                    .w_full()
                    .wrap()
                    .gap(3.0)
                    .px(8.0)
                    .py(6.0)
                    .border(BORDER_W, s.border.with_alpha(0.5))
                    .children(cat_tabs)
                    .build(arena),
            )
            .child(
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(6.0)
                    .px(10.0)
                    .py(6.0)
                    .child(text_mono(arena, "Recent:", c.text_muted, 10.0))
                    .children(recent_tiles)
                    .build(arena),
            )
            .child(div().col().w_full().p(10.0).child(grid).build(arena))
            .child(footer)
            .build(arena)
    }
}
