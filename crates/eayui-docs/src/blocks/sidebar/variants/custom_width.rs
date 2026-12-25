//! Interactive `Sidebar -> Variants` block #22: `sidebar-custom-width`
//! (Spanbench Settings Console comparing `Narrow`, `Default`, `Wide`, and `Roomy` widths).

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::navbar::{ask, asked, pick, put, set};
use eayui_components::{
    Icon, IconKind, Separator, SidebarSide, build_sidebar_resize_handle, resolve_sidebar_resize, ui,
};
use eayui_core::{BorderSides, CursorStyle, NodeId, UiArena, text_no_wrap};

struct WidthPreset {
    name: &'static str,
    rem: &'static str,
    px: f32,
    cut_count: usize,
}

const CW_PRESETS: [WidthPreset; 4] = [
    WidthPreset {
        name: "Narrow",
        rem: "14rem",
        px: 224.0,
        cut_count: 6,
    },
    WidthPreset {
        name: "Default",
        rem: "16rem",
        px: 256.0,
        cut_count: 4,
    },
    WidthPreset {
        name: "Wide",
        rem: "19rem",
        px: 304.0,
        cut_count: 0,
    },
    WidthPreset {
        name: "Roomy",
        rem: "22rem",
        px: 352.0,
        cut_count: 0,
    },
];

const CW_NAV: [(usize, IconKind, &str, &str); 10] = [
    (
        0,
        IconKind::Settings,
        "General",
        "The project's name, its region and who is told when a deploy fails.",
    ),
    (
        0,
        IconKind::Globe,
        "Domains and certificates",
        "Custom domains, apex redirects, and automated TLS certificate renewals.",
    ),
    (
        0,
        IconKind::KeyRound,
        "Environment variables and secrets",
        "Encrypted runtime secrets scoped per preview, staging, and production branch.",
    ),
    (
        0,
        IconKind::Hammer,
        "Build cache and deployment hooks",
        "Incremental Cargo artifact caching, WASM opt passes, and deploy webhooks.",
    ),
    (
        0,
        IconKind::Workflow,
        "Webhook configuration and signing",
        "Outbound event endpoints, HMAC signing secrets, and automatic retry backoff.",
    ),
    (
        1,
        IconKind::CreditCard,
        "Billing and subscription",
        "Seat allocation, invoice history, spending caps, and payment methods.",
    ),
    (
        1,
        IconKind::Group,
        "Team members and permissions",
        "Role-based access control, pending invites, and workspace ownership.",
    ),
    (
        1,
        IconKind::ShieldCheck,
        "Single sign-on and directory sync",
        "SAML 2.0 identity providers, SCIM group provisioning, and enforced MFA.",
    ),
    (
        1,
        IconKind::ScrollText,
        "Log retention and audit trail",
        "Immutable security logs, export streams, and compliance retention windows.",
    ),
    (
        1,
        IconKind::Bell,
        "Notifications",
        "Deploy alerts, incident escalation channels, and weekly digest rules.",
    ),
];

fn truncate_label(label: &str, max_chars: usize) -> String {
    if label.chars().count() <= max_chars {
        label.to_string()
    } else {
        let take = max_chars.saturating_sub(1);
        let mut s: String = label.chars().take(take).collect();
        s.push('…');
        s
    }
}

