use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, AppShell, Attachment, Avatar, AvatarStatus, Badge, BadgeTone,
    Button, ButtonVariant, ChatMarker, ChatMessage, ChatRole, ControlSize, IconKind, InputPrompt,
    LayoutGrid, Navbar, ProgressBar, Sidebar, SidebarGroup, SidebarItem, Status, StatusKind,
    UserTile, ui,
};
use eayui_core::{NodeId, UiArena};

const THREAD_META: [(&str, &str, &str, &str, &str); 3] = [
    (
        "eayui v0.11 Architecture",
        "Generate a Pure Rust GPU dashboard with collapsible sidebar and live hover tooltips.",
        "Done! Composed AppShell + Sidebar + Chart (spring hover tooltips) + DataTable in 100% Pure Rust GPU with zero HTML/CSS.",
        "dashboard.rs",
        "6.4 KB",
    ),
    (
        "WGSL SDF Drop Shadows",
        "How do we keep rounded-box elevation shadows crisp at 120 FPS on Retina displays?",
        "Each card renders an analytic signed-distance box falloff inside the single instanced fragment shader — zero multi-pass blur overhead.",
        "rect_sdf.wgsl",
        "3.1 KB",
    ),
    (
        "TextEngine Glyph Cache",
        "Can we avoid re-shaping static labels every frame during spring animations?",
        "Yes — cosmic-text buffers and atlas UV rects are cached per styled run, keeping frame layout under 0.4 ms.",
        "text_atlas.rs",
        "4.8 KB",
    ),
];

const QUICK_CHIPS: [&str; 3] = [
    "Optimize WGSL branch",
    "Add tablet breakpoint",
    "Generate Chart snippet",
];

impl DocsApp {
    /// Renders `chat-01`: Multi-thread AI Chat Workspace with clickable thread sidebar,
    /// removable attachment pill, quick-prompt chips that append live replies, and InputPrompt.
    pub(crate) fn render_block_chat_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let b = &self.blocks;
        let preview_w = self.block_preview_width(arena, 3, max_w);
        let show_sidebar = preview_w >= 640.0;
        let active_t = b.chat_thread % THREAD_META.len();
        let (title, q0, a0, att_name, att_meta) = THREAD_META[active_t];

