//! Search bar, live multi-size color-aware inspector, and narrow-screen category strip.

use crate::DocsApp;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconCategory, IconKind, IconStyle,
};
use eayui_core::{CursorStyle, NodeId, UiArena, div, text_bold, text_mono, text_no_wrap};

use super::IconsPageState;

impl DocsApp {
    pub(super) fn render_icons_search_bar(&self, arena: &mut UiArena, focused: bool) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let st = &self.icons;

        let total = IconKind::ALL.len();
        let display_q = if st.query.is_empty() {
            if focused {
                "|".to_string()
            } else {
                format!(
                    "Search {total} icons across {} categories (e.g. rust, python, react, nextjs, flutter, github)...",
                    IconCategory::ALL.len()
                )
            }
        } else if focused {
            format!("{}|", st.query)
        } else {
            st.query.clone()
        };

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
                    display_q,
                    if st.query.is_empty() && !focused {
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
                    .cursor(CursorStyle::Pointer)
                    .on_click(crate::Msg::from(
                        crate::page_msg::IconsPageMsg::IconsSearchClear,
                    ))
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
            .py(9.0)
            .rounded(t.radius.md)
            .bg(c.surface)
            .border(
                if focused { 1.5 } else { 1.0 },
                if focused { c.accent } else { c.border },
            )
            .hover_bg(c.elevated)
            .cursor(CursorStyle::Text)
            .on_click(crate::Msg::from(
                crate::page_msg::IconsPageMsg::IconsSearchFocus,
            ))
            .children(search_kids)
            .build(arena);

        let view_btn = Button::new(if st.show_labels { "Compact" } else { "Labels" })
            .leading_icon(if st.show_labels {
                IconKind::Grid
            } else {
                IconKind::LayoutGrid
            })
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::from(
                crate::page_msg::IconsPageMsg::IconsViewToggle,
            ))
            .build(arena, t);

