//! Block #25 (`sidebar-offcanvas`): Zero-width full-hide sidebar switching between
//! `Push` spring reflow and `Overlay` backdrop scrim modes.

use super::{icon_toggle_btn, mini_metric, pill_btn};
use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::navbar::{ask, asked, pick, put, set};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind, SidebarSide,
    build_sidebar_resize_handle, resolve_sidebar_resize, ui,
};
use eayui_core::{BorderSides, CursorStyle, NodeId, UiArena, text_no_wrap};

impl DocsApp {
    /// Block #25: `sidebar-offcanvas` — Collapses completely to `0px` in `Push` or `Overlay` mode.
    pub(crate) fn render_block_sidebar_offcanvas(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        // Choosing how the drawer opens also opens it.
        if let Some(mode) = asked(arena, 25, 3, 2) {
            put(arena, 25, 1, mode);
            put(arena, 25, 2, 1);
        }
        let page = pick(arena, 25, 0, 5, 0);
        let overlay = pick(arena, 25, 1, 2, 0) == 1;
        let open = pick(arena, 25, 2, 2, 1) == 1;
        let preview_w = self.block_preview_width(arena, 25, max_w);
        let active = page % 5;
        let overlay_mode = overlay || preview_w < 560.0;

        const ITEMS: [(IconKind, &str, &str); 5] = [
            (
                IconKind::LayoutDashboard,
                "Executive Overview",
                "100% canvas focus when rail hides",
            ),
            (
                IconKind::BarChart,
                "Funnel Analytics",
                "Compare cohorts side-by-side without clipping",
            ),
            (
                IconKind::Database,
                "SQL Workbench",
                "Wide result grids automatically expand +244 px",
            ),
            (
                IconKind::Workflow,
                "ETL Pipelines",
                "Inspect DAG stages across full horizontal span",
            ),
            (
                IconKind::Settings,
                "Cluster Config",
                "Zero-layout-shift scrim overlay on tablets",
            ),
        ];

        let rs = resolve_sidebar_resize(
            arena,
            0x5356_4F43_512E,
            244.0,
            190.0,
            340.0,
            SidebarSide::Left,
            None,
        );

        let build_rail =
            |arena: &mut UiArena, w: f32, opacity: f32, floating: bool, show_handle: bool| {
                ui!(arena, t =>
                    Column(
                        w: w,
                        min_w: w,
                        max_w: w,
                        shrink_0,
                        h_full,
                        clip,
                        opacity: opacity,
                        p: 12.0,
                        gap: 3.0,
                        bg: c.surface,
                        if floating {
                            border_sides: BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border_strong),
                        } else {
                            border_sides: BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border),
                        },
                        children: [
                            Row(
                                w_full,
                                items_center,
                                justify_between,
                                px: 8.0,
                                pb: 10.0,
                                children: [
                                    Text("DataForge", color: c.text, size: 13.0, weight: SemiBold),
                                    icon_toggle_btn(
                                        arena,
                                        t,
                                        IconKind::Close,
                                        set(25, 2, usize::from(!open)),
                                    ),
                                ],
                            ),
                            for (i, &(ic, lbl, _)) in ITEMS.iter().enumerate() {
                                let is_act = i == active;
                                let txt = if is_act {
                                    ui!(arena, t =>
                                        Text(lbl, color: c.text, size: 12.0, weight: Medium)
                                    )
                                } else {
                                    ui!(arena, t => Text(lbl, color: c.text_secondary, size: 12.0))
                                };
                                Row(
                                    w_full,
                                    items_center,
                                    gap: 8.0,
                                    px: 9.0,
                                    py: 7.0,
                                    rounded: t.radius.md,
                                    hover_bg: c.hover,
                                    cursor: CursorStyle::Pointer,
                                    on_click: set(25, 0, i),
                                    if is_act { bg: c.elevated, border: (1.0, c.border) },
                                    children: [
                                        Icon(
                                            ic,
                                            size: 13.5,
                                            color: if is_act { c.accent } else { c.text_muted },
                                        ),
                                        text_no_wrap(arena, txt),
                                    ],
                                )
                            }
                            if show_handle {
                                build_sidebar_resize_handle(
                                    arena,
                                    t,
                                    SidebarSide::Left,
                                    eayui_core::Action::from_id(rs.action),
                                    rs.dragging,
                                )
                            }
                        ],
                    )
                )
            };

        let (_, act_name, act_desc) = ITEMS[active];

        let main_col = ui!(arena, t =>
            Column(
                grow: 1.0,
                min_w: 0.0,
                children: [
                    Row(
                        wrap,
                        w_full,
                        items_center,
                        justify_between,
                        gap: 8.0,
                        px: 16.0,
                        py: 11.0,
                        border_sides: BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border),
                        children: [
                            Row(
                                items_center,
                                gap: 8.0,
                                children: [
                                    icon_toggle_btn(
                                        arena,
                                        t,
                                        IconKind::PanelLeft,
                                        set(25, 2, usize::from(!open)),
                                    ),
                                    Text(act_name, color: c.text, size: 13.5, weight: SemiBold),
                                    Badge(
                                        if open { "Visible" } else { "+244px Reclaimed" },
                                        tone: if open {
                                            BadgeTone::Neutral
                                        } else {
                                            BadgeTone::Success
                                        },
                                    ),
                                ],
                            ),
                            Row(
                                items_center,
                                gap: 4.0,
                                children: [
                                    pill_btn(arena, t, "Push", !overlay, ask(25, 3, 0)),
                                    pill_btn(arena, t, "Overlay", overlay, ask(25, 3, 1)),
                                ],
                            ),
                        ],
                    ),
                    Column(
                        w_full,
                        grow: 1.0,
                        gap: 14.0,
                        p: 18.0,
                        children: [
                            Text(act_desc, color: c.text_muted, size: 13.0),
                            Row(
                                wrap,
                                w_full,
                                gap: 10.0,
                                children: [
                                    mini_metric(
                                        arena,
                                        t,
                                        "Rail Width",
                                        if open { "244 px" } else { "0 px" },
                                        if overlay_mode {
                                            "Overlay scrim"
                                        } else {
                                            "Push reflow"
                                        },
                                    ),
                                    mini_metric(
                                        arena,
                                        t,
                                        "Workspace Span",
                                        if open && !overlay_mode { "74%" } else { "100%" },
                                        "Full-bleed canvas",
                                    ),
                                    mini_metric(
                                        arena,
                                        t,
                                        "Transition",
                                        "Spring",
                                        "Zero layout jitter",
                                    ),
                                ],
                            ),
                            Row(
                                wrap,
                                items_center,
                                gap: 8.0,
                                children: [
                                    Button(
                                        if open {
                                            "Hide Offcanvas Sidebar"
                                        } else {
                                            "Reveal Offcanvas Sidebar"
                                        },
                                        leading_icon: IconKind::PanelLeft,
                                        variant: ButtonVariant::Primary,
                                        size: ControlSize::Sm,
                                        on_click: set(25, 2, usize::from(!open)),
                                    ),
                                ],
                            ),
                        ],
                    ),
                ],
            )
        );

        let open_t = arena
            .animate_spring(0x5356_4F43_0001, if open { 1.0 } else { 0.0 })
            .clamp(0.0, 1.0);
        let smooth_w = if rs.dragging {
            rs.width
        } else {
            arena.animate_spring(0x5356_4F43_0002, rs.width)
        };

        let shell = if overlay_mode {
            ui!(arena, t =>
                Column(
                    w_full,
                    min_h: 410.0,
                    bg: c.canvas,
                    border: (1.0, c.border),
                    rounded: t.radius.lg,
                    clip,
                    children: [
                        Row(w_full, min_h: 410.0, child: main_col),
                        if open_t > 0.01 {
                            let scrim = ui!(arena, t =>
                                Container(
                                    absolute,
                                    inset_all: 0.0,
                                    z_index: 10,
                                    bg: c.canvas.with_alpha(0.68 * open_t),
                                    cursor: CursorStyle::Pointer,
                                    on_click: set(25, 2, usize::from(!open)),
                                )
                            );
                            let slide_x = -smooth_w * (1.0 - open_t);
                            let drawer = ui!(arena, t =>
                                Container(
                                    absolute,
                                    inset: (Some(0.0), None, Some(0.0), Some(slide_x)),
                                    z_index: 20,
                                    shadow_lg,
                                    child: build_rail(arena, smooth_w, open_t, true, open_t > 0.85),
                                )
                            );
                            scrim,
                            drawer,
                        }
                    ],
                )
            )
        } else {
            let rail_w = smooth_w * open_t;
            ui!(arena, t =>
                Row(
                    w_full,
                    min_h: 410.0,
                    bg: c.canvas,
                    border: (1.0, c.border),
                    rounded: t.radius.lg,
                    clip,
                    children: [
                        if rail_w > 2.0 {
                            build_rail(arena, rail_w, open_t, false, open && open_t > 0.85)
                        }
                        main_col,
                    ],
                )
            )
        };

        self.block_frame(
            arena,
            BlockMeta {
                index: 25,
                slug: "sidebar-offcanvas",
                title: "Offcanvas Collapsible Sidebar",
            },
            order,
            preview_w,
            max_w,
            shell,
        )
    }
}
