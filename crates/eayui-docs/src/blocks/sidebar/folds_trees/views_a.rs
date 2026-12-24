//! Interactive renderers for `Sidebar -> Folds and trees` (`indices 63..=64`).

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::navbar::{pick, set};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind, SidebarSide,
    build_sidebar_resize_handle, resolve_sidebar_resize, ui,
};
use eayui_core::{BorderSides, CursorStyle, NodeId, UiArena};

impl DocsApp {
    /// #63 `sidebar-collapsible-groups` — Accordion section folds with Expand/Collapse All.
    pub(crate) fn render_block_sidebar_collapsible_groups(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let groups_open = pick(arena, 63, 0, 8, 0b011) as u8;
        let current = pick(arena, 63, 1, 9, 0);
        let preview_w = self.block_preview_width(arena, 63, max_w);
        let compact = preview_w < 540.0;

        type Group = (&'static str, &'static [(&'static str, IconKind, usize)]);
        const GROUPS: [Group; 3] = [
            (
                "Workspace",
                &[
                    ("Overview", IconKind::Home, 0),
                    ("Inbox", IconKind::Inbox, 1),
                    ("Analytics", IconKind::BarChart, 2),
                ],
            ),
            (
                "Engineering",
                &[
                    ("Deployments", IconKind::Rocket, 3),
                    ("Shaders & GPU", IconKind::Layers, 4),
                    ("CLI Runners", IconKind::Terminal, 5),
                ],
            ),
            (
                "Governance",
                &[
                    ("Access Roles", IconKind::ShieldCheck, 6),
                    ("API Keys", IconKind::KeyRound, 7),
                    ("Audit Logs", IconKind::FileText, 8),
                ],
            ),
        ];

        let mut active_title = "Overview";
        let mut active_group = "Workspace";
        let all_open = groups_open == 0b0000_0111;

        let mut rail_kids: Vec<NodeId> = vec![ui!(arena, t =>
            Row(
                w_full,
                items_center,
                justify_between,
                pb: 6.0,
                border_sides: BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border),
                children: [
                    Text("Foldable Rail", color: c.text, size: 13.0, weight: SemiBold),
                    Button(
                        if all_open { "Collapse All" } else { "Expand All" },
                        variant: ButtonVariant::Ghost,
                        size: ControlSize::Sm,
                        on_click: set(63, 0, if all_open { 0 } else { 0b111 }),
                    ),
                ],
            )
        )];

        for (g_idx, &(g_name, items)) in GROUPS.iter().enumerate() {
            let is_open = (groups_open & (1u8 << g_idx)) != 0;
            let hdr = ui!(arena, t =>
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    px: 8.0,
                    py: 6.0,
                    rounded: t.radius.sm,
                    hover_bg: c.hover,
                    cursor: CursorStyle::Pointer,
                    on_click: set(63, 0, usize::from(groups_open ^ (1 << g_idx))),
                    children: [
                        Row(
                            items_center,
                            gap: 6.0,
                            children: [
                                Icon(
                                    if is_open {
                                        IconKind::ChevronDown
                                    } else {
                                        IconKind::ChevronRight
                                    },
                                    size: 12.0,
                                    color: c.text_muted,
                                ),
                                Text(g_name, color: c.text_secondary, size: 11.5, weight: SemiBold),
                            ],
                        ),
                        Text(
                            format!("{}", items.len()),
                            color: c.text_muted,
                            size: 10.0,
                            family: Mono,
                            no_wrap,
                        ),
                    ],
                )
            );
            rail_kids.push(hdr);

            for &(name, _, item_id) in items {
                if current == item_id {
                    active_title = name;
                    active_group = g_name;
                }
            }
            if let Some(grp_box) =
                arena.collapsible_box(0x4654_4347_0000 + g_idx as u64, is_open, |arena| {
                    ui!(arena, t =>
                        Column(
                            w_full,
                            gap: 2.0,
                            children: [
                                for &(name, ic, item_id) in items.iter() {
                                    let active = current == item_id;
                                    Row(
                                        w_full,
                                        items_center,
                                        gap: 8.0,
                                        pl: 20.0,
                                        pr: 8.0,
                                        py: 6.5,
                                        rounded: t.radius.sm,
                                        bg: if active {
                                            c.elevated
                                        } else {
                                            c.canvas.with_alpha(0.0)
                                        },
                                        hover_bg: c.hover,
                                        cursor: CursorStyle::Pointer,
                                        on_click: set(63, 1, (item_id as u64) as usize),
                                        children: [
                                            Icon(
                                                ic,
                                                size: 13.0,
                                                color: if active { c.accent } else { c.text_muted },
                                            ),
                                            Text(
                                                name,
                                                color: if active { c.text } else { c.text_muted },
                                                size: 12.0,
                                                weight: Medium,
                                                no_wrap,
                                            ),
                                        ],
                                    )
                                }
                            ],
                        )
                    )
                })
            {
                rail_kids.push(grp_box);
            }
        }

        let open_count = groups_open.count_ones();
        let cg_rs = resolve_sidebar_resize(
            arena,
            0x4654_4347_512E,
            244.0,
            190.0,
            340.0,
            SidebarSide::Left,
            None,
        );
        if !compact {
            rail_kids.push(build_sidebar_resize_handle(
                arena,
                t,
                SidebarSide::Left,
                eayui_core::Action::from_id(cg_rs.action),
                cg_rs.dragging,
            ));
        }

        let body = ui!(arena, t =>
            Container(
                if compact { col } else { row },
                w_full,
                min_h: 340.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                clip,
                children: [
                    Column(
                        w: if compact { preview_w - 2.0 } else { cg_rs.width },
                        shrink_0,
                        clip,
                        p: 12.0,
                        gap: 4.0,
                        bg: c.surface,
                        border_sides: if compact {
                            BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border)
                        } else {
                            BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border)
                        },
                        children: [..rail_kids],
                    ),
                    Column(
                        grow: 1.0,
                        min_w: 0.0,
                        p: 20.0,
                        gap: 12.0,
                        children: [
                            Row(
                                w_full,
                                justify_between,
                                items_center,
                                children: [
                                    Text(
                                        format!("{active_group} / {active_title}"),
                                        color: c.text,
                                        size: 16.0,
                                        weight: SemiBold,
                                    ),
                                    Badge(
                                        format!("{open_count}/3 groups open"),
                                        tone: BadgeTone::Accent,
                                    ),
                                ],
                            ),
                            Text(
                                "Click any section header to fold or unfold its items independently, or use Expand/Collapse All to toggle every group at once.",
                                color: c.text_muted,
                                size: 12.5,
                            ),
                        ],
                    ),
                ],
            )
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 63,
                slug: "sidebar-collapsible-groups",
                title: "Collapsible Accordion Groups Sidebar",
            },
            order,
            preview_w,
            max_w,
            body,
        )
    }

    /// #64 `sidebar-nested-tree` — Multi-level IDE file explorer with expandable folder branches.
    pub(crate) fn render_block_sidebar_nested_tree(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let dirs_open = pick(arena, 64, 0, 16, 0b1111) as u8;
        let file = pick(arena, 64, 1, 7, 1);
        let preview_w = self.block_preview_width(arena, 64, max_w);
        let compact = preview_w < 540.0;

        let dir_open = |bit: u8| (dirs_open & (1u8 << bit)) != 0;

        const FILES: [(&str, &str, &str); 7] = [
            (
                "crates/eayui-core/src/renderer.rs",
                "428 LOC",
                "Instanced SDF quad + glass draw pass",
            ),
            (
                "crates/eayui-core/src/layout.rs",
                "312 LOC",
                "Taffy flexbox tree & viewport constraints",
            ),
            (
                "crates/eayui-components/src/sidebar.rs",
                "294 LOC",
                "Responsive sidebar rail & drawer primitive",
            ),
            (
                "crates/eayui-components/src/dialog.rs",
                "388 LOC",
                "Spring-animated modal dialog overlay",
            ),
            (
                "shaders/quad.wgsl",
                "196 LOC",
                "Rounded rect, border, and soft drop shadow",
            ),
            (
                "shaders/liquid_glass.wgsl",
                "244 LOC",
                "Multi-pass optical refraction & specular rim",
            ),
            (
                "Cargo.toml",
                "68 LOC",
                "Workspace crate manifest & shared deps",
            ),
        ];

        let make_dir = |arena: &mut UiArena, label: &str, depth: usize, bit: u8| -> NodeId {
            let open = dir_open(bit);
            ui!(arena, t =>
                Row(
                    w_full,
                    items_center,
                    gap: 6.0,
                    pl: 8.0 + depth as f32 * 14.0,
                    pr: 8.0,
                    py: 5.0,
                    rounded: t.radius.sm,
                    hover_bg: c.hover,
                    cursor: CursorStyle::Pointer,
                    on_click: set(64, 0, usize::from(dirs_open ^ (1 << bit))),
                    children: [
                        Icon(
                            if open { IconKind::ChevronDown } else { IconKind::ChevronRight },
                            size: 11.0,
                            color: c.text_muted,
                        ),
                        Icon(
                            if open { IconKind::FolderOpen } else { IconKind::Folder },
                            size: 13.0,
                            color: c.accent,
                        ),
                        Text(label, color: c.text_secondary, size: 12.0, weight: Medium, no_wrap),
                    ],
                )
            )
        };

        let make_file = |arena: &mut UiArena, label: &str, depth: usize, idx: usize| -> NodeId {
            let active = file == idx;
            ui!(arena, t =>
                Row(
                    w_full,
                    items_center,
                    gap: 6.0,
                    pl: 22.0 + depth as f32 * 14.0,
                    pr: 8.0,
                    py: 5.0,
                    rounded: t.radius.sm,
                    bg: if active { c.elevated } else { c.canvas.with_alpha(0.0) },
                    hover_bg: c.hover,
                    cursor: CursorStyle::Pointer,
                    on_click: set(64, 1, idx),
                    children: [
                        Icon(
                            IconKind::FileText,
                            size: 12.0,
                            color: if active { c.accent } else { c.text_muted },
                        ),
                        Text(
                            label,
                            color: if active { c.text } else { c.text_muted },
                            size: 11.5,
                            family: Mono,
                            no_wrap,
                        ),
                    ],
                )
            )
        };

        let nt_rs = resolve_sidebar_resize(
            arena,
            0x4654_4E54_512E,
            256.0,
            196.0,
            360.0,
            SidebarSide::Left,
            None,
        );

        let (sel_path, sel_loc, sel_desc) = FILES[file.min(FILES.len() - 1)];

        let body = ui!(arena, t =>
            Container(
                if compact { col } else { row },
                w_full,
                min_h: 340.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                clip,
                children: [
                    Column(
                        w: if compact { preview_w - 2.0 } else { nt_rs.width },
                        shrink_0,
                        clip,
                        p: 12.0,
                        gap: 2.0,
                        bg: c.surface,
                        border_sides: if compact {
                            BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border)
                        } else {
                            BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border)
                        },
                        children: [
                            Row(
                                w_full,
                                justify_between,
                                items_center,
                                pb: 6.0,
                                border_sides: BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border),
                                children: [
                                    Text(
                                        "EXPLORER",
                                        color: c.text_muted,
                                        size: 10.5,
                                        weight: SemiBold,
                                    ),
                                    Badge("eayui", tone: BadgeTone::Neutral),
                                ],
                            ),
                            make_dir(arena, "crates", 0, 0),
                            if let Some(crates_box) =
                                arena.collapsible_box(0x4654_4E54_0000, dir_open(0), |arena| {
                                    ui!(arena, t =>
                                        Column(
                                            w_full,
                                            gap: 2.0,
                                            children: [
                                                make_dir(arena, "eayui-core", 1, 1),
                                                if let Some(core_box) = arena.collapsible_box(
                                                    0x4654_4E54_0001,
                                                    dir_open(1),
                                                    |arena| ui!(arena, t =>
                                                        Column(
                                                            w_full,
                                                            gap: 2.0,
                                                            children: [
                                                                make_file(arena, "renderer.rs", 2, 0),
                                                                make_file(arena, "layout.rs", 2, 1),
                                                            ],
                                                        )
                                                    ),
                                                ) {
                                                    core_box
                                                }
                                                make_dir(arena, "eayui-components", 1, 2),
                                                if let Some(comp_box) = arena.collapsible_box(
                                                    0x4654_4E54_0002,
                                                    dir_open(2),
                                                    |arena| ui!(arena, t =>
                                                        Column(
                                                            w_full,
                                                            gap: 2.0,
                                                            children: [
                                                                make_file(arena, "sidebar.rs", 2, 2),
                                                                make_file(arena, "dialog.rs", 2, 3),
                                                            ],
                                                        )
                                                    ),
                                                ) {
                                                    comp_box
                                                }
                                            ],
                                        )
                                    )
                                })
                            {
                                crates_box
                            }
                            make_dir(arena, "shaders", 0, 3),
                            if let Some(sh_box) =
                                arena.collapsible_box(0x4654_4E54_0003, dir_open(3), |arena| {
                                    ui!(arena, t =>
                                        Column(
                                            w_full,
                                            gap: 2.0,
                                            children: [
                                                make_file(arena, "quad.wgsl", 1, 4),
                                                make_file(arena, "liquid_glass.wgsl", 1, 5),
                                            ],
                                        )
                                    )
                                })
                            {
                                sh_box
                            }
                            make_file(arena, "Cargo.toml", 0, 6),
                            if !compact {
                                build_sidebar_resize_handle(
                                    arena,
                                    t,
                                    SidebarSide::Left,
                                    eayui_core::Action::from_id(nt_rs.action),
                                    nt_rs.dragging,
                                )
                            }
                        ],
                    ),
                    Column(
                        grow: 1.0,
                        min_w: 0.0,
                        p: 20.0,
                        gap: 12.0,
                        children: [
                            Row(
                                wrap,
                                w_full,
                                justify_between,
                                items_center,
                                gap: 8.0,
                                children: [
                                    Text(sel_path, color: c.accent, size: 12.0, family: Mono),
                                    Badge(sel_loc, tone: BadgeTone::Success),
                                ],
                            ),
                            Column(
                                w_full,
                                gap: 6.0,
                                p: 14.0,
                                rounded: t.radius.md,
                                bg: c.surface,
                                border: (1.0, c.border),
                                children: [
                                    Text(
                                        "Module Role",
                                        color: c.text,
                                        size: 13.0,
                                        weight: SemiBold,
                                    ),
                                    Text(sel_desc, color: c.text_muted, size: 12.0),
                                ],
                            ),
                        ],
                    ),
                ],
            )
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 64,
                slug: "sidebar-nested-tree",
                title: "Multi-Level Nested File Tree Sidebar",
            },
            order,
            preview_w,
            max_w,
            body,
        )
    }
}
