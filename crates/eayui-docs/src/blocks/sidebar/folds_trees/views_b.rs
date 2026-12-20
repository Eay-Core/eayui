//! Interactive renderers for `Sidebar -> Folds and trees` (`indices 65..=66`).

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
    /// #65 `sidebar-grouped-menu` — Sectioned navigation with live star-pinned Favorites & density toggle.
    pub(crate) fn render_block_sidebar_grouped_menu(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let ft = &self.blocks.ft;
        let preview_w = self.block_preview_width(arena, 65, max_w);
        let compact_vp = preview_w < 540.0;
        let row_py = arena.animate_spring(0x7106_5001, if ft.gm_compact { 4.5 } else { 8.0 });
        let max_rail = (preview_w - 220.0).clamp(210.0, 340.0);
        let resize = resolve_sidebar_resize(
            arena,
            0x7106_5002,
            252.0,
            180.0,
            max_rail,
            SidebarSide::Left,
            None,
        );

        const ITEMS: [(&str, &str, IconKind); 6] = [
            ("Dashboard", "Core", IconKind::LayoutDashboard),
            ("Pull Requests", "Core", IconKind::Code),
            ("Release Trains", "Core", IconKind::Rocket),
            ("Design Tokens", "System", IconKind::Sparkles),
            ("Telemetry", "System", IconKind::Activity),
            ("Billing & Seats", "System", IconKind::CreditCard),
        ];

        let mut rail_kids: Vec<NodeId> = vec![
            div()
                .row()
                .w_full()
                .justify_between()
                .items_center()
                .pb(6.0)
                .border_sides(BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
                .children([
                    text_semibold(arena, "Grouped Menu", c.text, 13.0),
                    Button::new(if ft.gm_compact { "Compact" } else { "Cozy" })
                        .variant(ButtonVariant::Outline)
                        .size(ControlSize::Sm)
                        .on_click(crate::Msg::from(
                            crate::block_msg::MiscBlockMsg::FtGmCompact,
                        ))
                        .build(arena, t),
                ])
                .build(arena),
        ];

        let favs: Vec<usize> = (0..ITEMS.len())
            .filter(|&i| (ft.gm_starred_mask & (1u8 << i)) != 0)
            .collect();
        rail_kids.push(text_semibold(arena, "FAVORITES", c.text_muted, 10.0));
        if favs.is_empty() {
            rail_kids.push(text(
                arena,
                "Click any star below to pin.",
                c.text_muted,
                11.0,
            ));
        } else {
            for idx in favs {
                let (name, _, ic) = ITEMS[idx];
                let active = ft.gm_active_item == idx;
                let lbl = text_medium(
                    arena,
                    name,
                    if active { c.text } else { c.text_secondary },
                    12.0,
                );
                rail_kids.push(
                    div()
                        .row()
                        .w_full()
                        .items_center()
                        .gap(8.0)
                        .px(8.0)
                        .py(row_py)
                        .rounded(t.radius.sm)
                        .bg(if active {
                            c.elevated
                        } else {
                            c.canvas.with_alpha(0.0)
                        })
                        .hover_bg(c.hover)
                        .cursor(CursorStyle::Pointer)
                        .on_click(crate::Msg::from(
                            crate::block_msg::MiscBlockMsg::FtGmItemBase((idx as u64) as usize),
                        ))
                        .children([
                            Icon::new(ic).size(13.0).color(c.accent).build(arena, t),
                            text_no_wrap(arena, lbl),
                        ])
                        .build(arena),
                );
            }
        }

        for section in ["Core", "System"] {
            rail_kids.push(
                div()
                    .w_full()
                    .pt(6.0)
                    .border_sides(BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border))
                    .child(text_semibold(arena, section, c.text_muted, 10.5))
                    .build(arena),
            );
            for (idx, &(name, grp, ic)) in ITEMS.iter().enumerate() {
                if grp != section {
                    continue;
                }
                let active = ft.gm_active_item == idx;
                let starred = (ft.gm_starred_mask & (1u8 << idx)) != 0;
                let lbl = text_medium(
                    arena,
                    name,
                    if active { c.text } else { c.text_muted },
                    12.0,
                );
                let star_btn = div()
                    .row()
                    .p(3.0)
                    .rounded(4.0)
                    .hover_bg(c.elevated)
                    .cursor(CursorStyle::Pointer)
                    .on_click(crate::Msg::from(
                        crate::block_msg::MiscBlockMsg::FtGmStarBase((idx as u64) as usize),
                    ))
                    .child(
                        Icon::new(IconKind::Star)
                            .size(12.0)
                            .color(if starred { c.accent } else { c.text_muted })
                            .build(arena, t),
                    )
                    .build(arena);
                rail_kids.push(
                    div()
                        .row()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .px(8.0)
                        .py(row_py)
                        .rounded(t.radius.sm)
                        .bg(if active {
                            c.elevated
                        } else {
                            c.canvas.with_alpha(0.0)
                        })
                        .hover_bg(c.hover)
                        .cursor(CursorStyle::Pointer)
                        .on_click(crate::Msg::from(
                            crate::block_msg::MiscBlockMsg::FtGmItemBase((idx as u64) as usize),
                        ))
                        .children([
                            div()
                                .row()
                                .items_center()
                                .gap(8.0)
                                .children([
                                    Icon::new(ic)
                                        .size(13.0)
                                        .color(if active { c.accent } else { c.text_muted })
                                        .build(arena, t),
                                    text_no_wrap(arena, lbl),
                                ])
                                .build(arena),
                            star_btn,
                        ])
                        .build(arena),
                );
            }
        }

        let (sel_name, sel_grp, _) = ITEMS[ft.gm_active_item.min(ITEMS.len() - 1)];
        let mut sidebar_b = div()
            .col()
            .w(if compact_vp {
                preview_w - 2.0
            } else {
                resize.width
            })
            .shrink_0()
            .p(12.0)
            .gap(4.0)
            .bg(c.surface)
            .border_sides(if compact_vp {
                BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border)
            } else {
                BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border)
            })
            .children(rail_kids);
        if !compact_vp {
            let h = build_sidebar_resize_handle(
                arena,
                t,
                SidebarSide::Left,
                eayui_core::Action::from_id(resize.action),
                resize.dragging,
            );
            sidebar_b = sidebar_b.child(h);
        }
        let sidebar = sidebar_b.build(arena);

        let detail = div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .p(20.0)
            .gap(10.0)
            .children([
                div()
                    .row()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .children([
                        text_semibold(arena, format!("{sel_grp} · {sel_name}"), c.text, 16.0),
                        Badge::new(format!("{} pinned", ft.gm_starred_mask.count_ones()))
                            .tone(BadgeTone::Accent)
                            .build(arena, t),
                    ])
                    .build(arena),
                text(
                    arena,
                    "Click the star icon on any sidebar route to pin or unpin it from Favorites in real time, or switch between Cozy and Compact density.",
                    c.text_muted,
                    12.5,
                ),
            ])
            .build(arena);

        let body = if compact_vp { div().col() } else { div().row() }
            .w_full()
            .min_h(340.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .clip()
            .children([sidebar, detail])
            .build(arena);

        self.block_frame(
            arena,
            BlockMeta {
                index: 65,
                slug: "sidebar-grouped-menu",
                title: "Grouped Menu with Pinned Favorites",
                description: "",
                code: "",
            },
            order,
            preview_w,
            max_w,
            body,
        )
    }

    /// #66 `sidebar-searchable-tree` — Filterable hierarchical symbol tree with domain presets.
    pub(crate) fn render_block_sidebar_searchable_tree(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let ft = &self.blocks.ft;
        let preview_w = self.block_preview_width(arena, 66, max_w);
        let compact = preview_w < 540.0;

        const SYMBOLS: [(&str, &str, usize, &str); 6] = [
            (
                "LiquidGlassPass",
                "Shaders",
                1,
                "pub struct LiquidGlassPass { refraction: f32, blur: f32 }",
            ),
            (
                "SdfQuadPipeline",
                "Shaders",
                1,
                "pub fn encode_quads(&mut self, pass: &mut RenderPass)",
            ),
            (
                "TaffyLayoutEngine",
                "Layout",
                2,
                "pub fn compute_layout(&mut self, root: NodeId, size: Size)",
            ),
            (
                "ResponsiveGrid",
                "Layout",
                2,
                "pub fn columns_for_width(w: f32, min_col: f32) -> usize",
            ),
            (
                "UiArenaState",
                "State",
                3,
                "pub fn animate_spring(&mut self, key: u64, target: f32) -> f32",
            ),
            (
                "ActionRouter",
                "State",
                3,
                "pub fn dispatch(&mut self, action_id: ActionId) -> bool",
            ),
        ];

        let pills: Vec<NodeId> = ["All", "Shaders", "Layout", "State"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| {
                let active = ft.st_filter == i;
                let txt = text_medium(arena, lbl, if active { c.text } else { c.text_muted }, 11.0);
                div()
                    .row()
                    .px(8.0)
                    .py(4.0)
                    .rounded(t.radius.sm)
                    .bg(if active { c.elevated } else { c.canvas })
                    .border(1.0, if active { c.border_strong } else { c.border })
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(crate::Msg::from(
                        crate::block_msg::MiscBlockMsg::FtStFilterBase((i as u64) as usize),
                    ))
                    .child(text_no_wrap(arena, txt))
                    .build(arena)
            })
            .collect();

        let matched: Vec<_> = SYMBOLS
            .iter()
            .enumerate()
            .filter(|(_, s)| ft.st_filter == 0 || s.2 == ft.st_filter)
            .collect();

        let mut tree_kids: Vec<NodeId> = vec![
            div()
                .row()
                .w_full()
                .justify_between()
                .items_center()
                .children([
                    text_semibold(arena, "Symbol Tree", c.text, 13.0),
                    Badge::new(format!("{} matches", matched.len()))
                        .tone(BadgeTone::Accent)
                        .build(arena, t),
                ])
                .build(arena),
            div().row().wrap().gap(4.0).children(pills).build(arena),
        ];

        let mut last_mod = "";
        for &(idx, sym) in &matched {
            if sym.1 != last_mod {
                last_mod = sym.1;
                tree_kids.push(
                    div()
                        .row()
                        .items_center()
                        .gap(6.0)
                        .pt(6.0)
                        .children([
                            Icon::new(IconKind::FolderOpen)
                                .size(12.0)
                                .color(c.accent)
                                .build(arena, t),
                            text_semibold(arena, sym.1, c.text_secondary, 11.0),
                        ])
                        .build(arena),
                );
            }
            let active = ft.st_active_symbol == idx;
            let lbl = text_mono(
                arena,
                sym.0,
                if active { c.text } else { c.text_muted },
                11.5,
            );
            tree_kids.push(
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(6.0)
                    .pl(18.0)
                    .pr(8.0)
                    .py(5.5)
                    .rounded(t.radius.sm)
                    .bg(if active {
                        c.elevated
                    } else {
                        c.canvas.with_alpha(0.0)
                    })
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(crate::Msg::from(
                        crate::block_msg::MiscBlockMsg::FtStItemBase((idx as u64) as usize),
                    ))
                    .children([
                        Icon::new(IconKind::Braces)
                            .size(12.0)
                            .color(if active { c.accent } else { c.text_muted })
                            .build(arena, t),
                        text_no_wrap(arena, lbl),
                    ])
                    .build(arena),
            );
        }

        let cur = SYMBOLS[ft.st_active_symbol.min(SYMBOLS.len() - 1)];
        let max_rail = (preview_w - 220.0).clamp(220.0, 350.0);
        let resize = resolve_sidebar_resize(
            arena,
            0x7106_6002,
            268.0,
            196.0,
            max_rail,
            SidebarSide::Left,
            None,
        );
        let mut sidebar_b = div()
            .col()
            .w(if compact {
                preview_w - 2.0
            } else {
                resize.width
            })
            .shrink_0()
            .p(12.0)
            .gap(4.0)
            .bg(c.surface)
            .border_sides(if compact {
                BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border)
            } else {
                BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border)
            })
            .children(tree_kids);
        if !compact {
            let h = build_sidebar_resize_handle(
                arena,
                t,
                SidebarSide::Left,
                eayui_core::Action::from_id(resize.action),
                resize.dragging,
            );
            sidebar_b = sidebar_b.child(h);
        }
        let sidebar = sidebar_b.build(arena);

        let inspector = div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .p(20.0)
            .gap(12.0)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children([
                        text_semibold(arena, cur.0, c.text, 16.0),
                        Badge::new(cur.1).tone(BadgeTone::Neutral).build(arena, t),
                    ])
                    .build(arena),
                div()
                    .p(12.0)
                    .rounded(t.radius.md)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .child(text_mono(arena, cur.3, c.accent, 11.5))
                    .build(arena),
            ])
            .build(arena);

        let body = if compact { div().col() } else { div().row() }
            .w_full()
            .min_h(330.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .clip()
            .children([sidebar, inspector])
            .build(arena);

        self.block_frame(
            arena,
            BlockMeta {
                index: 66,
                slug: "sidebar-searchable-tree",
                title: "Filterable Hierarchical Symbol Tree",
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
