use super::chrome::BlockMeta;
use super::state::*;
use crate::DocsApp;
use eayui_components::{
    AppShell, Attachment, Avatar, AvatarStatus, Badge, BadgeTone, Button, ButtonVariant,
    ChatMarker, ChatMessage, ChatRole, ControlSize, IconKind, InputPrompt, LayoutGrid, Navbar,
    ProgressBar, Sidebar, SidebarGroup, SidebarItem, Status, StatusKind, UserTile,
};
use eayui_core::{NodeId, UiArena, div, text, text_medium, text_semibold};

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
    pub(super) fn render_block_chat_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let b = &self.blocks;
        let preview_w = self.block_preview_width(arena, 3, max_w);
        let show_sidebar = preview_w >= 640.0;
        let active_t = b.chat_thread % THREAD_META.len();
        let (title, q0, a0, att_name, att_meta) = THREAD_META[active_t];

        let new_chat = Button::new("+ Reset Thread")
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Sm)
            .full_width(true)
            .on_click(ACT_BLOCKS_CHAT_NEW)
            .build(arena, t);

        let user_ftr = UserTile::new("EAY Dev")
            .subtitle("dev@eay.core")
            .status(AvatarStatus::Online)
            .on_click(ACT_BLOCKS_CHAT_THREAD_BASE)
            .build(arena, t);

        let side = Sidebar::new([SidebarGroup::new(
            "Recent Threads",
            [
                SidebarItem::new(THREAD_META[0].0, active_t == 0, ACT_BLOCKS_CHAT_THREAD_BASE)
                    .icon(IconKind::Grid),
                SidebarItem::new(
                    THREAD_META[1].0,
                    active_t == 1,
                    ACT_BLOCKS_CHAT_THREAD_BASE + 1,
                )
                .icon(IconKind::Sparkles),
                SidebarItem::new(
                    THREAD_META[2].0,
                    active_t == 2,
                    ACT_BLOCKS_CHAT_THREAD_BASE + 2,
                )
                .icon(IconKind::Search),
            ],
        )])
        .id(510)
        .width(214.0)
        .header(new_chat)
        .footer(user_ftr)
        .build(arena, t);

        let nav = Navbar::new()
            .height(46.0)
            .left([text_semibold(arena, title, c.text, t.type_scale.small)])
            .right([Status::new("GPU Engine Online", StatusKind::Online).build(arena, t)])
            .build(arena, t);

        let mut msg_nodes = vec![
            ChatMarker::new("Today").build(arena, t),
            ChatMessage::new("You", q0, ChatRole::User)
                .timestamp("18:08")
                .id(5110 + active_t as u64)
                .build(arena, t),
            ChatMessage::new("Assistant", a0, ChatRole::Assistant)
                .timestamp("18:09")
                .attachments([Attachment::new(att_name).meta(att_meta).build(arena, t)])
                .id(5120 + active_t as u64)
                .build(arena, t),
        ];

        for (i, &(tid, uq, aa)) in b.chat_replies.iter().enumerate() {
            if tid == active_t {
                msg_nodes.push(
                    ChatMessage::new("You", uq, ChatRole::User)
                        .timestamp("Just now")
                        .id(5130 + i as u64 * 2)
                        .build(arena, t),
                );
                msg_nodes.push(
                    ChatMessage::new("Assistant", aa, ChatRole::Assistant)
                        .timestamp("Just now")
                        .id(5131 + i as u64 * 2)
                        .build(arena, t),
                );
            }
        }

        let quick_btns: Vec<NodeId> = QUICK_CHIPS
            .iter()
            .enumerate()
            .map(|(i, &lbl)| {
                Button::new(lbl)
                    .leading_icon(IconKind::Sparkles)
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(ACT_BLOCKS_CHAT_PROMPT_BASE + i as u64)
                    .build(arena, t)
            })
            .collect();
        let quick_row = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .gap(6.0)
            .children(quick_btns)
            .build(arena);

        let composer = if b.chat_has_attachment {
            let composer_att = Attachment::new("theme.toml")
                .meta("1.2 KB")
                .on_remove(ACT_BLOCKS_CHAT_ATTACH)
                .build(arena, t);
            InputPrompt::new("", ACT_BLOCKS_CHAT_PROMPT_BASE)
                .model_badge("eayui-gpu • 120 FPS")
                .attachments([composer_att])
                .on_attach(ACT_BLOCKS_CHAT_ATTACH)
                .build(arena, t)
        } else {
            InputPrompt::new("", ACT_BLOCKS_CHAT_PROMPT_BASE)
                .model_badge("eayui-gpu • 120 FPS")
                .on_attach(ACT_BLOCKS_CHAT_ATTACH)
                .build(arena, t)
        };

        msg_nodes.push(quick_row);
        msg_nodes.push(composer);

        let content = div()
            .col()
            .w_full()
            .gap(t.space.sm)
            .children(msg_nodes)
            .build(arena);

        let preview = if show_sidebar {
            AppShell::new(side, nav, content).build(arena, t)
        } else {
            let thread_bar: Vec<NodeId> = THREAD_META
                .iter()
                .enumerate()
                .map(|(i, &(nm, ..))| {
                    Button::new(nm)
                        .variant(if i == active_t {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Outline
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_BLOCKS_CHAT_THREAD_BASE + i as u64)
                        .build(arena, t)
                })
                .collect();
            div()
                .col()
                .w_full()
                .gap(t.space.sm)
                .children([
                    nav,
                    div()
                        .row()
                        .wrap()
                        .gap(6.0)
                        .children(thread_bar)
                        .build(arena),
                    content,
                ])
                .build(arena)
        };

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
    pub(super) fn render_block_kanban_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let b = &self.blocks;
        let preview_w = self.block_preview_width(arena, 5, max_w);

        let board_hdr = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .children([
                div()
                    .col()
                    .gap(2.0)
                    .children([
                        text_semibold(arena, "Sprint 24 — GPU Core", c.text, t.type_scale.label),
                        text(
                            arena,
                            "Move any card left or right between columns or add a new sprint task.",
                            c.text_muted,
                            t.type_scale.caption,
                        ),
                    ])
                    .build(arena),
                Button::new("+ New Task")
                    .leading_icon(IconKind::Plus)
                    .variant(ButtonVariant::Primary)
                    .size(ControlSize::Sm)
                    .on_click(ACT_BLOCKS_KANBAN_ADD)
                    .build(arena, t),
            ])
            .build(arena);

        let col_defs = [
            (0u8, "Backlog", BadgeTone::Neutral),
            (1u8, "In Progress", BadgeTone::Warning),
            (2u8, "Done", BadgeTone::Success),
        ];

        let cols: Vec<NodeId> = col_defs
            .iter()
            .map(|&(col_idx, col_name, col_tone)| {
                let mut cards: Vec<NodeId> = Vec::new();
                for (task_i, task) in b.kanban_tasks.iter().enumerate() {
                    if task.col != col_idx {
                        continue;
                    }
                    let tag_tone = match task.col {
                        2 => BadgeTone::Success,
                        1 => BadgeTone::Warning,
                        _ => BadgeTone::Accent,
                    };
                    let top = div()
                        .row()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .children([
                            Badge::new(task.tag).tone(tag_tone).build(arena, t),
                            Avatar::new(task.assignee)
                                .size(ControlSize::Sm)
                                .status(AvatarStatus::Online)
                                .build(arena, t),
                        ])
                        .build(arena);

                    let prog_key = 0x4B41_4E42_0000_0000 ^ (task_i as u64);
                    let anim_prog = arena
                        .animate_spring(prog_key, task.progress)
                        .clamp(0.0, 1.0);
                    let pb = ProgressBar::new(160.0, anim_prog).build(arena, t);

                    let mut move_btns = Vec::new();
                    if task.col > 0 {
                        move_btns.push(
                            Button::new("Back")
                                .leading_icon(IconKind::ArrowLeft)
                                .variant(ButtonVariant::Ghost)
                                .size(ControlSize::Sm)
                                .on_click(ACT_BLOCKS_KANBAN_LEFT_BASE + task_i as u64)
                                .build(arena, t),
                        );
                    }
                    if task.col < 2 {
                        move_btns.push(
                            Button::new(if task.col == 0 { "Start" } else { "Ship" })
                                .trailing_icon(IconKind::ArrowRight)
                                .variant(ButtonVariant::Outline)
                                .size(ControlSize::Sm)
                                .on_click(ACT_BLOCKS_KANBAN_RIGHT_BASE + task_i as u64)
                                .build(arena, t),
                        );
                    }

                    let footer = div()
                        .row()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .gap(6.0)
                        .children([
                            text(arena, task.assignee, c.text_muted, 10.5),
                            div().row().gap(4.0).children(move_btns).build(arena),
                        ])
                        .build(arena);

                    cards.push(
                        div()
                            .col()
                            .w_full()
                            .gap(8.0)
                            .p(12.0)
                            .bg(c.surface)
                            .border(1.0, c.border)
                            .rounded(t.radius.md)
                            .children([
                                top,
                                text_medium(arena, task.title, c.text, t.type_scale.small),
                                pb,
                                footer,
                            ])
                            .build(arena),
                    );
                }

                let count_str = cards.len().to_string();
                let hdr = div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .children([
                        text_semibold(arena, col_name, c.text, t.type_scale.small),
                        Badge::new(count_str).tone(col_tone).build(arena, t),
                    ])
                    .build(arena);

                let mut col_children = vec![hdr];
                if cards.is_empty() {
                    col_children.push(
                        div()
                            .w_full()
                            .p(14.0)
                            .bg(c.surface.with_alpha(0.5))
                            .border(1.0, c.border)
                            .rounded(t.radius.md)
                            .child(text(arena, "No tasks in this column", c.text_muted, 11.5))
                            .build(arena),
                    );
                } else {
                    col_children.extend(cards);
                }

                div()
                    .col()
                    .w_full()
                    .gap(10.0)
                    .p(12.0)
                    .bg(c.elevated.with_alpha(0.5))
                    .border(1.0, c.border)
                    .rounded(t.radius.lg)
                    .children(col_children)
                    .build(arena)
            })
            .collect();

        let grid = LayoutGrid::responsive((preview_w - 32.0).max(240.0), 230.0, 3, cols)
            .gap(t.space.md)
            .build(arena, t);

        let preview = div()
            .col()
            .w_full()
            .gap(14.0)
            .p(16.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([board_hdr, grid])
            .build(arena);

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