        let copy_mode_btn = Button::new(st.copy_mode.button_label())
            .leading_icon(IconKind::Copy)
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::from(
                crate::page_msg::IconsPageMsg::IconsCopyMode,
            ))
            .build(arena, t);

        div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .gap(8.0)
            .children([search_box, view_btn, copy_mode_btn])
            .build(arena)
    }

    pub(super) fn render_icons_compact_categories(
        &self,
        arena: &mut UiArena,
        total: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let active = self.icons.category;
        let q = self.icons.query.trim().to_ascii_lowercase();
        let has_query = !q.is_empty();

        let mut per_cat = [0usize; IconCategory::ALL.len()];
        let mut all_matched = 0usize;
        if has_query {
            for &kind in IconKind::ALL {
                if IconsPageState::matches_query(kind, &q) {
                    all_matched += 1;
                    if let Some(pos) = IconCategory::ALL
                        .iter()
                        .position(|&cat| cat == kind.category())
                    {
                        per_cat[pos] += 1;
                    }
                }
            }
        } else {
            all_matched = total;
            for &kind in IconKind::ALL {
                if let Some(pos) = IconCategory::ALL
                    .iter()
                    .position(|&cat| cat == kind.category())
                {
                    per_cat[pos] += 1;
                }
            }
        }

        let chip =
            |arena: &mut UiArena, label: String, selected: bool, dimmed: bool, act: crate::Msg| {
                let lbl_raw = text_mono(
                    arena,
                    label,
                    if selected {
                        c.on_accent
                    } else if dimmed {
                        c.text_muted.with_alpha(0.45)
                    } else {
                        c.text_secondary
                    },
                    11.0,
                );
                let lbl = text_no_wrap(arena, lbl_raw);
                div()
                    .px(10.0)
                    .py(5.0)
                    .rounded(t.radius.full)
                    .bg(if selected { c.accent } else { c.surface })
                    .border(1.0, if selected { c.accent } else { c.border })
                    .hover_bg(if selected { c.accent } else { c.elevated })
                    .cursor(CursorStyle::Pointer)
                    .on_click(act)
                    .child(lbl)
                    .build(arena)
            };

        let mut chips = Vec::with_capacity(IconCategory::ALL.len() + 1);
        chips.push(chip(
            arena,
            format!("All ({all_matched})"),
            active.is_none(),
            false,
            crate::Msg::Page(crate::PageMsg::Icons(
                crate::page_msg::IconsPageMsg::IconsCatAll,
            )),
        ));
        for (i, &cat) in IconCategory::ALL.iter().enumerate() {
            let count = per_cat[i];
            let selected = active == Some(cat);
            chips.push(chip(
                arena,
                format!("{} ({count})", cat.label()),
                selected,
                has_query && count == 0 && !selected,
                crate::Msg::Page(crate::PageMsg::Icons(
                    crate::page_msg::IconsPageMsg::IconsCatBase((i as u64) as usize),
                )),
            ));
        }
        div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .gap(6.0)
            .children(chips)
            .build(arena)
    }

    pub(super) fn render_icons_inspector(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let st = &self.icons;
        let kind = IconKind::ALL[st.selected_idx % IconKind::ALL.len()];
        let snippet = st.snippet_for(kind);
        let active_color = st.resolve_color(t);
        let accent_color = if st.has_custom_paint() {
            active_color
        } else {
            c.accent
        };

        let preview_box = |arena: &mut UiArena, style: IconStyle, col: eayui_core::Rgba| {
            let active = st.style == style;
            div()
                .w(48.0)
                .h(48.0)
                .items_center()
                .justify_center()
                .rounded(t.radius.md)
                .bg(c.canvas)
                .border(1.0, if active { c.accent } else { c.border })
                .child(st.make_icon(kind, style, 26.0).color(col).build(arena, t))
                .build(arena)
        };

        let previews = div()
            .row()
            .items_center()
            .gap(8.0)
            .children([
                preview_box(arena, IconStyle::Outline, active_color),
                preview_box(arena, IconStyle::Fill, accent_color),
                preview_box(arena, IconStyle::Duotone, accent_color),
                div()
                    .row()
                    .items_center()
                    .gap(10.0)
                    .px(10.0)
                    .py(8.0)
                    .rounded(t.radius.md)
                    .bg(c.canvas)
                    .border(1.0, c.border)
                    .children([14.0_f32, 18.0, 24.0].map(|sz| {
                        st.make_icon(kind, st.style, sz)
                            .color(active_color)
                            .build(arena, t)
                    }))
                    .build(arena),
            ])
            .build(arena);

        let title_row = div()
            .row()
            .wrap()
            .items_center()
            .gap(8.0)
            .children([
                text_bold(arena, format!("IconKind::{kind:?}"), c.text, 14.0),
                Badge::new(kind.category().label())
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
                text_mono(arena, kind.slug(), c.text_muted, 11.0),
            ])
            .build(arena);

        let info_col = div()
            .col()
            .grow(1.0)
            .min_w(200.0)
            .gap(4.0)
            .children([title_row, text_mono(arena, snippet, c.text_secondary, 11.0)])
            .build(arena);

        let copy_btn = Button::new(if st.copied_idx == Some(st.selected_idx) {
            "Copied"
        } else {
            "Copy Snippet"
        })
        .leading_icon(if st.copied_idx == Some(st.selected_idx) {
            IconKind::Check
        } else {
            IconKind::Copy
        })
        .variant(ButtonVariant::Outline)
        .size(ControlSize::Sm)
        .on_click(crate::Msg::from(
            crate::page_msg::IconsPageMsg::IconsCopyInspector,
        ))
        .build(arena, t);

        div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(14.0)
            .px(14.0)
            .py(12.0)
            .rounded(t.radius.lg)
            .bg(c.surface)
            .border(1.0, c.border)
            .children([previews, info_col, copy_btn])
            .build(arena)
    }
}
