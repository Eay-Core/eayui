//! Dedicated `/icons` gallery page showcasing every built-in GPU SDF [`IconKind`].

use crate::{DocsApp, FocusedField, SCROLL_MAIN, copy_to_clipboard};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind, IconStyle, Separator,
};
use eayui_core::{ActionId, NodeId, UiArena, div, text, text_bold, text_mono, text_no_wrap};

const ACT_ICONS_SEARCH_FOCUS: ActionId = 16_000;
const ACT_ICONS_SEARCH_CLEAR: ActionId = 16_001;
const ACT_ICONS_STYLE_OUTLINE: ActionId = 16_002;
const ACT_ICONS_STYLE_FILL: ActionId = 16_003;
const ACT_ICONS_SIZE_BASE: ActionId = 16_004; // +0..3 (16, 20, 24, 32)
const ACT_ICONS_COPY_MODE: ActionId = 16_008;
const ACT_ICONS_PICK_BASE: ActionId = 16_020; // +0..IconKind::ALL.len()

const ICON_SIZES: [f32; 4] = [16.0, 20.0, 24.0, 32.0];

/// Interactive filter, style, and copy state for `/icons`.
#[derive(Debug, Clone)]
pub(crate) struct IconsPageState {
    pub query: String,
    pub style: IconStyle,
    pub size_idx: usize,
    pub copy_widget_snippet: bool,
    pub copied_idx: Option<usize>,
    pub last_copied_snippet: Option<String>,
}

impl Default for IconsPageState {
    fn default() -> Self {
        Self {
            query: String::new(),
            style: IconStyle::Outline,
            size_idx: 2, // 24px default
            copy_widget_snippet: true,
            copied_idx: None,
            last_copied_snippet: None,
        }
    }
}

