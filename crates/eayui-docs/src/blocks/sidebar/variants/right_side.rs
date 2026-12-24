//! Block #26 (`sidebar-right`): Right-anchored collapsible inspector & navigation sidebar
//! supporting `Bordered` or `Floating` dock styles synced with the primary left canvas.

use super::{icon_toggle_btn, mini_metric, pill_btn};
use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::navbar::{ask, asked, pick, put, set};
use eayui_components::{
    Badge, BadgeTone, Icon, IconKind, SidebarSide, build_sidebar_resize_handle,
    resolve_sidebar_resize, ui,
};
use eayui_core::{BorderSides, CursorStyle, NodeId, UiArena, text_no_wrap};

impl DocsApp {
    /// Block #26: `sidebar-right` — Right-anchored collapsible inspector & nav sidebar.
    pub(crate) fn render_block_sidebar_right(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        // Choosing how the panel looks also opens it.
        if let Some(style) = asked(arena, 26, 3, 2) {
            put(arena, 26, 1, style);
            put(arena, 26, 2, 1);
        }
        let panel = pick(arena, 26, 0, 5, 0);
        let floating = pick(arena, 26, 1, 2, 0) == 1;
        let open = pick(arena, 26, 2, 2, 1) == 1;
        let preview_w = self.block_preview_width(arena, 26, max_w);
        let active = panel % 5;

        const PANELS: [(IconKind, &str, &str, &str); 5] = [
            (
                IconKind::FileText,
                "Outline",
                "4 sections",
                "Jump directly to headings, hero frames, and export anchors.",
            ),
            (
                IconKind::Sliders,
                "Properties",
                "Tokenized",
                "Inspect width, corner radius, shadow blur, and Liquid Glass refraction.",
            ),
            (
                IconKind::Activity,
                "Activity",
                "6 events",
                "Track recent layout edits, theme swaps, and published builds.",
            ),
            (
                IconKind::MessageCircle,
                "Comments",
                "2 threads",
                "Inline reviewer notes anchored to the active design frame.",
            ),
            (
                IconKind::Download,
                "Export",
                "Rust / WASM",
                "Generate production ui! macro code or release WebAssembly bundles.",
            ),
        ];

        let (_, act_lbl, act_tag, act_desc) = PANELS[active];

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
                                    Text(
                                        "Design Canvas",
                                        color: c.text,
                                        size: 13.5,
                                        weight: SemiBold,
                                    ),
                                    Badge("side=\"right\"", tone: BadgeTone::Accent),
                                ],
                            ),
                            Row(
                                items_center,
                                gap: 6.0,
                                children: [
                                    pill_btn(arena, t, "Bordered", !floating, ask(26, 3, 0)),
                                    pill_btn(arena, t, "Floating", floating, ask(26, 3, 1)),
                                    icon_toggle_btn(
                                        arena,
                                        t,
                                        IconKind::PanelRight,
                                        set(26, 2, usize::from(!open)),
                                    ),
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
                            Column(
                                w_full,
                                gap: 8.0,
                                p: 16.0,
                                rounded: t.radius.lg,
                                bg: c.surface,
                                border: (1.0, c.border),
                                children: [
                                    Row(
                                        w_full,
                                        items_center,
                                        justify_between,
                                        children: [
                                            Text(
                                                format!("Inspector: {act_lbl}"),
                                                color: c.text,
                                                size: 14.0,
                                                weight: SemiBold,
                                            ),
                                            Badge(act_tag, tone: BadgeTone::Neutral),
                                        ],
                                    ),
                                    Text(act_desc, color: c.text_muted, size: 12.5),
                                ],
                            ),
                            Row(
                                wrap,
                                w_full,
                                gap: 10.0,
                                children: [
                                    mini_metric(arena, t, "Dock Edge", "Right", "Trailing column"),
                                    mini_metric(
                                        arena,
                                        t,
                                        "Dock Style",
                                        if floating { "Floating" } else { "Bordered" },
                                        if open { "248 px open" } else { "Collapsed" },
                                    ),
                                ],
                            ),
                        ],
                    ),
                ],
            )
        );

        let rs = resolve_sidebar_resize(
            arena,
            0x5356_5254_512E,
            248.0,
            190.0,
            340.0,
            SidebarSide::Right,
            None,
        );
        let is_open = open && preview_w >= 540.0;
        let open_t = arena
            .animate_spring(0x5356_5254_0001, if is_open { 1.0 } else { 0.0 })
            .clamp(0.0, 1.0);
        let smooth_w = if rs.dragging {
            rs.width
        } else {
            arena.animate_spring(0x5356_5254_0002, rs.width)
        };
        let right_w = smooth_w * open_t;

        let mut cols = vec![main_col];
        if right_w > 2.0 {
            let mut r_kids = vec![ui!(arena, t =>
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    px: 8.0,
                    pb: 8.0,
                    children: [
                        Text("Inspector Rail", color: c.text, size: 12.5, weight: SemiBold),
                        Text(
                            format!("{:.0}px", smooth_w),
                            color: c.text_muted,
                            size: 10.0,
                            family: Mono,
                        ),
                    ],
                )
            )];
            for (i, &(ic, lbl, tag, _)) in PANELS.iter().enumerate() {
                let is_act = i == active;
                let txt = if is_act {
                    ui!(arena, t => Text(lbl, color: c.text, size: 12.0, weight: Medium))
                } else {
                    ui!(arena, t => Text(lbl, color: c.text_secondary, size: 12.0))
                };
                r_kids.push(ui!(arena, t =>
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        gap: 6.0,
                        px: 9.0,
                        py: 7.0,
                        rounded: t.radius.md,
                        hover_bg: c.hover,
                        cursor: CursorStyle::Pointer,
                        on_click: set(26, 0, i),
                        if is_act { bg: c.elevated, border: (1.0, c.border) },
                        children: [
                            Row(
                                items_center,
                                gap: 8.0,
                                children: [
                                    Icon(
                                        ic,
                                        size: 13.5,
                                        color: if is_act { c.accent } else { c.text_muted },
                                    ),
                                    text_no_wrap(arena, txt),
                                ],
                            ),
                            Text(tag, color: c.text_muted, size: 10.0, family: Mono),
                        ],
                    )
                ));
            }
            if is_open && open_t > 0.85 {
                r_kids.push(build_sidebar_resize_handle(
                    arena,
                    t,
                    SidebarSide::Right,
                    eayui_core::Action::from_id(rs.action),
                    rs.dragging,
                ));
            }

            let right_rail = if floating {
                ui!(arena, t =>
                    Column(
                        w: right_w,
                        min_w: right_w,
                        max_w: right_w,
                        shrink_0,
                        clip,
                        opacity: open_t,
                        p: 10.0 * open_t,
                        child: Column(
                            w_full,
                            h_full,
                            p: 10.0,
                            gap: 3.0,
                            rounded: 14.0,
                            bg: c.surface,
                            border: (1.0, c.border_strong),
                            children: [..r_kids],
                        ),
                    )
                )
            } else {
                ui!(arena, t =>
                    Column(
                        w: right_w,
                        min_w: right_w,
                        max_w: right_w,
                        shrink_0,
                        clip,
                        opacity: open_t,
                        p: 12.0,
                        gap: 3.0,
                        bg: c.surface,
                        border_sides: BorderSides::only(0.0, 0.0, 0.0, 1.0, c.border),
                        children: [..r_kids],
                    )
                )
            };
            cols.push(right_rail);
        }

        let shell = ui!(arena, t =>
            Row(
                w_full,
                min_h: 410.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                clip,
                children: [..cols],
            )
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 26,
                slug: "sidebar-right",
                title: "Right-Side Inspector Sidebar",
            },
            order,
            preview_w,
            max_w,
            shell,
        )
    }
}
