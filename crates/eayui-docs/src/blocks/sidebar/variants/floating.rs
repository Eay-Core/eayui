//! Block #23 (`sidebar-floating`): Detached floating rounded card sidebar with
//! configurable elevation (`Subtle`, `Elevated`, `Glass`) and icon-rail collapse.

use super::{icon_toggle_btn, mini_metric, pill_btn};
use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::navbar::{flag, pick, set, toggle};
use eayui_components::{
    Badge, BadgeTone, Icon, IconKind, SidebarSide, build_sidebar_resize_handle,
    resolve_sidebar_resize, ui,
};
use eayui_core::{BorderSides, CursorStyle, LiquidGlass, NodeId, UiArena, text_no_wrap};

impl DocsApp {
    /// Block #23: `sidebar-floating` — Detached floating rounded card sidebar.
    pub(crate) fn render_block_sidebar_floating(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let preview_w = self.block_preview_width(arena, 23, max_w);
        let collapsed = flag(arena, 23, 1, false) || preview_w < 540.0;
        let active = pick(arena, 23, 0, 6, 0) % 6;
        let elev = pick(arena, 23, 2, 3, 1) % 3;

        const ITEMS: [(IconKind, &str, &str, &str); 6] = [
            (
                IconKind::LayoutDashboard,
                "Overview",
                "99.98%",
                "All edge PoPs healthy across 24 regions.",
            ),
            (
                IconKind::Rocket,
                "Releases",
                "v0.18.0",
                "12 artifacts promoted to production in 42s.",
            ),
            (
                IconKind::Layers,
                "Deployments",
                "18 live",
                "Zero-downtime blue/green rollout active.",
            ),
            (
                IconKind::Activity,
                "Telemetry",
                "0.42 ms",
                "P99 SDF frame time under budget on WebGL2.",
            ),
            (
                IconKind::Group,
                "Team",
                "14 seats",
                "4 engineers online in the current sprint.",
            ),
            (
                IconKind::CreditCard,
                "Billing",
                "$148/mo",
                "Next invoice scheduled for Jan 1, 2027.",
            ),
        ];

        let rs = resolve_sidebar_resize(
            arena,
            0x5356_464C_512E,
            224.0,
            180.0,
            320.0,
            SidebarSide::Left,
            None,
        );
        let expand_t = arena
            .animate_spring(0x5356_464C_0001, if collapsed { 0.0 } else { 1.0 })
            .clamp(0.0, 1.0);
        let smooth_exp_w = if rs.dragging {
            rs.width
        } else {
            arena.animate_spring(0x5356_464C_0002, rs.width)
        };
        let rail_w = 60.0 + (smooth_exp_w - 60.0) * expand_t;
        let label_alpha = ((expand_t - 0.25) / 0.65).clamp(0.0, 1.0);
        let show_labels = label_alpha > 0.02;

        let (_, act_name, act_metric, act_desc) = ITEMS[active];

        let shell = ui!(arena, t =>
            Row(
                w_full,
                min_h: 420.0,
                p: 12.0,
                gap: 14.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                children: [
                    Column(
                        w: rail_w,
                        min_w: rail_w,
                        max_w: rail_w,
                        shrink_0,
                        clip,
                        p: 10.0,
                        gap: 3.0,
                        rounded: 14.0,
                        bg: c.surface,
                        border: (1.0, if elev == 1 { c.border_strong } else { c.border }),
                        if elev == 1 {
                            shadow_lg,
                        } else if elev == 2 { liquid_glass: LiquidGlass::REGULAR },
                        children: [
                            Row(
                                w_full,
                                items_center,
                                justify_between,
                                px: 6.0,
                                pb: 10.0,
                                child: Row(
                                    items_center,
                                    gap: 8.0,
                                    children: [
                                        Icon(IconKind::Sparkles, size: 16.0, color: c.accent),
                                        if show_labels {
                                            Row(
                                                opacity: label_alpha,
                                                child: Text(
                                                    "Orbit Cloud",
                                                    color: c.text,
                                                    size: 13.0,
                                                    weight: SemiBold,
                                                ),
                                            )
                                        }
                                    ],
                                ),
                            ),
                            for (i, &(ic, lbl, _, _)) in ITEMS.iter().enumerate() {
                                let is_act = i == active;
                                Row(
                                    w_full,
                                    items_center,
                                    justify_center,
                                    gap: 9.0,
                                    px: if show_labels { 10.0 * label_alpha } else { 0.0 },
                                    py: 7.5,
                                    rounded: t.radius.md,
                                    hover_bg: c.hover,
                                    cursor: CursorStyle::Pointer,
                                    on_click: set(23, 0, i),
                                    if show_labels { justify_start },
                                    if is_act { bg: c.elevated, border: (1.0, c.border) },
                                    children: [
                                        Icon(
                                            ic,
                                            size: 14.0,
                                            color: if is_act { c.accent } else { c.text_muted },
                                        ),
                                        if show_labels {
                                            let txt = if is_act {
                                                ui!(arena, t =>
                                                    Text(
                                                        lbl,
                                                        color: c.text,
                                                        size: 12.5,
                                                        weight: Medium,
                                                    )
                                                )
                                            } else {
                                                ui!(arena, t =>
                                                    Text(lbl, color: c.text_secondary, size: 12.5)
                                                )
                                            };
                                            Row(
                                                opacity: label_alpha,
                                                child: text_no_wrap(arena, txt),
                                            )
                                        }
                                    ],
                                )
                            }
                            if !collapsed && expand_t > 0.85 {
                                build_sidebar_resize_handle(
                                    arena,
                                    t,
                                    SidebarSide::Left,
                                    eayui_core::Action::from_id(rs.action),
                                    rs.dragging,
                                )
                            }
                        ],
                    ),
                    Column(
                        grow: 1.0,
                        min_w: 0.0,
                        gap: 14.0,
                        p: 8.0,
                        children: [
                            Row(
                                wrap,
                                w_full,
                                items_center,
                                justify_between,
                                gap: 8.0,
                                pb: 12.0,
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
                                                toggle(23, 1),
                                            ),
                                            Text(
                                                act_name,
                                                color: c.text,
                                                size: 14.0,
                                                weight: SemiBold,
                                            ),
                                            Badge("Floating", tone: BadgeTone::Accent),
                                        ],
                                    ),
                                    Row(
                                        wrap,
                                        gap: 4.0,
                                        children: [
                                            for (i, &lbl) in ["Subtle", "Elevated", "Glass"].iter().enumerate() {
                                                pill_btn(arena, t, lbl, elev == i, set(23, 2, i))
                                            }
                                        ],
                                    ),
                                ],
                            ),
                            Row(
                                wrap,
                                w_full,
                                gap: 10.0,
                                children: [
                                    mini_metric(arena, t, "Active Section", act_metric, act_name),
                                    mini_metric(
                                        arena,
                                        t,
                                        "Outer Gutter",
                                        "12 px",
                                        "Detached from edge",
                                    ),
                                    mini_metric(
                                        arena,
                                        t,
                                        "Elevation",
                                        ["Subtle", "Shadow Lg", "Liquid Glass"][elev],
                                        "GPU SDF pass",
                                    ),
                                ],
                            ),
                            Column(
                                w_full,
                                gap: 6.0,
                                p: 16.0,
                                rounded: t.radius.lg,
                                bg: c.surface.with_alpha(0.6),
                                border: (1.0, c.border),
                                children: [
                                    Text(
                                        format!("{act_name} — Floating Shell"),
                                        color: c.text,
                                        size: 13.5,
                                        weight: SemiBold,
                                    ),
                                    Text(act_desc, color: c.text_muted, size: 12.5),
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
                index: 23,
                slug: "sidebar-floating",
                title: "Floating Sidebar Variant",
            },
            order,
            preview_w,
            max_w,
            shell,
        )
    }
}
