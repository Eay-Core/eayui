use crate::DocsApp;
use crate::previews::{
    ACT_LV_GRID_COLS_BASE, ACT_LV_GRID_DELEGATE, ACT_LV_LIST_MODE_BASE, ACT_LV_LIST_REVERSE,
    ACT_LV_MASONRY_COLS_BASE, ACT_LV_PAGE_AXIS_TOGGLE, ACT_LV_PAGE_DOT_BASE, ACT_LV_PAGE_NEXT,
    ACT_LV_PAGE_PEEK_TOGGLE, ACT_LV_PAGE_PREV, ACT_LV_PAGE_VERT_NEXT, ACT_LV_PAGE_VERT_PREV,
    ACT_LV_STACK_POS_BASE, ACT_LV_WRAP_ALIGN_BASE, SCROLL_LV_GRID_EX, SCROLL_LV_LIST_EX_SEP,
    SCROLL_LV_MASONRY_EX,
};
use eayui_components::{
    Avatar, AvatarStatus, Badge, BadgeTone, Button, ButtonVariant, ControlSize, GridView, IconKind,
    ListAxis, ListView, MasonryGrid, MasonryItem, PageAxis, PageView, Positioned, Stack,
    StackAlignment, Wrap, WrapAlignment, step_page_index, ui,
};
use eayui_core::{ActionId, NodeId, Rgba, UiArena};

impl DocsApp {
    pub(crate) fn handle_layout_views_actions(&mut self, action_id: ActionId) -> bool {
        let lv = &mut self.preview.layout_views;
        match action_id {
            id if (ACT_LV_LIST_MODE_BASE..ACT_LV_LIST_MODE_BASE + 4).contains(&id) => {
                lv.list_mode = (id - ACT_LV_LIST_MODE_BASE) as usize;
            }
            ACT_LV_LIST_REVERSE => lv.list_reverse = !lv.list_reverse,
            ACT_LV_GRID_DELEGATE => lv.grid_use_extent = !lv.grid_use_extent,
            id if (ACT_LV_GRID_COLS_BASE..ACT_LV_GRID_COLS_BASE + 3).contains(&id) => {
                lv.grid_use_extent = false;
                lv.grid_columns = match id - ACT_LV_GRID_COLS_BASE {
                    0 => 2,
                    2 => 4,
                    _ => 3,
                };
            }
            id if (ACT_LV_WRAP_ALIGN_BASE..ACT_LV_WRAP_ALIGN_BASE + 4).contains(&id) => {
                lv.wrap_align = match id - ACT_LV_WRAP_ALIGN_BASE {
                    1 => WrapAlignment::Center,
                    2 => WrapAlignment::End,
                    3 => WrapAlignment::SpaceBetween,
                    _ => WrapAlignment::Start,
                };
            }
            id if (ACT_LV_STACK_POS_BASE..ACT_LV_STACK_POS_BASE + 4).contains(&id) => {
                lv.stack_badge_pos = match id - ACT_LV_STACK_POS_BASE {
                    0 => StackAlignment::TopLeft,
                    2 => StackAlignment::BottomLeft,
                    3 => StackAlignment::BottomRight,
                    _ => StackAlignment::TopRight,
                };
            }
            ACT_LV_PAGE_PREV => lv.page_current = step_page_index(lv.page_current, -1, 4, false),
            ACT_LV_PAGE_NEXT => lv.page_current = step_page_index(lv.page_current, 1, 4, false),
            id if (ACT_LV_PAGE_DOT_BASE..ACT_LV_PAGE_DOT_BASE + 4).contains(&id) => {
                lv.page_current = (id - ACT_LV_PAGE_DOT_BASE) as usize;
            }
            ACT_LV_PAGE_AXIS_TOGGLE => {
                lv.page_axis = match lv.page_axis {
                    PageAxis::Horizontal => PageAxis::Vertical,
                    PageAxis::Vertical => PageAxis::Horizontal,
                };
            }
            ACT_LV_PAGE_PEEK_TOGGLE => lv.page_peek = !lv.page_peek,
            ACT_LV_PAGE_VERT_PREV => {
                lv.page_vert_current = step_page_index(lv.page_vert_current, -1, 3, false);
            }
            ACT_LV_PAGE_VERT_NEXT => {
                lv.page_vert_current = step_page_index(lv.page_vert_current, 1, 3, false);
            }
            id if (ACT_LV_MASONRY_COLS_BASE..ACT_LV_MASONRY_COLS_BASE + 3).contains(&id) => {
                lv.masonry_cols = match id - ACT_LV_MASONRY_COLS_BASE {
                    0 => 2,
                    2 => 4,
                    _ => 3,
                };
            }
            _ => return false,
        }
        true
    }