        // Built even when hidden so its collapse spring keeps ticking across viewport changes.
        let side = ui!(arena, t =>
            Sidebar(
                [SidebarGroup::new(
                    "Recent Threads",
                    [
                        SidebarItem::new(THREAD_META[0].0, active_t == 0, crate::Msg::Block(crate::BlockMsg::Explorer(crate::block_msg::ExplorerBlockMsg::BlocksChatThreadBase(0))))
                            .icon(IconKind::Grid),
                        SidebarItem::new(THREAD_META[1].0, active_t == 1, crate::Msg::Block(crate::BlockMsg::Explorer(crate::block_msg::ExplorerBlockMsg::BlocksChatThreadBase(1))))
                            .icon(IconKind::Sparkles),
                        SidebarItem::new(THREAD_META[2].0, active_t == 2, crate::Msg::Block(crate::BlockMsg::Explorer(crate::block_msg::ExplorerBlockMsg::BlocksChatThreadBase(2))))
                            .icon(IconKind::Search),
                    ],
                )],
                id: 510,
                width: 214.0,
                resizable: true,
                min_width: 180.0,
                max_width: 300.0,
                header: Button(
                    "+ Reset Thread",
                    variant: ButtonVariant::Primary,
                    size: ControlSize::Sm,
                    full_width: true,
                    on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksChatNew),
                ),
                footer: UserTile(
                    "EAY Dev",
                    subtitle: "dev@eay.core",
                    status: AvatarStatus::Online,
                    on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksChatThreadBase(0)),
                ),
            )
        );

        let nav = ui!(arena, t =>
            Navbar(
                height: 46.0,
                left: [Text(title, size: t.type_scale.small, weight: SemiBold)],
                right: [Status("GPU Engine Online", StatusKind::Online)],
            )
        );

        let feed_raw = ui!(arena, t =>
            Column(
                w_full,
                gap: t.space.sm,
                children: [
                    ChatMarker("Today"),
                    ChatMessage("You", q0, ChatRole::User, timestamp: "18:08", id: 5110 + active_t as u64),
                    ChatMessage(
                        "Assistant",
                        a0,
                        ChatRole::Assistant,
                        timestamp: "18:09",
                        attachments: [Attachment(att_name, meta: att_meta)],
                        id: 5120 + active_t as u64,
                    ),
                    for (i, &(tid, uq, aa)) in b.chat_replies.iter().enumerate() {
                        if tid == active_t {
                            ChatMessage("You", uq, ChatRole::User, timestamp: "Just now", id: 5130 + i as u64 * 2),
                            ChatMessage(
                                "Assistant",
                                aa,
                                ChatRole::Assistant,
                                timestamp: "Just now",
                                id: 5131 + i as u64 * 2,
                            ),
                        }
                    }
                ],
            )
        );
        let feed_anim = AnimatedSwitcher::new(0xC4A7_5001, active_t as u64, feed_raw)
            .preset(AnimatePreset::SlideUp)
            .distance(8.0)
            .motion(t.motion)
            .build(arena);

        let content = ui!(arena, t =>
            Column(
                w_full,
                gap: t.space.sm,
                children: [
                    feed_anim,
                    Row(
                        wrap,
                        w_full,
                        items_center,
                        gap: 6.0,
                        children: [
                            for (i, lbl) in QUICK_CHIPS.into_iter().enumerate() {
                                Button(
                                    lbl,
                                    leading_icon: IconKind::Sparkles,
                                    variant: ButtonVariant::Outline,
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksChatPromptBase((i as u64) as usize)),
                                )
                            }
                        ],
                    ),
                    if b.chat_has_attachment {
                        InputPrompt(
                            "",
                            crate::Msg::Block(crate::BlockMsg::Explorer(crate::block_msg::ExplorerBlockMsg::BlocksChatPromptBase(0))),
                            model_badge: "eayui-gpu • 120 FPS",
                            attachments: [Attachment("theme.toml", meta: "1.2 KB", on_remove: crate::Msg::Block(crate::BlockMsg::Explorer(crate::block_msg::ExplorerBlockMsg::BlocksChatAttach)))],
                            on_attach: crate::Msg::Block(crate::BlockMsg::Explorer(crate::block_msg::ExplorerBlockMsg::BlocksChatAttach)),
                        )
                    } else {
                        InputPrompt(
                            "",
                            crate::Msg::Block(crate::BlockMsg::Explorer(crate::block_msg::ExplorerBlockMsg::BlocksChatPromptBase(0))),
                            model_badge: "eayui-gpu • 120 FPS",
                            on_attach: crate::Msg::Block(crate::BlockMsg::Explorer(crate::block_msg::ExplorerBlockMsg::BlocksChatAttach)),
                        )
                    }
                ],
            )
        );

        let preview = ui!(arena, t =>
            if show_sidebar {
                AppShell(side, nav, content)
            } else {
                Column(
                    w_full,
                    gap: t.space.sm,
                    children: [
                        nav,
                        Row(
                            wrap,
                            gap: 6.0,
                            children: [
                                for (i, &(nm, ..)) in THREAD_META.iter().enumerate() {
                                    Button(
                                        nm,
                                        variant: if i == active_t { ButtonVariant::Primary } else { ButtonVariant::Outline },
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksChatThreadBase((i as u64) as usize)),
                                    )
                                }
                            ],
                        ),
                        content,
                    ],
                )
            }
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 3,
                slug: "chat-01",
                title: "AI & Team Workspace Chat",
                description: "Switch between live conversation threads, click quick-prompt chips to append replies, and toggle attachments.",
                code: "let shell = AppShell::new(thread_sidebar, status_navbar,\n    div().col().gap(10.0).children([messages, quick_prompt_row, input_prompt]).build(arena),\n).build(arena, theme);",
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }

    /// Renders `kanban-01`: Interactive Sprint Kanban Board where cards can be moved live
    /// across Backlog, In Progress, and Done columns and new sprint tasks can be added.
    pub(crate) fn render_block_kanban_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let b = &self.blocks;
        let preview_w = self.block_preview_width(arena, 5, max_w);

        let board_hdr = ui!(arena, t =>
            Row(
                wrap,
                w_full,
                items_center,
                justify_between,
                gap: 8.0,
                children: [
                    Column(
                        gap: 2.0,
                        children: [
                            Text("Sprint 24 — GPU Core", size: t.type_scale.label, weight: SemiBold),
                            Text(
                                "Move any card left or right between columns or add a new sprint task.",
                                color: c.text_muted,
                                size: t.type_scale.caption,
                            ),
                        ],
                    ),
                    Button(
                        "+ New Task",
                        leading_icon: IconKind::Plus,
                        variant: ButtonVariant::Primary,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksKanbanAdd),
                    ),
                ],
            )
        );

        let col_defs = [
            (0u8, "Backlog", BadgeTone::Neutral),
            (1u8, "In Progress", BadgeTone::Warning),
            (2u8, "Done", BadgeTone::Success),
        ];
        let cols: Vec<NodeId> = col_defs
            .into_iter()
            .map(|(col_idx, col_name, col_tone)| {
                let count = b.kanban_tasks.iter().filter(|task| task.col == col_idx).count();
                ui!(arena, t =>
                    Column(
                        w_full,
                        gap: 10.0,
                        p: 12.0,
                        bg: c.elevated.with_alpha(0.5),
                        border: (1.0, c.border),
                        rounded: t.radius.lg,
                        children: [
                            Row(
                                w_full,
                                items_center,
                                justify_between,
                                children: [
                                    Text(col_name, size: t.type_scale.small, weight: SemiBold),
                                    Badge(count.to_string(), tone: col_tone),
                                ],
                            ),
                            if count == 0 {
                                Container(
                                    w_full,
                                    p: 14.0,
                                    bg: c.surface.with_alpha(0.5),
                                    border: (1.0, c.border),
                                    rounded: t.radius.md,
                                    child: Text("No tasks in this column", color: c.text_muted, size: 11.5),
                                )
                            }
                            for (task_i, task) in b.kanban_tasks.iter().enumerate() {
                                if task.col == col_idx {
                                    Column(
                                        w_full,
                                        gap: 8.0,
                                        p: 12.0,
                                        bg: c.surface,
                                        border: (1.0, c.border),
                                        rounded: t.radius.md,
                                        layout_key: 0x4B41_4E43_0000_0000 ^ (task_i as u64),
                                        children: [
                                            Row(
                                                w_full,
                                                items_center,
                                                justify_between,
                                                children: [
                                                    Badge(
                                                        task.tag,
                                                        tone: match task.col {
                                                            2 => BadgeTone::Success,
                                                            1 => BadgeTone::Warning,
                                                            _ => BadgeTone::Accent,
                                                        },
                                                    ),
                                                    Avatar(task.assignee, size: ControlSize::Sm, status: AvatarStatus::Online),
                                                ],
                                            ),
                                            Text(task.title, size: t.type_scale.small, weight: Medium),
                                            ProgressBar(
                                                160.0,
                                                arena
                                                    .animate_spring(0x4B41_4E42_0000_0000 ^ (task_i as u64), task.progress)
                                                    .clamp(0.0, 1.0),
                                            ),
                                            Row(
                                                w_full,
                                                items_center,
                                                justify_between,
                                                gap: 6.0,
                                                children: [
                                                    Text(task.assignee, color: c.text_muted, size: 10.5),
                                                    Row(
                                                        gap: 4.0,
                                                        children: [
                                                            if task.col > 0 {
                                                                Button(
                                                                    "Back",
                                                                    leading_icon: IconKind::ArrowLeft,
                                                                    variant: ButtonVariant::Ghost,
                                                                    size: ControlSize::Sm,
                                                                    on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksKanbanLeftBase((task_i as u64) as usize)),
                                                                )
                                                            }
                                                            if task.col < 2 {
                                                                Button(
                                                                    if task.col == 0 { "Start" } else { "Ship" },
                                                                    trailing_icon: IconKind::ArrowRight,
                                                                    variant: ButtonVariant::Outline,
                                                                    size: ControlSize::Sm,
                                                                    on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksKanbanRightBase((task_i as u64) as usize)),
                                                                )
                                                            }
                                                        ],
                                                    ),
                                                ],
                                            ),
                                        ],
                                    )
                                }
                            }
                        ],
                    )
                )
            })
            .collect();

        let preview = ui!(arena, t =>
            Column(
                w_full,
                gap: 14.0,
                p: 16.0,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                children: [
                    board_hdr,
                    LayoutGrid::responsive((preview_w - 32.0).max(240.0), 230.0, 3, cols).gap(t.space.md),
                ],
            )
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 5,
                slug: "kanban-01",
                title: "Interactive Sprint Kanban",
                description: "Move tasks across Backlog, In Progress, and Done with spring-animated progress bars and instant task creation.",
                code: "LayoutGrid::responsive(avail_w, 230.0, 3, [backlog_col, in_progress_col, done_col])\n    .gap(theme.space.md)\n    .build(arena, theme)",
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }
}
