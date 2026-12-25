//! Interactive renderers for `Sidebar -> Folds and trees` (`indices 65..=66`).

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::navbar::{flag, pick, set, toggle};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind, SidebarSide,
    build_sidebar_resize_handle, resolve_sidebar_resize, ui,
};
use eayui_core::{BorderSides, CursorStyle, NodeId, UiArena};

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
        let current = pick(arena, 65, 0, 6, 0);
        let stars = pick(arena, 65, 1, 64, 0b101) as u8;
        let compact = flag(arena, 65, 2, false);
        let preview_w = self.block_preview_width(arena, 65, max_w);
        let compact_vp = preview_w < 540.0;
        let row_py = arena.animate_spring(0x7106_5001, if compact { 4.5 } else { 8.0 });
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

        let mut rail_kids: Vec<NodeId> = vec![ui!(arena, t =>
            Row(
                w_full,
                justify_between,
                items_center,
                pb: 6.0,
                border_sides: BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border),
                children: [
                    Text("Grouped Menu", color: c.text, size: 13.0, weight: SemiBold),
                    Button(
                        if compact { "Compact" } else { "Cozy" },
                        variant: ButtonVariant::Outline,
                        size: ControlSize::Sm,
                        on_click: toggle(65, 2),
                    ),
                ],
            )
        )];

        let favs: Vec<usize> = (0..ITEMS.len())
            .filter(|&i| (stars & (1u8 << i)) != 0)
            .collect();
        rail_kids.push(ui!(arena, t =>
            Text("FAVORITES", color: c.text_muted, size: 10.0, weight: SemiBold)
        ));
        if favs.is_empty() {
            rail_kids.push(ui!(arena, t =>
                Text("Click any star below to pin.", color: c.text_muted, size: 11.0)
            ));
        } else {
            for idx in favs {
                let (name, _, ic) = ITEMS[idx];
                let active = current == idx;
                rail_kids.push(ui!(arena, t =>
                    Row(
                        w_full,
                        items_center,
                        gap: 8.0,
                        px: 8.0,
                        py: row_py,
                        rounded: t.radius.sm,
                        bg: if active { c.elevated } else { c.canvas.with_alpha(0.0) },
                        hover_bg: c.hover,
                        cursor: CursorStyle::Pointer,
                        on_click: set(65, 0, idx),
                        children: [
                            Icon(ic, size: 13.0, color: c.accent),
                            Text(
                                name,
                                color: if active { c.text } else { c.text_secondary },
                                size: 12.0,
                                weight: Medium,
                                no_wrap,
                            ),
                        ],
                    )
                ));
            }
        }

        for section in ["Core", "System"] {
            rail_kids.push(ui!(arena, t =>
                Container(
                    w_full,
                    pt: 6.0,
                    border_sides: BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border),
                    child: Text(section, color: c.text_muted, size: 10.5, weight: SemiBold),
                )
            ));
            for (idx, &(name, grp, ic)) in ITEMS.iter().enumerate() {
                if grp != section {
                    continue;
                }
                let active = current == idx;
                let starred = (stars & (1u8 << idx)) != 0;
                rail_kids.push(ui!(arena, t =>
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        px: 8.0,
                        py: row_py,
                        rounded: t.radius.sm,
                        bg: if active { c.elevated } else { c.canvas.with_alpha(0.0) },
                        hover_bg: c.hover,
                        cursor: CursorStyle::Pointer,
                        on_click: set(65, 0, idx),
                        children: [
                            Row(
                                items_center,
                                gap: 8.0,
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
                            ),
                            Row(
                                p: 3.0,
                                rounded: 4.0,
                                hover_bg: c.elevated,
                                cursor: CursorStyle::Pointer,
                                on_click: set(65, 1, usize::from(stars ^ (1 << idx))),
                                child: Icon(
                                    IconKind::Star,
                                    size: 12.0,
                                    color: if starred { c.accent } else { c.text_muted },
                                ),
                            ),
                        ],
                    )
                ));
            }
        }

        let (sel_name, sel_grp, _) = ITEMS[current.min(ITEMS.len() - 1)];

        let body = ui!(arena, t =>
            Container(
                if compact_vp { col } else { row },
                w_full,
                min_h: 340.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                clip,
                children: [
                    Column(
                        w: if compact_vp { preview_w - 2.0 } else { resize.width },
                        shrink_0,
                        p: 12.0,
                        gap: 4.0,
                        bg: c.surface,
                        border_sides: if compact_vp {
                            BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border)
                        } else {
                            BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border)
                        },
                        children: [
                            ..rail_kids,
                            if !compact_vp {
                                build_sidebar_resize_handle(
                                    arena,
                                    t,
                                    SidebarSide::Left,
                                    eayui_core::Action::from_id(resize.action),
                                    resize.dragging,
                                )
                            }
                        ],
                    ),
                    Column(
                        grow: 1.0,
                        min_w: 0.0,
                        p: 20.0,
                        gap: 10.0,
                        children: [
                            Row(
                                w_full,
                                justify_between,
                                items_center,
                                children: [
                                    Text(
                                        format!("{sel_grp} · {sel_name}"),
                                        color: c.text,
                                        size: 16.0,
                                        weight: SemiBold,
                                    ),
                                    Badge(
                                        format!("{} pinned", stars.count_ones()),
                                        tone: BadgeTone::Accent,
                                    ),
                                ],
                            ),
                            Text(
                                "Click the star icon on any sidebar route to pin or unpin it from Favorites in real time, or switch between Cozy and Compact density.",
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
                index: 65,
                slug: "sidebar-grouped-menu",
                title: "Grouped Menu with Pinned Favorites",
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
        let filter = pick(arena, 66, 0, 4, 0);
        let current = pick(arena, 66, 1, 6, 0);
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

        let matched: Vec<_> = SYMBOLS
            .iter()
            .enumerate()
            .filter(|(_, s)| filter == 0 || s.2 == filter)
            .collect();

        let mut tree_kids: Vec<NodeId> = vec![
            ui!(arena, t =>
                Row(
                    w_full,
                    justify_between,
                    items_center,
                    children: [
                        Text("Symbol Tree", color: c.text, size: 13.0, weight: SemiBold),
                        Badge(format!("{} matches", matched.len()), tone: BadgeTone::Accent),
                    ],
                )
            ),
            ui!(arena, t =>
                Row(
                    wrap,
                    gap: 4.0,
                    children: [
                        for (i, &lbl) in ["All", "Shaders", "Layout", "State"].iter().enumerate() {
                            let active = filter == i;
                            Row(
                                px: 8.0,
                                py: 4.0,
                                rounded: t.radius.sm,
                                bg: if active { c.elevated } else { c.canvas },
                                border: (1.0, if active { c.border_strong } else { c.border }),
                                hover_bg: c.hover,
                                cursor: CursorStyle::Pointer,
                                on_click: set(66, 0, i),
                                child: Text(
                                    lbl,
                                    color: if active { c.text } else { c.text_muted },
                                    size: 11.0,
                                    weight: Medium,
                                    no_wrap,
                                ),
                            )
                        }
                    ],
                )
            ),
        ];

        let mut last_mod = "";
        for &(idx, sym) in &matched {
            if sym.1 != last_mod {
                last_mod = sym.1;
                tree_kids.push(ui!(arena, t =>
                    Row(
                        items_center,
                        gap: 6.0,
                        pt: 6.0,
                        children: [
                            Icon(IconKind::FolderOpen, size: 12.0, color: c.accent),
                            Text(sym.1, color: c.text_secondary, size: 11.0, weight: SemiBold),
                        ],
                    )
                ));
            }
            let active = current == idx;
            tree_kids.push(ui!(arena, t =>
                Row(
                    w_full,
                    items_center,
                    gap: 6.0,
                    pl: 18.0,
                    pr: 8.0,
                    py: 5.5,
                    rounded: t.radius.sm,
                    bg: if active { c.elevated } else { c.canvas.with_alpha(0.0) },
                    hover_bg: c.hover,
                    cursor: CursorStyle::Pointer,
                    on_click: set(66, 1, idx),
                    children: [
                        Icon(
                            IconKind::Braces,
                            size: 12.0,
                            color: if active { c.accent } else { c.text_muted },
                        ),
                        Text(
                            sym.0,
                            color: if active { c.text } else { c.text_muted },
                            size: 11.5,
                            family: Mono,
                            no_wrap,
                        ),
                    ],
                )
            ));
        }

        let cur = SYMBOLS[current.min(SYMBOLS.len() - 1)];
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

        let body = ui!(arena, t =>
            Container(
                if compact { col } else { row },
                w_full,
                min_h: 330.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                clip,
                children: [
                    Column(
                        w: if compact { preview_w - 2.0 } else { resize.width },
                        shrink_0,
                        p: 12.0,
                        gap: 4.0,
                        bg: c.surface,
                        border_sides: if compact {
                            BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border)
                        } else {
                            BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border)
                        },
                        children: [
                            ..tree_kids,
                            if !compact {
                                build_sidebar_resize_handle(
                                    arena,
                                    t,
                                    SidebarSide::Left,
                                    eayui_core::Action::from_id(resize.action),
                                    resize.dragging,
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
                                items_center,
                                gap: 8.0,
                                children: [
                                    Text(cur.0, color: c.text, size: 16.0, weight: SemiBold),
                                    Badge(cur.1, tone: BadgeTone::Neutral),
                                ],
                            ),
                            Container(
                                p: 12.0,
                                rounded: t.radius.md,
                                bg: c.surface,
                                border: (1.0, c.border),
                                child: Text(cur.3, color: c.accent, size: 11.5, family: Mono),
                            ),
                        ],
                    ),
                ],
            )
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 66,
                slug: "sidebar-searchable-tree",
                title: "Filterable Hierarchical Symbol Tree",
            },
            order,
            preview_w,
            max_w,
            body,
        )
    }
}
