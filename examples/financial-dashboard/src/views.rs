//! Secondary page views (`Cash Flow`, `Portfolio`, `Ledger`) and shared helpers
//! for `eayui-financial-dashboard`.

use eayui_components::{
    AlertBanner, Badge, BadgeTone, Button, ButtonVariant, Card, Chart, ChartKind, ChartPoint,
    ColumnAlign, ControlSize, DataTable, Separator, StatTile, TableColumn, TableRow, TextInput,
    format_number, ui,
};
use eayui_core::{EayTheme, NodeId, UiArena};

use crate::{
    ACT_BUY_ETF, ACT_BUY_TBILLS, ACT_CAT_FILTER_BASE, ACT_CHART_AREA, ACT_CHART_BAR,
    ACT_CHART_LINE, ACT_CLEAR_FILTER, ACT_DISMISS_NOTICE, ACT_FOCUS_FILTER, ACT_PAGE_NEXT,
    ACT_PAGE_PREV, ACT_PERIOD_BASE, ACT_REDEEM_TBILLS, ACT_ROW_SELECT_BASE, ACT_SORT_BASE,
    ChartMode, FinancialApp, FocusTarget, LEDGER_CATEGORIES, PERIODS,
};

pub(crate) fn fmt_usd(amount: f64) -> String {
    format!("${}", format_number(amount, 0, true))
}

pub(crate) fn period_series(
    period: usize,
) -> (&'static [&'static str], [f32; 6], [f32; 6], &'static str) {
    match period {
        0 => (
            &["Mon", "Tue", "Wed", "Thu", "Fri", "Sat"],
            [14.2, 19.5, 16.8, 22.4, 26.1, 18.0],
            [8.4, 9.1, 7.6, 11.2, 10.5, 6.8],
            "Last 7 days ($k)",
        ),
        1 => (
            &["W1", "W2", "W3", "W4", "W5", "Now"],
            [24.0, 29.5, 27.0, 34.2, 31.8, 38.4],
            [14.5, 15.2, 16.0, 17.4, 15.8, 16.2],
            "Last 30 days ($k)",
        ),
        2 => (
            &["Oct W1", "Oct W3", "Nov W1", "Nov W3", "Dec W1", "Dec W2"],
            [48.0, 54.0, 61.0, 67.5, 74.0, 82.0],
            [31.0, 33.5, 35.0, 37.2, 39.0, 40.5],
            "Last 90 days ($k)",
        ),
        _ => (
            &["Jul", "Aug", "Sep", "Oct", "Nov", "Dec"],
            [62.0, 74.0, 69.0, 88.0, 95.0, 112.0],
            [41.0, 44.0, 46.0, 51.0, 53.0, 58.0],
            "Year to date ($k)",
        ),
    }
}

pub(crate) fn notice_banner(
    app: &FinancialApp,
    arena: &mut UiArena,
    t: &EayTheme,
) -> Option<NodeId> {
    let (msg, tone) = app.notice.as_ref()?;
    Some(ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: t.space.sm,
            children: [
                Container(
                    grow: 1.0,
                    min_w: 0.0,
                    child: AlertBanner("Treasury Update", msg.as_str(), tone: *tone),
                ),
                Button("Dismiss", variant: ButtonVariant::Ghost, size: ControlSize::Sm, on_click: ACT_DISMISS_NOTICE),
            ],
        )
    ))
}

