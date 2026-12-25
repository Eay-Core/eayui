use crate::DocsApp;
use eayui_components::{
    Animate, AnimateGroup, AnimatePreset, AppShell, Attachment, AvatarStatus, Badge, BadgeTone,
    Breadcrumb, BreadcrumbItem, Button, ButtonVariant, Card, ChatMarker, ChatMessage, ChatRole,
    ControlSize, IconKind, InputPrompt, Kbd, LayoutGrid, Navbar, Separator, Sidebar, SidebarGroup,
    SidebarItem, UserTile, ui,
};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    pub(super) fn examples_navbar(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let app_wrap = ui!(arena, t =>
            Column(
                w: 480.0,
                child: Navbar(
                    on_toggle_sidebar: crate::Msg::Preview(crate::PreviewMsg::SidebarCollapse),
                    left: [
                        Breadcrumb(
                            [
                                BreadcrumbItem::link(
                                    "Acme",
                                    crate::previews::ACT_PREVIEW_SECONDARY,
                                ),
                                BreadcrumbItem::link(
                                    "Pipelines",
                                    crate::previews::ACT_PREVIEW_SECONDARY,
                                ),
                                BreadcrumbItem::current("wasm-release"),
                            ],
                        ),
                    ],
                    right: [
                        Kbd("Cmd+K"),
                        Button(
                            "Deploy",
                            variant: ButtonVariant::Primary,
                            size: ControlSize::Sm,
                            on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                        ),
                    ],
                ),
            )
        );
        let min_wrap = ui!(arena, t =>
            Column(
                w: 480.0,
                child: Navbar(
                    height: 42.0,
                    left: [
                        Text("eayui", color: c.text, size: t.type_scale.small, weight: SemiBold),
                    ],
                    right: [
                        Button(
                            "Docs",
                            variant: ButtonVariant::Ghost,
                            size: ControlSize::Sm,
                            on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                        ),
                        Button(
                            "Sign In",
                            variant: ButtonVariant::Outline,
                            size: ControlSize::Sm,
                            on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                        ),
                    ],
                ),
            )
        );

        vec![
            self.example_frame(
                arena,
                "Dashboard Topbar with Breadcrumb & CTA",
                "Sidebar collapse toggle, nested breadcrumb trail, shortcut hint, and deploy button.",
                app_wrap,
            ),
            self.example_frame(
                arena,
                "Compact Marketing Header",
                "42px minimal bar with brand wordmark and right-aligned navigation actions.",
                min_wrap,
            ),
        ]
    }

    pub(super) fn examples_user_tile(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let roster = [
            ("Ada Lovelace", "GPU Architect", AvatarStatus::Online, false),
            ("Max Leiter", "In a meeting", AvatarStatus::Away, false),
            ("Evil Rabbit", "Do not disturb", AvatarStatus::Busy, false),
            (
                "Grace Hopper",
                "Last seen 2h ago",
                AvatarStatus::Offline,
                true,
            ),
        ];
        let statuses = ui!(arena, t =>
            Column(
                w: 300.0,
                rounded: t.radius.lg,
                border: (1.0, c.border),
                bg: c.surface,
                box_shadow: t.shadow.sm,
                clip,
                children: [
                    for (i, &(name, sub, status, selected)) in roster.iter().enumerate() {
                        if i > 0 {
                            Separator::horizontal()
                        }
                        UserTile(
                            name,
                            subtitle: sub,
                            status: status,
                            show_status_label: true,
                            selected: selected,
                            on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                        ),
                    }
                ],
            )
        );

        let compact_row = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.md,
                children: [
                    UserTile(
                        "Ada Lovelace",
                        status: AvatarStatus::Online,
                        compact: true,
                        bordered: true,
                        on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                    UserTile(
                        "nannndev",
                        subtitle: "github.com/Eay-Core/eayui",
                        status: AvatarStatus::Online,
                        show_status_label: true,
                        bordered: true,
                        on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                ],
            )
        );

        let quiet = ui!(arena, t =>
            UserTile(
                "Sofia Davis",
                subtitle: "Product · sofia@eay.dev",
                status: AvatarStatus::Online,
                show_chevron: false,
            )
        );

        vec![
            self.example_frame(
                arena,
                "Presence Roster",
                "Grouped surface with status pills, selection, and a real menu chevron.",
                statuses,
            ),
            self.example_frame(
                arena,
                "Compact Avatar-Only & Elevated Tile",
                "Collapsed sidebar chip plus a bordered account tile with presence label.",
                compact_row,
            ),
            self.example_frame(
                arena,
                "Quiet Inline (No Chevron)",
                "Borderless read-only tile for headers that are not menus.",
                quiet,
            ),
        ]
    }

    pub(super) fn examples_layout_grid(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let make_tile = |arena: &mut UiArena, title: &str, sub: &str| {
            ui!(arena, t =>
                Column(
                    p: t.space.sm,
                    bg: c.surface,
                    border: (1.0, c.border),
                    rounded: t.radius.md,
                    gap: 2.0,
                    children: [
                        Text(title, color: c.text, size: t.type_scale.small, weight: SemiBold),
                        Text(sub, color: c.text_muted, size: t.type_scale.caption),
                    ],
                )
            )
        };

        let two_col_tiles = [
            make_tile(arena, "North America", "14.2 ms avg"),
            make_tile(arena, "Europe West", "18.6 ms avg"),
            make_tile(arena, "Asia Pacific", "24.1 ms avg"),
            make_tile(arena, "South America", "31.4 ms avg"),
        ];
        let grid_2_wrap = ui!(arena, t =>
            Column(
                w: 460.0,
                child: LayoutGrid(2, two_col_tiles, gap: t.space.sm),
            )
        );

        let four_col_tiles: Vec<NodeId> = (1..=8)
            .map(|i| make_tile(arena, &format!("Slot {i}"), "1fr"))
            .collect();
        let grid_4_wrap = ui!(arena, t =>
            Column(
                w: 460.0,
                child: LayoutGrid(4, four_col_tiles, gap: t.space.xs),
            )
        );

        vec![
            self.example_frame(
                arena,
                "2-Column Regional Telemetry Grid",
                "Equal-width card grid with balanced spacing.",
                grid_2_wrap,
            ),
            self.example_frame(
                arena,
                "4-Column Dense Slot Matrix",
                "High-density 4-column layout for swatch grids and asset pickers.",
                grid_4_wrap,
            ),
        ]
    }

    pub(super) fn examples_app_shell(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let shell_wrap = ui!(arena, t =>
            Column(
                w: 480.0,
                child: AppShell(
                    Sidebar(
                        [SidebarGroup::new(
                            "Workspace",
                            [
                                SidebarItem::new(
                                    "Dashboard",
                                    true,
                                    crate::previews::ACT_PREVIEW_SECONDARY,
                                )
                                .icon(IconKind::Grid),
                                SidebarItem::new(
                                    "Deployments",
                                    false,
                                    crate::previews::ACT_PREVIEW_SECONDARY,
                                )
                                .icon(IconKind::Sparkles),
                                SidebarItem::new(
                                    "Settings",
                                    false,
                                    crate::previews::ACT_PREVIEW_SECONDARY,
                                )
                                .icon(IconKind::Settings),
                            ],
                        )],
                        width: 156.0,
                    ),
                    Navbar(
                        height: 40.0,
                        left: [
                            Text(
                                "Console",
                                color: c.text,
                                size: t.type_scale.small,
                                weight: SemiBold,
                            ),
                        ],
                        right: [Badge("Prod", tone: BadgeTone::Success)],
                    ),
                    Column(
                        p: t.space.md,
                        gap: t.space.xs,
                        bg: c.surface,
                        border: (1.0, c.border),
                        rounded: t.radius.md,
                        children: [
                            Text(
                                "Main Viewport Slot",
                                color: c.text,
                                size: t.type_scale.small,
                                weight: SemiBold,
                            ),
                            Text(
                                "Routes, dashboards, and split editors mount here while chrome stays anchored.",
                                color: c.text_muted,
                                size: t.type_scale.caption,
                            ),
                        ],
                    ),
                ),
            )
        );

        vec![self.example_frame(
            arena,
            "Anchored Sidebar + Topbar Workspace Shell",
            "Composes Sidebar, Navbar, and Main Content Slot into a single responsive frame.",
            shell_wrap,
        )]
    }

    pub(super) fn examples_chat_message(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let att1 = ui!(arena, t => Attachment("frame_trace.json", meta: "18.4 KB"));
        let att2 = ui!(arena, t => Attachment("sdf_quad.wgsl", meta: "3.1 KB"));
        let thread = ui!(arena, t =>
            Column(
                w: 460.0,
                gap: t.space.sm,
                children: [
                    ChatMarker("Yesterday"),
                    ChatMessage(
                        "You",
                        "Audit our SDF renderer for any redundant draw calls.",
                        ChatRole::User,
                        timestamp: "09:12",
                        id: 10,
                    ),
                    ChatMessage(
                        "Assistant",
                        "Found 1 redundant clear pass. Merging it drops total draw calls to 2 per frame.",
                        ChatRole::Assistant,
                        timestamp: "09:13",
                        attachments: [att1, att2],
                        id: 11,
                    ),
                ],
            )
        );

        vec![self.example_frame(
            arena,
            "Threaded Conversation with Date Marker & Multi-Attachments",
            "Combines ChatMarker, User/Assistant bubbles, timestamps, and Attachment chips.",
            thread,
        )]
    }

    pub(super) fn examples_input_prompt(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let bare_wrap = ui!(arena, t =>
            Column(
                w: 460.0,
                child: InputPrompt(
                    "",
                    crate::Msg::Preview(crate::PreviewMsg::Primary),
                    model_badge: "eayui-fast",
                    on_attach: crate::previews::ACT_PREVIEW_SECONDARY,
                ),
            )
        );

        let a1 = ui!(arena, t =>
            Attachment(
                "theme.rs",
                meta: "2.4 KB",
                on_remove: crate::previews::ACT_PREVIEW_SECONDARY,
            )
        );
        let a2 = ui!(arena, t =>
            Attachment(
                "screenshot.png",
                meta: "142 KB",
                on_remove: crate::previews::ACT_PREVIEW_SECONDARY,
            )
        );
        let files_wrap = ui!(arena, t =>
            Column(
                w: 460.0,
                child: InputPrompt(
                    "Generate light mode contrast tokens for all 5 semantic tones",
                    crate::Msg::Preview(crate::PreviewMsg::Primary),
                    model_badge: "eayui-pro",
                    attachments: [a1, a2],
                    on_attach: crate::previews::ACT_PREVIEW_SECONDARY,
                ),
            )
        );

        vec![
            self.example_frame(
                arena,
                "Minimal Composer with Model Pill",
                "Clean empty state ready for quick commands or questions.",
                bare_wrap,
            ),
            self.example_frame(
                arena,
                "Populated Composer with Removable Attachments",
                "Multi-file attachment tray above the prompt input and send button.",
                files_wrap,
            ),
        ]
    }

    pub(super) fn examples_animate(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let replay_gen = self.preview.animate_replay_gen;

        let make_card = |arena: &mut UiArena, title: &str, preset: AnimatePreset, slot: u64| {
            ui!(arena, t =>
                Animate(
                    8100 + slot * 100 + replay_gen,
                    Card(title, subtitle: "360ms cubic ease-out", width: 136.0),
                    preset: preset,
                    duration_ms: 360,
                    distance: 18.0,
                )
            )
        };
        let col = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.md,
                children: [
                    Button(
                        "Replay All Presets",
                        variant: ButtonVariant::Primary,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::AnimateReplay),
                    ),
                    Row(
                        items_center,
                        gap: t.space.sm,
                        children: [
                            make_card(arena, "Fade", AnimatePreset::Fade, 1),
                            make_card(arena, "SlideUp", AnimatePreset::SlideUp, 2),
                            make_card(arena, "Pop", AnimatePreset::Pop, 3),
                        ],
                    ),
                ],
            )
        );

        vec![self.example_frame(
            arena,
            "Side-by-Side Entrance Presets",
            "Click Replay All Presets to compare Fade, SlideUp, and Pop trajectories live.",
            col,
        )]
    }

    pub(super) fn examples_animate_group(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let replay_gen = self.preview.animate_replay_gen;

        let rows: Vec<NodeId> = [
            ("1. Parse Tokens", "0.08 ms", BadgeTone::Success),
            ("2. Compute Taffy Layout", "0.14 ms", BadgeTone::Success),
            ("3. Shape Cosmic Glyphs", "0.11 ms", BadgeTone::Accent),
            ("4. Submit SDF Quads", "0.09 ms", BadgeTone::Neutral),
        ]
        .into_iter()
        .map(|(step, dur, tone)| {
            ui!(arena, t =>
                Row(
                    w: 420.0,
                    items_center,
                    justify_between,
                    px: t.space.md,
                    py: t.space.xs,
                    bg: c.surface,
                    border: (1.0, c.border),
                    rounded: t.radius.sm,
                    children: [
                        Text(step, color: c.text, size: t.type_scale.small, weight: Medium),
                        Badge(dur, tone: tone),
                    ],
                )
            )
        })
        .collect();

        let col = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.md,
                children: [
                    Button(
                        "Replay Stagger Wave",
                        variant: ButtonVariant::Primary,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::AnimateReplay),
                    ),
                    AnimateGroup(
                        8600 + replay_gen,
                        rows,
                        preset: AnimatePreset::SlideUp,
                        stagger_ms: 65,
                        duration_ms: 320,
                        distance: 16.0,
                        gap: t.space.xs,
                    ),
                ],
            )
        );

        vec![self.example_frame(
            arena,
            "65ms Staggered Pipeline Cascade",
            "Choreographs list items with deterministic per-index GPU stagger delays.",
            col,
        )]
    }
}
