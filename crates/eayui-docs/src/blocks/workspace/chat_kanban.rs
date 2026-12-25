use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::navbar::{ask, asked, list, pick, put, put_list, set};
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

/// The chips under the chat: label, question and answer.
const QUICK_CHIPS: [(&str, &str, &str); 3] = [
    (
        "Optimize WGSL branch",
        "Optimize WGSL fragment branch cost",
        "Replaced branchy AA step with smoothstep SDF union — saved 0.08 ms/frame on WebGL2 and Metal.",
    ),
    (
        "Add tablet breakpoint",
        "Add responsive tablet breakpoint",
        "Bound container width to arena.animate_spring so Desktop -> Tablet -> Mobile transitions smoothly at 120 FPS.",
    ),
    (
        "Generate Chart snippet",
        "Generate Rust chart snippet",
        "Chart::multi_series(months, [desktop, mobile]).kind(ChartKind::Area).tooltip_indicator(Dot).build(arena, theme)",
    ),
];

/// A card of the board: what it says, and the column and progress it starts with.
struct Task {
    title: &'static str,
    tag: &'static str,
    assignee: &'static str,
    /// `0` = Backlog, `1` = In Progress, `2` = Done.
    col: usize,
    progress: f32,
}

const fn task(
    title: &'static str,
    tag: &'static str,
    assignee: &'static str,
    col: usize,
    progress: f32,
) -> Task {
    Task {
        title,
        tag,
        assignee,
        col,
        progress,
    }
}

