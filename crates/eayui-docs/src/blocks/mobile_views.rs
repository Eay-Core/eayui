use super::chrome::BlockMeta;
use super::state::*;
use crate::DocsApp;
use eayui_components::{
    Badge, BadgeTone, BottomNavItem, BottomNavStyle, BottomNavigationBar, Button, ButtonSize,
    ButtonVariant, DismissAction, DismissDirection, Dismissible, ExpansionTile, FabDialItem,
    FabSize, FloatingActionButton, IconKind, MasonryGrid, MasonryItem, NavRailDestination,
    NavigationRail, PageView, Positioned, RefreshIndicator, RefreshState, ReorderableItem,
    ReorderableListView, SliverAppBar, SliverAppBarMode, Stack, StackAlignment, TagInput,
};
use eayui_core::{NodeId, Rgba, UiArena, div, text, text_medium, text_semibold};

const MEDIA_CODE: &str = "SliverAppBar::new(\"Discover\", SCROLL_FEED, [MasonryGrid::new(3, cards).build(arena, theme)])\n    .mode(SliverAppBarMode::Pinned)\n    .build(arena, theme)";
const INBOX_CODE: &str = "div().col().children([\n    RefreshIndicator::new(1, refresh_state, dismissible_rows).build(arena, theme),\n    BottomNavigationBar::new(tabs, active).style(BottomNavStyle::FloatingPill).build(arena, theme),\n]).build(arena)";
const ONBOARD_CODE: &str = "PageView::new(steps, active_step, ACT_PREV, ACT_NEXT)\n    .on_select_page(ACT_DOT_BASE)\n    .build(arena, theme)";
const PRIO_CODE: &str = "div().row().children([\n    NavigationRail::new(dests, sel).extended(ext).build(arena, theme),\n    ReorderableListView::new(sprint_items).build(arena, theme),\n]).build(arena)";

pub(super) const ONBOARD_SUGGESTIONS: [&str; 4] = ["wasm", "taffy", "sdf", "a11y"];

impl DocsApp {
    /// Block 9 (`media-feed-01`): SliverAppBar + MasonryGrid + Stack + Positioned discovery feed.
    pub(super) fn render_block_media_feed_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let pw = self.block_preview_width(arena, 9, max_w);
        let cols = if pw < 520.0 { 2 } else { 3 };

