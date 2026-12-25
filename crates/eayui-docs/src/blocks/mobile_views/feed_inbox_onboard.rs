use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::navbar::{ask, ask_each, asked, flag, list, pick, put, put_list, set, toggle};
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, BottomNavItem, BottomNavStyle,
    BottomNavigationBar, Button, ButtonSize, ButtonVariant, DismissAction, DismissDirection,
    Dismissible, FabDialItem, FabSize, FloatingActionButton, IconKind, MasonryGrid, MasonryItem,
    PageView, Positioned, RefreshIndicator, RefreshState, SliverAppBar, SliverAppBarMode, Stack,
    StackAlignment, TagInput, ui,
};
use eayui_core::{NodeId, Rgba, UiArena};

/// Two tags to start with, and four to suggest.
const ONBOARD_TAGS: [&str; 6] = ["rust", "wgpu", "wasm", "taffy", "sdf", "a11y"];

impl DocsApp {
    /// Block 9 (`media-feed-01`): SliverAppBar + MasonryGrid + Stack + Positioned discovery feed.
    pub(crate) fn render_block_media_feed_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let filter = pick(arena, 9, 0, 4, 0);
        let c = &t.colors;
        let pw = self.block_preview_width(arena, 9, max_w);
        let cols = if pw < 520.0 { 2 } else { 3 };

        let filters = ["All", "Shaders", "Layouts", "Motion"];
        let filter_row = ui!(arena, t =>
            Row(
                wrap,
                gap: 6.0,
                children: [
                    for (i, lbl) in filters.into_iter().enumerate() {
                        Button(
                            lbl,
                            variant: if filter == i {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Outline
                            },
                            size: ButtonSize::Xs,
                            on_click: set(9, 0, (i as u64) as usize),
                        )
                    }
                ],
            )
        );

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
            if filter != 0 && filter != cat_id {
                continue;
            }
            let saved = flag(arena, 9, 1 + idx as u64, matches!(idx, 0 | 2 | 5));
            let save_t =
                arena.animate_spring(0xB09_0010 + idx as u64, if saved { 1.0 } else { 0.0 });

            let top_badge = ui!(arena, t => Badge(cat, tone: BadgeTone::Neutral));
            let save_btn = ui!(arena, t =>
                Button(
                    if saved { "Saved" } else { "Save" },
                    leading_icon: if saved { IconKind::Star } else { IconKind::Plus },
                    variant: if saved { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                    size: ButtonSize::Xs,
                    on_click: toggle(9, 1 + idx as u64),
                )
            );

            let stacked = ui!(arena, t =>
                Stack(
                    Column(
                        w_full,
                        h: h,
                        p: 12.0,
                        justify_end,
                        gap: 3.0,
                        bg: tint.with_alpha(0.18 + 0.10 * save_t),
                        border: (1.0, tint.with_alpha(0.42 + 0.25 * save_t)),
                        rounded: t.radius.md,
                        scale: 1.0 + 0.014 * save_t,
                        children: [
                            Text(title, color: c.text, size: t.type_scale.small, weight: SemiBold),
                            Text(cat, color: c.text_muted, size: t.type_scale.caption),
                        ],
                    ),
                    layer: Positioned::align(top_badge, StackAlignment::TopLeft, 8.0),
                    layer: Positioned::align(save_btn, StackAlignment::TopRight, 8.0),
                )
            );
            items.push(MasonryItem::new(stacked, h));
        }
        let grid = ui!(arena, t =>
            AnimatedSwitcher(
                0xB09_0001,
                filter as u64,
                MasonryGrid(cols, items, spacing: 10.0, bordered: false),
                preset: AnimatePreset::Fade,
                motion: t.motion,
            )
        );

