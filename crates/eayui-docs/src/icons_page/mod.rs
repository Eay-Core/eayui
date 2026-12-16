//! Dedicated `/icons` gallery page with 47-category sidebar, live coloring, and 3-mode copy.

mod grid;
mod parts;
mod sidebar;

use crate::{DocsApp, FocusedField, SCROLL_MAIN, copy_to_clipboard};
use eayui_components::{Badge, BadgeTone, Icon, IconCategory, IconKind, IconStyle};
use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena, div, text_bold, text_mono};
use std::cell::Cell;

pub(super) const SCROLL_ICONS_GRID: u64 = SCROLL_MAIN + 107;
pub(super) const SCROLL_ICONS_SIDEBAR: u64 = SCROLL_MAIN + 108;

pub(super) const ACT_ICONS_SEARCH_FOCUS: ActionId = 16_000;
pub(super) const ACT_ICONS_SEARCH_CLEAR: ActionId = 16_001;
pub(super) const ACT_ICONS_STYLE_OUTLINE: ActionId = 16_002;
pub(super) const ACT_ICONS_STYLE_FILL: ActionId = 16_003;
pub(super) const ACT_ICONS_SIZE_BASE: ActionId = 16_004; // +0..4 (16, 20, 24, 32)
pub(super) const ACT_ICONS_COPY_MODE: ActionId = 16_008;
pub(super) const ACT_ICONS_STROKE_BASE: ActionId = 16_009; // +0..4 (Auto, 1.5, 2.0, 2.5)
pub(super) const ACT_ICONS_RESET: ActionId = 16_015;
pub(super) const ACT_ICONS_COPY_INSPECTOR: ActionId = 16_016;
pub(super) const ACT_ICONS_VIEW_TOGGLE: ActionId = 16_017;
pub(super) const ACT_ICONS_COLOR_BASE: ActionId = 16_020; // +0..12 color presets
pub(super) const ACT_ICONS_CAT_ALL: ActionId = 16_040;
pub(super) const ACT_ICONS_CAT_BASE: ActionId = 16_041; // +0..47 icon categories
pub(super) const ACT_ICONS_PICK_BASE: ActionId = 16_100; // +0..IconKind::ALL.len()

pub(super) const ICON_SIZES: [f32; 4] = [16.0, 20.0, 24.0, 32.0];
pub(super) const STROKE_PRESETS: [(Option<f32>, &str); 4] = [
    (None, "Auto"),
    (Some(1.45), "1.5"),
    (Some(1.95), "2.0"),
    (Some(2.45), "2.5"),
];

/// Curated live tint swatch for the `/icons` customizer.
#[derive(Debug, Clone, Copy)]
pub(super) struct IconColorPreset {
    pub name: &'static str,
    pub hex_label: &'static str,
    pub hex_u32: Option<u32>,
    pub use_accent: bool,
}

pub(super) const ICON_COLOR_PRESETS: [IconColorPreset; 12] = [
    IconColorPreset {
        name: "Default",
        hex_label: "Theme",
        hex_u32: None,
        use_accent: false,
    },
    IconColorPreset {
        name: "Accent",
        hex_label: "Accent",
        hex_u32: None,
        use_accent: true,
    },
    IconColorPreset {
        name: "Coral",
        hex_label: "#F56565",
        hex_u32: Some(0xF56565),
        use_accent: false,
    },
    IconColorPreset {
        name: "Rose",
        hex_label: "#F43F5E",
        hex_u32: Some(0xF43F5E),
        use_accent: false,
    },
    IconColorPreset {
        name: "Orange",
        hex_label: "#F97316",
        hex_u32: Some(0xF97316),
        use_accent: false,
    },
    IconColorPreset {
        name: "Amber",
        hex_label: "#F59E0B",
        hex_u32: Some(0xF59E0B),
        use_accent: false,
    },
    IconColorPreset {
        name: "Emerald",
        hex_label: "#10B981",
        hex_u32: Some(0x10B981),
        use_accent: false,
    },
    IconColorPreset {
        name: "Teal",
        hex_label: "#14B8A6",
        hex_u32: Some(0x14B8A6),
        use_accent: false,
    },
    IconColorPreset {
        name: "Cyan",
        hex_label: "#06B6D4",
        hex_u32: Some(0x06B6D4),
        use_accent: false,
    },
    IconColorPreset {
        name: "Sky",
        hex_label: "#38BDF8",
        hex_u32: Some(0x38BDF8),
        use_accent: false,
    },
    IconColorPreset {
        name: "Indigo",
        hex_label: "#6366F1",
        hex_u32: Some(0x6366F1),
        use_accent: false,
    },
    IconColorPreset {
        name: "Violet",
        hex_label: "#A855F7",
        hex_u32: Some(0xA855F7),
        use_accent: false,
    },
];

