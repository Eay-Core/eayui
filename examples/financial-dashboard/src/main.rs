//! Full-featured Pure Rust GPU financial dashboard showcasing live KPIs,
//! period-reactive multi-series charts, interactive portfolio rebalancing,
//! filterable/sortable ledger with transaction inspector drawer, budget rings,
//! quick transfer/deposit modal, collapsible sidebar, and status bar.
//!
//! ```bash
//! cargo run -p eayui-financial-dashboard
//! ```

mod overlays;
mod overview;
mod overview_mix;
mod views;

use eayui_components::{
    AppShell, Badge, BadgeTone, Button, ButtonVariant, ControlSize, IconKind, Navbar, Sidebar,
    SidebarGroup, SidebarItem, SortDirection, StatusBar, UserTile, format_number, ui,
};
use eayui_core::{ActionId, EayApp, EayTheme, NodeId, Result, ScrollId, UiArena, run_app};
use winit::keyboard::{ModifiersState, NamedKey};

pub(crate) const SCROLL_BODY: ScrollId = 101;
pub(crate) const SCROLL_DRAWER: ScrollId = 102;

pub(crate) const ACT_NAV_OVERVIEW: ActionId = 1;
pub(crate) const ACT_NAV_CASHFLOW: ActionId = 2;
pub(crate) const ACT_NAV_PORTFOLIO: ActionId = 3;
pub(crate) const ACT_NAV_LEDGER: ActionId = 4;
pub(crate) const ACT_TOGGLE_SIDEBAR: ActionId = 9;
pub(crate) const ACT_TOGGLE_THEME: ActionId = 10;

pub(crate) const ACT_PERIOD_BASE: ActionId = 20;
pub(crate) const ACT_CHART_BAR: ActionId = 30;
pub(crate) const ACT_CHART_AREA: ActionId = 31;
pub(crate) const ACT_CHART_LINE: ActionId = 32;
pub(crate) const ACT_CHART_SELECT_BASE: ActionId = 300;

pub(crate) const ACT_FOCUS_FILTER: ActionId = 40;
pub(crate) const ACT_CLEAR_FILTER: ActionId = 41;
pub(crate) const ACT_CAT_FILTER_BASE: ActionId = 42;
pub(crate) const ACT_SORT_BASE: ActionId = 50;
pub(crate) const ACT_PAGE_PREV: ActionId = 60;
pub(crate) const ACT_PAGE_NEXT: ActionId = 61;

pub(crate) const ACT_OPEN_TRANSFER: ActionId = 70;
pub(crate) const ACT_OPEN_DEPOSIT: ActionId = 71;
pub(crate) const ACT_CLOSE_TRANSFER: ActionId = 72;
pub(crate) const ACT_CONFIRM_TRANSFER: ActionId = 73;
pub(crate) const ACT_FOCUS_RECIPIENT: ActionId = 74;
pub(crate) const ACT_FOCUS_AMOUNT: ActionId = 75;
pub(crate) const ACT_TX_MODE_SEND: ActionId = 76;
pub(crate) const ACT_TX_MODE_DEPOSIT: ActionId = 77;
pub(crate) const ACT_TX_CAT_BASE: ActionId = 80;
pub(crate) const ACT_DISMISS_NOTICE: ActionId = 90;

pub(crate) const ACT_BUY_TBILLS: ActionId = 110;
pub(crate) const ACT_REDEEM_TBILLS: ActionId = 111;
pub(crate) const ACT_BUY_ETF: ActionId = 112;

pub(crate) const ACT_ROW_SELECT_BASE: ActionId = 1000;
pub(crate) const ACT_CLOSE_DRAWER: ActionId = 150;
pub(crate) const ACT_SETTLE_ENTRY: ActionId = 151;
pub(crate) const ACT_VOID_ENTRY: ActionId = 152;
pub(crate) const ACT_BUDGET_JUMP_BASE: ActionId = 160;
pub(crate) const ACT_TASK_TOGGLE_BASE: ActionId = 200;
pub(crate) const ACT_ACCENT_BASE: ActionId = 210;
pub(crate) const ACT_RATING_BASE: ActionId = 220;
pub(crate) const ACT_WORKERS_DEC: ActionId = 230;
pub(crate) const ACT_WORKERS_INC: ActionId = 231;
pub(crate) const ACT_TOGGLE_AUTO_REBAL: ActionId = 232;
pub(crate) const ACT_TOGGLE_ALERTS: ActionId = 233;
pub(crate) const ACT_TOGGLE_DIAG: ActionId = 234;
pub(crate) const ACT_COPY_SNIPPET: ActionId = 235;
pub(crate) const ACT_ACCORDION_BASE: ActionId = 240;