        let body = ui!(arena, t =>
            SliverAppBar(
                "Discover GPU UI",
                9240,
                [filter_row, grid],
                subtitle: "Scroll down to collapse the sticky header over a balanced MasonryGrid",
                mode: SliverAppBarMode::Pinned,
                expanded_height: 112.0,
                collapsed_height: 46.0,
                viewport_height: 330.0,
            )
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 9,
                slug: "media-feed-01",
                title: "Media Discovery Feed",
            },
            order,
            pw,
            max_w,
            body,
        )
    }

    /// Block 10 (`inbox-01`): RefreshIndicator + Dismissible + BottomNavigationBar triage app.
    pub(crate) fn render_block_inbox_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        if asked(arena, 10, 6, 1).is_some() {
            for slot in [0, 2, 3, 4, 5] {
                put(arena, 10, slot, 0);
            }
        }
        let tab = pick(arena, 10, 0, 4, 0);
        let refresh = pick(arena, 10, 1, 3, 0);
        // Per message: 0 in the inbox, 1 archived, 2 deleted.
        let places = [2, 3, 4, 5].map(|slot| pick(arena, 10, slot, 3, 0));
        let c = &t.colors;
        let pw = self.block_preview_width(arena, 10, max_w);

        let refresh_state = match refresh {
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
        let active_tab = tab;
        for (idx, (title, preview)) in messages.into_iter().enumerate() {
            let status = places[idx];
            let visible = match active_tab {
                1 => status == 1,
                2 => status == 2,
                _ => status == 0,
            };
            if !visible {
                continue;
            }
            rows.push(ui!(arena, t =>
                Container(
                    w_full,
                    layout_key: 0xB10_0100 + idx as u64,
                    child: Dismissible(
                        100 + idx as u64,
                        Row(
                            w_full,
                            items_center,
                            justify_between,
                            gap: 8.0,
                            px: 12.0,
                            py: 10.0,
                            bg: c.surface,
                            border: (1.0, c.border),
                            rounded: t.radius.md,
                            children: [
                                Column(
                                    grow: 1.0,
                                    min_w: 0.0,
                                    gap: 2.0,
                                    children: [
                                        Text(
                                            title,
                                            color: c.text,
                                            size: t.type_scale.small,
                                            weight: SemiBold,
                                        ),
                                        Text(
                                            preview,
                                            color: c.text_muted,
                                            size: t.type_scale.caption,
                                        ),
                                    ],
                                ),
                                Row(
                                    shrink_0,
                                    gap: 4.0,
                                    children: [
                                        Button(
                                            "Archive",
                                            variant: ButtonVariant::Outline,
                                            size: ButtonSize::Xs,
                                            on_click: set(10, 2 + (idx as u64) as usize as u64, 1),
                                        ),
                                        Button(
                                            "Delete",
                                            variant: ButtonVariant::Ghost,
                                            size: ButtonSize::Xs,
                                            on_click: set(10, 2 + (idx as u64) as usize as u64, 2),
                                        ),
                                    ],
                                ),
                            ],
                        ),
                        direction: DismissDirection::Horizontal,
                        start_background: DismissAction::new("Archive", IconKind::Check, BadgeTone::Success),
                        end_background: DismissAction::new("Delete", IconKind::Close, BadgeTone::Danger),
                    ),
                )
            ));
        }

        if rows.is_empty() {
            rows.push(ui!(arena, t =>
                Column(
                    w_full,
                    items_center,
                    py: 28.0,
                    gap: 8.0,
                    children: [
                        Text(
                            "Inbox zero — all threads triaged.",
                            color: c.text_muted,
                            size: t.type_scale.small,
                            weight: Medium,
                        ),
                        Button(
                            "Restore Messages",
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Xs,
                            on_click: ask(10, 6, 0),
                        ),
                    ],
                )
            ));
        }

        let unread = places.iter().filter(|&&s| s == 0).count();

        let mut inbox_tab = BottomNavItem::new("Inbox", IconKind::File, set(10, 0, 0));
        if unread > 0 {
            inbox_tab = inbox_tab.badge(unread.to_string());
        }

        let body = ui!(arena, t =>
            Row(
                w_full,
                justify_center,
                child: Column(
                    w_full,
                    max_w: 540.0,
                    gap: 10.0,
                    children: [
                        RefreshIndicator(
                            501,
                            refresh_state,
                            AnimatedSwitcher(
                                0xB10_0001,
                                active_tab as u64,
                                Column(w_full, gap: 8.0, children: [..rows]),
                                preset: AnimatePreset::SlideUp,
                                distance: 8.0,
                                motion: t.motion,
                            ),
                            on_refresh: set(10, 1, (refresh + 1) % 3),
                            label: "Synced 100% pure-Rust inbox",
                            height: 250.0,
                            scroll_id: 9241,
                        ),
                        BottomNavigationBar(
                            [
                                inbox_tab,
                                BottomNavItem::new("Archived", IconKind::Check, set(10, 0, 1)),
                                BottomNavItem::new("Trash", IconKind::Close, set(10, 0, 2)),
                                BottomNavItem::new(
                                    "Sync",
                                    IconKind::Sparkles,
                                    set(10, 1, (refresh + 1) % 3),
                                ),
                            ],
                            active_tab.min(2),
                            style: BottomNavStyle::FloatingPill,
                        ),
                    ],
                ),
            )
        );
        self.block_frame(
            arena,
            BlockMeta {
                index: 10,
                slug: "inbox-01",
                title: "Smart Triage Inbox",
            },
            order,
            pw,
            max_w,
            body,
        )
    }

    /// Block 11 (`onboarding-01`): PageView + TagInput + FloatingActionButton onboarding flow.
    pub(crate) fn render_block_onboarding_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        if let Some(step) = asked(arena, 11, 2, 3) {
            put(arena, 11, 0, step);
            put(arena, 11, 1, 0);
        }
        let step = pick(arena, 11, 0, 3, 0);
        let menu_open = pick(arena, 11, 1, 2, 0) == 1;
        // The chosen tags, as places in `ONBOARD_TAGS` from 1.
        let mut chosen = list(arena, 11, 5..11, 6, &[1, 2]);
        if let Some(i) = asked(arena, 11, 3, 4).filter(|i| !chosen.contains(&(i + 3))) {
            chosen.push(i + 3);
        }
        if let Some(i) = asked(arena, 11, 4, 6).filter(|i| *i < chosen.len()) {
            chosen.remove(i);
        }
        put_list(arena, 11, 5..11, &chosen);
        let tags: Vec<String> = chosen.iter().map(|i| ONBOARD_TAGS[i - 1].into()).collect();
        let c = &t.colors;
        let pw = self.block_preview_width(arena, 11, max_w);
        let page_w = (pw - 40.0).clamp(280.0, 520.0);

        let p1 = ui!(arena, t =>
            Column(
                w_full,
                h_full,
                p: 18.0,
                justify_center,
                gap: 8.0,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.md,
                children: [
                    Badge("Step 1 of 3", tone: BadgeTone::Accent),
                    Text(
                        "Welcome to eayui",
                        color: c.text,
                        size: t.type_scale.heading,
                        weight: SemiBold,
                    ),
                    Text(
                        "Build native desktop and WebAssembly interfaces at 120 FPS with 100 pure-Rust GPU primitives.",
                        color: c.text_muted,
                        size: t.type_scale.small,
                    ),
                ],
            )
        );

        let sugs = ONBOARD_TAGS[2..]
            .iter()
            .enumerate()
            .map(|(i, &s)| (s, ask(11, 3, (i as u64) as usize)));

        let p2 = ui!(arena, t =>
            Column(
                w_full,
                h_full,
                p: 16.0,
                gap: 8.0,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.md,
                children: [
                    Badge("Step 2 of 3 · Select Capabilities", tone: BadgeTone::Accent),
                    TagInput(
                        &tags,
                        "",
                        set(11, 1, usize::from(!menu_open)),
                        ask_each(11, 4),
                        max_tags: 6,
                        suggestions: sugs,
                    ),
                ],
            )
        );

        let p3 = ui!(arena, t =>
            Column(
                w_full,
                h_full,
                p: 18.0,
                justify_center,
                gap: 8.0,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.md,
                children: [
                    Badge("Step 3 of 3 · Ready", tone: BadgeTone::Success),
                    Text(
                        format!("Workspace configured with {} tags", tags.len()),
                        color: c.text,
                        size: t.type_scale.label,
                        weight: SemiBold,
                    ),
                    Text(
                        "Click the Speed Dial FAB below to launch or jump back to any step.",
                        color: c.text_muted,
                        size: t.type_scale.small,
                    ),
                ],
            )
        );

        let body = ui!(arena, t =>
            Column(
                w_full,
                items_center,
                gap: 12.0,
                children: [
                    PageView(
                        [p1, p2, p3],
                        step,
                        set(11, 0, step.saturating_sub(1)),
                        set(11, 0, step + 1),
                        size: (page_w, 196.0),
                        on_select_page: ask_each(11, 2),
                        id: 0x4F4E_424F_0001,
                    ),
                    Row(
                        w: page_w,
                        justify_end,
                        child: FloatingActionButton(
                            IconKind::Sparkles,
                            set(11, 1, usize::from(!menu_open)),
                            size: FabSize::Extended,
                            label: if menu_open { "Close Menu" } else { "Quick Jump" },
                            speed_dial: (
                                menu_open,
                                [
                                    FabDialItem::new(
                                        "Step 1 · Intro",
                                        IconKind::Grid,
                                        ask(11, 2, 0),
                                    ),
                                    FabDialItem::new(
                                        "Step 2 · Tags",
                                        IconKind::Plus,
                                        ask(11, 2, 1),
                                    ),
                                    FabDialItem::new(
                                        "Step 3 · Launch",
                                        IconKind::Check,
                                        ask(11, 2, 2),
                                    ),
                                ],
                            ),
                        ),
                    ),
                ],
            )
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 11,
                slug: "onboarding-01",
                title: "Product Onboarding Wizard",
            },
            order,
            pw,
            max_w,
            body,
        )
    }
}
