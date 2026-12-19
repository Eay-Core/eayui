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
use eayui_core::{EayApp, EayTheme, Message, NodeId, Result, ScrollId, UiArena, run_app};
use winit::keyboard::{ModifiersState, NamedKey};

pub(crate) const SCROLL_BODY: ScrollId = 101;
pub(crate) const SCROLL_DRAWER: ScrollId = 102;

/// Everything that can happen in this app.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(crate) enum Msg {
    Nav(Section),
    ToggleSidebar,
    ToggleTheme,

    /// Show the reporting period at this index of `PERIODS`.
    Period(usize),
    Chart(ChartMode),
    /// Select (or deselect) the chart point at this index.
    ChartSelect(usize),

    Focus(FocusTarget),
    ClearFilter,
    /// Filter the ledger by the category at this index.
    CategoryFilter(usize),
    /// Open the ledger filtered by the category at this index.
    BudgetJump(usize),
    /// Sort the ledger by the column at this index.
    Sort(usize),
    PagePrev,
    PageNext,

    OpenTransfer,
    OpenDeposit,
    CloseTransfer,
    ConfirmTransfer,
    /// Switch the transfer form between sending (`false`) and depositing (`true`).
    TransferIsDeposit(bool),
    /// Pick the transfer category at this index of `TX_CATEGORIES`.
    TransferCategory(usize),
    DismissNotice,

    Rebalance(Trade),

    /// Inspect the ledger entry with this id.
    SelectRow(u64),
    CloseDrawer,
    SettleEntry,
    VoidEntry,

    ToggleTask(usize),
    Accent(usize),
    /// A star was picked; the index is zero-based.
    Rating(usize),
    WorkersDec,
    WorkersInc,
    ToggleAutoRebalance,
    ToggleAlerts,
    ToggleDiagnostics,
    CopySnippet,
    ToggleAccordion(usize),
}

impl Message for Msg {}

