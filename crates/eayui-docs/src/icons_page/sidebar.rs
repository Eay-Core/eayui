//! Left sidebar with live color customizer and all 47 scrollable icon categories.

use crate::DocsApp;
use eayui_components::{Icon, IconCategory, IconKind, IconStyle, Separator};
use eayui_core::{CursorStyle, NodeId, UiArena, div, text, text_bold, text_mono, text_no_wrap};

use super::{ICON_SIZES, IconsPageState, SCROLL_ICONS_SIDEBAR, STROKE_PRESETS};

impl DocsApp {
    /// Renders the scrollable left sidebar containing Customizer + all 47 icon categories.
    pub(super) fn render_icons_sidebar(&self, arena: &mut UiArena, total: usize) -> NodeId {
        let t = &self.theme;
        let customizer = self.render_icons_customizer_panel(arena);
        let sep = Separator::horizontal().build(arena, t);
        let categories = self.render_icons_category_rail(arena, total);

        let inner = div()
            .col()
            .w_full()
            .gap(14.0)
            .px(14.0)
            .py(16.0)
            .pt(16.0 + self.glass_top())
            .children([customizer, sep, categories])
            .build(arena);

        div()
            .col()
            .w(272.0)
            .min_w(272.0)
            .h_full()
            .min_h(0.0)
            .shrink_0()
            .clip()
            .scroll_y(SCROLL_ICONS_SIDEBAR)
            .child(inner)
            .build(arena)
    }

    /// Renders the live Customizer controls (Style, interactive HSV/Two-Tone/Gradient picker, Size, Stroke, Reset).
    pub(super) fn render_icons_customizer_panel(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let st = &self.icons;
        let customized = st.has_customizations();

        let reset_lbl_raw = text_mono(
            arena,
            "Reset",
            if customized { c.accent } else { c.text_muted },
            11.0,
        );
        let reset_lbl = text_no_wrap(arena, reset_lbl_raw);
        let reset_btn = div()
            .row()
            .items_center()
            .gap(4.0)
            .px(7.0)
            .py(3.0)
            .rounded(t.radius.sm)
            .hover_bg(c.elevated)
            .cursor(CursorStyle::Pointer)
            .on_click(crate::Msg::from(crate::page_msg::IconsPageMsg::IconsReset))
            .children([
                Icon::new(IconKind::RotateCcw)
                    .size(11.0)
                    .color(if customized { c.accent } else { c.text_muted })
                    .build(arena, t),
                reset_lbl,
            ])
            .build(arena);

        let header = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([text_bold(arena, "Customizer", c.text, 13.0), reset_btn])
            .build(arena);

        let seg_btn = |arena: &mut UiArena, label: &str, active: bool, act: crate::Msg| {
            let raw = text_mono(
                arena,
                label,
                if active {
                    c.on_accent
                } else {
                    c.text_secondary
                },
                10.5,
            );
            let lbl = text_no_wrap(arena, raw);
            div()
                .row()
                .grow(1.0)
                .h(27.0)
                .items_center()
                .justify_center()
                .rounded(t.radius.md)
                .bg(if active { c.accent } else { c.surface })
                .border(1.0, if active { c.accent } else { c.border })
                .hover_bg(if active { c.accent } else { c.elevated })
                .cursor(CursorStyle::Pointer)
                .on_click(act)
                .child(lbl)
                .build(arena)
        };

        let style_row = div()
            .col()
            .w_full()
            .gap(6.0)
            .children([
                text(arena, "Style", c.text_secondary, 12.0),
                div()
                    .row()
                    .w_full()
                    .gap(5.0)
                    .children([
                        seg_btn(
                            arena,
                            "Outline",
                            st.style == IconStyle::Outline,
                            crate::Msg::Page(crate::PageMsg::Icons(
                                crate::page_msg::IconsPageMsg::IconsStyleOutline,
                            )),
                        ),
                        seg_btn(
                            arena,
                            "Fill",
                            st.style == IconStyle::Fill,
                            crate::Msg::Page(crate::PageMsg::Icons(
                                crate::page_msg::IconsPageMsg::IconsStyleFill,
                            )),
                        ),
                        seg_btn(
                            arena,
                            "Duotone",
                            st.style == IconStyle::Duotone,
                            crate::Msg::Page(crate::PageMsg::Icons(
                                crate::page_msg::IconsPageMsg::IconsStyleDuotone,
                            )),
                        ),
                    ])
                    .build(arena),
            ])
            .build(arena);

        let paint_section = self.render_icons_paint_section(arena);

        let size_btns: Vec<NodeId> = ICON_SIZES
            .iter()
            .enumerate()
            .map(|(i, sz)| {
                let lbl_s = format!("{}", *sz as u32);
                seg_btn(
                    arena,
                    &lbl_s,
                    st.size_idx == i,
                    crate::Msg::Page(crate::PageMsg::Icons(
                        crate::page_msg::IconsPageMsg::IconsSizeBase((i as u64) as usize),
                    )),
                )
            })
            .collect();
        let size_row = div()
            .col()
            .w_full()
            .gap(6.0)
            .children([
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .children([
                        text(arena, "Size", c.text_secondary, 12.0),
                        text_mono(
                            arena,
                            format!("{}px", st.active_size() as u32),
                            c.text_muted,
                            11.0,
                        ),
                    ])
                    .build(arena),
                div()
                    .row()
                    .w_full()
                    .gap(5.0)
                    .children(size_btns)
                    .build(arena),
            ])
            .build(arena);

        let stroke_btns: Vec<NodeId> = STROKE_PRESETS
            .iter()
            .enumerate()
            .map(|(i, (_, lbl))| {
                seg_btn(
                    arena,
                    lbl,
                    st.stroke_idx == i,
                    crate::Msg::Page(crate::PageMsg::Icons(
                        crate::page_msg::IconsPageMsg::IconsStrokeBase((i as u64) as usize),
                    )),
                )
            })
            .collect();
        let stroke_row = div()
            .col()
            .w_full()
            .gap(6.0)
            .children([
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .children([
                        text(arena, "Stroke width", c.text_secondary, 12.0),
                        text_mono(
                            arena,
                            STROKE_PRESETS[st.stroke_idx % STROKE_PRESETS.len()].1,
                            c.text_muted,
                            11.0,
                        ),
                    ])
                    .build(arena),
                div()
                    .row()
                    .w_full()
                    .gap(5.0)
                    .children(stroke_btns)
                    .build(arena),
            ])
            .build(arena);

        div()
            .col()
            .w_full()
            .gap(12.0)
            .p(12.0)
            .rounded(t.radius.lg)
            .bg(c.surface)
            .border(1.0, c.border)
            .children([header, style_row, paint_section, size_row, stroke_row])
            .build(arena)
    }

