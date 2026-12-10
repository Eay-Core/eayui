use super::chrome::BlockMeta;
use super::state::*;
use crate::DocsApp;
use eayui_components::{
    Avatar, AvatarStatus, Badge, BadgeTone, Button, ButtonVariant, Calendar, ControlSize, Icon,
    IconKind, LayoutGrid, Separator, Status, StatusKind, Switch, Toast, ToastTone, month_name,
};
use eayui_core::{NodeId, UiArena, div, text, text_bold, text_medium, text_mono, text_semibold};

const TIME_SLOTS: [&str; 5] = [
    "09:00 AM",
    "10:30 AM",
    "01:00 PM",
    "02:30 PM",
    "04:00 PM",
];

impl DocsApp {
    /// Renders `pricing-01`: SaaS Pricing & Billing Matrix with spring-animated
    /// Monthly vs Annual price interpolation and interactive tier selection.
    pub(super) fn render_block_pricing_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let b = &self.blocks;
        let preview_w = self.block_preview_width(arena, 6, max_w);

        let billing_switch = Switch::new(
            if b.pricing_annual {
                "Annual Billing (Save 20%)"
            } else {
                "Monthly Billing"
            },
            b.pricing_annual,
        )
        .size(ControlSize::Sm)
        .on_click(ACT_BLOCKS_PRICING_BILLING)
        .build(arena, t);

        let hdr = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(10.0)
            .children([
                div()
                    .col()
                    .gap(2.0)
                    .children([
                        text_semibold(
                            arena,
                            "Simple, Predictable Pricing",
                            c.text,
                            t.type_scale.heading,
                        ),
                        text(
                            arena,
                            "Toggle annual billing to watch prices interpolate smoothly via spring physics.",
                            c.text_muted,
                            t.type_scale.caption,
                        ),
                    ])
                    .build(arena),
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children([
                        billing_switch,
                        Badge::new("-20%").tone(BadgeTone::Success).build(arena, t),
                    ])
                    .build(arena),
            ])
            .build(arena);

        let tiers: [(&str, f32, f32, &str, bool, &[&str]); 3] = [
            (
                "Starter",
                0.0,
                0.0,
                "For solo Rust builders shipping native desktop or WASM prototypes.",
                false,
                &[
                    "All 82 GPU components",
                    "Dark & Light monochrome presets",
                    "MIT open-source license",
                    "Community GitHub support",
                ],
            ),
            (
                "Pro",
                29.0,
                23.0,
                "For product teams building high-density dashboards and tools.",
                true,
                &[
                    "Everything in Starter",
                    "Interactive Charts + Hover Tooltips",
                    "Custom brand theme token compiler",
                    "Priority engineering Slack channel",
                ],
            ),
            (
                "Enterprise",
                99.0,
                79.0,
                "For organizations deploying mission-critical internal suites.",
                false,
                &[
                    "Unlimited workspace seats",
                    "Custom WGSL shader passes & audit",
                    "Dedicated SLA & architecture reviews",
                    "Private registry & SSO / SOC2 pack",
                ],
            ),
        ];

        let cards: Vec<NodeId> = tiers
            .iter()
            .enumerate()
            .map(|(i, &(name, monthly, annual, desc, popular, feats))| {
                let is_sel = b.pricing_selected_tier == i;
                let target_price = if b.pricing_annual { annual } else { monthly };
                let anim_price = arena
                    .animate_spring(0x5052_4943_0000_0000 ^ (i as u64), target_price)
                    .max(0.0);
                let price_str = if target_price == 0.0 && anim_price < 0.5 {
                    "$0".to_string()
                } else {
                    format!("${:.0}", anim_price.round())
                };

                let mut top_row_items = vec![text_semibold(arena, name, c.text, t.type_scale.label)];
                if popular {
                    top_row_items.push(
                        Badge::new("Most Popular")
                            .tone(BadgeTone::Accent)
                            .build(arena, t),
                    );
                } else if is_sel {
                    top_row_items.push(
                        Badge::new("Active")
                            .tone(BadgeTone::Success)
                            .build(arena, t),
                    );
                }
                let top_row = div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .children(top_row_items)
                    .build(arena);

                let price_row = div()
                    .row()
                    .items_end()
                    .gap(4.0)
                    .children([
                        text_bold(arena, price_str, c.text, 28.0),
                        text(
                            arena,
                            if b.pricing_annual {
                                "/ seat / mo (billed yearly)"
                            } else {
                                "/ seat / mo"
                            },
                            c.text_muted,
                            11.0,
                        ),
                    ])
                    .build(arena);

                let feat_nodes: Vec<NodeId> = feats
                    .iter()
                    .map(|&f| {
                        div()
                            .row()
                            .items_center()
                            .gap(6.0)
                            .children([
                                Icon::new(IconKind::Check)
                                    .size(12.0)
                                    .color(c.accent)
                                    .build(arena, t),
                                text(arena, f, c.text_secondary, 11.5),
                            ])
                            .build(arena)
                    })
                    .collect();

                let cta = Button::new(if is_sel {
                    "Selected Plan"
                } else {
                    "Choose Plan"
                })
                .variant(if is_sel || popular {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Outline
                })
                .size(ControlSize::Sm)
                .full_width(true)
                .on_click(ACT_BLOCKS_PRICING_TIER_BASE + i as u64)
                .build(arena, t);

                div()
                    .col()
                    .w_full()
                    .justify_between()
                    .gap(12.0)
                    .p(18.0)
                    .bg(if is_sel { c.elevated } else { c.surface })
                    .border(
                        if is_sel || popular { 1.5 } else { 1.0 },
                        if is_sel {
                            c.accent
                        } else if popular {
                            c.border_strong
                        } else {
                            c.border
                        },
                    )
                    .rounded(t.radius.lg)
                    .children([
                        div()
                            .col()
                            .gap(8.0)
                            .children([
                                top_row,
                                price_row,
                                text(arena, desc, c.text_muted, 11.5),
                                Separator::horizontal().build(arena, t),
                                div().col().gap(6.0).children(feat_nodes).build(arena),
                            ])
                            .build(arena),
                        cta,
                    ])
                    .build(arena)
            })
            .collect();