/// A portfolio trade offered on the Portfolio page.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Trade {
    BuyTBills,
    RedeemTBills,
    BuyEtf,
}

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

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Section {
    Overview,
    CashFlow,
    Portfolio,
    Ledger,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum FocusTarget {
    None,
    Filter,
    Recipient,
    Amount,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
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

    fn rebalance(&mut self, trade: Trade) {
        match trade {
            Trade::BuyTBills => {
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
            Trade::RedeemTBills => {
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
            Trade::BuyEtf => {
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
        }
    }
}

impl EayApp for FinancialApp {
    type Msg = Msg;

    fn title(&self) -> &str {
        "eayui — Financial Dashboard"
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Nav(section) => self.section = section,
            Msg::ToggleSidebar => self.sidebar_collapsed = !self.sidebar_collapsed,
            Msg::ToggleTheme => {
                self.dark = !self.dark;
                self.rebuild_theme();
            }
            Msg::Period(index) => {
                self.period = index;
                self.selected_chart_idx = None;
            }
            Msg::Chart(mode) => self.chart_mode = mode,
            Msg::ChartSelect(idx) => {
                self.selected_chart_idx = if self.selected_chart_idx == Some(idx) {
                    None
                } else {
                    Some(idx)
                };
            }
            Msg::Focus(target) => self.focus = target,
            Msg::ClearFilter => {
                self.filter.clear();
                self.category_filter = 0;
                self.page = 1;
            }
            Msg::CategoryFilter(index) => {
                self.category_filter = index;
                self.page = 1;
            }
            Msg::BudgetJump(index) => {
                self.category_filter = index;
                self.section = Section::Ledger;
                self.page = 1;
            }
            Msg::Sort(col) => {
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
            Msg::PagePrev => self.page = self.page.saturating_sub(1).max(1),
            Msg::PageNext => {
                self.page += 1;
                self.clamp_page();
            }
            Msg::OpenTransfer => {
                self.transfer_open = true;
                self.transfer_is_deposit = false;
                self.transfer_cat_idx = 0;
                self.form_error = None;
                self.focus = FocusTarget::Recipient;
            }
            Msg::OpenDeposit => {
                self.transfer_open = true;
                self.transfer_is_deposit = true;
                self.recipient = "Enterprise Client Invoice".into();
                self.amount = "15000".into();
                self.form_error = None;
                self.focus = FocusTarget::Recipient;
            }
            Msg::CloseTransfer => {
                self.transfer_open = false;
                self.form_error = None;
                self.focus = FocusTarget::None;
            }
            Msg::TransferIsDeposit(deposit) => {
                self.transfer_is_deposit = deposit;
                self.form_error = None;
            }
            Msg::TransferCategory(index) => self.transfer_cat_idx = index,
            Msg::ConfirmTransfer => self.submit_transfer(),
            Msg::DismissNotice => self.notice = None,
            Msg::Rebalance(trade) => self.rebalance(trade),
            Msg::SelectRow(id) => self.inspected_entry_id = Some(id),
            Msg::CloseDrawer => self.inspected_entry_id = None,
            Msg::SettleEntry => {
                if let Some(target_id) = self.inspected_entry_id
                    && let Some(entry) = self.entries.iter_mut().find(|e| e.id == target_id)
                {
                    entry.status = "Settled";
                    let name = entry.counterparty.clone();
                    self.notice =
                        Some((format!("Marked \"{name}\" as Settled."), BadgeTone::Success));
                }
            }
            Msg::VoidEntry => {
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
            Msg::ToggleTask(idx) => {
                if let Some(done) = self.tasks_done.get_mut(idx) {
                    *done = !*done;
                }
            }
            Msg::Accent(index) => {
                self.accent_idx = index;
                self.rebuild_theme();
            }
            Msg::Rating(star) => self.rating = star + 1,
            Msg::WorkersDec => self.workers = (self.workers - 1).clamp(1, 16),
            Msg::WorkersInc => self.workers = (self.workers + 1).clamp(1, 16),
            Msg::ToggleAutoRebalance => self.auto_rebalance = !self.auto_rebalance,
            Msg::ToggleAlerts => self.live_alerts = !self.live_alerts,
            Msg::ToggleDiagnostics => self.diagnostics_running = !self.diagnostics_running,
            Msg::CopySnippet => self.snippet_copied = !self.snippet_copied,
            Msg::ToggleAccordion(idx) => {
                if let Some(open) = self.accordion_open.get_mut(idx) {
                    *open = !*open;
                }
            }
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
                Some(arena.message(Msg::Nav(Section::Portfolio))),
            )
            .item(
                format!(
                    "Operating Cash: ${}",
                    format_number(self.balance_usd, 0, true)
                ),
                Some(arena.message(Msg::Nav(Section::Overview))),
            )
            .item(
                format!("{pending} Pending"),
                Some(arena.message(Msg::Nav(Section::Ledger))),
            )
            .trailing(format!("Range: {}", PERIODS[self.period]), None)
            .trailing(
                if self.dark {
                    "Theme: Dark"
                } else {
                    "Theme: Light"
                },
                Some(arena.message(Msg::ToggleTheme)),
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
                                SidebarItem::new("Overview", self.section == Section::Overview, Msg::Nav(Section::Overview))
                                    .icon(IconKind::Grid),
                                SidebarItem::new("Cash Flow", self.section == Section::CashFlow, Msg::Nav(Section::CashFlow))
                                    .icon(IconKind::Sparkles),
                                SidebarItem::new("Portfolio", self.section == Section::Portfolio, Msg::Nav(Section::Portfolio))
                                    .icon(IconKind::Star),
                                SidebarItem::new("Ledger", self.section == Section::Ledger, Msg::Nav(Section::Ledger))
                                    .icon(IconKind::File),
                            ],
                        ),
                    ],
                    width: 215.0,
                    collapsed: self.sidebar_collapsed,
                    header: UserTile("EAY Treasury", subtitle: "USD · Multi-Account"),
                ),
                Navbar(
                    on_toggle_sidebar: Msg::ToggleSidebar,
                    left: [Text(title, weight: SemiBold)],
                    right: [
                        Badge(PERIODS[self.period], tone: BadgeTone::Accent),
                        Button(
                            "+ Deposit",
                            variant: ButtonVariant::Outline,
                            size: ControlSize::Sm,
                            on_click: Msg::OpenDeposit,
                        ),
                        Button(
                            "New Transfer",
                            variant: ButtonVariant::Primary,
                            size: ControlSize::Sm,
                            on_click: Msg::OpenTransfer,
                        ),
                        Button(
                            if self.dark { "Light" } else { "Dark" },
                            variant: ButtonVariant::Ghost,
                            size: ControlSize::Sm,
                            on_click: Msg::ToggleTheme,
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