/// Output format copied to the clipboard when clicking an icon on `/icons`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CopyMode {
    /// Builder API call (`Icon::new(IconKind::...).size(...).build(arena, theme)`).
    Builder,
    /// Declarative `ui!` macro call (`Icon(IconKind::..., size: ...)`).
    UiMacro,
    /// Raw enum variant (`IconKind::...`).
    Enum,
}

impl CopyMode {
    /// Cycles `Builder -> UiMacro -> Enum -> Builder`.
    pub(super) const fn next(self) -> Self {
        match self {
            Self::Builder => Self::UiMacro,
            Self::UiMacro => Self::Enum,
            Self::Enum => Self::Builder,
        }
    }

    /// Short button label for the active copy format.
    pub(super) const fn button_label(self) -> &'static str {
        match self {
            Self::Builder => "Copy: Builder",
            Self::UiMacro => "Copy: ui!",
            Self::Enum => "Copy: Enum",
        }
    }
}

/// Interactive filter, style, category, stroke, color, and copy state for `/icons`.
#[derive(Debug, Clone)]
pub(crate) struct IconsPageState {
    pub query: String,
    pub style: IconStyle,
    pub size_idx: usize,
    pub stroke_idx: usize,
    pub color_idx: usize,
    pub show_labels: bool,
    pub category: Option<IconCategory>,
    pub copy_mode: CopyMode,
    pub copied_idx: Option<usize>,
    pub selected_idx: usize,
    pub last_copied_snippet: Option<String>,
    pub pending_scroll_reset: Cell<bool>,
}

impl Default for IconsPageState {
    fn default() -> Self {
        let default_idx = IconKind::ALL
            .iter()
            .position(|&k| k == IconKind::Settings2)
            .unwrap_or(0);
        Self {
            query: String::new(),
            style: IconStyle::Outline,
            size_idx: 2, // 24px default
            stroke_idx: 0,
            color_idx: 0,
            show_labels: false,
            category: None,
            copy_mode: CopyMode::Builder,
            copied_idx: None,
            selected_idx: default_idx,
            last_copied_snippet: None,
            pending_scroll_reset: Cell::new(false),
        }
    }
}

impl IconsPageState {
    pub(super) fn active_size(&self) -> f32 {
        ICON_SIZES[self.size_idx % ICON_SIZES.len()]
    }

    pub(super) fn active_stroke(&self) -> Option<f32> {
        STROKE_PRESETS[self.stroke_idx % STROKE_PRESETS.len()].0
    }

