//! Pricing & Billing showcase blocks #49–#50:
//! - `Pricing`: `pricing-comparison` (#49)
//! - `Billing`: `billing-usage` (#50)

use super::{act_toggle, sc_bar_spring, sc_pill};
use crate::DocsApp;
use eayui_components::{Badge, BadgeTone, Button, ButtonVariant, ControlSize};
use eayui_core::{BorderSides, NodeId, UiArena, div, text, text_medium, text_mono, text_semibold};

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
        let annual = self.blocks.sc.is_on(49, 0);

        let rows: Vec<NodeId> = [
            (
                "Every core GPU component",
                "Included",
                "Included",
                "Included",
            ),
            ("63 Production /blocks", "12 Free", "All 63", "All + Custom"),
            (
                "Liquid Glass Optical Shaders",
                "Basic",
                "Full Studio",
                "Custom WGSL",
            ),
            ("Commercial Team Seats", "1 Seat", "Up to 10", "Unlimited"),
            (
                "Dedicated Slack & SLA",
                "Community",
                "48h Email",
                "4h Priority",
            ),
        ]
        .iter()
        .map(|&(feat, s, p, e)| {
            div()
                .row()
                .w_full()
                .items_center()
                .py(9.0)
                .px(12.0)
                .border_sides(BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border))
                .children([
                    div()
                        .row()
                        .grow(1.8)
                        .basis(0.0)
                        .child(text_medium(arena, feat, c.text, 12.0))
                        .build(arena),
                    div()
                        .row()
                        .grow(1.0)
                        .basis(0.0)
                        .child(text(arena, s, c.text_muted, 11.5))
                        .build(arena),
                    div()
                        .row()
                        .grow(1.0)
                        .basis(0.0)
                        .child(text_semibold(arena, p, c.accent, 11.5))
                        .build(arena),
                    div()
                        .row()
                        .grow(1.0)
                        .basis(0.0)
                        .child(text(arena, e, c.text_secondary, 11.5))
                        .build(arena),
                ])
                .build(arena)
        })
        .collect();

        let pro_val = arena.animate_spring(0x5C49_0001, if annual { 39.0 } else { 49.0 });
        let ent_val = arena.animate_spring(0x5C49_0002, if annual { 149.0 } else { 189.0 });
        let pro_price = format!("${:.0}/mo", pro_val.round());
        let ent_price = format!("${:.0}/mo", ent_val.round());

        let body = div()
            .col()
            .w_full()
            .gap(14.0)
            .p(20.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .gap(8.0)
                    .children([
                        text_semibold(arena, "Compare Plans & Capabilities", c.text, 16.0),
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
                    ])
                    .build(arena),
                div()
                    .col()
                    .w_full()
                    .rounded(t.radius.md)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .children([
                        div()
                            .row()
                            .w_full()
                            .px(12.0)
                            .py(11.0)
                            .bg(c.elevated)
                            .children([
                                div()
                                    .row()
                                    .grow(1.8)
                                    .basis(0.0)
                                    .child(text_semibold(arena, "Capability", c.text, 12.0))
                                    .build(arena),
                                div()
                                    .row()
                                    .grow(1.0)
                                    .basis(0.0)
                                    .child(text_semibold(arena, "OSS · $0", c.text, 12.0))
                                    .build(arena),
                                div()
                                    .row()
                                    .grow(1.0)
                                    .basis(0.0)
                                    .child(text_semibold(
                                        arena,
                                        format!("Pro · {pro_price}"),
                                        c.accent,
                                        12.0,
                                    ))
                                    .build(arena),
                                div()
                                    .row()
                                    .grow(1.0)
                                    .basis(0.0)
                                    .child(text_semibold(
                                        arena,
                                        format!("Scale · {ent_price}"),
                                        c.text,
                                        12.0,
                                    ))
                                    .build(arena),
                            ])
                            .build(arena),
                        div().col().w_full().children(rows).build(arena),
                    ])
                    .build(arena),
            ])
            .build(arena);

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
        let auto_topup = self.blocks.sc.is_on(50, 0);

        let meters: Vec<NodeId> = [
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
        .enumerate()
        .map(|(i, &(name, val, pct))| {
            div()
                .col()
                .grow(1.0)
                .basis(0.0)
                .min_w(165.0)
                .gap(6.0)
                .p(14.0)
                .rounded(t.radius.md)
                .bg(c.surface)
                .border(1.0, c.border)
                .children([
                    text(arena, name, c.text_muted, 11.0),
                    text_semibold(arena, val, c.text, 14.0),
                    sc_bar_spring(arena, t, 0x5C50_0000 ^ (i as u64), 6.0, pct),
                ])
                .build(arena)
        })
        .collect();

        let invoices: Vec<NodeId> = [
            ("INV-2026-12", "Dec 01, 2026", "$149.00", "Paid"),
            ("INV-2026-11", "Nov 01, 2026", "$149.00", "Paid"),
            ("INV-2026-10", "Oct 01, 2026", "$129.00", "Paid"),
        ]
        .iter()
        .map(|&(id, date, amt, status)| {
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .px(12.0)
                .py(8.5)
                .rounded(t.radius.md)
                .bg(c.surface)
                .border(1.0, c.border)
                .children([
                    div()
                        .row()
                        .items_center()
                        .gap(10.0)
                        .children([
                            text_mono(arena, id, c.text, 11.5),
                            text(arena, date, c.text_muted, 11.5),
                        ])
                        .build(arena),
                    div()
                        .row()
                        .items_center()
                        .gap(10.0)
                        .children([
                            text_semibold(arena, amt, c.text, 12.0),
                            Badge::new(status).tone(BadgeTone::Success).build(arena, t),
                        ])
                        .build(arena),
                ])
                .build(arena)
        })
        .collect();

        let body = div()
            .col()
            .w_full()
            .gap(14.0)
            .p(20.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .gap(8.0)
                    .children([
                        div()
                            .col()
                            .gap(2.0)
                            .children([
                                text_semibold(
                                    arena,
                                    "Scale Plan · Cycle ends Dec 31",
                                    c.text,
                                    16.0,
                                ),
                                text(
                                    arena,
                                    "Visa ending in 4242 · Next invoice estimated $149.00",
                                    c.text_muted,
                                    11.5,
                                ),
                            ])
                            .build(arena),
                        Button::new(if auto_topup {
                            "Auto-Scale: On"
                        } else {
                            "Auto-Scale: Off"
                        })
                        .variant(if auto_topup {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Outline
                        })
                        .size(ControlSize::Sm)
                        .on_click(act_toggle(50, 0))
                        .build(arena, t),
                    ])
                    .build(arena),
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .gap(10.0)
                    .children(meters)
                    .build(arena),
                div()
                    .col()
                    .w_full()
                    .gap(6.0)
                    .children(invoices)
                    .build(arena),
            ])
            .build(arena);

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