pub(crate) fn cashflow(app: &FinancialApp, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
    let t = theme;
    let (cats, rev_vals, exp_vals, range_desc) = period_series(app.period);
    let net_points: Vec<ChartPoint<'_>> = cats
        .iter()
        .zip(rev_vals.iter().zip(exp_vals.iter()))
        .map(|(cat, (r, e))| ChartPoint::new(*cat, (r - e).max(0.0)))
        .collect();

    let total_inflow: f64 = app
        .entries
        .iter()
        .filter(|e| e.signed_amount > 0.0)
        .map(|e| e.signed_amount)
        .sum();
    let total_outflow: f64 = app
        .entries
        .iter()
        .filter(|e| e.signed_amount < 0.0)
        .map(|e| e.signed_amount.abs())
        .sum();

    let chart = Chart::new(net_points)
        .kind(match app.chart_mode {
            ChartMode::Bar => ChartKind::Bar,
            ChartMode::Area => ChartKind::Area,
            ChartMode::Line => ChartKind::Line,
        })
        .size(640.0, 220.0)
        .title("Net Operating Surplus")
        .subtitle(range_desc)
        .value_suffix("k")
        .show_grid(true)
        .show_tooltip(true)
        .animate(true)
        .id(0xF200 + app.period as u64)
        .build(arena, t);

    let maybe_notice = notice_banner(app, arena, t);

    ui!(arena, t =>
        Column(
            w_full,
            gap: t.space.lg,
            children: [
                if let Some(banner) = maybe_notice {
                    banner
                }
                Row(
                    wrap,
                    gap: t.space.md,
                    children: [
                        StatTile("Ledger Inflows", fmt_usd(total_inflow), tag: ("Settled", BadgeTone::Success)),
                        StatTile("Ledger Outflows", fmt_usd(total_outflow), tag: ("Tracked", BadgeTone::Warning)),
                        StatTile("Net Ledger Flow", fmt_usd((total_inflow - total_outflow).abs()), tag: (if total_inflow >= total_outflow { "Surplus" } else { "Deficit" }, if total_inflow >= total_outflow { BadgeTone::Success } else { BadgeTone::Danger })),
                    ],
                ),
                Card(
                    "Net Cash Flow Trend",
                    subtitle: "Switch period or chart mode to inspect net surplus",
                    action: Row(
                        gap: t.space.xs,
                        children: [
                            for (i, label) in PERIODS.into_iter().enumerate() {
                                Button(
                                    label,
                                    variant: if app.period == i { ButtonVariant::Primary } else { ButtonVariant::Ghost },
                                    size: ControlSize::Sm,
                                    on_click: ACT_PERIOD_BASE + i as u64,
                                )
                            }
                        ],
                    ),
                    children: [
                        Row(
                            gap: t.space.xs,
                            children: [
                                Button("Line", variant: if app.chart_mode == ChartMode::Line { ButtonVariant::Primary } else { ButtonVariant::Outline }, size: ControlSize::Sm, on_click: ACT_CHART_LINE),
                                Button("Area", variant: if app.chart_mode == ChartMode::Area { ButtonVariant::Primary } else { ButtonVariant::Outline }, size: ControlSize::Sm, on_click: ACT_CHART_AREA),
                                Button("Bar", variant: if app.chart_mode == ChartMode::Bar { ButtonVariant::Primary } else { ButtonVariant::Outline }, size: ControlSize::Sm, on_click: ACT_CHART_BAR),
                            ],
                        ),
                        chart,
                    ],
                ),
            ],
        )
    )
}

pub(crate) fn portfolio(app: &FinancialApp, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
    let t = theme;
    let total = app.total_net_worth().max(1.0);
    let pct = |v: f64| ((v / total) * 100.0) as f32;

    let slices = [
        ChartPoint::new("US T-Bills", pct(app.tbills_usd)),
        ChartPoint::new("Operating Cash", pct(app.balance_usd)),
        ChartPoint::new("Index ETFs", pct(app.etf_usd)),
        ChartPoint::new("FX Reserve", pct(app.fx_usd)),
    ];
    let donut = Chart::new(slices)
        .kind(ChartKind::Donut)
        .size(560.0, 240.0)
        .title("Live Treasury Allocation (%)")
        .value_suffix("%")
        .show_tooltip(true)
        .build(arena, t);

    let annual_yield = app.tbills_usd * 0.0485 + app.etf_usd * 0.064;
    let maybe_notice = notice_banner(app, arena, t);

    ui!(arena, t =>
        Column(
            w_full,
            gap: t.space.lg,
            children: [
                if let Some(banner) = maybe_notice {
                    banner
                }
                Row(
                    wrap,
                    gap: t.space.md,
                    children: [
                        StatTile("Total Portfolio", fmt_usd(total), tag: ("Live", BadgeTone::Accent)),
                        StatTile("Est. Annual Yield", fmt_usd(annual_yield), tag: ("4.85% T-Bills", BadgeTone::Success)),
                        StatTile("Liquid Cash", fmt_usd(app.balance_usd), tag: (format!("{:.0}%", pct(app.balance_usd)), BadgeTone::Neutral)),
                    ],
                ),
                Card(
                    "Treasury Allocation & Rebalancing",
                    subtitle: "Move capital between Operating Cash, T-Bills, and ETFs in real time",
                    action: Row(
                        wrap,
                        gap: t.space.xs,
                        children: [
                            Button("Buy $10k T-Bills", variant: ButtonVariant::Primary, size: ControlSize::Sm, on_click: ACT_BUY_TBILLS),
                            Button("Redeem $10k T-Bills", variant: ButtonVariant::Outline, size: ControlSize::Sm, on_click: ACT_REDEEM_TBILLS),
                            Button("Buy $5k ETFs", variant: ButtonVariant::Secondary, size: ControlSize::Sm, on_click: ACT_BUY_ETF),
                        ],
                    ),
                    children: [donut],
                ),
                Card(
                    "Holdings Breakdown",
                    subtitle: "Updated immediately on transfers, deposits, and rebalances",
                    children: [
                        holding_row(arena, t, "US 3M T-Bills", app.tbills_usd, pct(app.tbills_usd), "+4.85% APY", BadgeTone::Success),
                        Separator::horizontal(),
                        holding_row(arena, t, "Operating Checking", app.balance_usd, pct(app.balance_usd), "Liquid", BadgeTone::Neutral),
                        Separator::horizontal(),
                        holding_row(arena, t, "Global Equity ETFs", app.etf_usd, pct(app.etf_usd), "+6.4% 30d", BadgeTone::Success),
                        Separator::horizontal(),
                        holding_row(arena, t, "EUR / JPY Reserve", app.fx_usd, pct(app.fx_usd), "-0.8% 30d", BadgeTone::Warning),
                    ],
                ),
            ],
        )
    )
}

