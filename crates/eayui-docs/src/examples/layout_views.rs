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
    StackAlignment, Wrap, WrapAlignment, step_page_index,
};
use eayui_core::{
    ActionId, NodeId, Rgba, UiArena, div, text, text_bold, text_medium, text_semibold,
};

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
        .map(|(sender, msg, time)| {
            let av = Avatar::new(sender).size(ControlSize::Sm).build(arena, t);
            let copy = div()
                .col()
                .grow(1.0)
                .gap(2.0)
                .children([
                    text_semibold(arena, sender, c.text, t.type_scale.small),
                    text(arena, msg, c.text_muted, t.type_scale.caption),
                ])
                .build(arena);
            div()
                .row()
                .w_full()
                .items_center()
                .gap(t.space.sm)
                .py(8.0)
                .px(t.space.xs)
                .children([
                    av,
                    copy,
                    text(arena, time, c.text_muted, t.type_scale.caption),
                ])
                .build(arena)
        })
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
            div()
                .col()
                .w(104.0)
                .shrink_0()
                .p(t.space.sm)
                .gap(4.0)
                .bg(c.surface)
                .border(1.0, c.border)
                .rounded(t.radius.md)
                .children([
                    text_semibold(arena, ttl, c.text, t.type_scale.small),
                    Badge::new(tag).tone(BadgeTone::Accent).build(arena, t),
                ])
                .build(arena)
        })
        .collect();
        let horizontal = ListView::new(rail_cards)
            .axis(ListAxis::Horizontal)
            .width(440.0)
            .gap(t.space.sm)
            .build(arena, t);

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
                div()
                    .col()
                    .h(72.0)
                    .p(t.space.sm)
                    .justify_between()
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .rounded(t.radius.md)
                    .children([
                        text_semibold(arena, format!("Preset {i}"), c.text, t.type_scale.small),
                        text(arena, "Auto extent", c.text_muted, t.type_scale.caption),
                    ])
                    .build(arena)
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
            div()
                .col()
                .p(t.space.sm)
                .gap(4.0)
                .bg(c.surface)
                .border(1.0, c.border)
                .rounded(t.radius.md)
                .children([
                    text(arena, k, c.text_muted, t.type_scale.caption),
                    text_bold(arena, v, c.text, t.type_scale.heading),
                    Badge::new("Live").tone(tone).build(arena, t),
                ])
                .build(arena)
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
            Button::new(lbl)
                .variant(if i == 2 {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Outline
                })
                .size(ControlSize::Sm)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, t)
        })
        .collect();
        let chip_wrap = Wrap::new(filter_btns)
            .spacing(6.0)
            .alignment(WrapAlignment::Start)
            .width(380.0)
            .build(arena, t);

        let team: Vec<NodeId> = ["Ada", "Max", "Grace", "Linus", "Ken", "Dennis"]
            .into_iter()
            .map(|name| {
                div()
                    .row()
                    .items_center()
                    .gap(6.0)
                    .px(8.0)
                    .py(4.0)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .rounded(999.0)
                    .children([
                        Avatar::new(name)
                            .size(ControlSize::Sm)
                            .status(AvatarStatus::Online)
                            .build(arena, t),
                        text_medium(arena, name, c.text, t.type_scale.caption),
                    ])
                    .build(arena)
            })
            .collect();
        let centered_wrap = Wrap::new(team)
            .spacing(8.0)
            .alignment(WrapAlignment::Center)
            .width(360.0)
            .build(arena, t);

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

        let card_bg = div()
            .col()
            .w(360.0)
            .h(160.0)
            .p(t.space.md)
            .justify_end()
            .bg(Rgba::hex(0x3B82F6).with_alpha(0.14))
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                text_semibold(arena, "Pure Rust GPU Renderer", c.text, t.type_scale.body),
                text(
                    arena,
                    "Layered badges, status tags, and CTA overlay",
                    c.text_muted,
                    t.type_scale.caption,
                ),
            ])
            .build(arena);
        let top_left = Badge::new("FEATURED")
            .tone(BadgeTone::Accent)
            .build(arena, t);
        let top_right = Button::new("")
            .a11y_label("Favorite")
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .leading_icon(IconKind::Star)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
            .build(arena, t);
        let media_stack = Stack::new(card_bg)
            .layer(Positioned::align(top_left, StackAlignment::TopLeft, 12.0))
            .layer(Positioned::align(top_right, StackAlignment::TopRight, 12.0))
            .rounded(t.radius.lg)
            .build(arena, t);

        let av = Avatar::new("Eay Core")
            .size(ControlSize::Lg)
            .build(arena, t);
        let counter_dot = div()
            .row()
            .px(5.0)
            .py(1.0)
            .bg(c.danger)
            .rounded(999.0)
            .child(text_bold(arena, "3", c.on_accent, 10.0))
            .build(arena);
        let av_stack = Stack::new(av)
            .clip(false)
            .layer(
                Positioned::new(counter_dot)
                    .top(-4.0)
                    .right(-6.0)
                    .z_index(2),
            )
            .build(arena, t);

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
            div()
                .col()
                .w_full()
                .h_full()
                .items_center()
                .justify_center()
                .gap(4.0)
                .bg(c.elevated)
                .rounded(t.radius.md)
                .children([
                    text_semibold(arena, ttl, c.text, t.type_scale.body),
                    text(arena, sub, c.text_muted, t.type_scale.caption),
                ])
                .build(arena)
        })
        .collect();
        let vertical_pv = PageView::new(
            vert_pages,
            lv.page_vert_current,
            crate::Msg::Demo(crate::DemoMsg::Lv(crate::LvMsg::PageVertPrev)),
            crate::Msg::Demo(crate::DemoMsg::Lv(crate::LvMsg::PageVertNext)),
        )
        .id(0x5A6E_2001)
        .axis(PageAxis::Vertical)
        .size(380.0, 140.0)
        .build(arena, t);

        let peek_pages: Vec<NodeId> = ["Canvas", "Shaders", "Tokens", "Export"]
            .into_iter()
            .enumerate()
            .map(|(i, lbl)| {
                div()
                    .col()
                    .w_full()
                    .h_full()
                    .items_center()
                    .justify_center()
                    .gap(4.0)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .rounded(t.radius.md)
                    .children([
                        Badge::new(format!("Card {}", i + 1))
                            .tone(BadgeTone::Accent)
                            .build(arena, t),
                        text_semibold(arena, lbl, c.text, t.type_scale.body),
                    ])
                    .build(arena)
            })
            .collect();
        let peek_pv = PageView::new(
            peek_pages,
            lv.page_current,
            crate::Msg::Demo(crate::DemoMsg::Lv(crate::LvMsg::PagePrev)),
            crate::Msg::Demo(crate::DemoMsg::Lv(crate::LvMsg::PageNext)),
        )
        .id(0x5A6E_2002)
        .size(400.0, 136.0)
        .viewport_fraction(0.82)
        .on_select_page(|i| {
            crate::Msg::Demo(crate::DemoMsg::Lv(crate::demo_msg::LvMsg::PageDot(i)))
        })
        .build(arena, t);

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
            let card = div()
                .col()
                .w_full()
                .h(h)
                .p(t.space.sm)
                .justify_between()
                .bg(c.surface)
                .border(1.0, c.border)
                .rounded(t.radius.md)
                .children([
                    text_semibold(arena, ttl, c.text, t.type_scale.small),
                    Badge::new(tag).tone(BadgeTone::Neutral).build(arena, t),
                ])
                .build(arena);
            MasonryItem::new(card, h)
        })
        .collect();
        let gallery = MasonryGrid::new(3, gallery_items)
            .width(460.0)
            .height(220.0)
            .spacing(8.0)
            .bordered(true)
            .scroll_id(SCROLL_LV_MASONRY_EX)
            .build(arena, t);

        vec![self.example_frame(
            arena,
            "Scrollable Height-Balanced Masonry Gallery",
            "Greedily assigns variable-height cards to the shortest lane inside a scrollable viewport.",
            gallery,
        )]
    }
}
