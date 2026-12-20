//! Lucide-style category-grouped compact square grid with floating hover tooltips.

use crate::DocsApp;
use eayui_components::{IconCategory, IconKind, Tooltip, TooltipPlacement, TooltipStyle};
use eayui_core::{CursorStyle, NodeId, UiArena, div, text, text_bold, text_mono, text_no_wrap};

use super::IconsPageState;

impl DocsApp {
    /// Builds the filtered icon sections grouped under category headers.
    /// Returns `(grid_node, matched_count)`.
    pub(super) fn render_icons_grid(&self, arena: &mut UiArena) -> (NodeId, usize) {
        let t = &self.theme;
        let c = &t.colors;
        let st = &self.icons;
        let q = st.query.trim().to_ascii_lowercase();
        let active_size = st.active_size();
        let icon_color = st.resolve_color(t);
        let compact = !st.show_labels;

        let categories: Vec<IconCategory> = match st.category {
            Some(cat) => vec![cat],
            None => IconCategory::ALL.to_vec(),
        };

        let mut sections = Vec::new();
        let mut shown = 0usize;

        for cat in categories {
            let mut tiles = Vec::new();
            for (idx, &kind) in IconKind::ALL.iter().enumerate() {
                if kind.category() != cat {
                    continue;
                }
                if !IconsPageState::matches_query(kind, &q) {
                    continue;
                }
                let slug = kind.slug();
                let act = crate::Msg::Page(crate::PageMsg::Icons(
                    crate::page_msg::IconsPageMsg::IconsPickBase((idx as u64) as usize),
                ));
                let is_copied = st.copied_idx == Some(idx);
                let is_selected = st.selected_idx == idx;
                let hovered = arena.hover_factor(act) > 0.05;
                let tile_icon_color = if st.has_custom_paint() {
                    icon_color
                } else if is_copied || is_selected {
                    c.accent
                } else {
                    c.text
                };

                let tile = if compact {
                    let tile_box = div()
                        .w(56.0)
                        .h(56.0)
                        .items_center()
                        .justify_center()
                        .rounded(10.0)
                        .bg(if is_copied || is_selected {
                            c.accent_subtle
                        } else {
                            c.surface
                        })
                        .border(
                            1.0,
                            if is_copied {
                                c.success
                            } else if is_selected {
                                c.accent
                            } else {
                                c.border
                            },
                        )
                        .hover_bg(c.elevated)
                        .hover_lift(1.5)
                        .press_scale(0.95)
                        .cursor(CursorStyle::Pointer)
                        .on_click(act)
                        .child(
                            st.make_icon(kind, st.style, active_size)
                                .color(tile_icon_color)
                                .build(arena, t),
                        )
                        .build(arena);

                    if hovered || is_copied {
                        let pill_bg = if is_copied { c.success } else { c.accent };
                        Tooltip::new(if is_copied { "Copied!" } else { slug }, tile_box)
                            .placement(TooltipPlacement::Bottom)
                            .visible(true)
                            .arrow(false)
                            .side_offset(6.0)
                            .style(TooltipStyle {
                                bg: Some(pill_bg),
                                fg: Some(c.on_accent),
                                border: Some(pill_bg),
                                radius: Some(6.0),
                                pad_x: Some(8.0),
                                pad_y: Some(3.0),
                                font_size: Some(11.0),
                                z_index: None,
                            })
                            .build(arena, t)
                    } else {
                        tile_box
                    }
                } else {
                    let lbl_raw = text_mono(
                        arena,
                        if is_copied { "Copied!" } else { slug },
                        if is_copied {
                            c.success
                        } else if is_selected {
                            c.accent
                        } else {
                            c.text_secondary
                        },
                        10.0,
                    );
                    let lbl = text_no_wrap(arena, lbl_raw);
                    div()
                        .col()
                        .w(118.0)
                        .h(88.0)
                        .items_center()
                        .justify_center()
                        .gap(9.0)
                        .px(8.0)
                        .clip()
                        .rounded(t.radius.lg)
                        .bg(if is_copied || is_selected {
                            c.accent_subtle
                        } else {
                            c.surface
                        })
                        .border(
                            1.0,
                            if is_copied {
                                c.success
                            } else if is_selected {
                                c.accent
                            } else {
                                c.border
                            },
                        )
                        .hover_bg(c.elevated)
                        .hover_lift(1.5)
                        .press_scale(0.97)
                        .cursor(CursorStyle::Pointer)
                        .on_click(act)
                        .children([
                            st.make_icon(kind, st.style, active_size)
                                .color(tile_icon_color)
                                .build(arena, t),
                            lbl,
                        ])
                        .build(arena)
                };

                tiles.push(tile);
            }

            if tiles.is_empty() {
                continue;
            }
            let cat_count = tiles.len();
            shown += cat_count;

            let grid_row = div()
                .row()
                .wrap()
                .w_full()
                .gap(if compact { 8.0 } else { 10.0 })
                .children(tiles)
                .build(arena);

            if st.category.is_none() {
                let sec_hdr = div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(8.0)
                    .children([
                        text_bold(arena, cat.label(), c.text, 14.0),
                        text_mono(arena, format!("{cat_count}"), c.text_muted, 11.0),
                    ])
                    .build(arena);
                sections.push(
                    div()
                        .col()
                        .w_full()
                        .gap(10.0)
                        .children([sec_hdr, grid_row])
                        .build(arena),
                );
            } else {
                sections.push(grid_row);
            }
        }

        let node = if sections.is_empty() {
            div()
                .row()
                .w_full()
                .py(48.0)
                .justify_center()
                .child(text(
                    arena,
                    "No icons match your filter.",
                    c.text_muted,
                    t.type_scale.body,
                ))
                .build(arena)
        } else {
            div()
                .col()
                .w_full()
                .gap(22.0)
                .children(sections)
                .build(arena)
        };

        (node, shown)
    }
}