pub(crate) const ACCENT_HEXES: [(&str, &str); 5] = [
    ("Monochrome", "#F4F4F5"),
    ("Indigo", "#6366F1"),
    ("Emerald", "#10B981"),
    ("Sky", "#0EA5E9"),
    ("Rose", "#F43F5E"),
];

pub(crate) const PERIODS: [&str; 4] = ["7D", "30D", "90D", "YTD"];
pub(crate) const LEDGER_CATEGORIES: [&str; 6] =
    ["All", "Revenue", "Cloud", "Payroll", "Operations", "Yield"];
pub(crate) const TX_CATEGORIES: [&str; 4] = ["Cloud", "Payroll", "Operations", "Revenue"];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Section {
    Overview,
    CashFlow,
    Portfolio,
    Ledger,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum FocusTarget {
    None,
    Filter,
    Recipient,
    Amount,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ChartMode {
    Bar,
    Area,
    Line,
}

pub(crate) struct LedgerEntry {
    pub(crate) id: u64,
    pub(crate) date: &'static str,
    pub(crate) counterparty: String,
    pub(crate) category: &'static str,
    pub(crate) signed_amount: f64,
    pub(crate) status: &'static str,
}

impl LedgerEntry {
    pub(crate) fn formatted_amount(&self) -> String {
        let sign = if self.signed_amount >= 0.0 { "+" } else { "-" };
        format!(
            "{sign}${}",
            format_number(self.signed_amount.abs(), 2, true)
        )
    }
}

pub(crate) struct FinancialApp {
    pub(crate) section: Section,
    pub(crate) sidebar_collapsed: bool,
    pub(crate) dark: bool,
    theme: EayTheme,
    pub(crate) period: usize,
    pub(crate) chart_mode: ChartMode,
    pub(crate) selected_chart_idx: Option<usize>,
    pub(crate) balance_usd: f64,
    pub(crate) tbills_usd: f64,
    pub(crate) etf_usd: f64,
    pub(crate) fx_usd: f64,
    pub(crate) filter: String,
    pub(crate) category_filter: usize,
    pub(crate) sort_col: usize,
    pub(crate) sort_dir: SortDirection,
    pub(crate) page: usize,
    pub(crate) focus: FocusTarget,
    pub(crate) transfer_open: bool,
    pub(crate) transfer_is_deposit: bool,
    pub(crate) transfer_cat_idx: usize,
    pub(crate) recipient: String,
    pub(crate) amount: String,
    pub(crate) form_error: Option<String>,
    pub(crate) notice: Option<(String, BadgeTone)>,
    pub(crate) inspected_entry_id: Option<u64>,
    pub(crate) tasks_done: [bool; 4],
    pub(crate) accent_idx: usize,
    pub(crate) rating: usize,
    pub(crate) workers: i64,
    pub(crate) auto_rebalance: bool,
    pub(crate) live_alerts: bool,
    pub(crate) diagnostics_running: bool,
    pub(crate) snippet_copied: bool,
    pub(crate) accordion_open: [bool; 3],
    next_id: u64,
    pub(crate) entries: Vec<LedgerEntry>,
}

impl FinancialApp {
    fn new() -> Self {
        Self {
            section: Section::Overview,
            sidebar_collapsed: false,
            dark: true,
            theme: EayTheme::dark(),
            period: 3,
            chart_mode: ChartMode::Bar,
            selected_chart_idx: None,
            balance_usd: 111_527.0,
            tbills_usd: 205_896.0,
            etf_usd: 77_211.0,
            fx_usd: 34_316.0,
            filter: String::new(),
            category_filter: 0,
            sort_col: 0,
            sort_dir: SortDirection::Desc,
            page: 1,
            focus: FocusTarget::None,
            transfer_open: false,
            transfer_is_deposit: false,
            transfer_cat_idx: 0,
            recipient: "AWS Cloud Treasury".into(),
            amount: "1250".into(),
            form_error: None,
            notice: None,
            inspected_entry_id: None,
            tasks_done: [true, true, false, false],
            accent_idx: 0,
            rating: 5,
            workers: 8,
            auto_rebalance: true,
            live_alerts: true,
            diagnostics_running: false,
            snippet_copied: false,
            accordion_open: [true, false, false],
            next_id: 100,
            entries: vec![
                LedgerEntry {
                    id: 1,
                    date: "2026-12-12",
                    counterparty: "Stripe Enterprise Payout".into(),
                    category: "Revenue",
                    signed_amount: 48_200.0,
                    status: "Settled",
                },
                LedgerEntry {
                    id: 2,
                    date: "2026-12-11",
                    counterparty: "AWS Cloud Infrastructure".into(),
                    category: "Cloud",
                    signed_amount: -6_420.0,
                    status: "Settled",
                },
                LedgerEntry {
                    id: 3,
                    date: "2026-12-10",
                    counterparty: "Global Payroll Batch".into(),
                    category: "Payroll",
                    signed_amount: -31_800.0,
                    status: "Settled",
                },
                LedgerEntry {
                    id: 4,
                    date: "2026-12-09",
                    counterparty: "Acme Corp Annual License".into(),
                    category: "Revenue",
                    signed_amount: 24_000.0,
                    status: "Settled",
                },
                LedgerEntry {
                    id: 5,
                    date: "2026-12-08",
                    counterparty: "Cloudflare Enterprise".into(),
                    category: "Cloud",
                    signed_amount: -1_950.0,
                    status: "Pending",
                },
                LedgerEntry {
                    id: 6,
                    date: "2026-12-07",
                    counterparty: "US Treasury T-Bill Yield".into(),
                    category: "Yield",
                    signed_amount: 3_410.0,
                    status: "Settled",
                },
                LedgerEntry {
                    id: 7,
                    date: "2026-12-06",
                    counterparty: "Figma & Linear Annual".into(),
                    category: "Operations",
                    signed_amount: -4_850.0,
                    status: "Settled",
                },
                LedgerEntry {
                    id: 8,
                    date: "2026-12-05",
                    counterparty: "Q4 Marketing Campaign".into(),
                    category: "Operations",
                    signed_amount: -5_200.0,
                    status: "Pending",
                },
            ],
        }
    }

    fn rebuild_theme(&mut self) {
        let base = if self.dark {
            EayTheme::dark()
        } else {
            EayTheme::light()
        };
        if self.accent_idx == 0 {
            self.theme = base;
        } else if let Some((_, hex)) = ACCENT_HEXES.get(self.accent_idx) {
            self.theme = base.to_builder().accent_hex(hex).build().unwrap_or(base);
        }
    }

    pub(crate) fn total_net_worth(&self) -> f64 {
        self.balance_usd + self.tbills_usd + self.etf_usd + self.fx_usd
    }

    pub(crate) fn pending_count(&self) -> usize {
        self.entries
            .iter()
            .filter(|e| e.status == "Pending")
            .count()
    }

    pub(crate) fn category_spend(&self, category: &str) -> f64 {
        self.entries
            .iter()
            .filter(|e| e.category == category && e.signed_amount < 0.0)
            .map(|e| e.signed_amount.abs())
            .sum()
    }

    pub(crate) fn filtered_entries(&self) -> Vec<&LedgerEntry> {
        let cat = LEDGER_CATEGORIES[self.category_filter];
        let q = self.filter.trim().to_ascii_lowercase();
        self.entries
            .iter()
            .filter(|e| cat == "All" || e.category == cat)
            .filter(|e| {
                q.is_empty()
                    || e.counterparty.to_ascii_lowercase().contains(&q)
                    || e.category.to_ascii_lowercase().contains(&q)
                    || e.status.to_ascii_lowercase().contains(&q)
                    || e.date.contains(&q)
            })
            .collect()
    }

    fn clamp_page(&mut self) {
        let max_p = self.filtered_entries().len().div_ceil(5).max(1);
        self.page = self.page.clamp(1, max_p);
    }

    fn submit_transfer(&mut self) {
        let amt: f64 = self.amount.trim().parse().unwrap_or(0.0);
        let to = self.recipient.trim();
        if to.is_empty() {
            self.form_error = Some("Recipient / counterparty name is required.".into());
            return;
        }
        if amt <= 0.0 {
            self.form_error = Some("Enter a valid USD amount greater than $0.".into());
            return;
        }
        if !self.transfer_is_deposit && amt > self.balance_usd {
            self.form_error = Some(format!(
                "Insufficient operating cash (${} available).",
                format_number(self.balance_usd, 2, true)
            ));
            return;
        }

        let signed = if self.transfer_is_deposit { amt } else { -amt };
        self.balance_usd += signed;
        let category = if self.transfer_is_deposit {
            "Revenue"
        } else {
            TX_CATEGORIES[self.transfer_cat_idx]
        };
        let id = self.next_id;
        self.next_id += 1;
        let status = if self.transfer_is_deposit {
            "Settled"
        } else {
            "Pending"
        };
        let verb = if self.transfer_is_deposit {
            "Recorded deposit"
        } else {
            "Scheduled transfer"
        };
        let msg = format!("{verb} of ${} ({to}).", format_number(amt, 2, true));

        self.entries.insert(
            0,
            LedgerEntry {
                id,
                date: "2026-12-13",
                counterparty: to.to_string(),
                category,
                signed_amount: signed,
                status,
            },
        );
        self.notice = Some((msg, BadgeTone::Success));
        self.form_error = None;
        self.transfer_open = false;
        self.focus = FocusTarget::None;
        self.page = 1;
    }

    fn rebalance(&mut self, action_id: ActionId) {
        match action_id {
            ACT_BUY_TBILLS => {
                if self.balance_usd < 10_000.0 {
                    self.notice = Some((
                        "Need at least $10,000 operating cash to buy T-Bills.".into(),
                        BadgeTone::Warning,
                    ));
                    return;
                }
                self.balance_usd -= 10_000.0;
                self.tbills_usd += 10_000.0;
                self.notice = Some((
                    "Allocated $10,000 from Operating Cash into US 3M T-Bills (4.85% APY).".into(),
                    BadgeTone::Success,
                ));
            }
            ACT_REDEEM_TBILLS => {
                if self.tbills_usd < 10_000.0 {
                    self.notice = Some((
                        "T-Bill balance is below $10,000.".into(),
                        BadgeTone::Warning,
                    ));
                    return;
                }
                self.tbills_usd -= 10_000.0;
                self.balance_usd += 10_000.0;
                self.notice = Some((
                    "Redeemed $10,000 from US 3M T-Bills back to Operating Cash.".into(),
                    BadgeTone::Accent,
                ));
            }
            ACT_BUY_ETF => {
                if self.balance_usd < 5_000.0 {
                    self.notice = Some((
                        "Need at least $5,000 operating cash to buy Index ETFs.".into(),
                        BadgeTone::Warning,
                    ));
                    return;
                }
                self.balance_usd -= 5_000.0;
                self.etf_usd += 5_000.0;
                self.notice = Some((
                    "Allocated $5,000 from Operating Cash into Global Equity ETFs.".into(),
                    BadgeTone::Success,
                ));
            }
            _ => {}
        }
    }
}

impl EayApp for FinancialApp {
    type Msg = ();

    fn title(&self) -> &str {
        "eayui — Financial Dashboard"
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn on_action(&mut self, action_id: ActionId) {
        match action_id {
            ACT_NAV_OVERVIEW => self.section = Section::Overview,
            ACT_NAV_CASHFLOW => self.section = Section::CashFlow,
            ACT_NAV_PORTFOLIO => self.section = Section::Portfolio,
            ACT_NAV_LEDGER => self.section = Section::Ledger,
            ACT_TOGGLE_SIDEBAR => self.sidebar_collapsed = !self.sidebar_collapsed,
            ACT_TOGGLE_THEME => {
                self.dark = !self.dark;
                self.rebuild_theme();
            }
            id if (ACT_PERIOD_BASE..ACT_PERIOD_BASE + 4).contains(&id) => {
                self.period = (id - ACT_PERIOD_BASE) as usize;
                self.selected_chart_idx = None;
            }
            ACT_CHART_BAR => self.chart_mode = ChartMode::Bar,
            ACT_CHART_AREA => self.chart_mode = ChartMode::Area,
            ACT_CHART_LINE => self.chart_mode = ChartMode::Line,
            id if (ACT_CHART_SELECT_BASE..ACT_CHART_SELECT_BASE + 16).contains(&id) => {
                let idx = (id - ACT_CHART_SELECT_BASE) as usize;
                self.selected_chart_idx = if self.selected_chart_idx == Some(idx) {
                    None
                } else {
                    Some(idx)
                };
            }
            ACT_FOCUS_FILTER => self.focus = FocusTarget::Filter,
            ACT_CLEAR_FILTER => {
                self.filter.clear();
                self.category_filter = 0;
                self.page = 1;
            }
            id if (ACT_CAT_FILTER_BASE..ACT_CAT_FILTER_BASE + 6).contains(&id) => {
                self.category_filter = (id - ACT_CAT_FILTER_BASE) as usize;
                self.page = 1;
            }
            id if (ACT_BUDGET_JUMP_BASE..ACT_BUDGET_JUMP_BASE + 6).contains(&id) => {
                self.category_filter = (id - ACT_BUDGET_JUMP_BASE) as usize;
                self.section = Section::Ledger;
                self.page = 1;
            }
            id if (ACT_SORT_BASE..ACT_SORT_BASE + 5).contains(&id) => {
                let col = (id - ACT_SORT_BASE) as usize;
                if self.sort_col == col {
                    self.sort_dir = match self.sort_dir {
                        SortDirection::Asc => SortDirection::Desc,
                        SortDirection::Desc => SortDirection::Asc,
                    };
                } else {
                    self.sort_col = col;
                    self.sort_dir = SortDirection::Asc;
                }
            }
            ACT_PAGE_PREV => self.page = self.page.saturating_sub(1).max(1),
            ACT_PAGE_NEXT => {
                self.page += 1;
                self.clamp_page();
            }
            ACT_OPEN_TRANSFER => {
                self.transfer_open = true;
                self.transfer_is_deposit = false;
                self.transfer_cat_idx = 0;
                self.form_error = None;
                self.focus = FocusTarget::Recipient;
            }
            ACT_OPEN_DEPOSIT => {
                self.transfer_open = true;
                self.transfer_is_deposit = true;
                self.recipient = "Enterprise Client Invoice".into();
                self.amount = "15000".into();
                self.form_error = None;
                self.focus = FocusTarget::Recipient;
            }
            ACT_CLOSE_TRANSFER => {
                self.transfer_open = false;
                self.form_error = None;
                self.focus = FocusTarget::None;
            }
            ACT_TX_MODE_SEND => {
                self.transfer_is_deposit = false;
                self.form_error = None;
            }
            ACT_TX_MODE_DEPOSIT => {
                self.transfer_is_deposit = true;
                self.form_error = None;
            }
            id if (ACT_TX_CAT_BASE..ACT_TX_CAT_BASE + 4).contains(&id) => {
                self.transfer_cat_idx = (id - ACT_TX_CAT_BASE) as usize;
            }
            ACT_CONFIRM_TRANSFER => self.submit_transfer(),
            ACT_FOCUS_RECIPIENT => self.focus = FocusTarget::Recipient,
            ACT_FOCUS_AMOUNT => self.focus = FocusTarget::Amount,
            ACT_DISMISS_NOTICE => self.notice = None,
            ACT_BUY_TBILLS | ACT_REDEEM_TBILLS | ACT_BUY_ETF => self.rebalance(action_id),
            id if id >= ACT_ROW_SELECT_BASE => {
                self.inspected_entry_id = Some(id - ACT_ROW_SELECT_BASE);
            }
            ACT_CLOSE_DRAWER => self.inspected_entry_id = None,
            ACT_SETTLE_ENTRY => {
                if let Some(target_id) = self.inspected_entry_id
                    && let Some(entry) = self.entries.iter_mut().find(|e| e.id == target_id)
                {
                    entry.status = "Settled";
                    let name = entry.counterparty.clone();
                    self.notice =
                        Some((format!("Marked \"{name}\" as Settled."), BadgeTone::Success));
                }
            }
            ACT_VOID_ENTRY => {
                if let Some(target_id) = self.inspected_entry_id
                    && let Some(pos) = self.entries.iter().position(|e| e.id == target_id)
                {
                    let removed = self.entries.remove(pos);
                    self.balance_usd = (self.balance_usd - removed.signed_amount).max(0.0);
                    self.inspected_entry_id = None;
                    self.clamp_page();
                    self.notice = Some((
                        format!("Voided \"{}\" and adjusted balance.", removed.counterparty),
                        BadgeTone::Warning,
                    ));
                }
            }
            id if (ACT_TASK_TOGGLE_BASE..ACT_TASK_TOGGLE_BASE + 4).contains(&id) => {
                let idx = (id - ACT_TASK_TOGGLE_BASE) as usize;
                self.tasks_done[idx] = !self.tasks_done[idx];
            }
            id if (ACT_ACCENT_BASE..ACT_ACCENT_BASE + 5).contains(&id) => {
                self.accent_idx = (id - ACT_ACCENT_BASE) as usize;
                self.rebuild_theme();
            }
            id if (ACT_RATING_BASE..ACT_RATING_BASE + 5).contains(&id) => {
                self.rating = (id - ACT_RATING_BASE) as usize + 1;
            }
            ACT_WORKERS_DEC => self.workers = (self.workers - 1).clamp(1, 16),
            ACT_WORKERS_INC => self.workers = (self.workers + 1).clamp(1, 16),
            ACT_TOGGLE_AUTO_REBAL => self.auto_rebalance = !self.auto_rebalance,
            ACT_TOGGLE_ALERTS => self.live_alerts = !self.live_alerts,
            ACT_TOGGLE_DIAG => self.diagnostics_running = !self.diagnostics_running,
            ACT_COPY_SNIPPET => self.snippet_copied = !self.snippet_copied,
            id if (ACT_ACCORDION_BASE..ACT_ACCORDION_BASE + 3).contains(&id) => {
                let idx = (id - ACT_ACCORDION_BASE) as usize;
                self.accordion_open[idx] = !self.accordion_open[idx];
            }
            _ => {}
        }
    }

    fn on_text_input(&mut self, text: &str) {
        match self.focus {
            FocusTarget::Filter => {
                self.filter.push_str(text);
                self.page = 1;
            }
            FocusTarget::Recipient => {
                self.recipient.push_str(text);
                self.form_error = None;
            }
            FocusTarget::Amount => {
                for ch in text.chars() {
                    if ch.is_ascii_digit() || (ch == '.' && !self.amount.contains('.')) {
                        self.amount.push(ch);
                    }
                }
                self.form_error = None;
            }
            FocusTarget::None => {}
        }
    }

    fn on_key_named(&mut self, key: NamedKey, _modifiers: ModifiersState) {
        match key {
            NamedKey::Escape => {
                self.focus = FocusTarget::None;
                self.transfer_open = false;
                self.inspected_entry_id = None;
            }
            NamedKey::Tab if self.transfer_open => {
                self.focus = match self.focus {
                    FocusTarget::Recipient => FocusTarget::Amount,
                    _ => FocusTarget::Recipient,
                };
            }
            NamedKey::Backspace => match self.focus {
                FocusTarget::Filter => {
                    self.filter.pop();
                    self.page = 1;
                }
                FocusTarget::Recipient => {
                    self.recipient.pop();
                }
                FocusTarget::Amount => {
                    self.amount.pop();
                }
                FocusTarget::None => {}
            },
            NamedKey::Enter if self.transfer_open => self.submit_transfer(),
            _ => {}
        }
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let t = theme;
        let title = match self.section {
            Section::Overview => "Treasury Overview",
            Section::CashFlow => "Cash Flow",
            Section::Portfolio => "Portfolio Allocation",
            Section::Ledger => "Transaction Ledger",
        };
        let page_node = match self.section {
            Section::Overview => overview::render(self, arena, t),
            Section::CashFlow => views::cashflow(self, arena, t),
            Section::Portfolio => views::portfolio(self, arena, t),
            Section::Ledger => views::ledger(self, arena, t),
        };

        let pending = self.pending_count();
        let status_bar = StatusBar::new()
            .item(
                format!(
                    "Net Worth: ${}",
                    format_number(self.total_net_worth(), 0, true)
                ),
                Some(ACT_NAV_PORTFOLIO),
            )
            .item(
                format!(
                    "Operating Cash: ${}",
                    format_number(self.balance_usd, 0, true)
                ),
                Some(ACT_NAV_OVERVIEW),
            )
            .item(format!("{pending} Pending"), Some(ACT_NAV_LEDGER))
            .trailing(format!("Range: {}", PERIODS[self.period]), None)
            .trailing(
                if self.dark {
                    "Theme: Dark"
                } else {
                    "Theme: Light"
                },
                Some(ACT_TOGGLE_THEME),
            )
            .build(arena, t);

        let body = ui!(arena, t =>
            Column(
                w_full,
                h_full,
                children: [
                    Column(
                        w_full,
                        grow: 1.0,
                        min_h: 0.0,
                        clip,
                        scroll_y: SCROLL_BODY,
                        p: t.space.lg,
                        children: [page_node],
                    ),
                    status_bar,
                ],
            )
        );

        let shell = ui!(arena, t =>
            AppShell(
                Sidebar(
                    [
                        SidebarGroup::new(
                            "Treasury",
                            [
                                SidebarItem::new("Overview", self.section == Section::Overview, ACT_NAV_OVERVIEW)
                                    .icon(IconKind::Grid),
                                SidebarItem::new("Cash Flow", self.section == Section::CashFlow, ACT_NAV_CASHFLOW)
                                    .icon(IconKind::Sparkles),
                                SidebarItem::new("Portfolio", self.section == Section::Portfolio, ACT_NAV_PORTFOLIO)
                                    .icon(IconKind::Star),
                                SidebarItem::new("Ledger", self.section == Section::Ledger, ACT_NAV_LEDGER)
                                    .icon(IconKind::File),
                            ],
                        ),
                    ],
                    width: 215.0,
                    collapsed: self.sidebar_collapsed,
                    header: UserTile("EAY Treasury", subtitle: "USD · Multi-Account"),
                ),
                Navbar(
                    on_toggle_sidebar: ACT_TOGGLE_SIDEBAR,
                    left: [Text(title, weight: SemiBold)],
                    right: [
                        Badge(PERIODS[self.period], tone: BadgeTone::Accent),
                        Button(
                            "+ Deposit",
                            variant: ButtonVariant::Outline,
                            size: ControlSize::Sm,
                            on_click: ACT_OPEN_DEPOSIT,
                        ),
                        Button(
                            "New Transfer",
                            variant: ButtonVariant::Primary,
                            size: ControlSize::Sm,
                            on_click: ACT_OPEN_TRANSFER,
                        ),
                        Button(
                            if self.dark { "Light" } else { "Dark" },
                            variant: ButtonVariant::Ghost,
                            size: ControlSize::Sm,
                            on_click: ACT_TOGGLE_THEME,
                        ),
                    ],
                ),
                body,
            )
        );

        let mut layers = vec![shell];
        if let Some(modal) = overlays::transfer_modal(self, arena, t) {
            layers.push(modal);
        }
        if let Some(drawer) = overlays::transaction_drawer(self, arena, t) {
            layers.push(drawer);
        }

        ui!(arena, t =>
            Container(
                w_full,
                h_full,
                children: [
                    for layer in layers {
                        layer
                    }
                ],
            )
        )
    }
}

fn main() -> Result<()> {
    run_app(FinancialApp::new())
}