fn holding_row(
    arena: &mut UiArena,
    t: &EayTheme,
    name: &str,
    value: f64,
    share_pct: f32,
    delta: &str,
    tone: BadgeTone,
) -> NodeId {
    let c = &t.colors;
    ui!(arena, t =>
        Row(
            w_full,
            justify_between,
            items_center,
            py: 4.0,
            children: [
                Column(
                    gap: 2.0,
                    children: [
                        Text(name, weight: Medium, color: c.text),
                        Text(format!("{share_pct:.1}% of portfolio"), size: t.type_scale.caption, color: c.text_muted),
                    ],
                ),
                Row(
                    gap: t.space.md,
                    items_center,
                    children: [
                        Text(fmt_usd(value), family: Mono, color: c.text),
                        Badge(delta, tone: tone),
                    ],
                ),
            ],
        )
    )
}

pub(crate) fn ledger(app: &FinancialApp, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
    let t = theme;
    let filtered = app.filtered_entries();
    let columns = [
        TableColumn::new("Date").sortable(ACT_SORT_BASE),
        TableColumn::new("Counterparty").sortable(ACT_SORT_BASE + 1),
        TableColumn::new("Category").sortable(ACT_SORT_BASE + 2),
        TableColumn::new("Amount")
            .align(ColumnAlign::Right)
            .mono(true)
            .sortable(ACT_SORT_BASE + 3),
        TableColumn::new("Status").sortable(ACT_SORT_BASE + 4),
    ];

    let rows: Vec<TableRow<'_>> = filtered
        .iter()
        .map(|e| {
            TableRow::new([
                e.date.to_string(),
                e.counterparty.clone(),
                e.category.to_string(),
                e.formatted_amount(),
                e.status.to_string(),
            ])
            .on_click(ACT_ROW_SELECT_BASE + e.id)
        })
        .collect();

    let has_filter = !app.filter.is_empty() || app.category_filter != 0;
    let toolbar = ui!(arena, t =>
        Column(
            w_full,
            gap: t.space.sm,
            children: [
                Row(
                    w_full,
                    wrap,
                    justify_between,
                    items_center,
                    gap: t.space.sm,
                    children: [
                        Row(
                            gap: t.space.xs,
                            items_center,
                            children: [
                                TextInput(
                                    app.filter.as_str(),
                                    placeholder: "Search counterparty, date, or status...",
                                    focused: app.focus == FocusTarget::Filter,
                                    on_click: ACT_FOCUS_FILTER,
                                ),
                                if has_filter {
                                    Button("Clear", variant: ButtonVariant::Ghost, size: ControlSize::Sm, on_click: ACT_CLEAR_FILTER)
                                }
                            ],
                        ),
                        Badge(format!("{} matching", filtered.len()), tone: BadgeTone::Neutral),
                    ],
                ),
                Row(
                    wrap,
                    gap: t.space.xs,
                    children: [
                        for (i, cat) in LEDGER_CATEGORIES.into_iter().enumerate() {
                            Button(
                                cat,
                                variant: if app.category_filter == i { ButtonVariant::Primary } else { ButtonVariant::Outline },
                                size: ControlSize::Sm,
                                on_click: ACT_CAT_FILTER_BASE + i as u64,
                            )
                        }
                    ],
                ),
            ],
        )
    );

    let table = DataTable::new(columns, rows)
        .toolbar(toolbar)
        .sort(app.sort_col, app.sort_dir)
        .pagination(app.page, 5, ACT_PAGE_PREV, ACT_PAGE_NEXT)
        .empty_message("No transactions match the current filter.")
        .build(arena, t);

    let maybe_notice = notice_banner(app, arena, t);

    ui!(arena, t =>
        Column(
            w_full,
            gap: t.space.lg,
            children: [
                if let Some(banner) = maybe_notice {
                    banner
                }
                Card(
                    "General Ledger",
                    subtitle: "Click any row to inspect receipt, settle pending transfers, or void & refund",
                    children: [table],
                ),
            ],
        )
    )
}
