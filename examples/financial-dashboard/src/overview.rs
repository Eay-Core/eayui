//! Upgraded fintech bento Overview page for `eayui-financial-dashboard`.

use eayui_components::{
    Badge, BadgeTone, BadgeVariant, BorderRadius, BoxDecoration, BoxShadow, Button, ButtonVariant,
    Card, Chart, ChartKind, ChartPoint, ChartSeries, CircularProgress, ControlSize, Gradient, Icon,
    IconKind, Outline, ProgressBar, Separator, ui,
};
use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena};

use crate::views::{fmt_usd, notice_banner, period_series};
use crate::{
    ACT_BUDGET_JUMP_BASE, ACT_CHART_AREA, ACT_CHART_BAR, ACT_CHART_LINE, ACT_CHART_SELECT_BASE,
    ACT_NAV_LEDGER, ACT_NAV_PORTFOLIO, ACT_OPEN_DEPOSIT, ACT_OPEN_TRANSFER, ACT_PERIOD_BASE,
    ACT_ROW_SELECT_BASE, ChartMode, FinancialApp, PERIODS,
};

pub(crate) fn render(app: &FinancialApp, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
    let t = theme;
    let c = &t.colors;
    let (cats, rev_vals, exp_vals, range_desc) = period_series(app.period);
    let rev_total: f64 = rev_vals.iter().map(|v| *v as f64 * 1000.0).sum();
    let exp_total: f64 = exp_vals.iter().map(|v| *v as f64 * 1000.0).sum();
    let net_surplus = (rev_total - exp_total).max(0.0);
    let net_margin = if rev_total > 0.0 {
        (net_surplus / rev_total).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let monthly_burn = (exp_total / 6.0).max(1.0);
    let runway_mo = app.total_net_worth() / monthly_burn;

    let pending_lbl = if app.pending_count() > 0 {
        format!("{} pending", app.pending_count())
    } else {
        "All clear".into()
    };
    let hero = hero_card(app, arena, t, runway_mo);
    let kpi_row = ui!(arena, t =>
        Row(
            w_full,
            wrap,
            gap: t.space.md,
            children: [
                sparkline_kpi(
                    arena,
                    t,
                    &format!("Revenue ({})", PERIODS[app.period]),
                    &fmt_usd(rev_total),
                    "+18.3%",
                    BadgeTone::Success,
                    IconKind::Sparkles,
                    c.success,
                    &rev_vals,
                ),
                sparkline_kpi(
                    arena,
                    t,
                    &format!("Expenses ({})", PERIODS[app.period]),
                    &fmt_usd(exp_total),
                    "-4.1%",
                    BadgeTone::Warning,
                    IconKind::Clock,
                    c.warning,
                    &exp_vals,
                ),
                sparkline_kpi(
                    arena,
                    t,
                    "Net Surplus",
                    &fmt_usd(net_surplus),
                    &format!("{:.0}% margin", net_margin * 100.0),
                    BadgeTone::Accent,
                    IconKind::Star,
                    c.accent,
                    &[
                        (rev_vals[0] - exp_vals[0]).max(1.0),
                        (rev_vals[1] - exp_vals[1]).max(1.0),
                        (rev_vals[2] - exp_vals[2]).max(1.0),
                        (rev_vals[3] - exp_vals[3]).max(1.0),
                        (rev_vals[4] - exp_vals[4]).max(1.0),
                        (rev_vals[5] - exp_vals[5]).max(1.0),
                    ],
                ),
                sparkline_kpi(
                    arena,
                    t,
                    "Operating Cash",
                    &fmt_usd(app.balance_usd),
                    &pending_lbl,
                    if app.pending_count() > 0 {
                        BadgeTone::Warning
                    } else {
                        BadgeTone::Success
                    },
                    IconKind::Grid,
                    c.accent,
                    &[96.0, 102.0, 99.0, 108.0, 105.0, (app.balance_usd / 1000.0) as f32],
                ),
            ],
        )
    );

    let main_chart = performance_chart(app, arena, t, cats, rev_vals, exp_vals, range_desc);
    let vcard = virtual_card_panel(app, arena, t);
    let recent = recent_transactions_card(app, arena, t);
    let budgets = budgets_and_ring_panel(app, arena, t, net_margin, net_surplus, runway_mo);
    let mixed = crate::overview_mix::render(app, arena, t);
    let maybe_notice = notice_banner(app, arena, t);

    ui!(arena, t =>
        Column(
            w_full,
            gap: t.space.lg,
            children: [
                if let Some(banner) = maybe_notice {
                    banner
                }
                hero,
                kpi_row,
                Row(
                    w_full,
                    wrap,
                    gap: t.space.lg,
                    items_start,
                    children: [main_chart, vcard],
                ),
                Row(
                    w_full,
                    wrap,
                    gap: t.space.lg,
                    items_start,
                    children: [recent, budgets],
                ),
                Separator::horizontal(),
                mixed,
            ],
        )
    )
}

fn hero_card(app: &FinancialApp, arena: &mut UiArena, t: &EayTheme, runway_mo: f64) -> NodeId {
    let hero_deco = BoxDecoration::new()
        .gradient(Gradient::linear_3(
            135.0,
            Rgba::rgba8(12, 18, 34, 255),
            Rgba::rgba8(24, 34, 58, 255),
            Rgba::rgba8(30, 41, 72, 255),
        ))
        .border_radius(BorderRadius::all(t.radius.lg))
        .outline(Outline::new(1.0, 0.0, Rgba::rgba8(99, 102, 241, 90)))
        .shadow(BoxShadow::new(
            0.0,
            14.0,
            32.0,
            -8.0,
            Rgba::rgba8(15, 23, 42, 160),
        ));

    ui!(arena, t =>
        Container(
            w_full,
            p: t.space.xl,
            col,
            gap: t.space.md,
            decoration: hero_deco,
            children: [
                Row(
                    w_full,
                    wrap,
                    gap: t.space.lg,
                    justify_between,
                    items_start,
                    children: [
                        Column(
                            gap: 4.0,
                            children: [
                                Row(
                                    gap: t.space.xs,
                                    items_center,
                                    children: [
                                        Text("TOTAL TREASURY NET WORTH", size: t.type_scale.caption, color: Rgba::rgba8(148, 163, 184, 255), weight: SemiBold),
                                        Badge("LIVE", tone: BadgeTone::Success, variant: BadgeVariant::Soft),
                                    ],
                                ),
                                Text(fmt_usd(app.total_net_worth()), size: 34.0, weight: Bold, color: Rgba::hex(0xFFFFFF)),
                                Text(
                                    format!("Runway {:.1} months · 4 active accounts · Instant settlement", runway_mo),
                                    size: t.type_scale.small,
                                    color: Rgba::rgba8(203, 213, 225, 215),
                                ),
                            ],
                        ),
                        Column(
                            gap: t.space.sm,
                            items_end,
                            children: [
                                Row(
                                    gap: t.space.xs,
                                    children: [
                                        for (i, label) in PERIODS.into_iter().enumerate() {
                                            Button(
                                                label,
                                                variant: if app.period == i { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                                                size: ControlSize::Sm,
                                                on_click: ACT_PERIOD_BASE + i as u64,
                                            )
                                        }
                                    ],
                                ),
                                Row(
                                    gap: t.space.xs,
                                    children: [
                                        Button("+ Record Deposit", variant: ButtonVariant::Secondary, size: ControlSize::Sm, on_click: ACT_OPEN_DEPOSIT),
                                        Button("Send Transfer", variant: ButtonVariant::Primary, size: ControlSize::Sm, on_click: ACT_OPEN_TRANSFER),
                                    ],
                                ),
                            ],
                        ),
                    ],
                ),
                Row(
                    w_full,
                    wrap,
                    gap: t.space.sm,
                    children: [
                        account_pill(arena, t, "Checking", &fmt_usd(app.balance_usd), ACT_NAV_LEDGER),
                        account_pill(arena, t, "US T-Bills", &fmt_usd(app.tbills_usd), ACT_NAV_PORTFOLIO),
                        account_pill(arena, t, "Index ETFs", &fmt_usd(app.etf_usd), ACT_NAV_PORTFOLIO),
                        account_pill(arena, t, "FX Reserve", &fmt_usd(app.fx_usd), ACT_NAV_PORTFOLIO),
                    ],
                ),
            ],
        )
    )
}

fn account_pill(
    arena: &mut UiArena,
    t: &EayTheme,
    label: &str,
    amount: &str,
    on_click: ActionId,
) -> NodeId {
    ui!(arena, t =>
        Container(
            row,
            items_center,
            gap: 8.0,
            px: 12.0,
            py: 6.0,
            rounded: t.radius.md,
            bg: Rgba::rgba8(255, 255, 255, 16),
            hover_bg: Rgba::rgba8(255, 255, 255, 28),
            border: (1.0, Rgba::rgba8(255, 255, 255, 26)),
            on_click: on_click,
            children: [
                Text(label, size: t.type_scale.caption, color: Rgba::rgba8(148, 163, 184, 255)),
                Text(amount, size: t.type_scale.small, weight: SemiBold, family: Mono, color: Rgba::hex(0xFFFFFF)),
            ],
        )
    )
}

#[allow(clippy::too_many_arguments)]
fn sparkline_kpi(
    arena: &mut UiArena,
    t: &EayTheme,
    label: &str,
    value: &str,
    delta: &str,
    tone: BadgeTone,
    icon: IconKind,
    spark_color: Rgba,
    samples: &[f32],
) -> NodeId {
    let c = &t.colors;
    let pts: Vec<ChartPoint<'_>> = samples
        .iter()
        .enumerate()
        .map(|(i, &v)| ChartPoint::new(if i == 0 { "A" } else { "B" }, v))
        .collect();
    let spark = Chart::new(pts)
        .kind(ChartKind::Sparkline)
        .size(92.0, 34.0)
        .color(spark_color)
        .framed(false)
        .build(arena, t);
    let icon_node = Icon::new(icon)
        .size(14.0)
        .color(spark_color)
        .build(arena, t);

    ui!(arena, t =>
        Container(
            w: 220.0,
            p: t.space.md,
            col,
            gap: t.space.sm,
            bg: c.surface,
            border: (1.0, c.border),
            rounded: t.radius.lg,
            children: [
                Row(
                    w_full,
                    justify_between,
                    items_center,
                    children: [
                        Row(
                            gap: 6.0,
                            items_center,
                            children: [
                                Container(
                                    w: 24.0,
                                    h: 24.0,
                                    row,
                                    items_center,
                                    justify_center,
                                    rounded: t.radius.sm,
                                    bg: spark_color.with_alpha(0.14),
                                    child: icon_node,
                                ),
                                Text(label, size: t.type_scale.caption, color: c.text_secondary, weight: Medium),
                            ],
                        ),
                        Badge(delta, tone: tone, variant: BadgeVariant::Soft),
                    ],
                ),
                Row(
                    w_full,
                    justify_between,
                    items_end,
                    children: [
                        Text(value, size: 20.0, weight: Bold, family: Mono, color: c.text),
                        spark,
                    ],
                ),
            ],
        )
    )
}

fn performance_chart(
    app: &FinancialApp,
    arena: &mut UiArena,
    t: &EayTheme,
    cats: &[&str],
    rev_vals: [f32; 6],
    exp_vals: [f32; 6],
    range_desc: &str,
) -> NodeId {
    let c = &t.colors;
    let rev = ChartSeries::new("Revenue", c.success, rev_vals);
    let exp = ChartSeries::new("Expenses", c.warning, exp_vals);
    let kind = match app.chart_mode {
        ChartMode::Bar => ChartKind::Bar,
        ChartMode::Area => ChartKind::Area,
        ChartMode::Line => ChartKind::Line,
    };
    let chart = Chart::multi_series(cats.iter().copied(), [rev, exp])
        .kind(kind)
        .size(560.0, 210.0)
        .title("Revenue vs. Operating Expenses")
        .subtitle(range_desc)
        .value_suffix("k")
        .show_grid(true)
        .show_tooltip(true)
        .animate(true)
        .id(0xF100 + app.period as u64)
        .on_select_base(ACT_CHART_SELECT_BASE)
        .selected(app.selected_chart_idx)
        .build(arena, t);

    let selected_summary = app.selected_chart_idx.and_then(|idx| {
        let label = cats.get(idx)?;
        let r = rev_vals.get(idx)?;
        let e = exp_vals.get(idx)?;
        Some(format!(
            "{label}: Revenue ${r:.1}k · Expenses ${e:.1}k · Net +${:.1}k",
            r - e
        ))
    });

    ui!(arena, t =>
        Card(
            "Cash Flow Performance",
            subtitle: "Click any bar or point to inspect exact period breakdown",
            action: Row(
                gap: t.space.xs,
                children: [
                    Button("Bar", variant: if app.chart_mode == ChartMode::Bar { ButtonVariant::Primary } else { ButtonVariant::Ghost }, size: ControlSize::Sm, on_click: ACT_CHART_BAR),
                    Button("Area", variant: if app.chart_mode == ChartMode::Area { ButtonVariant::Primary } else { ButtonVariant::Ghost }, size: ControlSize::Sm, on_click: ACT_CHART_AREA),
                    Button("Line", variant: if app.chart_mode == ChartMode::Line { ButtonVariant::Primary } else { ButtonVariant::Ghost }, size: ControlSize::Sm, on_click: ACT_CHART_LINE),
                ],
            ),
            children: [
                chart,
                if let Some(summary) = selected_summary {
                    Badge(summary, tone: BadgeTone::Accent, variant: BadgeVariant::Soft)
                }
            ],
        )
    )
}

fn virtual_card_panel(app: &FinancialApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let card_spend = app.category_spend("Cloud") + app.category_spend("Operations");
    let limit = 30_000.0;
    let ratio = (card_spend / limit).clamp(0.0, 1.0) as f32;

    let metallic_deco = BoxDecoration::new()
        .gradient(Gradient::linear_3(
            125.0,
            Rgba::rgba8(79, 70, 229, 255),
            Rgba::rgba8(99, 102, 241, 255),
            Rgba::rgba8(14, 165, 233, 255),
        ))
        .border_radius(BorderRadius::all(14.0))
        .shadow(BoxShadow::new(
            0.0,
            10.0,
            24.0,
            -6.0,
            Rgba::rgba8(79, 70, 229, 120),
        ));

    ui!(arena, t =>
        Card(
            "Corporate Treasury Card",
            subtitle: "Virtual spend card linked to Operating Cash",
            width: 300.0,
            children: [
                Container(
                    w_full,
                    h: 148.0,
                    p: t.space.lg,
                    col,
                    justify_between,
                    decoration: metallic_deco,
                    children: [
                        Row(
                            w_full,
                            justify_between,
                            items_center,
                            children: [
                                Text("EAY CORP · BLACK", size: 11.0, weight: SemiBold, color: Rgba::rgba8(255, 255, 255, 220)),
                                Badge("ACTIVE", tone: BadgeTone::Success, variant: BadgeVariant::Solid),
                            ],
                        ),
                        Text("••••  ••••  ••••  4829", size: 17.0, weight: Bold, family: Mono, color: Rgba::hex(0xFFFFFF)),
                        Row(
                            w_full,
                            justify_between,
                            items_center,
                            children: [
                                Text("ADA LOVELACE", size: 11.0, color: Rgba::rgba8(255, 255, 255, 200)),
                                Text("EXP 09/29", size: 11.0, family: Mono, color: Rgba::rgba8(255, 255, 255, 200)),
                            ],
                        ),
                    ],
                ),
                Column(
                    w_full,
                    gap: 6.0,
                    children: [
                        Row(
                            w_full,
                            justify_between,
                            children: [
                                Text("Monthly card limit", size: t.type_scale.caption, color: c.text_secondary),
                                Text(format!("{} / {}", fmt_usd(card_spend), fmt_usd(limit)), size: t.type_scale.caption, family: Mono, color: c.text),
                            ],
                        ),
                        ProgressBar(260.0, ratio),
                    ],
                ),
                Row(
                    w_full,
                    gap: t.space.xs,
                    children: [
                        Button("Send Funds", variant: ButtonVariant::Primary, size: ControlSize::Sm, on_click: ACT_OPEN_TRANSFER),
                        Button("Rebalance", variant: ButtonVariant::Outline, size: ControlSize::Sm, on_click: ACT_NAV_PORTFOLIO),
                    ],
                ),
            ],
        )
    )
}

fn recent_transactions_card(app: &FinancialApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let recent: Vec<NodeId> = app
        .entries
        .iter()
        .take(4)
        .map(|entry| {
            let is_inflow = entry.signed_amount >= 0.0;
            let ic = Icon::new(if is_inflow {
                IconKind::ArrowLeft
            } else {
                IconKind::ArrowRight
            })
            .size(13.0)
            .color(if is_inflow { c.success } else { c.text_secondary })
            .build(arena, t);
            ui!(arena, t =>
                Container(
                    w_full,
                    row,
                    justify_between,
                    items_center,
                    px: 10.0,
                    py: 8.0,
                    rounded: t.radius.md,
                    hover_bg: c.hover,
                    on_click: ACT_ROW_SELECT_BASE + entry.id,
                    children: [
                        Row(
                            gap: 10.0,
                            items_center,
                            children: [
                                Container(
                                    w: 28.0,
                                    h: 28.0,
                                    row,
                                    items_center,
                                    justify_center,
                                    rounded: t.radius.full,
                                    bg: if is_inflow { c.success.with_alpha(0.14) } else { c.elevated },
                                    child: ic,
                                ),
                                Column(
                                    gap: 2.0,
                                    children: [
                                        Text(entry.counterparty.as_str(), size: t.type_scale.small, weight: Medium, color: c.text),
                                        Text(format!("{} · {}", entry.category, entry.date), size: t.type_scale.caption, color: c.text_muted),
                                    ],
                                ),
                            ],
                        ),
                        Row(
                            gap: t.space.sm,
                            items_center,
                            children: [
                                Badge(
                                    entry.status,
                                    tone: if entry.status == "Pending" { BadgeTone::Warning } else { BadgeTone::Success },
                                    variant: BadgeVariant::Soft,
                                ),
                                Text(
                                    entry.formatted_amount(),
                                    size: t.type_scale.small,
                                    weight: SemiBold,
                                    family: Mono,
                                    color: if is_inflow { c.success } else { c.text },
                                ),
                            ],
                        ),
                    ],
                )
            )
        })
        .collect();

    ui!(arena, t =>
        Card(
            "Recent Transactions",
            subtitle: "Click any entry to inspect receipt or approve pending settlement",
            width: 470.0,
            action: Button("View All", variant: ButtonVariant::Ghost, size: ControlSize::Sm, on_click: ACT_NAV_LEDGER),
            children: [
                for node in recent {
                    node
                }
            ],
        )
    )
}

fn budgets_and_ring_panel(
    app: &FinancialApp,
    arena: &mut UiArena,
    t: &EayTheme,
    net_margin: f64,
    net_surplus: f64,
    runway_mo: f64,
) -> NodeId {
    let c = &t.colors;
    let payroll = app.category_spend("Payroll");
    let cloud = app.category_spend("Cloud");
    let ops = app.category_spend("Operations");

    ui!(arena, t =>
        Card(
            "Budgets & Savings Health",
            subtitle: "Synced live with General Ledger",
            width: 420.0,
            children: [
                Row(
                    w_full,
                    gap: t.space.lg,
                    items_center,
                    children: [
                        CircularProgress(net_margin as f32, size: 78.0),
                        Column(
                            gap: 4.0,
                            children: [
                                Text("Net Retention Rate", weight: SemiBold, color: c.text),
                                Text(format!("Surplus: {}", fmt_usd(net_surplus)), size: t.type_scale.small, color: c.success, family: Mono),
                                Text(format!("Runway: {:.1} months", runway_mo), size: t.type_scale.caption, color: c.text_muted),
                            ],
                        ),
                    ],
                ),
                Separator::horizontal(),
                budget_row(arena, t, "Payroll", payroll, 38_000.0, 3),
                budget_row(arena, t, "Cloud", cloud, 12_000.0, 2),
                budget_row(arena, t, "Operations", ops, 15_000.0, 4),
            ],
        )
    )
}

fn budget_row(
    arena: &mut UiArena,
    t: &EayTheme,
    label: &str,
    spent: f64,
    cap: f64,
    ledger_cat_idx: usize,
) -> NodeId {
    let c = &t.colors;
    let ratio = (spent / cap).clamp(0.0, 1.0) as f32;
    let pct = (ratio * 100.0).round() as u32;
    ui!(arena, t =>
        Column(
            w_full,
            gap: 5.0,
            children: [
                Row(
                    w_full,
                    justify_between,
                    items_center,
                    children: [
                        Row(
                            gap: 6.0,
                            items_center,
                            children: [
                                Text(label, size: t.type_scale.small, weight: Medium, color: c.text),
                                Badge(format!("{pct}%"), tone: if ratio > 0.85 { BadgeTone::Warning } else { BadgeTone::Neutral }, variant: BadgeVariant::Soft),
                            ],
                        ),
                        Row(
                            gap: 6.0,
                            items_center,
                            children: [
                                Text(format!("{} / {}", fmt_usd(spent), fmt_usd(cap)), size: t.type_scale.caption, color: c.text_secondary, family: Mono),
                                Button("View", variant: ButtonVariant::Ghost, size: ControlSize::Sm, on_click: ACT_BUDGET_JUMP_BASE + ledger_cat_idx as u64),
                            ],
                        ),
                    ],
                ),
                ProgressBar(380.0, ratio),
            ],
        )
    )
}