        let grid = LayoutGrid::responsive((preview_w - 32.0).max(240.0), 220.0, 3, cards)
            .gap(t.space.md)
            .build(arena, t);

        let sel_name = tiers[b.pricing_selected_tier % 3].0;
        let sel_price = if b.pricing_annual {
            tiers[b.pricing_selected_tier % 3].2
        } else {
            tiers[b.pricing_selected_tier % 3].1
        };
        let summary = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .px(14.0)
            .py(10.0)
            .bg(c.elevated.with_alpha(0.6))
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children([
                text_medium(
                    arena,
                    format!("Selected: {sel_name} Plan"),
                    c.text,
                    t.type_scale.small,
                ),
                text_mono(
                    arena,
                    format!(
                        "${:.0}/mo • {}",
                        sel_price,
                        if b.pricing_annual {
                            "Annual cycle"
                        } else {
                            "Monthly cycle"
                        }
                    ),
                    c.text_muted,
                    11.5,
                ),
            ])
            .build(arena);

        let preview = div()
            .col()
            .w_full()
            .gap(16.0)
            .p(18.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([hdr, grid, summary])
            .build(arena);

        self.block_frame(
            arena,
            BlockMeta {
                index: 6,
                slug: "pricing-01",
                title: "SaaS Pricing & Billing Matrix",
                description: "Monthly/Annual toggle with smooth spring-interpolated pricing counters, feature checklists, and active plan summary.",
                code: "let anim_price = arena.animate_spring(key, if annual { 23.0 } else { 29.0 });\nLayoutGrid::responsive(avail_w, 220.0, 3, tier_cards).gap(theme.space.md).build(arena, theme)",
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }

    /// Renders `booking-01`: Interactive Calendar + Time-Slot Scheduler block.
    pub(super) fn render_block_booking_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let b = &self.blocks;
        let preview_w = self.block_preview_width(arena, 7, max_w);
        let wide = preview_w >= 680.0;

        let cal = Calendar::new(b.booking_year, b.booking_month)
            .selected_day(Some(b.booking_day))
            .today(Some(10))
            .booked_days([5, 6, 12, 19, 25])
            .time_zone("UTC+7 (Asia/Jakarta)")
            .on_navigate(ACT_BLOCKS_BOOK_PREV_MONTH, ACT_BLOCKS_BOOK_NEXT_MONTH)
            .on_select_day_base(ACT_BLOCKS_BOOK_DAY_BASE)
            .build(arena, t);

        let slot_btns: Vec<NodeId> = TIME_SLOTS
            .iter()
            .enumerate()
            .map(|(i, &slot)| {
                Button::new(slot)
                    .leading_icon(IconKind::Clock)
                    .variant(if b.booking_slot == i {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .size(ControlSize::Sm)
                    .on_click(ACT_BLOCKS_BOOK_SLOT_BASE + i as u64)
                    .build(arena, t)
            })
            .collect();

        let date_label = format!(
            "{} {}, {} at {}",
            month_name(b.booking_month),
            b.booking_day,
            b.booking_year,
            TIME_SLOTS[b.booking_slot % TIME_SLOTS.len()]
        );

        let host_row = div()
            .row()
            .items_center()
            .gap(10.0)
            .children([
                Avatar::new("Grace Hopper")
                    .size(ControlSize::Md)
                    .status(AvatarStatus::Online)
                    .build(arena, t),
                div()
                    .col()
                    .gap(2.0)
                    .children([
                        text_semibold(arena, "Architecture Design Review", c.text, t.type_scale.small),
                        text(
                            arena,
                            "30 min • with Grace Hopper (GPU Systems)",
                            c.text_muted,
                            t.type_scale.caption,
                        ),
                    ])
                    .build(arena),
            ])
            .build(arena);

        let mut right_items = vec![
            host_row,
            Separator::horizontal().build(arena, t),
            text_medium(arena, "Select a Time Slot", c.text_secondary, t.type_scale.small),
            div().row().wrap().gap(8.0).children(slot_btns).build(arena),
            div()
                .row()
                .wrap()
                .w_full()
                .items_center()
                .justify_between()
                .gap(8.0)
                .px(12.0)
                .py(8.0)
                .bg(c.elevated)
                .border(1.0, c.border)
                .rounded(t.radius.md)
                .children([
                    text(arena, "Selected Slot", c.text_muted, 11.5),
                    text_mono(arena, date_label.clone(), c.text, 11.5),
                ])
                .build(arena),
            Button::new(if b.booking_confirmed {
                "Booking Confirmed (Click to Reschedule)"
            } else {
                "Confirm Meeting Slot"
            })
            .leading_icon(if b.booking_confirmed {
                IconKind::Check
            } else {
                IconKind::Calendar
            })
            .variant(ButtonVariant::Primary)
            .full_width(true)
            .on_click(ACT_BLOCKS_BOOK_CONFIRM)
            .build(arena, t),
        ];

        if b.booking_confirmed {
            right_items.push(
                Toast::new("Calendar Invite Sent", format!("Reserved {date_label}."))
                    .tone(ToastTone::Success)
                    .build(arena, t),
            );
        }

        let right_col = div()
            .col()
            .grow(1.0)
            .gap(12.0)
            .children(right_items)
            .build(arena);

        let preview = if wide {
            div()
                .row()
                .w_full()
                .items_start()
                .gap(20.0)
                .p(18.0)
                .bg(c.surface)
                .border(1.0, c.border)
                .rounded(t.radius.lg)
                .children([cal, right_col])
                .build(arena)
        } else {
            div()
                .col()
                .w_full()
                .items_center()
                .gap(16.0)
                .p(16.0)
                .bg(c.surface)
                .border(1.0, c.border)
                .rounded(t.radius.lg)
                .children([cal, right_col])
                .build(arena)
        };

        self.block_frame(
            arena,
            BlockMeta {
                index: 7,
                slug: "booking-01",
                title: "Calendar & Meeting Scheduler",
                description: "Interactive date calendar with booked-day indicators, selectable time slots, and live reservation confirmation.",
                code: "div().row().gap(20.0).children([\n    Calendar::new(year, month).selected_day(Some(day)).booked_days([5, 6, 12]).build(arena, theme),\n    time_slots_and_confirm_panel,\n]).build(arena)",
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }

    /// Renders `footer-01`: Multi-column responsive SaaS/OSS application footer block.
    pub(super) fn render_block_footer_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 8, max_w);

        let col_list = |title: &str, links: &[&str], arena: &mut UiArena| -> NodeId {
            let mut items = vec![text_semibold(arena, title, c.text, t.type_scale.small)];
            for &l in links {
                items.push(text(arena, l, c.text_muted, t.type_scale.caption));
            }
            div().col().gap(6.0).children(items).build(arena)
        };

        let brand = div()
            .col()
            .gap(6.0)
            .children([
                text_bold(arena, "eayui", c.text, t.type_scale.label),
                text(
                    arena,
                    "82 Pure Rust GPU components for Native Desktop & WebAssembly.",
                    c.text_muted,
                    t.type_scale.caption,
                ),
                Status::new("v0.11.0 Stable", StatusKind::Online).build(arena, t),
            ])
            .build(arena);

        let grid = LayoutGrid::responsive(
            (preview_w - 40.0).max(240.0),
            180.0,
            4,
            [
                brand,
                col_list("Documentation", &["Getting Started", "Components (82)", "Blocks", "Charts", "Themes"], arena),
                col_list("Engine", &["wgpu SDF Pipeline", "Taffy Flexbox", "Cosmic-Text Atlas", "WASM Target"], arena),
                col_list("Ecosystem", &["Eay-Core/eayui", "eay-workspace", "eay-sweep", "MIT License"], arena),
            ],
        )
        .gap(t.space.lg)
        .build(arena, t);

        let bottom = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .children([
                text(arena, "© 2026 EAY Corp. Built 100% in Rust.", c.text_muted, t.type_scale.caption),
                Badge::new("Zero HTML / CSS").tone(BadgeTone::Neutral).build(arena, t),
            ])
            .build(arena);

        let preview = div()
            .col()
            .w_full()
            .gap(t.space.md)
            .p(t.space.lg)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([grid, Separator::horizontal().build(arena, t), bottom])
            .build(arena);

        self.block_frame(
            arena,
            BlockMeta {
                index: 8,
                slug: "footer-01",
                title: "Multi-Column SaaS Footer",
                description: "Responsive 4-column application footer that gracefully collapses across Desktop, Tablet, and Mobile viewports.",
                code: "LayoutGrid::responsive(avail_w, 180.0, 4, [brand, docs, engine, ecosystem])\n    .gap(theme.space.lg)\n    .build(arena, theme)",
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }
}