/// The board at first, then what "New Task" adds in turn.
const TASKS: [Task; 9] = [
    task(
        "Subpixel glyph atlas caching",
        "Core",
        "Ada Lovelace",
        0,
        0.25,
    ),
    task(
        "Chart hover crosshair polish",
        "Charts",
        "Alan Turing",
        0,
        0.15,
    ),
    task(
        "Soft SDF drop-shadow pass",
        "Shader",
        "Grace Hopper",
        1,
        0.68,
    ),
    task(
        "Spring viewport reflow transitions",
        "Motion",
        "Margaret Hamilton",
        1,
        0.82,
    ),
    task(
        "82 Pure Rust GPU components",
        "Shipped",
        "Linus Torvalds",
        2,
        1.0,
    ),
    task(
        "Zero-copy WASM texture upload",
        "WASM",
        "Ken Thompson",
        0,
        0.15,
    ),
    task(
        "Keyboard focus-ring polish",
        "A11y",
        "Barbara Liskov",
        0,
        0.15,
    ),
    task(
        "GPU instanced sparkline batch",
        "Charts",
        "Donald Knuth",
        0,
        0.15,
    ),
    task(
        "Theme preset hot-reload",
        "Design",
        "Radia Perlman",
        0,
        0.15,
    ),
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
        let thread = pick(arena, 3, 0, 3, 0);
        // The last six answers, each as one number: thread * 3 + chip + 1.
        let mut replies = list(arena, 3, 4..10, 9, &[]);
        if let Some(chip) = asked(arena, 3, 2, 3) {
            if replies.len() == 6 {
                replies.remove(0);
            }
            replies.push(thread * 3 + chip + 1);
            put_list(arena, 3, 4..10, &replies);
        }
        if asked(arena, 3, 3, 1).is_some() {
            replies.retain(|r| (r - 1) / 3 != thread);
            put_list(arena, 3, 4..10, &replies);
            put(arena, 3, 1, 1);
        }
        let attached = pick(arena, 3, 1, 2, 1) == 1;
        let preview_w = self.block_preview_width(arena, 3, max_w);
        let show_sidebar = preview_w >= 640.0;
        let active_t = thread % THREAD_META.len();
        let (title, q0, a0, att_name, att_meta) = THREAD_META[active_t];

        // Built even when hidden so its collapse spring keeps ticking across viewport changes.
        let side = ui!(arena, t =>
            Sidebar(
                [SidebarGroup::new(
                    "Recent Threads",
                    [
                        SidebarItem::new(THREAD_META[0].0, active_t == 0, set(3, 0, 0))
                            .icon(IconKind::Grid),
                        SidebarItem::new(THREAD_META[1].0, active_t == 1, set(3, 0, 1))
                            .icon(IconKind::Sparkles),
                        SidebarItem::new(THREAD_META[2].0, active_t == 2, set(3, 0, 2))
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
                    on_click: ask(3, 3, 0),
                ),
                footer: UserTile(
                    "EAY Dev",
                    subtitle: "dev@eay.core",
                    status: AvatarStatus::Online,
                    on_click: set(3, 0, 0),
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

        let content = ui!(arena, t =>
            Column(
                w_full,
                gap: t.space.sm,
                children: [
                    AnimatedSwitcher(
                        0xC4A7_5001,
                        active_t as u64,
                        Column(
                            w_full,
                            gap: t.space.sm,
                            children: [
                                ChatMarker("Today"),
                                ChatMessage(
                                    "You",
                                    q0,
                                    ChatRole::User,
                                    timestamp: "18:08",
                                    id: 5110 + active_t as u64,
                                ),
                                ChatMessage(
                                    "Assistant",
                                    a0,
                                    ChatRole::Assistant,
                                    timestamp: "18:09",
                                    attachments: [Attachment(att_name, meta: att_meta)],
                                    id: 5120 + active_t as u64,
                                ),
                                for (i, reply) in replies.iter().map(|r| r - 1).enumerate() {
                                    if reply / 3 == active_t {
                                        let (_, uq, aa) = QUICK_CHIPS[reply % 3];
                                        ChatMessage(
                                            "You",
                                            uq,
                                            ChatRole::User,
                                            timestamp: "Just now",
                                            id: 5130 + i as u64 * 2,
                                        ),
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
                        ),
                        preset: AnimatePreset::SlideUp,
                        distance: 8.0,
                        motion: t.motion,
                    ),
                    Row(
                        wrap,
                        w_full,
                        items_center,
                        gap: 6.0,
                        children: [
                            for (i, (lbl, ..)) in QUICK_CHIPS.into_iter().enumerate() {
                                Button(
                                    lbl,
                                    leading_icon: IconKind::Sparkles,
                                    variant: ButtonVariant::Outline,
                                    size: ControlSize::Sm,
                                    on_click: ask(3, 2, i),
                                )
                            }
                        ],
                    ),
                    if attached {
                        InputPrompt(
                            "",
                            ask(3, 2, 0),
                            model_badge: "eayui-gpu • 120 FPS",
                            attachments: [
                                Attachment(
                                    "theme.toml",
                                    meta: "1.2 KB",
                                    on_remove: set(3, 1, usize::from(!attached)),
                                ),
                            ],
                            on_attach: set(3, 1, usize::from(!attached)),
                        )
                    } else {
                        InputPrompt(
                            "",
                            ask(3, 2, 0),
                            model_badge: "eayui-gpu • 120 FPS",
                            on_attach: set(3, 1, usize::from(!attached)),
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
                                        variant: if i == active_t {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Outline
                                        },
                                        size: ControlSize::Sm,
                                        on_click: set(3, 0, i),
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
        let added = pick(arena, 5, 12, 8, 0);
        let tasks: Vec<Task> = (0..5 + added)
            .map(|i| {
                let first = &TASKS[if i < 5 { i } else { 5 + (i - 5) % 4 }];
                let col = pick(arena, 5, i as u64, 3, first.col);
                let moved = [0.25, 0.65, 1.0][col];
                let progress = if col == first.col {
                    first.progress
                } else {
                    moved
                };
                Task {
                    col,
                    progress,
                    ..*first
                }
            })
            .collect();
        let preview_w = self.block_preview_width(arena, 5, max_w);

        let col_defs = [
            (0, "Backlog", BadgeTone::Neutral),
            (1, "In Progress", BadgeTone::Warning),
            (2, "Done", BadgeTone::Success),
        ];
        let cols: Vec<NodeId> = col_defs
            .into_iter()
            .map(|(col_idx, col_name, col_tone)| {
                let count = tasks.iter().filter(|task| task.col == col_idx).count();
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
                                    child: Text(
                                        "No tasks in this column",
                                        color: c.text_muted,
                                        size: 11.5,
                                    ),
                                )
                            }
                            for (task_i, task) in tasks.iter().enumerate() {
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
                                                    Avatar(
                                                        task.assignee,
                                                        size: ControlSize::Sm,
                                                        status: AvatarStatus::Online,
                                                    ),
                                                ],
                                            ),
                                            Text(
                                                task.title,
                                                size: t.type_scale.small,
                                                weight: Medium,
                                            ),
                                            ProgressBar(
                                                160.0,
                                                arena
                                                    .animate_spring(
                                                        0x4B41_4E42_0000_0000 ^ (task_i as u64),
                                                        task.progress,
                                                    )
                                                    .clamp(0.0, 1.0),
                                            ),
                                            Row(
                                                w_full,
                                                items_center,
                                                justify_between,
                                                gap: 6.0,
                                                children: [
                                                    Text(
                                                        task.assignee,
                                                        color: c.text_muted,
                                                        size: 10.5,
                                                    ),
                                                    Row(
                                                        gap: 4.0,
                                                        children: [
                                                            if task.col > 0 {
                                                                Button(
                                                                    "Back",
                                                                    leading_icon: IconKind::ArrowLeft,
                                                                    variant: ButtonVariant::Ghost,
                                                                    size: ControlSize::Sm,
                                                                    on_click: set(5, task_i as u64, task.col - 1),
                                                                )
                                                            }
                                                            if task.col < 2 {
                                                                Button(
                                                                    if task.col == 0 {
                                                                        "Start"
                                                                    } else {
                                                                        "Ship"
                                                                    },
                                                                    trailing_icon: IconKind::ArrowRight,
                                                                    variant: ButtonVariant::Outline,
                                                                    size: ControlSize::Sm,
                                                                    on_click: set(5, task_i as u64, task.col + 1),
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
                                    Text(
                                        "Sprint 24 — GPU Core",
                                        size: t.type_scale.label,
                                        weight: SemiBold,
                                    ),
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
                                on_click: set(5, 12, added + 1),
                            ),
                        ],
                    ),
                    LayoutGrid::responsive((preview_w - 32.0).max(240.0), 230.0, 3, cols)
                        .gap(t.space.md),
                ],
            )
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 5,
                slug: "kanban-01",
                title: "Interactive Sprint Kanban",
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }
}