impl DocsApp {
    /// Block #22: `sidebar-custom-width` — Spanbench Settings Console comparing
    /// `Narrow (224px)`, `Default (256px)`, `Wide (304px)`, and `Roomy (352px)`.
    pub(crate) fn render_block_sidebar_custom_width(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        // Choosing a width also opens a collapsed sidebar.
        if let Some(width) = asked(arena, 22, 3, 4) {
            put(arena, 22, 0, width);
            put(arena, 22, 2, 0);
        }
        let width_at = pick(arena, 22, 0, 4, 1);
        let page = pick(arena, 22, 1, 10, 0);
        let collapsed = pick(arena, 22, 2, 2, 0) == 1;
        let preview_w = self.block_preview_width(arena, 22, max_w);
        let compact = preview_w < 640.0;
        let preset_idx = width_at % CW_PRESETS.len();
        let preset = &CW_PRESETS[preset_idx];
        let active_item = page % CW_NAV.len();
        let (_, _, active_title, active_desc) = CW_NAV[active_item];

        let pref_w = if compact {
            preset.px.min(200.0)
        } else {
            preset.px
        };
        let rs = resolve_sidebar_resize(
            arena,
            0x5356_4357_512E,
            pref_w,
            180.0,
            if compact { 240.0 } else { 380.0 },
            SidebarSide::Left,
            None,
        );
        let open_t = arena
            .animate_spring(0x5356_4357_0002, if collapsed { 0.0 } else { 1.0 })
            .clamp(0.0, 1.0);
        let smooth_w = if rs.dragging {
            rs.width
        } else {
            arena.animate_spring(0x5356_4357_0001, rs.width)
        };
        let rail_w = smooth_w * open_t;
        let dyn_max_chars = ((smooth_w - 72.0) / 7.2).max(12.0) as usize;
        let dyn_cut_count = CW_NAV
            .iter()
            .filter(|(_, _, lbl, _)| lbl.chars().count() > dyn_max_chars)
            .count();

        let status_line = if collapsed {
            "Rail collapsed: 0 px — click the panel icon or any width preset to restore."
                .to_string()
        } else {
            let rem_val = smooth_w / 16.0;
            let dragged = (rs.width - pref_w).abs() > 2.0;
            if dragged {
                format!(
                    "Custom dragged {:.0} px ({rem_val:.1}rem): {dyn_cut_count} of 10 labels cut — drag edge or pick a preset.",
                    smooth_w
                )
            } else {
                format!(
                    "{} {} ({:.0} px): {} of 10 labels cut — drag right edge to resize freely.",
                    preset.name, preset.rem, smooth_w, preset.cut_count
                )
            }
        };

        let shell = ui!(arena, t =>
            Row(
                w_full,
                min_h: 520.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                clip,
                children: [
                    if rail_w > 2.0 {
                        let build_group = |arena: &mut UiArena, group_id: usize, heading: &str| {
                            let mut rows = vec![ui!(arena, t =>
                                Container(
                                    px: 8.0,
                                    pt: 8.0,
                                    pb: 4.0,
                                    child: Text(
                                        heading,
                                        color: c.text_muted,
                                        size: 11.0,
                                        weight: Medium,
                                    ),
                                )
                            )];
                            for (i, &(gid, ic, label, _)) in CW_NAV.iter().enumerate() {
                                if gid != group_id {
                                    continue;
                                }
                                let is_act = i == active_item;
                                let shown = truncate_label(label, dyn_max_chars);
                                let lbl_node = if is_act {
                                    ui!(arena, t =>
                                        Text(shown, color: c.text, size: 12.0, weight: Medium)
                                    )
                                } else {
                                    ui!(arena, t =>
                                        Text(shown, color: c.text_secondary, size: 12.0)
                                    )
                                };
                                rows.push(ui!(arena, t =>
                                    Row(
                                        w_full,
                                        items_center,
                                        gap: 8.0,
                                        px: 8.0,
                                        py: 6.5,
                                        rounded: t.radius.md,
                                        hover_bg: c.elevated,
                                        cursor: CursorStyle::Pointer,
                                        on_click: set(22, 1, i),
                                        if is_act { bg: c.elevated },
                                        children: [
                                            Icon(
                                                ic,
                                                size: 13.5,
                                                color: if is_act { c.text } else { c.text_muted },
                                            ),
                                            Row(
                                                grow: 1.0,
                                                min_w: 0.0,
                                                clip,
                                                child: text_no_wrap(arena, lbl_node),
                                            ),
                                        ],
                                    )
                                ));
                            }
                            ui!(arena, t => Column(w_full, gap: 1.5, children: [..rows]))
                        };
                        let rail = ui!(arena, t =>
                            Column(
                                w: rail_w,
                                min_w: rail_w,
                                max_w: rail_w,
                                shrink_0,
                                clip,
                                opacity: open_t,
                                p: 12.0,
                                justify_between,
                                bg: c.surface,
                                border_sides: BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border),
                                children: [
                                    Column(
                                        w_full,
                                        gap: 4.0,
                                        children: [
                                            Row(
                                                w_full,
                                                items_center,
                                                gap: 9.0,
                                                px: 6.0,
                                                pb: 10.0,
                                                children: [
                                                    Row(
                                                        w: 28.0,
                                                        h: 28.0,
                                                        shrink_0,
                                                        items_center,
                                                        justify_center,
                                                        rounded: t.radius.md,
                                                        bg: c.text,
                                                        child: Icon(
                                                            IconKind::Sliders,
                                                            size: 14.0,
                                                            color: c.canvas,
                                                        ),
                                                    ),
                                                    Column(
                                                        min_w: 0.0,
                                                        children: [
                                                            Text(
                                                                "Spanbench",
                                                                color: c.text,
                                                                size: 12.5,
                                                                weight: SemiBold,
                                                            ),
                                                            Text(
                                                                "Settings console",
                                                                color: c.text_muted,
                                                                size: 10.5,
                                                            ),
                                                        ],
                                                    ),
                                                ],
                                            ),
                                            build_group(arena, 0, "Project"),
                                            build_group(arena, 1, "Account"),
                                        ],
                                    ),
                                    Row(
                                        w_full,
                                        items_center,
                                        gap: 8.0,
                                        px: 6.0,
                                        pt: 12.0,
                                        children: [
                                            Row(
                                                w: 28.0,
                                                h: 28.0,
                                                shrink_0,
                                                items_center,
                                                justify_center,
                                                rounded: t.radius.full,
                                                bg: c.elevated,
                                                border: (1.0, c.border),
                                                child: Text(
                                                    "TD",
                                                    color: c.text,
                                                    size: 10.5,
                                                    weight: Medium,
                                                ),
                                            ),
                                            Column(
                                                min_w: 0.0,
                                                clip,
                                                children: [
                                                    Text(
                                                        "Tamsin Dray",
                                                        color: c.text,
                                                        size: 12.0,
                                                        weight: Medium,
                                                    ),
                                                    Text(
                                                        "tamsin@spanbench.example",
                                                        color: c.text_muted,
                                                        size: 10.5,
                                                    ),
                                                ],
                                            ),
                                        ],
                                    ),
                                    if !collapsed && open_t > 0.85 {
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
                        );
                        rail
                    }
                    Column(
                        grow: 1.0,
                        min_w: 0.0,
                        justify_between,
                        children: [
                            Column(
                                w_full,
                                children: [
                                    Row(
                                        wrap,
                                        w_full,
                                        items_center,
                                        justify_between,
                                        gap: 10.0,
                                        px: 16.0,
                                        py: 11.0,
                                        border_sides: BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border),
                                        children: [
                                            Row(
                                                items_center,
                                                gap: 8.0,
                                                children: [
                                                    Row(
                                                        w: 26.0,
                                                        h: 26.0,
                                                        shrink_0,
                                                        items_center,
                                                        justify_center,
                                                        rounded: t.radius.sm,
                                                        hover_bg: c.elevated,
                                                        cursor: CursorStyle::Pointer,
                                                        on_click: set(22, 2, usize::from(!collapsed)),
                                                        child: Icon(
                                                            IconKind::PanelLeft,
                                                            size: 14.0,
                                                            color: c.text_muted,
                                                        ),
                                                    ),
                                                    Separator::vertical().length(14.0),
                                                    Text(
                                                        active_title,
                                                        color: c.text,
                                                        size: 13.0,
                                                        weight: SemiBold,
                                                    ),
                                                ],
                                            ),
                                            Row(
                                                wrap,
                                                items_center,
                                                gap: 4.0,
                                                children: [
                                                    for (i, p) in CW_PRESETS.iter().enumerate() {
                                                        let act = i == preset_idx && !collapsed;
                                                        Row(
                                                            items_center,
                                                            px: 10.0,
                                                            py: 5.0,
                                                            rounded: t.radius.sm,
                                                            hover_bg: c.elevated,
                                                            cursor: CursorStyle::Pointer,
                                                            on_click: ask(22, 3, i),
                                                            if act {
                                                                bg: c.elevated,
                                                                border: (1.0, c.border),
                                                            },
                                                            child: Text(
                                                                p.name,
                                                                color: if act { c.text } else { c.text_muted },
                                                                size: 12.0,
                                                                weight: Medium,
                                                                no_wrap,
                                                            ),
                                                        )
                                                    }
                                                ],
                                            ),
                                        ],
                                    ),
                                    Column(
                                        w_full,
                                        grow: 1.0,
                                        gap: 14.0,
                                        p: 20.0,
                                        children: [
                                            Text(
                                                active_desc,
                                                color: c.text,
                                                size: 12.5,
                                                weight: Medium,
                                            ),
                                            Column(
                                                w_full,
                                                gap: 8.0,
                                                children: [
                                                    Text(
                                                        "Labels cut at each width",
                                                        color: c.text,
                                                        size: 12.5,
                                                        weight: SemiBold,
                                                    ),
                                                    Column(
                                                        w_full,
                                                        max_w: 380.0,
                                                        rounded: t.radius.md,
                                                        bg: c.surface.with_alpha(0.55),
                                                        border: (1.0, c.border),
                                                        clip,
                                                        children: [
                                                            for (i, p) in CW_PRESETS.iter().enumerate() {
                                                                let is_cur = i == preset_idx;
                                                                let left_txt = format!(
                                                                    "{}, {} ({:.0} px)",
                                                                    p.name, p.rem, p.px
                                                                );
                                                                let right_txt =
                                                                    format!("{} of 10", p.cut_count);
                                                                let l_node = if is_cur {
                                                                    ui!(arena, t =>
                                                                        Text(
                                                                            left_txt,
                                                                            color: c.text,
                                                                            size: 12.0,
                                                                            weight: SemiBold,
                                                                        )
                                                                    )
                                                                } else {
                                                                    ui!(arena, t =>
                                                                        Text(
                                                                            left_txt,
                                                                            color: c.text_secondary,
                                                                            size: 12.0,
                                                                        )
                                                                    )
                                                                };
                                                                Row(
                                                                    w_full,
                                                                    items_center,
                                                                    justify_between,
                                                                    gap: 10.0,
                                                                    px: 12.0,
                                                                    py: 9.5,
                                                                    hover_bg: c.elevated,
                                                                    cursor: CursorStyle::Pointer,
                                                                    on_click: ask(22, 3, i),
                                                                    if is_cur {
                                                                        bg: c.elevated.with_alpha(0.75),
                                                                    },
                                                                    if i + 1 < CW_PRESETS.len() {
                                                                        border_sides: BorderSides::only(
                                                                            0.0, 0.0, 1.0, 0.0, c.border,
                                                                        ),
                                                                    },
                                                                    children: [
                                                                        text_no_wrap(arena, l_node),
                                                                        Text(
                                                                            right_txt,
                                                                            color: if p.cut_count == 0 {
                                                                                c.success
                                                                            } else if is_cur {
                                                                                c.text
                                                                            } else {
                                                                                c.text_muted
                                                                            },
                                                                            size: 11.5,
                                                                            family: Mono,
                                                                            no_wrap,
                                                                        ),
                                                                    ],
                                                                )
                                                            }
                                                        ],
                                                    ),
                                                    Container(
                                                        max_w: 380.0,
                                                        child: Text(
                                                            "A label is cut when it is wider than the rail leaves for it. A compact viewport transitions to an 18rem slide-over drawer below 768 px.",
                                                            color: c.text_muted,
                                                            size: 11.5,
                                                        ),
                                                    ),
                                                ],
                                            ),
                                        ],
                                    ),
                                ],
                            ),
                            Row(
                                w_full,
                                items_center,
                                px: 16.0,
                                py: 10.0,
                                border_sides: BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border),
                                child: Text(
                                    status_line,
                                    color: c.text_muted,
                                    size: 11.0,
                                    family: Mono,
                                ),
                            ),
                        ],
                    ),
                ],
            )
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 22,
                slug: "sidebar-custom-width",
                title: "Custom Width Sidebar",
            },
            order,
            preview_w,
            max_w,
            shell,
        )
    }
}
