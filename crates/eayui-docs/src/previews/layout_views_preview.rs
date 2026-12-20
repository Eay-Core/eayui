use crate::catalog::ComponentId;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, GridView, IconKind, ListAxis, ListView,
    MasonryGrid, MasonryItem, PageAxis, PageView, Positioned, Stack, StackAlignment, Wrap,
    WrapAlignment,
};
use eayui_core::{
    EayTheme, NodeId, Rgba, UiArena, div, text, text_bold, text_medium, text_semibold,
};

use super::layout_views_state::*;
use super::state::PreviewState;

pub(super) fn build_layout_views_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    id: ComponentId,
    state: &PreviewState,
) -> Option<NodeId> {
    let stage_w = (arena.viewport_width - 540.0).clamp(320.0, 520.0);
    let lv = &state.layout_views;
    let c = &theme.colors;

    let node = match id {
        ComponentId::ListView => {
            let modes = ["Standard", "Separated", "Builder (5k)", "Horizontal"];
            let mode_btns: Vec<NodeId> = modes
                .iter()
                .enumerate()
                .map(|(i, lbl)| {
                    Button::new(*lbl)
                        .variant(if lv.list_mode == i {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Outline
                        })
                        .size(ControlSize::Sm)
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Lv(
                            crate::LvMsg::ListMode(i),
                        )))
                        .build(arena, theme)
                })
                .collect();
            let rev_btn = Button::new(if lv.list_reverse {
                "Order: Reversed"
            } else {
                "Order: Normal"
            })
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Lv(
                crate::LvMsg::ListReverse,
            )))
            .build(arena, theme);
            let controls = div()
                .row()
                .items_center()
                .gap(theme.space.xs)
                .children(mode_btns)
                .child(rev_btn)
                .build(arena);

            let entries = [
                ("eayui-core", "GPU SDF renderer & Taffy engine", "v0.12"),
                ("eayui-components", "91 Pure Rust primitives", "v0.12"),
                ("eayui-macros", "Zero-overhead ui! macro", "v0.12"),
                ("eayui-docs", "WASM interactive portal", "live"),
                ("wgpu-backend", "Metal / Vulkan / WebGPU", "120fps"),
                ("cosmic-text", "Subpixel glyph shaping atlas", "cached"),
            ];

            let list_node = match lv.list_mode {
                2 => ListView::builder(5_000, 34.0, 190.0, SCROLL_LV_LIST_BUILDER, |a, th, idx| {
                    let row_bg = if idx % 2 == 0 {
                        th.colors.surface
                    } else {
                        th.colors.elevated
                    };
                    div()
                        .row()
                        .w_full()
                        .h(34.0)
                        .items_center()
                        .justify_between()
                        .px(th.space.sm)
                        .bg(row_bg)
                        .rounded(th.radius.sm)
                        .children([
                            text_medium(
                                a,
                                format!("Item #{:04} — Lazy builder row", idx + 1),
                                th.colors.text,
                                th.type_scale.small,
                            ),
                            Badge::new("O(visible)")
                                .tone(BadgeTone::Accent)
                                .build(a, th),
                        ])
                        .build(a)
                })
                .width(stage_w)
                .build(arena, theme),
                3 => {
                    let cards: Vec<NodeId> = entries
                        .iter()
                        .take(4)
                        .map(|(ttl, sub, tag)| {
                            div()
                                .col()
                                .w(122.0)
                                .shrink_0()
                                .p(theme.space.sm)
                                .gap(4.0)
                                .bg(c.surface)
                                .border(1.0, c.border)
                                .rounded(theme.radius.md)
                                .children([
                                    text_semibold(arena, *ttl, c.text, theme.type_scale.caption),
                                    text(arena, *sub, c.text_muted, 10.5),
                                    Badge::new(*tag)
                                        .tone(BadgeTone::Neutral)
                                        .build(arena, theme),
                                ])
                                .build(arena)
                        })
                        .collect();
                    ListView::new(cards)
                        .axis(ListAxis::Horizontal)
                        .reverse(lv.list_reverse)
                        .width(stage_w)
                        .gap(theme.space.sm)
                        .build(arena, theme)
                }
                mode => {
                    let rows: Vec<NodeId> = entries
                        .iter()
                        .map(|(ttl, sub, tag)| {
                            div()
                                .row()
                                .w_full()
                                .items_center()
                                .justify_between()
                                .px(theme.space.sm)
                                .py(8.0)
                                .bg(if mode == 0 { c.surface } else { c.canvas })
                                .rounded(theme.radius.sm)
                                .children([
                                    div()
                                        .col()
                                        .gap(2.0)
                                        .children([
                                            text_medium(
                                                arena,
                                                *ttl,
                                                c.text,
                                                theme.type_scale.small,
                                            ),
                                            text(
                                                arena,
                                                *sub,
                                                c.text_muted,
                                                theme.type_scale.caption,
                                            ),
                                        ])
                                        .build(arena),
                                    Badge::new(*tag)
                                        .tone(BadgeTone::Neutral)
                                        .build(arena, theme),
                                ])
                                .build(arena)
                        })
                        .collect();
                    let builder = if mode == 1 {
                        ListView::separated(rows)
                    } else {
                        ListView::new(rows).gap(6.0)
                    };
                    builder
                        .reverse(lv.list_reverse)
                        .width(stage_w)
                        .height(190.0)
                        .scroll_id(SCROLL_LV_LIST_HERO)
                        .build(arena, theme)
                }
            };

            div()
                .col()
                .items_center()
                .gap(theme.space.sm)
                .children([controls, list_node])
                .build(arena)
        }
        ComponentId::GridView => {
            let del_btn = Button::new(if lv.grid_use_extent {
                "Delegate: Extent (135px max)"
            } else {
                "Delegate: Fixed Count"
            })
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Lv(
                crate::LvMsg::GridDelegate,
            )))
            .build(arena, theme);
            let col_btns: Vec<NodeId> = [2usize, 3, 4]
                .into_iter()
                .enumerate()
                .map(|(i, cols)| {
                    Button::new(format!("{cols} Cols"))
                        .variant(if !lv.grid_use_extent && lv.grid_columns == cols {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Outline
                        })
                        .size(ControlSize::Sm)
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Lv(
                            crate::LvMsg::GridCols(i),
                        )))
                        .build(arena, theme)
                })
                .collect();
            let controls = div()
                .row()
                .items_center()
                .gap(theme.space.xs)
                .child(del_btn)
                .children(col_btns)
                .build(arena);

            let tiles: Vec<NodeId> = (1..=12)
                .map(|i| {
                    div()
                        .col()
                        .h(68.0)
                        .items_center()
                        .justify_center()
                        .gap(4.0)
                        .bg(c.surface)
                        .border(1.0, c.border)
                        .rounded(theme.radius.md)
                        .children([
                            text_semibold(
                                arena,
                                format!("Tile #{i:02}"),
                                c.text,
                                theme.type_scale.small,
                            ),
                            text(
                                arena,
                                format!("{}×{} grid", i * 16, i * 9),
                                c.text_muted,
                                theme.type_scale.caption,
                            ),
                        ])
                        .build(arena)
                })
                .collect();

            let grid = if lv.grid_use_extent {
                GridView::extent(135.0, tiles)
            } else {
                GridView::count(lv.grid_columns, tiles)
            }
            .width(stage_w)
            .height(210.0)
            .spacing(8.0)
            .scroll_id(SCROLL_LV_GRID_HERO)
            .build(arena, theme);

            div()
                .col()
                .items_center()
                .gap(theme.space.sm)
                .children([controls, grid])
                .build(arena)
        }
        ComponentId::Wrap => {
            let aligns = [
                ("Start", WrapAlignment::Start),
                ("Center", WrapAlignment::Center),
                ("End", WrapAlignment::End),
                ("Between", WrapAlignment::SpaceBetween),
            ];
            let ctrl: Vec<NodeId> = aligns
                .into_iter()
                .enumerate()
                .map(|(i, (lbl, al))| {
                    Button::new(lbl)
                        .variant(if lv.wrap_align == al {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Outline
                        })
                        .size(ControlSize::Sm)
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Lv(
                            crate::LvMsg::WrapAlign(i),
                        )))
                        .build(arena, theme)
                })
                .collect();

            let tags = [
                ("Rust 2024", BadgeTone::Accent),
                ("wgpu", BadgeTone::Neutral),
                ("Taffy Flexbox", BadgeTone::Neutral),
                ("WebAssembly", BadgeTone::Success),
                ("120 FPS", BadgeTone::Accent),
                ("Cosmic Text", BadgeTone::Neutral),
                ("Zero DOM", BadgeTone::Warning),
                ("SDF Shaders", BadgeTone::Neutral),
                ("Layout & Views", BadgeTone::Success),
            ];
            let pills: Vec<NodeId> = tags
                .into_iter()
                .map(|(lbl, tone)| Badge::new(lbl).tone(tone).build(arena, theme))
                .collect();
            let wrapped = Wrap::new(pills)
                .spacing(8.0)
                .alignment(lv.wrap_align)
                .width(stage_w.min(400.0))
                .padding(theme.space.md)
                .build(arena, theme);
            let frame = div()
                .col()
                .bg(c.surface)
                .border(1.0, c.border)
                .rounded(theme.radius.md)
                .child(wrapped)
                .build(arena);

            div()
                .col()
                .items_center()
                .gap(theme.space.sm)
                .children([div().row().gap(6.0).children(ctrl).build(arena), frame])
                .build(arena)
        }
        ComponentId::Stack => {
            let corners = [
                ("TopLeft", StackAlignment::TopLeft),
                ("TopRight", StackAlignment::TopRight),
                ("BottomLeft", StackAlignment::BottomLeft),
                ("BottomRight", StackAlignment::BottomRight),
            ];
            let btns: Vec<NodeId> = corners
                .into_iter()
                .enumerate()
                .map(|(i, (lbl, pos))| {
                    Button::new(lbl)
                        .variant(if lv.stack_badge_pos == pos {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Outline
                        })
                        .size(ControlSize::Sm)
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Lv(
                            crate::LvMsg::StackPos(i),
                        )))
                        .build(arena, theme)
                })
                .collect();

            let base = div()
                .col()
                .w(360.0)
                .h(180.0)
                .items_center()
                .justify_center()
                .bg(c.elevated)
                .border(1.0, c.border)
                .rounded(theme.radius.lg)
                .child(text(
                    arena,
                    "Base Media Surface (360 × 180)",
                    c.text_muted,
                    theme.type_scale.small,
                ))
                .build(arena);
            let badge = Badge::new("LIVE · 120 FPS")
                .tone(BadgeTone::Success)
                .build(arena, theme);
            let center_btn = Button::new("Preview")
                .variant(ButtonVariant::Primary)
                .size(ControlSize::Sm)
                .leading_icon(IconKind::Sparkles)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
                .build(arena, theme);
            let stack = Stack::new(base)
                .layer(Positioned::align(badge, lv.stack_badge_pos, 12.0).z_index(2))
                .layer(Positioned::align(center_btn, StackAlignment::Center, 0.0).z_index(1))
                .rounded(theme.radius.lg)
                .build(arena, theme);

            div()
                .col()
                .items_center()
                .gap(theme.space.sm)
                .children([div().row().gap(6.0).children(btns).build(arena), stack])
                .build(arena)
        }
        ComponentId::PageView => {
            let axis_btn = Button::new(match lv.page_axis {
                PageAxis::Horizontal => "Axis: Horizontal",
                PageAxis::Vertical => "Axis: Vertical",
            })
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Lv(
                crate::LvMsg::PageAxisToggle,
            )))
            .build(arena, theme);
            let peek_btn = Button::new(if lv.page_peek {
                "Fraction: 0.84 (Peek)"
            } else {
                "Fraction: 1.0 (Full)"
            })
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Lv(
                crate::LvMsg::PagePeekToggle,
            )))
            .build(arena, theme);

            let specs = [
                (
                    "01",
                    "Onboarding",
                    "Spring-driven GPU snap paging",
                    Rgba::hex(0x3B82F6),
                ),
                (
                    "02",
                    "Layout & Views",
                    "Flutter-grade ergonomics in Rust",
                    Rgba::hex(0x10B981),
                ),
                (
                    "03",
                    "Peek Fraction",
                    "Preview adjacent cards seamlessly",
                    Rgba::hex(0x8B5CF6),
                ),
                (
                    "04",
                    "Zero WebView",
                    "100% wgpu + taffy + cosmic-text",
                    Rgba::hex(0xF59E0B),
                ),
            ];
            let pages: Vec<NodeId> = specs
                .into_iter()
                .map(|(num, ttl, sub, tint)| {
                    div()
                        .col()
                        .w_full()
                        .h_full()
                        .p(theme.space.md)
                        .items_center()
                        .justify_center()
                        .gap(6.0)
                        .bg(tint.with_alpha(0.12))
                        .border(1.0, tint.with_alpha(0.35))
                        .rounded(theme.radius.md)
                        .children([
                            text_bold(arena, num, c.text, 28.0),
                            text_semibold(arena, ttl, c.text, theme.type_scale.body),
                            text(arena, sub, c.text_muted, theme.type_scale.caption),
                        ])
                        .build(arena)
                })
                .collect();

            let pv = PageView::new(
                pages,
                lv.page_current,
                crate::Msg::Demo(crate::DemoMsg::Lv(crate::LvMsg::PagePrev)),
                crate::Msg::Demo(crate::DemoMsg::Lv(crate::LvMsg::PageNext)),
            )
            .id(0x5A6E_1001)
            .axis(lv.page_axis)
            .size(stage_w.min(400.0), 172.0)
            .viewport_fraction(if lv.page_peek { 0.84 } else { 1.0 })
            .on_select_page(eayui_core::indexed(|i| {
                crate::Msg::Demo(crate::DemoMsg::Lv(crate::demo_msg::LvMsg::PageDot(i)))
            }))
            .build(arena, theme);

            div()
                .col()
                .items_center()
                .gap(theme.space.sm)
                .children([
                    div()
                        .row()
                        .gap(theme.space.xs)
                        .children([axis_btn, peek_btn])
                        .build(arena),
                    pv,
                ])
                .build(arena)
        }
        ComponentId::MasonryGrid => {
            let col_btns: Vec<NodeId> = [2usize, 3, 4]
                .into_iter()
                .enumerate()
                .map(|(i, cols)| {
                    Button::new(format!("{cols} Cols"))
                        .variant(if lv.masonry_cols == cols {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Outline
                        })
                        .size(ControlSize::Sm)
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Lv(
                            crate::LvMsg::MasonryCols(i),
                        )))
                        .build(arena, theme)
                })
                .collect();

            let cards_spec: [(&str, f32, &str); 7] = [
                ("Shader Pipeline", 88.0, "WGSL"),
                ("Glyph Atlas", 56.0, "TTF"),
                ("Taffy Flex", 112.0, "Layout"),
                ("Spring Physics", 64.0, "120Hz"),
                ("Theme Tokens", 94.0, "AA"),
                ("Virtual Window", 60.0, "1M rows"),
                ("SDF Vectors", 76.0, "Icons"),
            ];
            let items: Vec<MasonryItem> = cards_spec
                .into_iter()
                .map(|(title, h, tag)| {
                    let card = div()
                        .col()
                        .w_full()
                        .h(h)
                        .p(theme.space.sm)
                        .justify_between()
                        .bg(c.surface)
                        .border(1.0, c.border)
                        .rounded(theme.radius.md)
                        .children([
                            text_semibold(arena, title, c.text, theme.type_scale.small),
                            Badge::new(tag).tone(BadgeTone::Neutral).build(arena, theme),
                        ])
                        .build(arena);
                    MasonryItem::new(card, h)
                })
                .collect();

            let masonry = MasonryGrid::new(lv.masonry_cols, items)
                .width(stage_w)
                .spacing(8.0)
                .build(arena, theme);

            div()
                .col()
                .items_center()
                .gap(theme.space.sm)
                .children([
                    div().row().gap(6.0).children(col_btns).build(arena),
                    masonry,
                ])
                .build(arena)
        }
        _ => return None,
    };
    Some(node)
}
