//! Pricing & Billing showcase blocks #49–#50:
//! - `Pricing`: `pricing-comparison` (#49)
//! - `Billing`: `billing-usage` (#50)

use super::{act_toggle, is_on, sc_bar_spring, sc_pill};
use crate::DocsApp;
use eayui_components::{Badge, BadgeTone, Button, ButtonVariant, ControlSize, ui};
use eayui_core::{BorderSides, NodeId, UiArena};

impl DocsApp {
    /// #49 `pricing-comparison` — Tier feature comparison matrix with Monthly/Annual toggle.
    pub(super) fn render_sc_pricing_comparison(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 49, max_w);
        let annual = is_on(arena, 49, 0);

        let pro_val = arena.animate_spring(0x5C49_0001, if annual { 39.0 } else { 49.0 });
        let ent_val = arena.animate_spring(0x5C49_0002, if annual { 149.0 } else { 189.0 });
        let pro_price = format!("${:.0}/mo", pro_val.round());
        let ent_price = format!("${:.0}/mo", ent_val.round());

        let body = ui!(arena, t =>
            Column(
                w_full,
                gap: 14.0,
                p: 20.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                children: [
                    Row(
                        wrap,
                        w_full,
                        justify_between,
                        items_center,
                        gap: 8.0,
                        children: [
                            Text(
                                "Compare Plans & Capabilities",
                                color: c.text,
                                size: 16.0,
                                weight: SemiBold,
                            ),
                            sc_pill(
                                arena,
                                t,
                                if annual {
                                    "Annual Billing (-20%)"
                                } else {
                                    "Monthly Billing"
                                },
                                annual,
                                act_toggle(49, 0),
                            ),
                        ],
                    ),
                    Column(
                        w_full,
                        rounded: t.radius.md,
                        bg: c.surface,
                        border: (1.0, c.border),
                        children: [
                            Row(
                                w_full,
                                px: 12.0,
                                py: 11.0,
                                bg: c.elevated,
                                children: [
                                    Row(
                                        grow: 1.8,
                                        basis: 0.0,
                                        child: Text(
                                            "Capability",
                                            color: c.text,
                                            size: 12.0,
                                            weight: SemiBold,
                                        ),
                                    ),
                                    Row(
                                        grow: 1.0,
                                        basis: 0.0,
                                        child: Text(
                                            "OSS · $0",
                                            color: c.text,
                                            size: 12.0,
                                            weight: SemiBold,
                                        ),
                                    ),
                                    Row(
                                        grow: 1.0,
                                        basis: 0.0,
                                        child: Text(
                                            format!("Pro · {pro_price}"),
                                            color: c.accent,
                                            size: 12.0,
                                            weight: SemiBold,
                                        ),
                                    ),
                                    Row(
                                        grow: 1.0,
                                        basis: 0.0,
                                        child: Text(
                                            format!("Scale · {ent_price}"),
                                            color: c.text,
                                            size: 12.0,
                                            weight: SemiBold,
                                        ),
                                    ),
                                ],
                            ),
                            Column(
                                w_full,
                                children: [
                                    for &(feat, s, p, e) in [
                                        (
                                            "Every core GPU component",
                                            "Included",
                                            "Included",
                                            "Included",
                                        ),
                                        (
                                            "63 Production /blocks",
                                            "12 Free",
                                            "All 63",
                                            "All + Custom",
                                        ),
                                        (
                                            "Liquid Glass Optical Shaders",
                                            "Basic",
                                            "Full Studio",
                                            "Custom WGSL",
                                        ),
                                        (
                                            "Commercial Team Seats",
                                            "1 Seat",
                                            "Up to 10",
                                            "Unlimited",
                                        ),
                                        (
                                            "Dedicated Slack & SLA",
                                            "Community",
                                            "48h Email",
                                            "4h Priority",
                                        ),
                                    ]
                                    .iter() {
                                        Row(
                                            w_full,
                                            items_center,
                                            py: 9.0,
                                            px: 12.0,
                                            border_sides: BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border),
                                            children: [
                                                Row(
                                                    grow: 1.8,
                                                    basis: 0.0,
                                                    child: Text(
                                                        feat,
                                                        color: c.text,
                                                        size: 12.0,
                                                        weight: Medium,
                                                    ),
                                                ),
                                                Row(
                                                    grow: 1.0,
                                                    basis: 0.0,
                                                    child: Text(s, color: c.text_muted, size: 11.5),
                                                ),
                                                Row(
                                                    grow: 1.0,
                                                    basis: 0.0,
                                                    child: Text(
                                                        p,
                                                        color: c.accent,
                                                        size: 11.5,
                                                        weight: SemiBold,
                                                    ),
                                                ),
                                                Row(
                                                    grow: 1.0,
                                                    basis: 0.0,
                                                    child: Text(
                                                        e,
                                                        color: c.text_secondary,
                                                        size: 11.5,
                                                    ),
                                                ),
                                            ],
                                        )
                                    }
                                ],
                            ),
                        ],
                    ),
                ],
            )
        );

        self.sc_wrap(
            arena,
            49,
            "pricing-comparison",
            "Feature Comparison Pricing",
            order,
            preview_w,
            max_w,
            body,
        )
    }

    /// #50 `billing-usage` — Metered usage breakdown, quota bars & invoice history.
    pub(super) fn render_sc_billing_usage(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 50, max_w);
        let auto_topup = is_on(arena, 50, 0);

        let body = ui!(arena, t =>
            Column(
                w_full,
                gap: 14.0,
                p: 20.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                children: [
                    Row(
                        wrap,
                        w_full,
                        justify_between,
                        items_center,
                        gap: 8.0,
                        children: [
                            Column(
                                gap: 2.0,
                                children: [
                                    Text(
                                        "Scale Plan · Cycle ends Dec 31",
                                        color: c.text,
                                        size: 16.0,
                                        weight: SemiBold,
                                    ),
                                    Text(
                                        "Visa ending in 4242 · Next invoice estimated $149.00",
                                        color: c.text_muted,
                                        size: 11.5,
                                    ),
                                ],
                            ),
                            Button(
                                if auto_topup { "Auto-Scale: On" } else { "Auto-Scale: Off" },
                                variant: if auto_topup {
                                    ButtonVariant::Primary
                                } else {
                                    ButtonVariant::Outline
                                },
                                size: ControlSize::Sm,
                                on_click: act_toggle(50, 0),
                            ),
                        ],
                    ),
                    Row(
                        wrap,
                        w_full,
                        gap: 10.0,
                        children: [
                            for (i, &(name, val, pct)) in [
                                (
                                    "Edge WASM Bandwidth",
                                    if auto_topup {
                                        "642 GB / 2 TB"
                                    } else {
                                        "642 GB / 1 TB"
                                    },
                                    if auto_topup { 0.32 } else { 0.64 },
                                ),
                                (
                                    "Build Runner Minutes",
                                    if auto_topup {
                                        "1,840 / 5,000 min"
                                    } else {
                                        "1,840 / 2,500 min"
                                    },
                                    if auto_topup { 0.37 } else { 0.74 },
                                ),
                                ("Team Collaborators", "7 / 10 seats", 0.70),
                            ]
                            .iter()
                            .enumerate() {
                                Column(
                                    grow: 1.0,
                                    basis: 0.0,
                                    min_w: 165.0,
                                    gap: 6.0,
                                    p: 14.0,
                                    rounded: t.radius.md,
                                    bg: c.surface,
                                    border: (1.0, c.border),
                                    children: [
                                        Text(name, color: c.text_muted, size: 11.0),
                                        Text(val, color: c.text, size: 14.0, weight: SemiBold),
                                        sc_bar_spring(arena, t, 0x5C50_0000 ^ (i as u64), 6.0, pct),
                                    ],
                                )
                            }
                        ],
                    ),
                    Column(
                        w_full,
                        gap: 6.0,
                        children: [
                            for &(id, date, amt, status) in [
                                ("INV-2026-12", "Dec 01, 2026", "$149.00", "Paid"),
                                ("INV-2026-11", "Nov 01, 2026", "$149.00", "Paid"),
                                ("INV-2026-10", "Oct 01, 2026", "$129.00", "Paid"),
                            ]
                            .iter() {
                                Row(
                                    w_full,
                                    items_center,
                                    justify_between,
                                    px: 12.0,
                                    py: 8.5,
                                    rounded: t.radius.md,
                                    bg: c.surface,
                                    border: (1.0, c.border),
                                    children: [
                                        Row(
                                            items_center,
                                            gap: 10.0,
                                            children: [
                                                Text(id, color: c.text, size: 11.5, family: Mono),
                                                Text(date, color: c.text_muted, size: 11.5),
                                            ],
                                        ),
                                        Row(
                                            items_center,
                                            gap: 10.0,
                                            children: [
                                                Text(
                                                    amt,
                                                    color: c.text,
                                                    size: 12.0,
                                                    weight: SemiBold,
                                                ),
                                                Badge(status, tone: BadgeTone::Success),
                                            ],
                                        ),
                                    ],
                                )
                            }
                        ],
                    ),
                ],
            )
        );

        self.sc_wrap(
            arena,
            50,
            "billing-usage",
            "Metered Billing & Invoices",
            order,
            preview_w,
            max_w,
            body,
        )
    }
}