    /// Renders the vertical category list with left rail, live search counts, and active pill badge.
    fn render_icons_category_rail(&self, arena: &mut UiArena, total: usize) -> NodeId {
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

        let cat_header = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(4.0)
            .children([
                text_bold(arena, "Categories", c.text, 13.0),
                text_mono(
                    arena,
                    format!("{}", IconCategory::ALL.len()),
                    c.text_muted,
                    11.0,
                ),
            ])
            .build(arena);

        let build_row =
            |arena: &mut UiArena, label: &str, count: usize, selected: bool, act: crate::Msg| {
                let dimmed = has_query && count == 0 && !selected;
                let indicator = div()
                    .w(2.0)
                    .h(18.0)
                    .shrink_0()
                    .rounded(t.radius.full)
                    .bg(if selected {
                        c.accent
                    } else if dimmed {
                        c.border.with_alpha(0.25)
                    } else {
                        c.border.with_alpha(0.55)
                    })
                    .build(arena);

                let lbl_raw = text(
                    arena,
                    label,
                    if selected {
                        c.accent
                    } else if dimmed {
                        c.text_muted.with_alpha(0.45)
                    } else {
                        c.text_secondary
                    },
                    12.5,
                );
                let lbl = text_no_wrap(arena, lbl_raw);

                let count_raw = text_mono(
                    arena,
                    format!("{count}"),
                    if selected {
                        c.accent
                    } else if dimmed {
                        c.text_muted.with_alpha(0.4)
                    } else {
                        c.text_muted
                    },
                    11.0,
                );
                let count_lbl = text_no_wrap(arena, count_raw);
                let count_badge = div()
                    .px(if selected { 8.0 } else { 4.0 })
                    .py(2.0)
                    .shrink_0()
                    .rounded(t.radius.full)
                    .bg(if selected {
                        c.accent_subtle
                    } else {
                        c.canvas.with_alpha(0.0)
                    })
                    .child(count_lbl)
                    .build(arena);

                let row_inner = div()
                    .row()
                    .grow(1.0)
                    .min_w(0.0)
                    .h(30.0)
                    .items_center()
                    .justify_between()
                    .gap(8.0)
                    .px(10.0)
                    .rounded(t.radius.md)
                    .bg(if selected {
                        c.elevated
                    } else {
                        c.canvas.with_alpha(0.0)
                    })
                    .hover_bg(c.elevated)
                    .cursor(CursorStyle::Pointer)
                    .on_click(act)
                    .children([lbl, count_badge])
                    .build(arena);

                div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(8.0)
                    .children([indicator, row_inner])
                    .build(arena)
            };

        let mut rows = Vec::with_capacity(IconCategory::ALL.len() + 1);
        rows.push(build_row(
            arena,
            "All icons",
            all_matched,
            active.is_none(),
            crate::Msg::Page(crate::PageMsg::Icons(
                crate::page_msg::IconsPageMsg::IconsCatAll,
            )),
        ));

        for (i, &cat) in IconCategory::ALL.iter().enumerate() {
            rows.push(build_row(
                arena,
                cat.label(),
                per_cat[i],
                active == Some(cat),
                crate::Msg::Page(crate::PageMsg::Icons(
                    crate::page_msg::IconsPageMsg::IconsCatBase((i as u64) as usize),
                )),
            ));
        }

        div()
            .col()
            .w_full()
            .gap(8.0)
            .children([
                cat_header,
                div().col().w_full().gap(2.0).children(rows).build(arena),
            ])
            .build(arena)
    }
}