    pub(super) fn examples_list_view(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let inbox_rows: Vec<NodeId> = [
            ("Ada Lovelace", "Reviewed SDF shader PR #412", "2m"),
            ("Max Leiter", "Published eayui v0.12.0 WASM", "14m"),
            ("Evil Rabbit", "Updated monochrome light contrast", "1h"),
            ("Grace Hopper", "Benchmarked 1M VirtualList rows", "3h"),
            ("Linus Torvalds", "Merged Taffy layout cache", "5h"),
        ]
        .into_iter()
        .map(|(sender, msg, time)| ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: t.space.sm,
                py: 8.0,
                px: t.space.xs,
                children: [
                    Avatar(sender, size: ControlSize::Sm),
                    Column(
                        grow: 1.0,
                        gap: 2.0,
                        children: [
                            Text(sender, color: c.text, size: t.type_scale.small, weight: SemiBold),
                            Text(msg, color: c.text_muted, size: t.type_scale.caption),
                        ],
                    ),
                    Text(time, color: c.text_muted, size: t.type_scale.caption),
                ],
            )
        ))
        .collect();
        let inbox = ListView::separated(inbox_rows)
            .width(440.0)
            .height(210.0)
            .scroll_id(SCROLL_LV_LIST_EX_SEP)
            .build(arena, t);

        let rail_cards: Vec<NodeId> = [
            ("Quickstart", "5 min"),
            ("Theming", "Tokens"),
            ("Charts", "8 modes"),
            ("Blocks", "Ready"),
        ]
        .into_iter()
        .map(|(ttl, tag)| {
            ui!(arena, t =>
                Column(
                    w: 104.0,
                    shrink_0,
                    p: t.space.sm,
                    gap: 4.0,
                    bg: c.surface,
                    border: (1.0, c.border),
                    rounded: t.radius.md,
                    children: [
                        Text(ttl, color: c.text, size: t.type_scale.small, weight: SemiBold),
                        Badge(tag, tone: BadgeTone::Accent),
                    ],
                )
            )
        })
        .collect();
        let horizontal = ui!(arena, t =>
            ListView(rail_cards, axis: ListAxis::Horizontal, width: 440.0, gap: t.space.sm)
        );

        vec![
            self.example_frame(
                arena,
                "ListView::separated Inbox Feed",
                "Automatically inserts 1px theme dividers between rows inside a wheel-scrollable frame.",
                inbox,
            ),
            self.example_frame(
                arena,
                "Horizontal Card Strip (ListAxis::Horizontal)",
                "Arranges uniform cards left-to-right with consistent spacing.",
                horizontal,
            ),
        ]
    }

    pub(super) fn examples_grid_view(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let extent_tiles: Vec<NodeId> = (1..=9)
            .map(|i| {
                ui!(arena, t =>
                    Column(
                        h: 72.0,
                        p: t.space.sm,
                        justify_between,
                        bg: c.surface,
                        border: (1.0, c.border),
                        rounded: t.radius.md,
                        children: [
                            Text(
                                format!("Preset {i}"),
                                color: c.text,
                                size: t.type_scale.small,
                                weight: SemiBold,
                            ),
                            Text("Auto extent", color: c.text_muted, size: t.type_scale.caption),
                        ],
                    )
                )
            })
            .collect();
        let extent_grid = GridView::extent(140.0, extent_tiles)
            .width(460.0)
            .height(190.0)
            .spacing(8.0)
            .scroll_id(SCROLL_LV_GRID_EX)
            .build(arena, t);

        let metrics: Vec<NodeId> = [
            ("FPS", "120", BadgeTone::Success),
            ("Draw Calls", "2", BadgeTone::Accent),
            ("Primitives", "91", BadgeTone::Neutral),
            ("Bundle", "WASM", BadgeTone::Accent),
        ]
        .into_iter()
        .map(|(k, v, tone)| {
            ui!(arena, t =>
                Column(
                    p: t.space.sm,
                    gap: 4.0,
                    bg: c.surface,
                    border: (1.0, c.border),
                    rounded: t.radius.md,
                    children: [
                        Text(k, color: c.text_muted, size: t.type_scale.caption),
                        Text(v, color: c.text, size: t.type_scale.heading, weight: Bold),
                        Badge("Live", tone: tone),
                    ],
                )
            )
        })
        .collect();
        let fixed_grid = GridView::count(2, metrics)
            .width(420.0)
            .main_axis_spacing(10.0)
            .cross_axis_spacing(10.0)
            .bordered(false)
            .build(arena, t);

        vec![
            self.example_frame(
                arena,
                "Scrollable GridView::extent(140.0)",
                "Automatically computes column count from container width with wheel scrolling.",
                extent_grid,
            ),
            self.example_frame(
                arena,
                "Borderless 2-Column Dashboard Grid",
                "GridView::count(2) without outer chrome for embedding inside pages and cards.",
                fixed_grid,
            ),
        ]
    }

    pub(super) fn examples_wrap(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let filter_btns: Vec<NodeId> = [
            "All",
            "Form Controls",
            "Layout & Views",
            "Navigation",
            "Overlays",
            "Data & Display",
            "Charts",
            "Themes",
        ]
        .into_iter()
        .enumerate()
        .map(|(i, lbl)| {
            ui!(arena, t =>
                Button(
                    lbl,
                    variant: if i == 2 { ButtonVariant::Primary } else { ButtonVariant::Outline },
                    size: ControlSize::Sm,
                    on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                )
            )
        })
        .collect();
        let chip_wrap = ui!(arena, t =>
            Wrap(filter_btns, spacing: 6.0, alignment: WrapAlignment::Start, width: 380.0)
        );

        let team: Vec<NodeId> = ["Ada", "Max", "Grace", "Linus", "Ken", "Dennis"]
            .into_iter()
            .map(|name| {
                ui!(arena, t =>
                    Row(
                        items_center,
                        gap: 6.0,
                        px: 8.0,
                        py: 4.0,
                        bg: c.surface,
                        border: (1.0, c.border),
                        rounded: 999.0,
                        children: [
                            Avatar(name, size: ControlSize::Sm, status: AvatarStatus::Online),
                            Text(name, color: c.text, size: t.type_scale.caption, weight: Medium),
                        ],
                    )
                )
            })
            .collect();
        let centered_wrap = ui!(arena, t =>
            Wrap(team, spacing: 8.0, alignment: WrapAlignment::Center, width: 360.0)
        );

        vec![
            self.example_frame(
                arena,
                "Wrapping Filter Bar",
                "Buttons flow onto multiple runs cleanly when constrained to a narrower width.",
                chip_wrap,
            ),
            self.example_frame(
                arena,
                "Centered Collaborator Pills",
                "WrapAlignment::Center balances multi-line pill clusters symmetrically.",
                centered_wrap,
            ),
        ]
    }

    pub(super) fn examples_stack(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let top_left = ui!(arena, t => Badge("FEATURED", tone: BadgeTone::Accent));
        let top_right = ui!(arena, t =>
            Button(
                "",
                a11y_label: "Favorite",
                variant: ButtonVariant::Secondary,
                size: ControlSize::Sm,
                leading_icon: IconKind::Star,
                on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
            )
        );
        let media_stack = ui!(arena, t =>
            Stack(
                Column(
                    w: 360.0,
                    h: 160.0,
                    p: t.space.md,
                    justify_end,
                    bg: Rgba::hex(0x3B82F6).with_alpha(0.14),
                    border: (1.0, c.border),
                    rounded: t.radius.lg,
                    children: [
                        Text(
                            "Pure Rust GPU Renderer",
                            color: c.text,
                            size: t.type_scale.body,
                            weight: SemiBold,
                        ),
                        Text(
                            "Layered badges, status tags, and CTA overlay",
                            color: c.text_muted,
                            size: t.type_scale.caption,
                        ),
                    ],
                ),
                layer: Positioned::align(top_left, StackAlignment::TopLeft, 12.0),
                layer: Positioned::align(top_right, StackAlignment::TopRight, 12.0),
                rounded: t.radius.lg,
            )
        );
        let counter_dot = ui!(arena, t =>
            Row(
                px: 5.0,
                py: 1.0,
                bg: c.danger,
                rounded: 999.0,
                child: Text("3", color: c.on_accent, size: 10.0, weight: Bold),
            )
        );
        let av_stack = ui!(arena, t =>
            Stack(
                Avatar("Eay Core", size: ControlSize::Lg),
                clip: false,
                layer: Positioned::new(counter_dot).top(-4.0).right(-6.0).z_index(2),
            )
        );

        vec![
            self.example_frame(
                arena,
                "Media Hero with Corner Overlays",
                "Anchors a TopLeft badge and TopRight action button over a styled hero card.",
                media_stack,
            ),
            self.example_frame(
                arena,
                "Unclipped Notification Counter Badge",
                "Disable clipping and use negative edge insets for floating notification counts.",
                av_stack,
            ),
        ]
    }

    pub(super) fn examples_page_view(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let lv = &self.preview.layout_views;

        let vert_pages: Vec<NodeId> = [
            ("Step 1 · Theme", "Choose monochrome or accent palette"),
            ("Step 2 · Layout", "Compose ListView, GridView, and Stack"),
            ("Step 3 · Ship", "Compile once to native + WebAssembly"),
        ]
        .into_iter()
        .map(|(ttl, sub)| {
            ui!(arena, t =>
                Column(
                    w_full,
                    h_full,
                    items_center,
                    justify_center,
                    gap: 4.0,
                    bg: c.elevated,
                    rounded: t.radius.md,
                    children: [
                        Text(ttl, color: c.text, size: t.type_scale.body, weight: SemiBold),
                        Text(sub, color: c.text_muted, size: t.type_scale.caption),
                    ],
                )
            )
        })
        .collect();
        let vertical_pv = ui!(arena, t =>
            PageView(
                vert_pages,
                lv.page_vert_current,
                crate::Msg::Demo(crate::DemoMsg::Lv(crate::LvMsg::PageVertPrev)),
                crate::Msg::Demo(crate::DemoMsg::Lv(crate::LvMsg::PageVertNext)),
                id: 0x5A6E_2001,
                axis: PageAxis::Vertical,
                size: (380.0, 140.0),
            )
        );

        let peek_pages: Vec<NodeId> = ["Canvas", "Shaders", "Tokens", "Export"]
            .into_iter()
            .enumerate()
            .map(|(i, lbl)| {
                ui!(arena, t =>
                    Column(
                        w_full,
                        h_full,
                        items_center,
                        justify_center,
                        gap: 4.0,
                        bg: c.surface,
                        border: (1.0, c.border),
                        rounded: t.radius.md,
                        children: [
                            Badge(format!("Card {}", i + 1), tone: BadgeTone::Accent),
                            Text(lbl, color: c.text, size: t.type_scale.body, weight: SemiBold),
                        ],
                    )
                )
            })
            .collect();
        let peek_pv = ui!(arena, t =>
            PageView(
                peek_pages,
                lv.page_current,
                crate::Msg::Demo(crate::DemoMsg::Lv(crate::LvMsg::PagePrev)),
                crate::Msg::Demo(crate::DemoMsg::Lv(crate::LvMsg::PageNext)),
                id: 0x5A6E_2002,
                size: (400.0, 136.0),
                viewport_fraction: 0.82,
                on_select_page: |i| crate::Msg::Demo(crate::DemoMsg::Lv(crate::demo_msg::LvMsg::PageDot(i))),
            )
        );

        vec![
            self.example_frame(
                arena,
                "Vertical Snap Paging (PageAxis::Vertical)",
                "Glides smoothly up and down with Up/Down chevron controls.",
                vertical_pv,
            ),
            self.example_frame(
                arena,
                "Peek-Next-Card (viewport_fraction = 0.82)",
                "Reveals neighboring pages on both edges while keeping the active card centered.",
                peek_pv,
            ),
        ]
    }

    pub(super) fn examples_masonry_grid(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let gallery_items: Vec<MasonryItem> = [
            ("Monochrome Dark", 96.0, "Preset"),
            ("Cobalt Accent", 64.0, "Brand"),
            ("Glass Elevation", 118.0, "Shadow"),
            ("Compact Density", 68.0, "Scale"),
            ("Editorial Serif", 88.0, "Typeset"),
            ("High Contrast", 74.0, "WCAG AA"),
            ("WASM Bundle", 104.0, "9 MB"),
            ("Spring Motion", 62.0, "120 FPS"),
        ]
        .into_iter()
        .map(|(ttl, h, tag)| {
            let card = ui!(arena, t =>
                Column(
                    w_full,
                    h: h,
                    p: t.space.sm,
                    justify_between,
                    bg: c.surface,
                    border: (1.0, c.border),
                    rounded: t.radius.md,
                    children: [
                        Text(ttl, color: c.text, size: t.type_scale.small, weight: SemiBold),
                        Badge(tag, tone: BadgeTone::Neutral),
                    ],
                )
            );
            MasonryItem::new(card, h)
        })
        .collect();
        let gallery = ui!(arena, t =>
            MasonryGrid(
                3,
                gallery_items,
                width: 460.0,
                height: 220.0,
                spacing: 8.0,
                bordered: true,
                scroll_id: SCROLL_LV_MASONRY_EX,
            )
        );

        vec![self.example_frame(
            arena,
            "Scrollable Height-Balanced Masonry Gallery",
            "Greedily assigns variable-height cards to the shortest lane inside a scrollable viewport.",
            gallery,
        )]
    }
}