        let filters = ["All", "Shaders", "Layouts", "Motion"];
        let filter_row = div()
            .row()
            .wrap()
            .gap(6.0)
            .children(filters.into_iter().enumerate().map(|(i, lbl)| {
                Button::new(lbl)
                    .variant(if self.blocks.media_filter == i {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .size(ButtonSize::Xs)
                    .on_click(ACT_BLOCKS_MEDIA_FILTER_BASE + i as u64)
                    .build(arena, t)
            }))
            .build(arena);

        let cards_spec = [
            ("WGSL SDF Blur", "Shaders", 1, 132.0, Rgba::hex(0x3B82F6)),
            ("Masonry Layout", "Layouts", 2, 168.0, Rgba::hex(0x10B981)),
            ("Spring Physics", "Motion", 3, 120.0, Rgba::hex(0x8B5CF6)),
            ("MSAA Glyphs", "Shaders", 1, 156.0, Rgba::hex(0xF59E0B)),
            ("Sliver Header", "Layouts", 2, 124.0, Rgba::hex(0xEC4899)),
            ("Swipe Triage", "Motion", 3, 146.0, Rgba::hex(0x06B6D4)),
        ];

        let mut items = Vec::new();
        for (idx, (title, cat, cat_id, h, tint)) in cards_spec.into_iter().enumerate() {
            if self.blocks.media_filter != 0 && self.blocks.media_filter != cat_id {
                continue;
            }
            let saved = self.blocks.media_saved[idx];
            let base = div()
                .col()
                .w_full()
                .h(h)
                .p(12.0)
                .justify_end()
                .gap(3.0)
                .bg(tint.with_alpha(0.18))
                .border(1.0, tint.with_alpha(0.42))
                .rounded(t.radius.md)
                .children([
                    text_semibold(arena, title, c.text, t.type_scale.small),
                    text(arena, cat, c.text_muted, t.type_scale.caption),
                ])
                .build(arena);

            let top_badge = Badge::new(cat).tone(BadgeTone::Neutral).build(arena, t);
            let save_btn = Button::new(if saved { "Saved" } else { "Save" })
                .leading_icon(if saved {
                    IconKind::Star
                } else {
                    IconKind::Plus
                })
                .variant(if saved {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                })
                .size(ButtonSize::Xs)
                .on_click(ACT_BLOCKS_MEDIA_LIKE_BASE + idx as u64)
                .build(arena, t);

            let stacked = Stack::new(base)
                .layer(Positioned::align(top_badge, StackAlignment::TopLeft, 8.0))
                .layer(Positioned::align(save_btn, StackAlignment::TopRight, 8.0))
                .build(arena, t);
            items.push(MasonryItem::new(stacked, h));
        }

        let grid = MasonryGrid::new(cols, items)
            .spacing(10.0)
            .bordered(false)
            .build(arena, t);

        let body = SliverAppBar::new("Discover GPU UI", SCROLL_BLK_MEDIA_FEED, [filter_row, grid])
            .subtitle("Scroll down to collapse the sticky header over a balanced MasonryGrid")
            .mode(SliverAppBarMode::Pinned)
            .expanded_height(112.0)
            .collapsed_height(46.0)
            .viewport_height(330.0)
            .build(arena, t);

        self.block_frame(
            arena,
            BlockMeta {
                index: 9,
                slug: "media-feed-01",
                title: "Media Discovery Feed",
                description: "SliverAppBar + MasonryGrid + Stack & Positioned overlay badges.",
                code: MEDIA_CODE,
            },
            order,
            pw,
            max_w,
            body,
        )
    }

    /// Block 10 (`inbox-01`): RefreshIndicator + Dismissible + BottomNavigationBar triage app.
    pub(super) fn render_block_inbox_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let pw = self.block_preview_width(arena, 10, max_w);

        let refresh_state = match self.blocks.inbox_refresh_stage {
            1 => RefreshState::Refreshing,
            2 => RefreshState::Done,
            _ => RefreshState::Idle,
        };

        let messages = [
            (
                "v0.46.0 Release Ready",
                "CI passed 100 components with 0 warnings",
            ),
            (
                "WebGPU Frame Budget",
                "Average pass time dropped to 0.34 ms",
            ),
            (
                "Design Tokens Synced",
                "7 base color families updated for Dark/Light",
            ),
            (
                "Keyboard Audit",
                "Focus rings verified across detail tabs & inputs",
            ),
        ];

        let mut rows = Vec::new();
        let active_tab = self.blocks.inbox_tab;
        for (idx, (title, preview)) in messages.into_iter().enumerate() {
            let status = self.blocks.inbox_status[idx];
            let visible = match active_tab {
                1 => status == 1,
                2 => status == 2,
                _ => status == 0,
            };
            if !visible {
                continue;
            }
            let card = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(8.0)
                .px(12.0)
                .py(10.0)
                .bg(c.surface)
                .border(1.0, c.border)
                .rounded(t.radius.md)
                .children([
                    div()
                        .col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .children([
                            text_semibold(arena, title, c.text, t.type_scale.small),
                            text(arena, preview, c.text_muted, t.type_scale.caption),
                        ])
                        .build(arena),
                    div()
                        .row()
                        .shrink_0()
                        .gap(4.0)
                        .children([
                            Button::new("Archive")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Xs)
                                .on_click(ACT_BLOCKS_INBOX_ARCHIVE_BASE + idx as u64)
                                .build(arena, t),
                            Button::new("Delete")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Xs)
                                .on_click(ACT_BLOCKS_INBOX_DELETE_BASE + idx as u64)
                                .build(arena, t),
                        ])
                        .build(arena),
                ])
                .build(arena);

