//! Interactive `Sidebar -> Variants` block #22: `sidebar-custom-width`
//! (Spanbench Settings Console comparing `Narrow`, `Default`, `Wide`, and `Roomy` widths).

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use eayui_components::{
    Icon, IconKind, Separator, SidebarSide, build_sidebar_resize_handle, resolve_sidebar_resize,
};
use eayui_core::{
    BorderSides, CursorStyle, NodeId, UiArena, div, text, text_medium, text_mono, text_no_wrap,
    text_semibold,
};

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
        let sv = &self.blocks.sv;
        let preview_w = self.block_preview_width(arena, 22, max_w);
        let compact = preview_w < 640.0;
        let preset_idx = sv.cw_width_idx % CW_PRESETS.len();
        let preset = &CW_PRESETS[preset_idx];
        let active_item = sv.cw_item % CW_NAV.len();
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
            .animate_spring(0x5356_4357_0002, if sv.cw_collapsed { 0.0 } else { 1.0 })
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

        let mut shell_cols: Vec<NodeId> = Vec::with_capacity(2);
        if rail_w > 2.0 {
            let brand_badge = div()
                .row()
                .w(28.0)
                .h(28.0)
                .shrink_0()
                .items_center()
                .justify_center()
                .rounded(t.radius.md)
                .bg(c.text)
                .child(
                    Icon::new(IconKind::Sliders)
                        .size(14.0)
                        .color(c.canvas)
                        .build(arena, t),
                )
                .build(arena);
            let brand_row = div()
                .row()
                .w_full()
                .items_center()
                .gap(9.0)
                .px(6.0)
                .pb(10.0)
                .children([
                    brand_badge,
                    div()
                        .col()
                        .min_w(0.0)
                        .children([
                            text_semibold(arena, "Spanbench", c.text, 12.5),
                            text(arena, "Settings console", c.text_muted, 10.5),
                        ])
                        .build(arena),
                ])
                .build(arena);

            let build_group = |arena: &mut UiArena, group_id: usize, heading: &str| {
                let mut rows = vec![
                    div()
                        .px(8.0)
                        .pt(8.0)
                        .pb(4.0)
                        .child(text_medium(arena, heading, c.text_muted, 11.0))
                        .build(arena),
                ];
                for (i, &(gid, ic, label, _)) in CW_NAV.iter().enumerate() {
                    if gid != group_id {
                        continue;
                    }
                    let is_act = i == active_item;
                    let shown = truncate_label(label, dyn_max_chars);
                    let lbl_node = if is_act {
                        text_medium(arena, shown, c.text, 12.0)
                    } else {
                        text(arena, shown, c.text_secondary, 12.0)
                    };
                    let mut row = div()
                        .row()
                        .w_full()
                        .items_center()
                        .gap(8.0)
                        .px(8.0)
                        .py(6.5)
                        .rounded(t.radius.md)
                        .hover_bg(c.elevated)
                        .cursor(CursorStyle::Pointer)
                        .on_click(crate::Msg::from(
                            crate::block_msg::MiscBlockMsg::SvCwItemBase((i as u64) as usize),
                        ))
                        .children([
                            Icon::new(ic)
                                .size(13.5)
                                .color(if is_act { c.text } else { c.text_muted })
                                .build(arena, t),
                            div()
                                .row()
                                .grow(1.0)
                                .min_w(0.0)
                                .clip()
                                .child(text_no_wrap(arena, lbl_node))
                                .build(arena),
                        ]);
                    if is_act {
                        row = row.bg(c.elevated);
                    }
                    rows.push(row.build(arena));
                }
                div().col().w_full().gap(1.5).children(rows).build(arena)
            };

            let project_grp = build_group(arena, 0, "Project");
            let account_grp = build_group(arena, 1, "Account");

            let avatar = div()
                .row()
                .w(28.0)
                .h(28.0)
                .shrink_0()
                .items_center()
                .justify_center()
                .rounded(t.radius.full)
                .bg(c.elevated)
                .border(1.0, c.border)
                .child(text_medium(arena, "TD", c.text, 10.5))
                .build(arena);
            let footer = div()
                .row()
                .w_full()
                .items_center()
                .gap(8.0)
                .px(6.0)
                .pt(12.0)
                .children([
                    avatar,
                    div()
                        .col()
                        .min_w(0.0)
                        .clip()
                        .children([
                            text_medium(arena, "Tamsin Dray", c.text, 12.0),
                            text(arena, "tamsin@spanbench.example", c.text_muted, 10.5),
                        ])
                        .build(arena),
                ])
                .build(arena);

            let mut rail_kids = vec![
                div()
                    .col()
                    .w_full()
                    .gap(4.0)
                    .children([brand_row, project_grp, account_grp])
                    .build(arena),
                footer,
            ];
            if !sv.cw_collapsed && open_t > 0.85 {
                rail_kids.push(build_sidebar_resize_handle(
                    arena,
                    t,
                    SidebarSide::Left,
                    eayui_core::Action::from_id(rs.action),
                    rs.dragging,
                ));
            }

            let rail = div()
                .col()
                .w(rail_w)
                .min_w(rail_w)
                .max_w(rail_w)
                .shrink_0()
                .clip()
                .opacity(open_t)
                .p(12.0)
                .justify_between()
                .bg(c.surface)
                .border_sides(BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border))
                .children(rail_kids)
                .build(arena);
            shell_cols.push(rail);
        }

        let toggle_ic = div()
            .row()
            .w(26.0)
            .h(26.0)
            .shrink_0()
            .items_center()
            .justify_center()
            .rounded(t.radius.sm)
            .hover_bg(c.elevated)
            .cursor(CursorStyle::Pointer)
            .on_click(crate::Msg::from(
                crate::block_msg::MiscBlockMsg::SvCwCollapse,
            ))
            .child(
                Icon::new(IconKind::PanelLeft)
                    .size(14.0)
                    .color(c.text_muted)
                    .build(arena, t),
            )
            .build(arena);
        let preset_btns: Vec<NodeId> = CW_PRESETS
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let act = i == preset_idx && !sv.cw_collapsed;
                let lbl = text_medium(arena, p.name, if act { c.text } else { c.text_muted }, 12.0);
                let mut btn = div()
                    .row()
                    .items_center()
                    .px(10.0)
                    .py(5.0)
                    .rounded(t.radius.sm)
                    .hover_bg(c.elevated)
                    .cursor(CursorStyle::Pointer)
                    .on_click(crate::Msg::from(
                        crate::block_msg::MiscBlockMsg::SvCwWidthBase((i as u64) as usize),
                    ))
                    .child(text_no_wrap(arena, lbl));
                if act {
                    btn = btn.bg(c.elevated).border(1.0, c.border);
                }
                btn.build(arena)
            })
            .collect();
        let main_hdr = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(10.0)
            .px(16.0)
            .py(11.0)
            .border_sides(BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children([
                        toggle_ic,
                        Separator::vertical().length(14.0).build(arena, t),
                        text_semibold(arena, active_title, c.text, 13.0),
                    ])
                    .build(arena),
                div()
                    .row()
                    .wrap()
                    .items_center()
                    .gap(4.0)
                    .children(preset_btns)
                    .build(arena),
            ])
            .build(arena);

        let mut table_rows: Vec<NodeId> = Vec::with_capacity(CW_PRESETS.len());
        for (i, p) in CW_PRESETS.iter().enumerate() {
            let is_cur = i == preset_idx;
            let left_txt = format!("{}, {} ({:.0} px)", p.name, p.rem, p.px);
            let right_txt = format!("{} of 10", p.cut_count);
            let l_node = if is_cur {
                text_semibold(arena, left_txt, c.text, 12.0)
            } else {
                text(arena, left_txt, c.text_secondary, 12.0)
            };
            let r_node = text_mono(
                arena,
                right_txt,
                if p.cut_count == 0 {
                    c.success
                } else if is_cur {
                    c.text
                } else {
                    c.text_muted
                },
                11.5,
            );
            let mut row = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(10.0)
                .px(12.0)
                .py(9.5)
                .hover_bg(c.elevated)
                .cursor(CursorStyle::Pointer)
                .on_click(crate::Msg::from(
                    crate::block_msg::MiscBlockMsg::SvCwWidthBase((i as u64) as usize),
                ))
                .children([text_no_wrap(arena, l_node), text_no_wrap(arena, r_node)]);
            if is_cur {
                row = row.bg(c.elevated.with_alpha(0.75));
            }
            if i + 1 < CW_PRESETS.len() {
                row = row.border_sides(BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border));
            }
            table_rows.push(row.build(arena));
        }
        let table_card = div()
            .col()
            .w_full()
            .max_w(380.0)
            .rounded(t.radius.md)
            .bg(c.surface.with_alpha(0.55))
            .border(1.0, c.border)
            .clip()
            .children(table_rows)
            .build(arena);

        let body = div()
            .col()
            .w_full()
            .grow(1.0)
            .gap(14.0)
            .p(20.0)
            .children([
                text_medium(arena, active_desc, c.text, 12.5),
                div()
                    .col()
                    .w_full()
                    .gap(8.0)
                    .children([
                        text_semibold(arena, "Labels cut at each width", c.text, 12.5),
                        table_card,
                        div()
                            .max_w(380.0)
                            .child(text(
                                arena,
                                "A label is cut when it is wider than the rail leaves for it. A compact viewport transitions to an 18rem slide-over drawer below 768 px.",
                                c.text_muted,
                                11.5,
                            ))
                            .build(arena),
                    ])
                    .build(arena),
            ])
            .build(arena);

        let status_line = if sv.cw_collapsed {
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
        let main_footer = div()
            .row()
            .w_full()
            .items_center()
            .px(16.0)
            .py(10.0)
            .border_sides(BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border))
            .child(text_mono(arena, status_line, c.text_muted, 11.0))
            .build(arena);

        let main_pane = div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .justify_between()
            .children([
                div().col().w_full().children([main_hdr, body]).build(arena),
                main_footer,
            ])
            .build(arena);
        shell_cols.push(main_pane);

        let shell = div()
            .row()
            .w_full()
            .min_h(520.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .clip()
            .children(shell_cols)
            .build(arena);

        self.block_frame(
            arena,
            BlockMeta {
                index: 22,
                slug: "sidebar-custom-width",
                title: "Custom Width Sidebar",
                description: "Compare Narrow, Default, Wide, and Roomy sidebar widths live with spring-interpolated resize and truncation counts.",
                code: "",
            },
            order,
            preview_w,
            max_w,
            shell,
        )
    }
}