    pub(super) fn active_color_preset(&self) -> &'static IconColorPreset {
        &ICON_COLOR_PRESETS[self.color_idx % ICON_COLOR_PRESETS.len()]
    }

    pub(super) fn resolve_color(&self, theme: &EayTheme) -> Rgba {
        let preset = self.active_color_preset();
        if let Some(hex) = preset.hex_u32 {
            Rgba::hex(hex)
        } else if preset.use_accent {
            theme.colors.accent
        } else {
            theme.colors.text
        }
    }

    pub(super) fn has_customizations(&self) -> bool {
        self.color_idx != 0
            || self.size_idx != 2
            || self.stroke_idx != 0
            || self.style != IconStyle::Outline
    }

    pub(super) fn reset_customizer(&mut self) {
        self.color_idx = 0;
        self.size_idx = 2;
        self.stroke_idx = 0;
        self.style = IconStyle::Outline;
    }

    /// Returns whether `kind` matches a pre-lowercased search query `q`.
    pub(super) fn matches_query(kind: IconKind, q: &str) -> bool {
        if q.is_empty() {
            return true;
        }
        let slug = kind.slug();
        if slug.contains(q) {
            return true;
        }
        let name_lc = format!("{kind:?}").to_ascii_lowercase();
        let cat_lc = kind.category().label().to_ascii_lowercase();
        name_lc.contains(q) || cat_lc.contains(q)
    }

    pub(super) fn snippet_for(&self, kind: IconKind) -> String {
        let size = self.active_size();
        match self.copy_mode {
            CopyMode::Enum => format!("IconKind::{kind:?}"),
            CopyMode::UiMacro => {
                let mut args = vec![format!("IconKind::{kind:?}")];
                if self.style == IconStyle::Fill {
                    args.push("style: IconStyle::Fill".to_string());
                }
                if let Some(sw) = self.active_stroke() {
                    args.push(format!("stroke_width: {sw:.1}"));
                }
                let preset = self.active_color_preset();
                if let Some(hex) = preset.hex_u32 {
                    args.push(format!("color: Rgba::hex(0x{hex:06X})"));
                } else if preset.use_accent {
                    args.push("color: theme.colors.accent".to_string());
                }
                args.push(format!("size: {size:.1}"));
                format!("Icon({})", args.join(", "))
            }
            CopyMode::Builder => {
                let mut s = format!("Icon::new(IconKind::{kind:?})");
                if self.style == IconStyle::Fill {
                    s.push_str(".style(IconStyle::Fill)");
                }
                if let Some(sw) = self.active_stroke() {
                    s.push_str(&format!(".stroke_width({sw:.1})"));
                }
                let preset = self.active_color_preset();
                if let Some(hex) = preset.hex_u32 {
                    s.push_str(&format!(".color(Rgba::hex(0x{hex:06X}))"));
                } else if preset.use_accent {
                    s.push_str(".color(theme.colors.accent)");
                }
                s.push_str(&format!(".size({size:.1}).build(arena, theme)"));
                s
            }
        }
    }

    pub(super) fn make_icon(&self, kind: IconKind, style: IconStyle, size: f32) -> Icon {
        let mut icon = Icon::new(kind).style(style).size(size);
        if let Some(sw) = self.active_stroke() {
            icon = icon.stroke_width(sw);
        }
        icon
    }
}

impl DocsApp {
    /// Handles click actions originating from `/icons`.
    pub(crate) fn handle_icons_action(&mut self, action_id: ActionId) -> bool {
        if !(16_000..=18_500).contains(&action_id) {
            return false;
        }
        let st = &mut self.icons;
        match action_id {
            ACT_ICONS_SEARCH_FOCUS => {
                self.focused_field = Some(FocusedField::IconsSearch);
            }
            ACT_ICONS_SEARCH_CLEAR => {
                st.query.clear();
                st.copied_idx = None;
                st.pending_scroll_reset.set(true);
            }
            ACT_ICONS_STYLE_OUTLINE => st.style = IconStyle::Outline,
            ACT_ICONS_STYLE_FILL => st.style = IconStyle::Fill,
            id if (ACT_ICONS_SIZE_BASE..ACT_ICONS_SIZE_BASE + ICON_SIZES.len() as u64)
                .contains(&id) =>
            {
                st.size_idx = (id - ACT_ICONS_SIZE_BASE) as usize;
            }
            ACT_ICONS_COPY_MODE => st.copy_mode = st.copy_mode.next(),
            ACT_ICONS_VIEW_TOGGLE => st.show_labels = !st.show_labels,
            id if (ACT_ICONS_STROKE_BASE..ACT_ICONS_STROKE_BASE + STROKE_PRESETS.len() as u64)
                .contains(&id) =>
            {
                st.stroke_idx = (id - ACT_ICONS_STROKE_BASE) as usize;
            }
            ACT_ICONS_RESET => st.reset_customizer(),
            id if (ACT_ICONS_COLOR_BASE
                ..ACT_ICONS_COLOR_BASE + ICON_COLOR_PRESETS.len() as u64)
                .contains(&id) =>
            {
                st.color_idx = (id - ACT_ICONS_COLOR_BASE) as usize;
            }
            ACT_ICONS_CAT_ALL => {
                st.category = None;
                st.pending_scroll_reset.set(true);
            }
            id if (ACT_ICONS_CAT_BASE..ACT_ICONS_CAT_BASE + IconCategory::ALL.len() as u64)
                .contains(&id) =>
            {
                let ci = (id - ACT_ICONS_CAT_BASE) as usize;
                st.category = Some(IconCategory::ALL[ci]);
                st.pending_scroll_reset.set(true);
            }
            ACT_ICONS_COPY_INSPECTOR => {
                let kind = IconKind::ALL[st.selected_idx % IconKind::ALL.len()];
                let snip = st.snippet_for(kind);
                copy_to_clipboard(&snip);
                st.copied_idx = Some(st.selected_idx);
                st.last_copied_snippet = Some(snip);
            }
            id if id >= ACT_ICONS_PICK_BASE
                && (id - ACT_ICONS_PICK_BASE) < IconKind::ALL.len() as u64 =>
            {
                let idx = (id - ACT_ICONS_PICK_BASE) as usize;
                let kind = IconKind::ALL[idx];
                let snippet = st.snippet_for(kind);
                copy_to_clipboard(&snippet);
                st.selected_idx = idx;
                st.copied_idx = Some(idx);
                st.last_copied_snippet = Some(snippet);
            }
            _ => return false,
        }
        true
    }