impl DocsApp {
    /// Handles click actions originating from `/icons`.
    pub(crate) fn handle_icons_action(&mut self, action_id: ActionId) -> bool {
        if !(16_000..=16_500).contains(&action_id) {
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
            }
            ACT_ICONS_STYLE_OUTLINE => st.style = IconStyle::Outline,
            ACT_ICONS_STYLE_FILL => st.style = IconStyle::Fill,
            id if (ACT_ICONS_SIZE_BASE..ACT_ICONS_SIZE_BASE + 4).contains(&id) => {
                st.size_idx = (id - ACT_ICONS_SIZE_BASE) as usize;
            }
            ACT_ICONS_COPY_MODE => st.copy_widget_snippet = !st.copy_widget_snippet,
            id if id >= ACT_ICONS_PICK_BASE
                && (id - ACT_ICONS_PICK_BASE) < IconKind::ALL.len() as u64 =>
            {
                let idx = (id - ACT_ICONS_PICK_BASE) as usize;
                let kind = IconKind::ALL[idx];
                let size = ICON_SIZES[st.size_idx % ICON_SIZES.len()];
                let snippet = if st.copy_widget_snippet {
                    if st.style == IconStyle::Fill {
                        format!(
                            "Icon::new(IconKind::{kind:?}).style(IconStyle::Fill).size({size:.1}).build(arena, theme)"
                        )
                    } else {
                        format!("Icon::new(IconKind::{kind:?}).size({size:.1}).build(arena, theme)")
                    }
                } else {
                    format!("IconKind::{kind:?}")
                };
                copy_to_clipboard(&snippet);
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
        let vw = arena.viewport_width;
        let page_px = if vw < 800.0 { t.space.md } else { t.space.xl };
        let total = IconKind::ALL.len();
        let active_size = ICON_SIZES[st.size_idx % ICON_SIZES.len()];
        let is_search_focused = self.focused_field == Some(FocusedField::IconsSearch);

        let hero = div()
            .col()
            .w_full()
            .items_center()
            .gap(t.space.sm)
            .py(t.space.md)
            .children([
                Badge::new(format!("{total} Pure-GPU SDF Icons"))
                    .tone(BadgeTone::Accent)
                    .build(arena, t),
                text_bold(arena, "Icon Library", c.text, 34.0),
                div()
                    .max_w(660.0)
                    .child(text(
                        arena,
                        "Crisp geometric icons rendered directly via GPU SDF pipelines in both Outline and Fill styles. Search below and click any icon to copy its Rust code.",
                        c.text_muted,
                        t.type_scale.body,
                    ))
                    .build(arena),
            ])
            .build(arena);

        // Search input box
        let search_left = div()
            .row()
            .items_center()
            .gap(8.0)
            .children([
                Icon::new(IconKind::Search)
                    .size(14.0)
                    .color(c.text_muted)
                    .build(arena, t),
                text_mono(
                    arena,
                    if st.query.is_empty() {
                        "Search icons (e.g. chevron, user, code, play)..."
                    } else {
                        st.query.as_str()
                    },
                    if st.query.is_empty() {
                        c.text_muted
                    } else {
                        c.text
                    },
                    12.0,
                ),
            ])
            .build(arena);
        let mut search_kids = vec![search_left];
        if !st.query.is_empty() {
            search_kids.push(
                div()
                    .px(5.0)
                    .py(2.0)
                    .rounded(t.radius.sm)
                    .hover_bg(c.hover)
                    .on_click(ACT_ICONS_SEARCH_CLEAR)
                    .child(
                        Icon::new(IconKind::Close)
                            .size(12.0)
                            .color(c.text_muted)
                            .build(arena, t),
                    )
                    .build(arena),
            );
        }
        let search_box = div()
            .row()
            .grow(1.0)
            .min_w(220.0)
            .items_center()
            .justify_between()
            .px(12.0)
            .py(8.0)
            .rounded(t.radius.md)
            .bg(c.surface)
            .border(
                if is_search_focused { 1.5 } else { 1.0 },
                if is_search_focused {
                    c.accent
                } else {
                    c.border
                },
            )
            .hover_bg(c.elevated)
            .on_click(ACT_ICONS_SEARCH_FOCUS)
            .children(search_kids)
            .build(arena);

        let style_btns = div()
            .row()
            .items_center()
            .gap(4.0)
            .children([
                Button::new("Outline")
                    .variant(if st.style == IconStyle::Outline {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .size(ControlSize::Sm)
                    .on_click(ACT_ICONS_STYLE_OUTLINE)
                    .build(arena, t),
                Button::new("Fill")
                    .variant(if st.style == IconStyle::Fill {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .size(ControlSize::Sm)
                    .on_click(ACT_ICONS_STYLE_FILL)
                    .build(arena, t),
            ])
            .build(arena);

        let size_btns: Vec<NodeId> = ICON_SIZES
            .iter()
            .enumerate()
            .map(|(i, sz)| {
                Button::new(format!("{}px", *sz as u32))
                    .variant(if st.size_idx == i {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .size(ControlSize::Sm)
                    .on_click(ACT_ICONS_SIZE_BASE + i as u64)
                    .build(arena, t)
            })
            .collect();

        let copy_mode_btn = Button::new(if st.copy_widget_snippet {
            "Copy: Widget"
        } else {
            "Copy: Enum"
        })
        .leading_icon(IconKind::Copy)
        .variant(ButtonVariant::Ghost)
        .size(ControlSize::Sm)
        .on_click(ACT_ICONS_COPY_MODE)
        .build(arena, t);

        let controls = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .gap(8.0)
            .child(search_box)
            .child(style_btns)
            .child(div().row().gap(4.0).children(size_btns).build(arena))
            .child(copy_mode_btn)
            .build(arena);

        // Filtered icon cards
        let q = st.query.trim().to_ascii_lowercase();
        let mut tiles = Vec::new();
        for (idx, &kind) in IconKind::ALL.iter().enumerate() {
            let name = format!("{kind:?}");
            if !q.is_empty() && !name.to_ascii_lowercase().contains(&q) {
                continue;
            }
            let is_copied = st.copied_idx == Some(idx);
            let lbl_raw = text_mono(
                arena,
                if is_copied { "Copied!" } else { name.as_str() },
                if is_copied {
                    c.success
                } else {
                    c.text_secondary
                },
                10.0,
            );
            let lbl = text_no_wrap(arena, lbl_raw);
            let tile = div()
                .col()
                .w(118.0)
                .h(88.0)
                .items_center()
                .justify_center()
                .gap(10.0)
                .px(8.0)
                .clip()
                .rounded(t.radius.md)
                .bg(if is_copied {
                    c.accent_subtle
                } else {
                    c.surface
                })
                .border(1.0, if is_copied { c.accent } else { c.border })
                .hover_bg(c.elevated)
                .on_click(ACT_ICONS_PICK_BASE + idx as u64)
                .children([
                    Icon::new(kind)
                        .style(st.style)
                        .size(active_size)
                        .color(if is_copied { c.accent } else { c.text })
                        .build(arena, t),
                    lbl,
                ])
                .build(arena);
            tiles.push(tile);
        }

        let shown = tiles.len();
        let mut meta_kids = vec![text_mono(
            arena,
            format!("Showing {shown} of {total} icons"),
            c.text_muted,
            11.0,
        )];
        if let Some(ref snip) = st.last_copied_snippet {
            meta_kids.push(
                div()
                    .px(8.0)
                    .py(3.0)
                    .rounded(t.radius.sm)
                    .bg(c.elevated)
                    .border(1.0, c.border)
                    .child(text_mono(arena, format!("Copied: {snip}"), c.success, 10.5))
                    .build(arena),
            );
        }
        let meta_row = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .children(meta_kids)
            .build(arena);

        let grid = if tiles.is_empty() {
            div()
                .row()
                .w_full()
                .py(40.0)
                .justify_center()
                .child(text(
                    arena,
                    "No icons match your search query.",
                    c.text_muted,
                    t.type_scale.body,
                ))
                .build(arena)
        } else {
            div()
                .row()
                .wrap()
                .w_full()
                .gap(10.0)
                .children(tiles)
                .build(arena)
        };

        let container = div()
            .col()
            .w_full()
            .max_w(1240.0)
            .gap(t.space.md)
            .px(page_px)
            .py(t.space.lg)
            .children([
                hero,
                Separator::horizontal().build(arena, t),
                controls,
                meta_row,
                grid,
            ])
            .build(arena);

        let body_h = (arena.viewport_height - 56.0).max(120.0);
        div()
            .col()
            .w_full()
            .h(body_h)
            .min_h(0.0)
            .items_center()
            .scroll_y(SCROLL_MAIN + 107)
            .child(container)
            .build(arena)
    }
}
