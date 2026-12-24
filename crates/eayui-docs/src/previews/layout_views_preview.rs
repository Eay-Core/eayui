use crate::catalog::ComponentId;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, GridView, IconKind, ListAxis, ListView,
    MasonryGrid, MasonryItem, PageAxis, PageView, Positioned, Stack, StackAlignment, Wrap,
    WrapAlignment, ui,
};
use eayui_core::{EayTheme, NodeId, Rgba, UiArena};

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

            let entries = [
                ("eayui-core", "GPU SDF renderer & Taffy engine", "v0.12"),
                ("eayui-components", "91 Pure Rust primitives", "v0.12"),
                ("eayui-macros", "Zero-overhead ui! macro", "v0.12"),
                ("eayui-docs", "WASM interactive portal", "live"),
                ("wgpu-backend", "Metal / Vulkan / WebGPU", "120fps"),
                ("cosmic-text", "Subpixel glyph shaping atlas", "cached"),
            ];

            let list_node = match lv.list_mode {
                2 => ListView::builder(
                    5_000,
                    34.0,
                    190.0,
                    SCROLL_LV_LIST_BUILDER,
                    |arena, th, idx| {
                        let row_bg = if idx % 2 == 0 {
                            th.colors.surface
                        } else {
                            th.colors.elevated
                        };
                        ui!(arena, theme =>
                            Row(
                                w_full,
                                h: 34.0,
                                items_center,
                                justify_between,
                                px: th.space.sm,
                                bg: row_bg,
                                rounded: th.radius.sm,
                                children: [
                                    Text(
                                        format!("Item #{:04} — Lazy builder row", idx + 1),
                                        color: th.colors.text,
                                        size: th.type_scale.small,
                                        weight: Medium,
                                    ),
                                    Badge::new("O(visible)")
                                        .tone(BadgeTone::Accent)
                                        .build(arena, th),
                                ],
                            )
                        )
                    },
                )
                .width(stage_w)
                .build(arena, theme),
                3 => {
                    let cards: Vec<NodeId> = entries
                        .iter()
                        .take(4)
                        .map(|(ttl, sub, tag)| {
                            ui!(arena, theme =>
                                Column(
                                    w: 122.0,
                                    shrink_0,
                                    p: theme.space.sm,
                                    gap: 4.0,
                                    bg: c.surface,
                                    border: (1.0, c.border),
                                    rounded: theme.radius.md,
                                    children: [
                                        Text(
                                            *ttl,
                                            color: c.text,
                                            size: theme.type_scale.caption,
                                            weight: SemiBold,
                                        ),
                                        Text(*sub, color: c.text_muted, size: 10.5),
                                        Badge(*tag, tone: BadgeTone::Neutral),
                                    ],
                                )
                            )
                        })
                        .collect();
                    ui!(arena, theme =>
                        ListView(
                            cards,
                            axis: ListAxis::Horizontal,
                            reverse: lv.list_reverse,
                            width: stage_w,
                            gap: theme.space.sm,
                        )
                    )
                }
                mode => {
                    let rows: Vec<NodeId> = entries
                        .iter()
                        .map(|(ttl, sub, tag)| {
                            ui!(arena, theme =>
                                Row(
                                    w_full,
                                    items_center,
                                    justify_between,
                                    px: theme.space.sm,
                                    py: 8.0,
                                    bg: if mode == 0 { c.surface } else { c.canvas },
                                    rounded: theme.radius.sm,
                                    children: [
                                        Column(
                                            gap: 2.0,
                                            children: [
                                                Text(
                                                    *ttl,
                                                    color: c.text,
                                                    size: theme.type_scale.small,
                                                    weight: Medium,
                                                ),
                                                Text(
                                                    *sub,
                                                    color: c.text_muted,
                                                    size: theme.type_scale.caption,
                                                ),
                                            ],
                                        ),
                                        Badge(*tag, tone: BadgeTone::Neutral),
                                    ],
                                )
                            )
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

            ui!(arena, theme =>
                Column(
                    items_center,
                    gap: theme.space.sm,
                    children: [
                        Row(
                            items_center,
                            gap: theme.space.xs,
                            children: [
                                for (i, lbl) in modes.iter().enumerate() {
                                    Button(
                                        *lbl,
                                        variant: if lv.list_mode == i {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Outline
                                        },
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Demo(crate::DemoMsg::Lv(
                                            crate::LvMsg::ListMode(i),
                                        )),
                                    )
                                }
                                Button(
                                    if lv.list_reverse {
                                        "Order: Reversed"
                                    } else {
                                        "Order: Normal"
                                    },
                                    variant: ButtonVariant::Secondary,
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Lv(
                                        crate::LvMsg::ListReverse,
                                    )),
                                ),
                            ],
                        ),
                        list_node,
                    ],
                )
            )
        }
        ComponentId::GridView => {
            let tiles: Vec<NodeId> = (1..=12)
                .map(|i| {
                    ui!(arena, theme =>
                        Column(
                            h: 68.0,
                            items_center,
                            justify_center,
                            gap: 4.0,
                            bg: c.surface,
                            border: (1.0, c.border),
                            rounded: theme.radius.md,
                            children: [
                                Text(
                                    format!("Tile #{i:02}"),
                                    color: c.text,
                                    size: theme.type_scale.small,
                                    weight: SemiBold,
                                ),
                                Text(
                                    format!("{}×{} grid", i * 16, i * 9),
                                    color: c.text_muted,
                                    size: theme.type_scale.caption,
                                ),
                            ],
                        )
                    )
                })
                .collect();

            ui!(arena, theme =>
                Column(
                    items_center,
                    gap: theme.space.sm,
                    children: [
                        Row(
                            items_center,
                            gap: theme.space.xs,
                            children: [
                                Button(
                                    if lv.grid_use_extent {
                                        "Delegate: Extent (135px max)"
                                    } else {
                                        "Delegate: Fixed Count"
                                    },
                                    variant: ButtonVariant::Secondary,
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Lv(
                                        crate::LvMsg::GridDelegate,
                                    )),
                                ),
                                for (i, cols) in [2usize, 3, 4].into_iter().enumerate() {
                                    Button(
                                        format!("{cols} Cols"),
                                        variant: if !lv.grid_use_extent && lv.grid_columns == cols {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Outline
                                        },
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Demo(crate::DemoMsg::Lv(
                                            crate::LvMsg::GridCols(i),
                                        )),
                                    )
                                }
                            ],
                        ),
                        {
                            if lv.grid_use_extent {
                                GridView::extent(135.0, tiles)
                            } else {
                                GridView::count(lv.grid_columns, tiles)
                            }
                            .width(stage_w)
                            .height(210.0)
                            .spacing(8.0)
                            .scroll_id(SCROLL_LV_GRID_HERO)
                            .build(arena, theme)
                        },
                    ],
                )
            )
        }
        ComponentId::Wrap => {
            let aligns = [
                ("Start", WrapAlignment::Start),
                ("Center", WrapAlignment::Center),
                ("End", WrapAlignment::End),
                ("Between", WrapAlignment::SpaceBetween),
            ];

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
                .map(|(lbl, tone)| {
                    ui!(arena, theme =>
                        Badge(lbl, tone: tone)
                    )
                })
                .collect();

            ui!(arena, theme =>
                Column(
                    items_center,
                    gap: theme.space.sm,
                    children: [
                        Row(
                            gap: 6.0,
                            children: [
                                for (i, (lbl, al)) in aligns.into_iter().enumerate() {
                                    Button(
                                        lbl,
                                        variant: if lv.wrap_align == al {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Outline
                                        },
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Demo(crate::DemoMsg::Lv(
                                            crate::LvMsg::WrapAlign(i),
                                        )),
                                    )
                                }
                            ],
                        ),
                        Column(
                            bg: c.surface,
                            border: (1.0, c.border),
                            rounded: theme.radius.md,
                            child: Wrap(
                                pills,
                                spacing: 8.0,
                                alignment: lv.wrap_align,
                                width: stage_w.min(400.0),
                                padding: theme.space.md,
                            ),
                        ),
                    ],
                )
            )
        }
        ComponentId::Stack => {
            let corners = [
                ("TopLeft", StackAlignment::TopLeft),
                ("TopRight", StackAlignment::TopRight),
                ("BottomLeft", StackAlignment::BottomLeft),
                ("BottomRight", StackAlignment::BottomRight),
            ];
            let badge = ui!(arena, theme => Badge("LIVE · 120 FPS", tone: BadgeTone::Success));
            let center_btn = ui!(arena, theme =>
                Button(
                    "Preview",
                    variant: ButtonVariant::Primary,
                    size: ControlSize::Sm,
                    leading_icon: IconKind::Sparkles,
                    on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                )
            );

            ui!(arena, theme =>
                Column(
                    items_center,
                    gap: theme.space.sm,
                    children: [
                        Row(
                            gap: 6.0,
                            children: [
                                for (i, (lbl, pos)) in corners.into_iter().enumerate() {
                                    Button(
                                        lbl,
                                        variant: if lv.stack_badge_pos == pos {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Outline
                                        },
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Demo(crate::DemoMsg::Lv(
                                            crate::LvMsg::StackPos(i),
                                        )),
                                    )
                                }
                            ],
                        ),
                        Stack(
                            Column(
                                w: 360.0,
                                h: 180.0,
                                items_center,
                                justify_center,
                                bg: c.elevated,
                                border: (1.0, c.border),
                                rounded: theme.radius.lg,
                                child: Text(
                                    "Base Media Surface (360 × 180)",
                                    color: c.text_muted,
                                    size: theme.type_scale.small,
                                ),
                            ),
                            layer: Positioned::align(badge, lv.stack_badge_pos, 12.0).z_index(2),
                            layer: Positioned::align(center_btn, StackAlignment::Center, 0.0)
                                .z_index(1),
                            rounded: theme.radius.lg,
                        ),
                    ],
                )
            )
        }
        ComponentId::PageView => {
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
                .map(|(num, ttl, sub, tint)| ui!(arena, theme =>
                    Column(
                        w_full,
                        h_full,
                        p: theme.space.md,
                        items_center,
                        justify_center,
                        gap: 6.0,
                        bg: tint.with_alpha(0.12),
                        border: (1.0, tint.with_alpha(0.35)),
                        rounded: theme.radius.md,
                        children: [
                            Text(num, color: c.text, size: 28.0, weight: Bold),
                            Text(ttl, color: c.text, size: theme.type_scale.body, weight: SemiBold),
                            Text(sub, color: c.text_muted, size: theme.type_scale.caption),
                        ],
                    )
                ))
                .collect();

            ui!(arena, theme =>
                Column(
                    items_center,
                    gap: theme.space.sm,
                    children: [
                        Row(
                            gap: theme.space.xs,
                            children: [
                                Button(
                                    match lv.page_axis {
                                        PageAxis::Horizontal => "Axis: Horizontal",
                                        PageAxis::Vertical => "Axis: Vertical",
                                    },
                                    variant: ButtonVariant::Secondary,
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Lv(
                                        crate::LvMsg::PageAxisToggle,
                                    )),
                                ),
                                Button(
                                    if lv.page_peek {
                                        "Fraction: 0.84 (Peek)"
                                    } else {
                                        "Fraction: 1.0 (Full)"
                                    },
                                    variant: ButtonVariant::Outline,
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Lv(
                                        crate::LvMsg::PagePeekToggle,
                                    )),
                                ),
                            ],
                        ),
                        PageView(
                            pages,
                            lv.page_current,
                            crate::Msg::Demo(crate::DemoMsg::Lv(crate::LvMsg::PagePrev)),
                            crate::Msg::Demo(crate::DemoMsg::Lv(crate::LvMsg::PageNext)),
                            id: 0x5A6E_1001,
                            axis: lv.page_axis,
                            size: (stage_w.min(400.0), 172.0),
                            viewport_fraction: if lv.page_peek { 0.84 } else { 1.0 },
                            on_select_page: |i| {
                                crate::Msg::Demo(crate::DemoMsg::Lv(
                                    crate::demo_msg::LvMsg::PageDot(i),
                                ))
                            },
                        ),
                    ],
                )
            )
        }
        ComponentId::MasonryGrid => {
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
                    let card = ui!(arena, theme =>
                        Column(
                            w_full,
                            h: h,
                            p: theme.space.sm,
                            justify_between,
                            bg: c.surface,
                            border: (1.0, c.border),
                            rounded: theme.radius.md,
                            children: [
                                Text(
                                    title,
                                    color: c.text,
                                    size: theme.type_scale.small,
                                    weight: SemiBold,
                                ),
                                Badge(tag, tone: BadgeTone::Neutral),
                            ],
                        )
                    );
                    MasonryItem::new(card, h)
                })
                .collect();

            ui!(arena, theme =>
                Column(
                    items_center,
                    gap: theme.space.sm,
                    children: [
                        Row(
                            gap: 6.0,
                            children: [
                                for (i, cols) in [2usize, 3, 4].into_iter().enumerate() {
                                    Button(
                                        format!("{cols} Cols"),
                                        variant: if lv.masonry_cols == cols {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Outline
                                        },
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Demo(crate::DemoMsg::Lv(
                                            crate::LvMsg::MasonryCols(i),
                                        )),
                                    )
                                }
                            ],
                        ),
                        MasonryGrid(lv.masonry_cols, items, width: stage_w, spacing: 8.0),
                    ],
                )
            )
        }
        _ => return None,
    };
    Some(node)
}
