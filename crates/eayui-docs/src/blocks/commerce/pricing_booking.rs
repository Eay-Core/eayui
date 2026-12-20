use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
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
        let b = &self.blocks;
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
                let sel_lift = arena
                    .animate_spring(0x5052_494C_0000_0000 ^ (i as u64), if is_sel { -4.0 } else { 0.0 });
                ui!(arena, t =>
                    Column(
                        w_full,
                        justify_between,
                        gap: 12.0,
                        p: 18.0,
                        bg: if is_sel { c.elevated } else { c.surface },
                        border: (
                            if is_sel || popular { 1.5 } else { 1.0 },
                            if is_sel { c.accent } else if popular { c.border_strong } else { c.border },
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
                                                if b.pricing_annual { "/ seat / mo (billed yearly)" } else { "/ seat / mo" },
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
                                                        Icon(IconKind::Check, size: 12.0, color: c.accent),
                                                        Text(f, color: c.text_secondary, size: 11.5),
                                                    ],
                                                )
                                            }
                                        ],
                                    ),
                                ],
                            ),
                            Button(
                                if is_sel { "Selected Plan" } else { "Choose Plan" },
                                variant: if is_sel || popular { ButtonVariant::Primary } else { ButtonVariant::Outline },
                                size: ControlSize::Sm,
                                full_width: true,
                                on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksPricingTierBase((i as u64) as usize)),
                            ),
                        ],
                    )
                )
            })
            .collect();

        let sel_name = tiers[b.pricing_selected_tier % 3].0;
        let sel_price = if b.pricing_annual {
            tiers[b.pricing_selected_tier % 3].2
        } else {
            tiers[b.pricing_selected_tier % 3].1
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
                                    Text("Simple, Predictable Pricing", size: t.type_scale.heading, weight: SemiBold),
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
                                        if b.pricing_annual { "Annual Billing (Save 20%)" } else { "Monthly Billing" },
                                        b.pricing_annual,
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksPricingBilling),
                                    ),
                                    Badge("-20%", tone: BadgeTone::Success),
                                ],
                            ),
                        ],
                    ),
                    LayoutGrid::responsive((preview_w - 32.0).max(240.0), 220.0, 3, cards).gap(t.space.md),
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
                            Text(format!("Selected: {sel_name} Plan"), size: t.type_scale.small, weight: Medium),
                            Text(
                                format!(
                                    "${:.0}/mo • {}",
                                    sel_price,
                                    if b.pricing_annual { "Annual cycle" } else { "Monthly cycle" }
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
    pub(crate) fn render_block_booking_01(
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

        let date_label = format!(
            "{} {}, {} at {}",
            month_name(b.booking_month),
            b.booking_day,
            b.booking_year,
            TIME_SLOTS[b.booking_slot % TIME_SLOTS.len()]
        );

        let cal_raw = ui!(arena, t =>
            Calendar(
                b.booking_year,
                b.booking_month,
                selected_day: Some(b.booking_day),
                today: Some(10),
                booked_days: [5, 6, 12, 19, 25],
                time_zone: "UTC+7 (Asia/Jakarta)",
                on_navigate: (crate::Msg::Block(crate::BlockMsg::Explorer(crate::block_msg::ExplorerBlockMsg::BlocksBookPrevMonth)), crate::Msg::Block(crate::BlockMsg::Explorer(crate::block_msg::ExplorerBlockMsg::BlocksBookNextMonth))),
                on_select_day_base: eayui_core::indexed(|i| crate::Msg::Block(crate::BlockMsg::Explorer(crate::block_msg::ExplorerBlockMsg::BlocksBookDayBase(i)))),
            )
        );
        let cal = AnimatedSwitcher::new(
            0xB00C_4101,
            (b.booking_year as u64) * 16 + b.booking_month as u64,
            cal_raw,
        )
        .preset(AnimatePreset::Fade)
        .distance(6.0)
        .motion(t.motion)
        .build(arena);
        let book_toast = arena.collapsible_box(0xB00C_70A5, b.booking_confirmed, |arena| {
            ui!(arena, t =>
                Toast("Calendar Invite Sent", format!("Reserved {date_label}."), tone: ToastTone::Success)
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
                            Avatar("Grace Hopper", size: ControlSize::Md, status: AvatarStatus::Online),
                            Column(
                                gap: 2.0,
                                children: [
                                    Text("Architecture Design Review", size: t.type_scale.small, weight: SemiBold),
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
                    Text("Select a Time Slot", color: c.text_secondary, size: t.type_scale.small, weight: Medium),
                    Row(
                        wrap,
                        gap: 8.0,
                        children: [
                            for (i, slot) in TIME_SLOTS.into_iter().enumerate() {
                                Button(
                                    slot,
                                    leading_icon: IconKind::Clock,
                                    variant: if b.booking_slot == i { ButtonVariant::Primary } else { ButtonVariant::Outline },
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksBookSlotBase((i as u64) as usize)),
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
                        if b.booking_confirmed { "Booking Confirmed (Click to Reschedule)" } else { "Confirm Meeting Slot" },
                        leading_icon: if b.booking_confirmed { IconKind::Check } else { IconKind::Calendar },
                        variant: ButtonVariant::Primary,
                        full_width: true,
                        on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksBookConfirm),
                    ),
                    if let Some(bt) = book_toast { bt }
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
                description: "Interactive date calendar with booked-day indicators, selectable time slots, and live reservation confirmation.",
                code: "div().row().gap(20.0).children([\n    Calendar::new(year, month).selected_day(Some(day)).booked_days([5, 6, 12]).build(arena, theme),\n    time_slots_and_confirm_panel,\n]).build(arena)",
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }
}