    /// Renders the dedicated `/icons` searchable GPU SDF icon gallery.
    pub(crate) fn render_icons_page(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let st = &self.icons;
        if st.pending_scroll_reset.replace(false) {
            arena.set_scroll_offset(SCROLL_ICONS_GRID, 0.0);
        }
        let vw = arena.viewport_width;
        let show_sidebar = vw >= 860.0;
        let total = IconKind::ALL.len();
        let is_search_focused = self.focused_field == Some(FocusedField::IconsSearch);

        let (grid, shown) = self.render_icons_grid(arena);
        let active_title = st.category.map_or("All icons", IconCategory::label);
        let header_row = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(10.0)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(10.0)
                    .children([
                        text_bold(arena, active_title, c.text, 24.0),
                        Badge::new(format!("{shown} icons"))
                            .tone(BadgeTone::Accent)
                            .build(arena, t),
                    ])
                    .build(arena),
                text_mono(
                    arena,
                    format!(
                        "{total} GPU SDF icons · {} categories · {}",
                        IconCategory::ALL.len(),
                        st.active_color_preset().hex_label,
                    ),
                    c.text_muted,
                    11.0,
                ),
            ])
            .build(arena);

        let search_bar = self.render_icons_search_bar(arena, is_search_focused);
        let inspector = self.render_icons_inspector(arena);

        let main_pad = if vw < 960.0 { t.space.md } else { t.space.lg };
        let mut main_children = vec![header_row, search_bar];
        if !show_sidebar {
            main_children.push(self.render_icons_customizer_panel(arena));
            main_children.push(self.render_icons_compact_categories(arena, total));
        }
        main_children.push(inspector);
        main_children.push(grid);

        let main_inner = div()
            .col()
            .w_full()
            .gap(t.space.md)
            .p(main_pad)
            .children(main_children)
            .build(arena);

        let body_h = (arena.viewport_height - 56.0).max(120.0);
        if show_sidebar {
            let sidebar = self.render_icons_sidebar(arena, total);
            let rail_sep = div()
                .w(1.0)
                .min_w(1.0)
                .h_full()
                .shrink_0()
                .bg(c.border)
                .build(arena);
            let main_scroll = div()
                .col()
                .grow(1.0)
                .min_w(0.0)
                .h_full()
                .min_h(0.0)
                .clip()
                .scroll_y(SCROLL_ICONS_GRID)
                .child(main_inner)
                .build(arena);
            let columns = div()
                .row()
                .w_full()
                .h_full()
                .min_w(0.0)
                .min_h(0.0)
                .max_w(1440.0)
                .grow(1.0)
                .children([sidebar, rail_sep, main_scroll])
                .build(arena);
            div()
                .row()
                .w_full()
                .h(body_h)
                .min_h(0.0)
                .clip()
                .justify_center()
                .child(columns)
                .build(arena)
        } else {
            div()
                .col()
                .w_full()
                .h(body_h)
                .min_h(0.0)
                .clip()
                .scroll_y(SCROLL_ICONS_GRID)
                .child(main_inner)
                .build(arena)
        }
    }
}
