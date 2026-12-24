use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::navbar::{ask, ask_each, asked, flag, pick, put, set, toggle};
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Avatar, AvatarStatus, Badge, BadgeTone, Button, ButtonVariant,
    Calendar, ControlSize, Icon, IconKind, LayoutGrid, Separator, Switch, Toast, ToastTone,
    month_name, ui,
};
use eayui_core::{NodeId, UiArena};

const TIME_SLOTS: [&str; 5] = ["09:00 AM", "10:30 AM", "01:00 PM", "02:30 PM", "04:00 PM"];

/// `(name, monthly, annual, desc, popular, feats)`.
type PricingTier<'a> = (&'a str, f32, f32, &'a str, bool, &'a [&'a str]);

impl DocsApp {
    /// Renders `pricing-01`: SaaS Pricing & Billing Matrix with spring-animated
    /// Monthly vs Annual price interpolation and interactive tier selection.
    pub(crate) fn render_block_pricing_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let yearly = flag(arena, 6, 0, true);
        let tier = pick(arena, 6, 1, 3, 1);
        let preview_w = self.block_preview_width(arena, 6, max_w);

        let tiers: [PricingTier; 3] = [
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

        // shortcut: `LayoutGrid::responsive` is not a `::new` constructor, so `ui!` can't take
        // the cards as a widget list; each card is its own `ui!`. Inline once `ui!` supports
        // named constructors.
        let cards: Vec<NodeId> = tiers
            .iter()
            .enumerate()
            .map(|(i, &(name, monthly, annual, desc, popular, feats))| {
                let is_sel = tier == i;
                let target_price = if yearly { annual } else { monthly };
                let anim_price = arena
                    .animate_spring(0x5052_4943_0000_0000 ^ (i as u64), target_price)
                    .max(0.0);
                let price_str = if target_price == 0.0 && anim_price < 0.5 {
                    "$0".to_string()
                } else {
                    format!("${:.0}", anim_price.round())
                };
                let sel_lift = arena.animate_spring(
                    0x5052_494C_0000_0000 ^ (i as u64),
                    if is_sel { -4.0 } else { 0.0 },
                );
                ui!(arena, t =>
                    Column(
                        w_full,
                        justify_between,
                        gap: 12.0,
                        p: 18.0,
                        bg: if is_sel { c.elevated } else { c.surface },
                        border: (
                            if is_sel || popular { 1.5 } else { 1.0 },
                            if is_sel {
                                c.accent
                            } else if popular {
                                c.border_strong
                            } else {
                                c.border
                            },
                        ),
                        rounded: t.radius.lg,
                        translate: (0.0, sel_lift),
                        children: [
                            Column(
                                gap: 8.0,
                                children: [
                                    Row(
                                        w_full,
                                        items_center,
                                        justify_between,
                                        children: [
                                            Text(name, size: t.type_scale.label, weight: SemiBold),
                                            if popular {
                                                Badge("Most Popular", tone: BadgeTone::Accent)
                                            } else if is_sel {
                                                Badge("Active", tone: BadgeTone::Success)
                                            }
                                        ],
                                    ),
                                    Row(
                                        items_end,
                                        gap: 4.0,
                                        children: [
                                            Text(price_str, size: 28.0, weight: Bold),
                                            Text(
                                                if yearly {
                                                    "/ seat / mo (billed yearly)"
                                                } else {
                                                    "/ seat / mo"
                                                },
                                                color: c.text_muted,
                                                size: 11.0,
                                            ),
                                        ],
                                    ),
                                    Text(desc, color: c.text_muted, size: 11.5),
                                    Separator::horizontal(),
                                    Column(
                                        gap: 6.0,
                                        children: [
                                            for &f in feats {
                                                Row(
                                                    items_center,
                                                    gap: 6.0,
                                                    children: [
                                                        Icon(
                                                            IconKind::Check,
                                                            size: 12.0,
                                                            color: c.accent,
                                                        ),
                                                        Text(
                                                            f,
                                                            color: c.text_secondary,
                                                            size: 11.5,
                                                        ),
                                                    ],
                                                )
                                            }
                                        ],
                                    ),
                                ],
                            ),
                            Button(
                                if is_sel { "Selected Plan" } else { "Choose Plan" },
                                variant: if is_sel || popular {
                                    ButtonVariant::Primary
                                } else {
                                    ButtonVariant::Outline
                                },
                                size: ControlSize::Sm,
                                full_width: true,
                                on_click: set(6, 1, i),
                            ),
                        ],
                    )
                )
            })
            .collect();

        let sel_name = tiers[tier % 3].0;
        let sel_price = if yearly {
            tiers[tier % 3].2
        } else {
            tiers[tier % 3].1
        };
        let preview = ui!(arena, t =>
            Column(
                w_full,
                gap: 16.0,
                p: 18.0,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                children: [
                    Row(
                        wrap,
                        w_full,
                        items_center,
                        justify_between,
                        gap: 10.0,
                        children: [
                            Column(
                                gap: 2.0,
                                children: [
                                    Text(
                                        "Simple, Predictable Pricing",
                                        size: t.type_scale.heading,
                                        weight: SemiBold,
                                    ),
                                    Text(
                                        "Toggle annual billing to watch prices interpolate smoothly via spring physics.",
                                        color: c.text_muted,
                                        size: t.type_scale.caption,
                                    ),
                                ],
                            ),
                            Row(
                                items_center,
                                gap: 8.0,
                                children: [
                                    Switch(
                                        if yearly {
                                            "Annual Billing (Save 20%)"
                                        } else {
                                            "Monthly Billing"
                                        },
                                        yearly,
                                        size: ControlSize::Sm,
                                        on_click: toggle(6, 0),
                                    ),
                                    Badge("-20%", tone: BadgeTone::Success),
                                ],
                            ),
                        ],
                    ),
                    LayoutGrid::responsive((preview_w - 32.0).max(240.0), 220.0, 3, cards)
                        .gap(t.space.md),
                    Row(
                        wrap,
                        w_full,
                        items_center,
                        justify_between,
                        gap: 8.0,
                        px: 14.0,
                        py: 10.0,
                        bg: c.elevated.with_alpha(0.6),
                        border: (1.0, c.border),
                        rounded: t.radius.md,
                        children: [
                            Text(
                                format!("Selected: {sel_name} Plan"),
                                size: t.type_scale.small,
                                weight: Medium,
                            ),
                            Text(
                                format!(
                                    "${:.0}/mo • {}",
                                    sel_price,
                                    if yearly {
                                        "Annual cycle"
                                    } else {
                                        "Monthly cycle"
                                    }
                                ),
                                color: c.text_muted,
                                size: 11.5,
                                family: Mono,
                            ),
                        ],
                    ),
                ],
            )
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 6,
                slug: "pricing-01",
                title: "SaaS Pricing & Billing Matrix",
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }

    /// Renders `booking-01`: Interactive Calendar + Time-Slot Scheduler block.
    pub(crate) fn render_block_booking_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        // Another date or time needs a new confirmation.
        let start = 2026 * 12 + 11;
        if let Some(next) = asked(arena, 7, 4, 2) {
            let month = pick(arena, 7, 0, 65_536, start);
            put(arena, 7, 0, if next == 1 { month + 1 } else { month - 1 });
            put(arena, 7, 3, 0);
        }
        if let Some(day) = asked(arena, 7, 5, 31) {
            put(arena, 7, 1, day + 1);
            put(arena, 7, 3, 0);
        }
        if let Some(time) = asked(arena, 7, 6, 5) {
            put(arena, 7, 2, time);
            put(arena, 7, 3, 0);
        }
        let months = pick(arena, 7, 0, 65_536, start);
        let (year, month) = ((months / 12) as i32, (months % 12 + 1) as u32);
        let day = pick(arena, 7, 1, 32, 14).max(1) as u32;
        let time = pick(arena, 7, 2, 5, 1);
        let confirmed = pick(arena, 7, 3, 2, 0) == 1;
        let preview_w = self.block_preview_width(arena, 7, max_w);
        let wide = preview_w >= 680.0;

        let date_label = format!(
            "{} {}, {} at {}",
            month_name(month),
            day,
            year,
            TIME_SLOTS[time]
        );
        let cal = ui!(arena, t =>
            AnimatedSwitcher(
                0xB00C_4101,
                (year as u64) * 16 + month as u64,
                Calendar(
                    year,
                    month,
                    selected_day: Some(day),
                    today: Some(10),
                    booked_days: [5, 6, 12, 19, 25],
                    time_zone: "UTC+7 (Asia/Jakarta)",
                    on_navigate: (ask(7, 4, 0), ask(7, 4, 1)),
                    on_select_day: ask_each(7, 5),
                ),
                preset: AnimatePreset::Fade,
                distance: 6.0,
                motion: t.motion,
            )
        );
        let book_toast = arena.collapsible_box(0xB00C_70A5, confirmed, |arena| {
            ui!(arena, t =>
                Toast(
                    "Calendar Invite Sent",
                    format!("Reserved {date_label}."),
                    tone: ToastTone::Success,
                )
            )
        });
        let right_col = ui!(arena, t =>
            Column(
                grow: 1.0,
                gap: 12.0,
                children: [
                    Row(
                        items_center,
                        gap: 10.0,
                        children: [
                            Avatar(
                                "Grace Hopper",
                                size: ControlSize::Md,
                                status: AvatarStatus::Online,
                            ),
                            Column(
                                gap: 2.0,
                                children: [
                                    Text(
                                        "Architecture Design Review",
                                        size: t.type_scale.small,
                                        weight: SemiBold,
                                    ),
                                    Text(
                                        "30 min • with Grace Hopper (GPU Systems)",
                                        color: c.text_muted,
                                        size: t.type_scale.caption,
                                    ),
                                ],
                            ),
                        ],
                    ),
                    Separator::horizontal(),
                    Text(
                        "Select a Time Slot",
                        color: c.text_secondary,
                        size: t.type_scale.small,
                        weight: Medium,
                    ),
                    Row(
                        wrap,
                        gap: 8.0,
                        children: [
                            for (i, slot) in TIME_SLOTS.into_iter().enumerate() {
                                Button(
                                    slot,
                                    leading_icon: IconKind::Clock,
                                    variant: if time == i {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Outline
                                    },
                                    size: ControlSize::Sm,
                                    on_click: ask(7, 6, i),
                                )
                            }
                        ],
                    ),
                    Row(
                        wrap,
                        w_full,
                        items_center,
                        justify_between,
                        gap: 8.0,
                        px: 12.0,
                        py: 8.0,
                        bg: c.elevated,
                        border: (1.0, c.border),
                        rounded: t.radius.md,
                        children: [
                            Text("Selected Slot", color: c.text_muted, size: 11.5),
                            Text(date_label.clone(), size: 11.5, family: Mono),
                        ],
                    ),
                    Button(
                        if confirmed {
                            "Booking Confirmed (Click to Reschedule)"
                        } else {
                            "Confirm Meeting Slot"
                        },
                        leading_icon: if confirmed { IconKind::Check } else { IconKind::Calendar },
                        variant: ButtonVariant::Primary,
                        full_width: true,
                        on_click: set(7, 3, usize::from(!confirmed)),
                    ),
                    if let Some(bt) = book_toast {
                        bt
                    }
                ],
            )
        );

        let preview = ui!(arena, t =>
            if wide {
                Row(
                    w_full,
                    items_start,
                    gap: 20.0,
                    p: 18.0,
                    bg: c.surface,
                    border: (1.0, c.border),
                    rounded: t.radius.lg,
                    children: [cal, right_col],
                )
            } else {
                Column(
                    w_full,
                    items_center,
                    gap: 16.0,
                    p: 16.0,
                    bg: c.surface,
                    border: (1.0, c.border),
                    rounded: t.radius.lg,
                    children: [cal, right_col],
                )
            }
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 7,
                slug: "booking-01",
                title: "Calendar & Meeting Scheduler",
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }
}