            rows.push(
                Dismissible::new(100 + idx as u64, card)
                    .direction(DismissDirection::Horizontal)
                    .start_background(DismissAction::new(
                        "Archive",
                        IconKind::Check,
                        BadgeTone::Success,
                    ))
                    .end_background(DismissAction::new(
                        "Delete",
                        IconKind::Close,
                        BadgeTone::Danger,
                    ))
                    .build(arena, t),
            );
        }

        if rows.is_empty() {
            rows.push(
                div()
                    .col()
                    .w_full()
                    .items_center()
                    .py(28.0)
                    .gap(8.0)
                    .children([
                        text_medium(
                            arena,
                            "Inbox zero — all threads triaged.",
                            c.text_muted,
                            t.type_scale.small,
                        ),
                        Button::new("Restore Messages")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Xs)
                            .on_click(ACT_BLOCKS_INBOX_RESET)
                            .build(arena, t),
                    ])
                    .build(arena),
            );
        }

        let unread = self.blocks.inbox_status.iter().filter(|&&s| s == 0).count();
        let list_node = div().col().w_full().gap(8.0).children(rows).build(arena);
        let feed = RefreshIndicator::new(501, refresh_state, list_node)
            .on_refresh(ACT_BLOCKS_INBOX_REFRESH)
            .label("Synced 100% pure-Rust inbox")
            .height(250.0)
            .scroll_id(SCROLL_BLK_INBOX)
            .build(arena, t);

        let mut inbox_tab = BottomNavItem::new("Inbox", IconKind::File, ACT_BLOCKS_INBOX_TAB_BASE);
        if unread > 0 {
            inbox_tab = inbox_tab.badge(unread.to_string());
        }
        let nav = BottomNavigationBar::new(
            [
                inbox_tab,
                BottomNavItem::new("Archived", IconKind::Check, ACT_BLOCKS_INBOX_TAB_BASE + 1),
                BottomNavItem::new("Trash", IconKind::Close, ACT_BLOCKS_INBOX_TAB_BASE + 2),
                BottomNavItem::new("Sync", IconKind::Sparkles, ACT_BLOCKS_INBOX_REFRESH),
            ],
            active_tab.min(2),
        )
        .style(BottomNavStyle::FloatingPill)
        .build(arena, t);

        let shell = div()
            .col()
            .w_full()
            .max_w(540.0)
            .gap(10.0)
            .children([feed, nav])
            .build(arena);

        let body = div()
            .row()
            .w_full()
            .justify_center()
            .child(shell)
            .build(arena);
        self.block_frame(
            arena,
            BlockMeta {
                index: 10,
                slug: "inbox-01",
                title: "Smart Triage Inbox",
                description: "RefreshIndicator + Dismissible triage actions + FloatingPill BottomNavigationBar.",
                code: INBOX_CODE,
            },
            order,
            pw,
            max_w,
            body,
        )
    }

    /// Block 11 (`onboarding-01`): PageView + TagInput + FloatingActionButton onboarding flow.
    pub(super) fn render_block_onboarding_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let pw = self.block_preview_width(arena, 11, max_w);
        let page_w = (pw - 40.0).clamp(280.0, 520.0);

        let p1 = div()
            .col()
            .w_full()
            .h_full()
            .p(18.0)
            .justify_center()
            .gap(8.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children([
                Badge::new("Step 1 of 3").tone(BadgeTone::Accent).build(arena, t),
                text_semibold(arena, "Welcome to eayui", c.text, t.type_scale.heading),
                text(
                    arena,
                    "Build native desktop and WebAssembly interfaces at 120 FPS with 100 pure-Rust GPU primitives.",
                    c.text_muted,
                    t.type_scale.small,
                ),
            ])
            .build(arena);

        let sugs = ONBOARD_SUGGESTIONS
            .iter()
            .enumerate()
            .map(|(i, &s)| (s, ACT_BLOCKS_ONBOARD_TAG_SUG_BASE + i as u64));
        let tag_field = TagInput::new(
            &self.blocks.onboard_tags,
            "",
            ACT_BLOCKS_ONBOARD_FAB,
            ACT_BLOCKS_ONBOARD_TAG_RM_BASE,
        )
        .max_tags(6)
        .suggestions(sugs)
        .build(arena, t);

        let p2 = div()
            .col()
            .w_full()
            .h_full()
            .p(16.0)
            .gap(8.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children([
                Badge::new("Step 2 of 3 · Select Capabilities")
                    .tone(BadgeTone::Accent)
                    .build(arena, t),
                tag_field,
            ])
            .build(arena);

        let p3 = div()
            .col()
            .w_full()
            .h_full()
            .p(18.0)
            .justify_center()
            .gap(8.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children([
                Badge::new("Step 3 of 3 · Ready")
                    .tone(BadgeTone::Success)
                    .build(arena, t),
                text_semibold(
                    arena,
                    format!(
                        "Workspace configured with {} tags",
                        self.blocks.onboard_tags.len()
                    ),
                    c.text,
                    t.type_scale.label,
                ),
                text(
                    arena,
                    "Click the Speed Dial FAB below to launch or jump back to any step.",
                    c.text_muted,
                    t.type_scale.small,
                ),
            ])
            .build(arena);

        let pager = PageView::new(
            [p1, p2, p3],
            self.blocks.onboard_step,
            ACT_BLOCKS_ONBOARD_PREV,
            ACT_BLOCKS_ONBOARD_NEXT,
        )
        .size(page_w, 196.0)
        .on_select_page(ACT_BLOCKS_ONBOARD_DOT_BASE)
        .id(0x4F4E_424F_0001)
        .build(arena, t);

        let fab = FloatingActionButton::new(IconKind::Sparkles, ACT_BLOCKS_ONBOARD_FAB)
            .size(FabSize::Extended)
            .label(if self.blocks.onboard_fab_open {
                "Close Menu"
            } else {
                "Quick Jump"
            })
            .speed_dial(
                self.blocks.onboard_fab_open,
                [
                    FabDialItem::new(
                        "Step 1 · Intro",
                        IconKind::Grid,
                        ACT_BLOCKS_ONBOARD_DOT_BASE,
                    ),
                    FabDialItem::new(
                        "Step 2 · Tags",
                        IconKind::Plus,
                        ACT_BLOCKS_ONBOARD_DOT_BASE + 1,
                    ),
                    FabDialItem::new(
                        "Step 3 · Launch",
                        IconKind::Check,
                        ACT_BLOCKS_ONBOARD_DOT_BASE + 2,
                    ),
                ],
            )
            .build(arena, t);

        let body = div()
            .col()
            .w_full()
            .items_center()
            .gap(12.0)
            .children([
                pager,
                div().row().w(page_w).justify_end().child(fab).build(arena),
            ])
            .build(arena);

        self.block_frame(
            arena,
            BlockMeta {
                index: 11,
                slug: "onboarding-01",
                title: "Product Onboarding Wizard",
                description: "Snap-paging PageView + interactive TagInput + Speed Dial FloatingActionButton.",
                code: ONBOARD_CODE,
            },
            order,
            pw,
            max_w,
            body,
        )
    }

    /// Block 12 (`priority-01`): NavigationRail + ReorderableListView + ExpansionTile sprint queue.
    pub(super) fn render_block_priority_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let pw = self.block_preview_width(arena, 12, max_w);

        let rail = NavigationRail::new(
            [
                NavRailDestination::new("Queue", IconKind::Grid, ACT_BLOCKS_PRIO_RAIL_BASE)
                    .badge("4"),
                NavRailDestination::new(
                    "Active",
                    IconKind::Sparkles,
                    ACT_BLOCKS_PRIO_RAIL_BASE + 1,
                ),
                NavRailDestination::new("Shipped", IconKind::Check, ACT_BLOCKS_PRIO_RAIL_BASE + 2),
            ],
            self.blocks.prio_rail_sel,
        )
        .id(0x5052_494F_0001)
        .extended(self.blocks.prio_rail_ext && pw >= 560.0)
        .leading(
            Button::new(if self.blocks.prio_rail_ext { "<" } else { ">" })
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Xs)
                .on_click(ACT_BLOCKS_PRIO_RAIL_EXT)
                .build(arena, t),
        )
        .height(280.0)
        .build(arena, t);

        let tasks = [
            (
                "P0 · Instanced SDF Shadows",
                "0.14 ms budget · Shader crate",
                "GPU",
            ),
            (
                "P1 · 100 Component Catalog",
                "All previews + variants verified",
                "Docs",
            ),
            (
                "P2 · Live Props Playground",
                "Auto-generated Rust builder code",
                "DX",
            ),
            (
                "P3 · Keyboard Focus Rings",
                "Tab, Esc, and Arrow key parity",
                "A11y",
            ),
        ];

        let mut reord_items = Vec::with_capacity(4);
        for (vis_idx, &task_id) in self.blocks.prio_order.iter().enumerate() {
            let (title, sub, tag) = tasks[task_id];
            let body = text(
                arena,
                format!(
                    "Rank #{} in sprint queue — click arrows to reprioritize.",
                    vis_idx + 1
                ),
                c.text_secondary,
                t.type_scale.caption,
            );
            let tile = ExpansionTile::new(
                600 + task_id as u64,
                title,
                self.blocks.prio_expanded[task_id],
                ACT_BLOCKS_PRIO_EXP_BASE + task_id as u64,
                body,
            )
            .subtitle(sub)
            .badge(tag, BadgeTone::Accent)
            .bordered(false)
            .build(arena, t);

            reord_items.push(
                ReorderableItem::new(task_id as u64, tile).with_step_actions(
                    ACT_BLOCKS_PRIO_UP_BASE + vis_idx as u64,
                    ACT_BLOCKS_PRIO_DOWN_BASE + vis_idx as u64,
                ),
            );
        }

        let list = ReorderableListView::new(reord_items)
            .show_handles(true)
            .show_step_buttons(true)
            .build(arena, t);

        let queue_col = div().col().grow(1.0).min_w(0.0).child(list).build(arena);
        let body = div()
            .row()
            .w_full()
            .items_start()
            .gap(12.0)
            .children([rail, queue_col])
            .build(arena);

        self.block_frame(
            arena,
            BlockMeta {
                index: 12,
                slug: "priority-01",
                title: "Priority Sprint Queue",
                description: "Adaptive NavigationRail + ReorderableListView + collapsible ExpansionTiles.",
                code: PRIO_CODE,
            },
            order,
            pw,
            max_w,
            body,
        )
    }
}
