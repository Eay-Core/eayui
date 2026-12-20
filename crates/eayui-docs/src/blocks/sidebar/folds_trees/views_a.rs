//! Interactive renderers for `Sidebar -> Folds and trees` (`indices 63..=64`).

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind, SidebarSide,
    build_sidebar_resize_handle, resolve_sidebar_resize,
};
use eayui_core::{
    BorderSides, CursorStyle, NodeId, UiArena, div, text, text_medium, text_mono, text_no_wrap,
    text_semibold,
};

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
        let ft = &self.blocks.ft;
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
        let all_open = ft.cg_open_mask == 0b0000_0111;

        let mut rail_kids: Vec<NodeId> = vec![
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .pb(6.0)
                .border_sides(BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
                .children([
                    text_semibold(arena, "Foldable Rail", c.text, 13.0),
                    Button::new(if all_open {
                        "Collapse All"
                    } else {
                        "Expand All"
                    })
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::from(
                        crate::block_msg::MiscBlockMsg::FtCgToggleAll,
                    ))
                    .build(arena, t),
                ])
                .build(arena),
        ];

        for (g_idx, &(g_name, items)) in GROUPS.iter().enumerate() {
            let is_open = (ft.cg_open_mask & (1u8 << g_idx)) != 0;
            let count_lbl = text_mono(arena, format!("{}", items.len()), c.text_muted, 10.0);
            let hdr = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .px(8.0)
                .py(6.0)
                .rounded(t.radius.sm)
                .hover_bg(c.hover)
                .cursor(CursorStyle::Pointer)
                .on_click(crate::Msg::from(
                    crate::block_msg::MiscBlockMsg::FtCgGroupBase((g_idx as u64) as usize),
                ))
                .children([
                    div()
                        .row()
                        .items_center()
                        .gap(6.0)
                        .children([
                            Icon::new(if is_open {
                                IconKind::ChevronDown
                            } else {
                                IconKind::ChevronRight
                            })
                            .size(12.0)
                            .color(c.text_muted)
                            .build(arena, t),
                            text_semibold(arena, g_name, c.text_secondary, 11.5),
                        ])
                        .build(arena),
                    text_no_wrap(arena, count_lbl),
                ])
                .build(arena);
            rail_kids.push(hdr);

            for &(name, _, item_id) in items {
                if ft.cg_active_item == item_id {
                    active_title = name;
                    active_group = g_name;
                }
            }
            if let Some(grp_box) =
                arena.collapsible_box(0x4654_4347_0000 + g_idx as u64, is_open, |arena| {
                    let g_rows: Vec<NodeId> = items
                        .iter()
                        .map(|&(name, ic, item_id)| {
                            let active = ft.cg_active_item == item_id;
                            let lbl = text_medium(
                                arena,
                                name,
                                if active { c.text } else { c.text_muted },
                                12.0,
                            );
                            div()
                                .row()
                                .w_full()
                                .items_center()
                                .gap(8.0)
                                .pl(20.0)
                                .pr(8.0)
                                .py(6.5)
                                .rounded(t.radius.sm)
                                .bg(if active {
                                    c.elevated
                                } else {
                                    c.canvas.with_alpha(0.0)
                                })
                                .hover_bg(c.hover)
                                .cursor(CursorStyle::Pointer)
                                .on_click(crate::Msg::from(
                                    crate::block_msg::MiscBlockMsg::FtCgItemBase(
                                        (item_id as u64) as usize,
                                    ),
                                ))
                                .children([
                                    Icon::new(ic)
                                        .size(13.0)
                                        .color(if active { c.accent } else { c.text_muted })
                                        .build(arena, t),
                                    text_no_wrap(arena, lbl),
                                ])
                                .build(arena)
                        })
                        .collect();
                    div().col().w_full().gap(2.0).children(g_rows).build(arena)
                })
            {
                rail_kids.push(grp_box);
            }
        }

        let open_count = ft.cg_open_mask.count_ones();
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
        let sidebar = div()
            .col()
            .w(if compact {
                preview_w - 2.0
            } else {
                cg_rs.width
            })
            .shrink_0()
            .clip()
            .p(12.0)
            .gap(4.0)
            .bg(c.surface)
            .border_sides(if compact {
                BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border)
            } else {
                BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border)
            })
            .children(rail_kids)
            .build(arena);

        let canvas = div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .p(20.0)
            .gap(12.0)
            .children([
                div()
                    .row()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .children([
                        text_semibold(arena, format!("{active_group} / {active_title}"), c.text, 16.0),
                        Badge::new(format!("{open_count}/3 groups open"))
                            .tone(BadgeTone::Accent)
                            .build(arena, t),
                    ])
                    .build(arena),
                text(
                    arena,
                    "Click any section header to fold or unfold its items independently, or use Expand/Collapse All to toggle every group at once.",
                    c.text_muted,
                    12.5,
                ),
            ])
            .build(arena);

        let body = if compact { div().col() } else { div().row() }
            .w_full()
            .min_h(340.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .clip()
            .children([sidebar, canvas])
            .build(arena);

        self.block_frame(
            arena,
            BlockMeta {
                index: 63,
                slug: "sidebar-collapsible-groups",
                title: "Collapsible Accordion Groups Sidebar",
                description: "",
                code: "",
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
        let ft = &self.blocks.ft;
        let preview_w = self.block_preview_width(arena, 64, max_w);
        let compact = preview_w < 540.0;

        let dir_open = |bit: u8| (ft.nt_dirs_mask & (1u8 << bit)) != 0;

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
            let lbl = text_medium(arena, label, c.text_secondary, 12.0);
            div()
                .row()
                .w_full()
                .items_center()
                .gap(6.0)
                .pl(8.0 + depth as f32 * 14.0)
                .pr(8.0)
                .py(5.0)
                .rounded(t.radius.sm)
                .hover_bg(c.hover)
                .cursor(CursorStyle::Pointer)
                .on_click(crate::Msg::from(
                    crate::block_msg::MiscBlockMsg::FtNtDirBase((bit as u64) as usize),
                ))
                .children([
                    Icon::new(if open {
                        IconKind::ChevronDown
                    } else {
                        IconKind::ChevronRight
                    })
                    .size(11.0)
                    .color(c.text_muted)
                    .build(arena, t),
                    Icon::new(if open {
                        IconKind::FolderOpen
                    } else {
                        IconKind::Folder
                    })
                    .size(13.0)
                    .color(c.accent)
                    .build(arena, t),
                    text_no_wrap(arena, lbl),
                ])
                .build(arena)
        };

        let make_file = |arena: &mut UiArena, label: &str, depth: usize, idx: usize| -> NodeId {
            let active = ft.nt_active_file == idx;
            let lbl = text_mono(
                arena,
                label,
                if active { c.text } else { c.text_muted },
                11.5,
            );
            div()
                .row()
                .w_full()
                .items_center()
                .gap(6.0)
                .pl(22.0 + depth as f32 * 14.0)
                .pr(8.0)
                .py(5.0)
                .rounded(t.radius.sm)
                .bg(if active {
                    c.elevated
                } else {
                    c.canvas.with_alpha(0.0)
                })
                .hover_bg(c.hover)
                .cursor(CursorStyle::Pointer)
                .on_click(crate::Msg::from(
                    crate::block_msg::MiscBlockMsg::FtNtFileBase((idx as u64) as usize),
                ))
                .children([
                    Icon::new(IconKind::FileText)
                        .size(12.0)
                        .color(if active { c.accent } else { c.text_muted })
                        .build(arena, t),
                    text_no_wrap(arena, lbl),
                ])
                .build(arena)
        };

        let mut rows: Vec<NodeId> = vec![
            div()
                .row()
                .w_full()
                .justify_between()
                .items_center()
                .pb(6.0)
                .border_sides(BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
                .children([
                    text_semibold(arena, "EXPLORER", c.text_muted, 10.5),
                    Badge::new("eayui").tone(BadgeTone::Neutral).build(arena, t),
                ])
                .build(arena),
        ];

        rows.push(make_dir(arena, "crates", 0, 0));
        if let Some(crates_box) = arena.collapsible_box(0x4654_4E54_0000, dir_open(0), |arena| {
            let mut sub = vec![make_dir(arena, "eayui-core", 1, 1)];
            if let Some(core_box) = arena.collapsible_box(0x4654_4E54_0001, dir_open(1), |arena| {
                let f0 = make_file(arena, "renderer.rs", 2, 0);
                let f1 = make_file(arena, "layout.rs", 2, 1);
                div()
                    .col()
                    .w_full()
                    .gap(2.0)
                    .children([f0, f1])
                    .build(arena)
            }) {
                sub.push(core_box);
            }
            sub.push(make_dir(arena, "eayui-components", 1, 2));
            if let Some(comp_box) = arena.collapsible_box(0x4654_4E54_0002, dir_open(2), |arena| {
                let f2 = make_file(arena, "sidebar.rs", 2, 2);
                let f3 = make_file(arena, "dialog.rs", 2, 3);
                div()
                    .col()
                    .w_full()
                    .gap(2.0)
                    .children([f2, f3])
                    .build(arena)
            }) {
                sub.push(comp_box);
            }
            div().col().w_full().gap(2.0).children(sub).build(arena)
        }) {
            rows.push(crates_box);
        }
        rows.push(make_dir(arena, "shaders", 0, 3));
        if let Some(sh_box) = arena.collapsible_box(0x4654_4E54_0003, dir_open(3), |arena| {
            let f4 = make_file(arena, "quad.wgsl", 1, 4);
            let f5 = make_file(arena, "liquid_glass.wgsl", 1, 5);
            div()
                .col()
                .w_full()
                .gap(2.0)
                .children([f4, f5])
                .build(arena)
        }) {
            rows.push(sh_box);
        }
        rows.push(make_file(arena, "Cargo.toml", 0, 6));

        let nt_rs = resolve_sidebar_resize(
            arena,
            0x4654_4E54_512E,
            256.0,
            196.0,
            360.0,
            SidebarSide::Left,
            None,
        );
        if !compact {
            rows.push(build_sidebar_resize_handle(
                arena,
                t,
                SidebarSide::Left,
                eayui_core::Action::from_id(nt_rs.action),
                nt_rs.dragging,
            ));
        }

        let (sel_path, sel_loc, sel_desc) = FILES[ft.nt_active_file.min(FILES.len() - 1)];
        let sidebar = div()
            .col()
            .w(if compact {
                preview_w - 2.0
            } else {
                nt_rs.width
            })
            .shrink_0()
            .clip()
            .p(12.0)
            .gap(2.0)
            .bg(c.surface)
            .border_sides(if compact {
                BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border)
            } else {
                BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border)
            })
            .children(rows)
            .build(arena);

        let inspector = div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .p(20.0)
            .gap(12.0)
            .children([
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .gap(8.0)
                    .children([
                        text_mono(arena, sel_path, c.accent, 12.0),
                        Badge::new(sel_loc).tone(BadgeTone::Success).build(arena, t),
                    ])
                    .build(arena),
                div()
                    .col()
                    .w_full()
                    .gap(6.0)
                    .p(14.0)
                    .rounded(t.radius.md)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .children([
                        text_semibold(arena, "Module Role", c.text, 13.0),
                        text(arena, sel_desc, c.text_muted, 12.0),
                    ])
                    .build(arena),
            ])
            .build(arena);

        let body = if compact { div().col() } else { div().row() }
            .w_full()
            .min_h(340.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .clip()
            .children([sidebar, inspector])
            .build(arena);

        self.block_frame(
            arena,
            BlockMeta {
                index: 64,
                slug: "sidebar-nested-tree",
                title: "Multi-Level Nested File Tree Sidebar",
                description: "",
                code: "",
            },
            order,
            preview_w,
            max_w,
            body,
        )
    }
}
