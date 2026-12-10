//! Column 2 of the Home bento showcase: Contribution History, Claimable Balance, and Q2 Dividends.

use super::card_shell;
use super::state::{
    ACT_HOME_CLAIM_TOGGLE, ACT_HOME_CONTRIB_BAR_BASE, ACT_HOME_CONTRIB_RANGE_TOGGLE,
    ACT_HOME_CONTRIB_REPORT_TOGGLE, ACT_HOME_DIVIDEND_SEL_BASE,
};
use crate::DocsApp;
use eayui_components::{Button, ButtonSize, ButtonVariant, ControlSize, Separator};
use eayui_core::{
    ActionId, NodeId, UiArena, div, text, text_bold, text_medium, text_mono, text_semibold,
};

const CONTRIB_MONTHS: [&str; 5] = ["Dec", "Jan", "Feb", "Mar", "Apr"];
const CONTRIB_6M_H: [f32; 5] = [66.0, 96.0, 74.0, 88.0, 52.0];
const CONTRIB_1Y_H: [f32; 5] = [84.0, 62.0, 98.0, 76.0, 92.0];
const CONTRIB_6M_VALS: [&str; 5] = ["$420", "$680", "$510", "$615", "$390"];
const CONTRIB_1Y_VALS: [&str; 5] = ["$1,420", "$1,120", "$1,890", "$1,340", "$1,680"];

const DIVIDEND_HOLDINGS: [(&str, &str, &str, [f32; 5]); 4] = [
    (
        "Vanguard",
        "450 Shares",
        "$312.40",
        [14.0, 20.0, 24.0, 18.0, 28.0],
    ),
    (
        "S&P 500 VOO",
        "112 Shares",
        "$248.10",
        [12.0, 16.0, 22.0, 26.0, 22.0],
    ),
    (
        "Apple AAPL",
        "85 Shares",
        "$118.80",
        [10.0, 14.0, 16.0, 20.0, 24.0],
    ),
    (
        "Realty Income",
        "320 Shares",
        "$194.50",
        [16.0, 18.0, 18.0, 22.0, 26.0],
    ),
];

impl DocsApp {
    /// Builds Column 2 cards: interactive Contribution History, Claimable Balance, and Q2 Dividends.
    pub(super) fn render_home_col_finance(&self, arena: &mut UiArena) -> Vec<NodeId> {
        vec![
            self.render_card_contribution_history(arena),
            self.render_card_claimable_balance(arena),
            self.render_card_dividends(arena),
        ]
    }

    fn render_card_contribution_history(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let range_btn = Button::new(if self.home.contrib_yearly { "1Y" } else { "6M" })
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Xs)
            .on_click(ACT_HOME_CONTRIB_RANGE_TOGGLE)
            .build(arena, t);
        let hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                text_semibold(arena, "Contribution History", c.text, t.type_scale.label),
                range_btn,
            ])
            .build(arena);
        let sub = text(
            arena,
            if self.home.contrib_yearly {
                "Last 12 months of deposits"
            } else {
                "Last 6 months of activity"
            },
            c.text_muted,
            t.type_scale.caption,
        );

        let heights = if self.home.contrib_yearly {
            CONTRIB_1Y_H
        } else {
            CONTRIB_6M_H
        };
        let vals = if self.home.contrib_yearly {
            CONTRIB_1Y_VALS
        } else {
            CONTRIB_6M_VALS
        };

        let mut bar_cols = Vec::with_capacity(5);
        for (i, month) in CONTRIB_MONTHS.iter().enumerate() {
            let act = ACT_HOME_CONTRIB_BAR_BASE + i as ActionId;
            let selected = self.home.contrib_selected == i;
            let hover = arena.hover_factor(act);
            let spawn = arena.animate_from(
                0x484F_4342_0000 ^ (self.home.anim_generation << 8) ^ i as u64,
                0.0,
                1.0,
            );
            let target_h = heights[i] + if selected { 6.0 } else { 0.0 } + hover * 4.0;
            let anim_h =
                (arena.animate_spring(0x484F_4348_0000 ^ i as u64, target_h) * spawn).max(8.0);
            let bar_col = if selected {
                c.accent
            } else {
                c.border_strong.lerp(c.text_secondary, hover * 0.65)
            };
            let bar = div()
                .w_full()
                .h(anim_h)
                .bg(bar_col)
                .rounded(t.radius.md)
                .build(arena);
            let lbl = text_mono(
                arena,
                *month,
                if selected { c.text } else { c.text_muted },
                t.type_scale.caption,
            );
            let col = div()
                .col()
                .grow(1.0)
                .basis_0()
                .h(124.0)
                .items_center()
                .justify_end()
                .gap(6.0)
                .on_click(act)
                .children([bar, lbl])
                .build(arena);
            bar_cols.push(col);
        }
        let chart = div()
            .row()
            .w_full()
            .items_end()
            .gap(8.0)
            .children(bar_cols)
            .build(arena);

        let sel_idx = self.home.contrib_selected.min(4);
        let left_meta = div()
            .col()
            .grow(1.0)
            .basis_0()
            .gap(3.0)
            .p(10.0)
            .bg(c.elevated)
            .rounded(t.radius.md)
            .children([
                text(arena, "Selected", c.text_muted, t.type_scale.caption),
                text_semibold(
                    arena,
                    format!("{} 2026", CONTRIB_MONTHS[sel_idx]),
                    c.text,
                    t.type_scale.body,
                ),
                text_mono(arena, vals[sel_idx], c.text_secondary, t.type_scale.caption),
            ])
            .build(arena);

        let right_meta = div()
            .col()
            .grow(1.0)
            .basis_0()
            .gap(3.0)
            .p(10.0)
            .bg(c.elevated)
            .rounded(t.radius.md)
            .children([
                text(arena, "Savings Plan", c.text_muted, t.type_scale.caption),
                text_semibold(arena, "Accelerated", c.text, t.type_scale.body),
                text(arena, "Recurring", c.text_secondary, t.type_scale.caption),
            ])
            .build(arena);

        let meta_row = div()
            .row()
            .w_full()
            .gap(8.0)
            .children([left_meta, right_meta])
            .build(arena);

        let report_btn = Button::new(if self.home.contrib_report_open {
            "Hide Report"
        } else {
            "View Full Report"
        })
        .variant(ButtonVariant::Primary)
        .size(ControlSize::Sm)
        .full_width(true)
        .on_click(ACT_HOME_CONTRIB_REPORT_TOGGLE)
        .build(arena, t);

        let mut children = vec![hdr, sub, chart, meta_row, report_btn];
        if let Some(details) =
            arena.collapsible_box(0x484F_4352_0001, self.home.contrib_report_open, |arena| {
                let row1 = div()
                    .row()
                    .w_full()
                    .justify_between()
                    .children([
                        text(arena, "Average monthly", c.text_muted, t.type_scale.caption),
                        text_mono(
                            arena,
                            if self.home.contrib_yearly {
                                "$1,490"
                            } else {
                                "$523"
                            },
                            c.text,
                            t.type_scale.caption,
                        ),
                    ])
                    .build(arena);
                let row2 = div()
                    .row()
                    .w_full()
                    .justify_between()
                    .children([
                        text(
                            arena,
                            "Auto-deposit status",
                            c.text_muted,
                            t.type_scale.caption,
                        ),
                        text_medium(arena, "Active", c.success, t.type_scale.caption),
                    ])
                    .build(arena);
                div()
                    .col()
                    .w_full()
                    .gap(6.0)
                    .pt_like(6.0, [row1, row2], arena)
            })
        {
            children.push(details);
        }

        card_shell(arena, t, children)
    }

    fn render_card_claimable_balance(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let target_bal = if self.home.balance_claimed {
            0.0
        } else {
            1211.29
        };
        let anim_bal = arena.animate_spring(0x484F_4241_0001, target_bal).max(0.0);

        let kicker = text_medium(
            arena,
            "Claimable Balance",
            c.text_secondary,
            t.type_scale.small,
        );
        let big_num = text_bold(arena, format!("${:.2}", anim_bal), c.text, 24.0);
        let status_txt = text_medium(
            arena,
            if self.home.balance_claimed {
                "Transfer Queued · Arrives in 1 day"
            } else {
                "Pending Setup · Ready to claim"
            },
            if self.home.balance_claimed {
                c.success
            } else {
                c.warning
            },
            t.type_scale.caption,
        );

        let line = |arena: &mut UiArena, k: &str, v: &str, bold: bool| -> NodeId {
            let val = if bold {
                text_semibold(arena, v, c.text, t.type_scale.small)
            } else {
                text_mono(arena, v, c.text_secondary, t.type_scale.caption)
            };
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .children([text(arena, k, c.text_muted, t.type_scale.caption), val])
                .build(arena)
        };

        let breakdown = div()
            .col()
            .w_full()
            .gap(6.0)
            .p(10.0)
            .bg(c.elevated)
            .rounded(t.radius.md)
            .children([
                line(arena, "Net Royalties", "$1,248.75", false),
                line(arena, "Processing Fee", "-$37.46", false),
                Separator::horizontal().build(arena, t),
                line(
                    arena,
                    "Ready to Claim",
                    if self.home.balance_claimed {
                        "$0.00 USD"
                    } else {
                        "$1,211.29 USD"
                    },
                    true,
                ),
            ])
            .build(arena);

        let cta = Button::new(if self.home.balance_claimed {
            "Reset Demo Balance"
        } else {
            "Claim Payout"
        })
        .variant(if self.home.balance_claimed {
            ButtonVariant::Outline
        } else {
            ButtonVariant::Secondary
        })
        .size(ControlSize::Sm)
        .full_width(true)
        .on_click(ACT_HOME_CLAIM_TOGGLE)
        .build(arena, t);

        card_shell(arena, t, vec![kicker, big_num, status_txt, breakdown, cta])
    }

    fn render_card_dividends(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let hdr = text_semibold(arena, "Q2 Dividend Income", c.text, t.type_scale.label);
        let sub = text(
            arena,
            "Quarterly payouts across portfolio holdings.",
            c.text_muted,
            t.type_scale.caption,
        );

        let mut rows = vec![hdr, sub];
        for (idx, &(name, shares, payout, bars)) in DIVIDEND_HOLDINGS.iter().enumerate() {
            let act = ACT_HOME_DIVIDEND_SEL_BASE + idx as ActionId;
            let selected = self.home.dividend_selected == idx;
            let hover = arena.hover_factor(act);

            let mini_bars: Vec<NodeId> = bars
                .iter()
                .enumerate()
                .map(|(bi, &h)| {
                    let target = h + if selected { 4.0 } else { 0.0 };
                    let ah = arena
                        .animate_spring(0x484F_4449_0000 ^ ((idx as u64) << 4) ^ bi as u64, target)
                        .max(4.0);
                    let col = if selected {
                        c.accent
                    } else {
                        c.border_strong.lerp(c.text_secondary, hover * 0.7)
                    };
                    div().w(7.0).h(ah).bg(col).rounded(2.0).build(arena)
                })
                .collect();
            let spark = div()
                .row()
                .h(32.0)
                .items_end()
                .gap(3.0)
                .children(mini_bars)
                .build(arena);

            let info = div()
                .col()
                .grow(1.0)
                .gap(2.0)
                .children([
                    text_medium(arena, name, c.text, t.type_scale.small),
                    text_mono(
                        arena,
                        if selected { payout } else { shares },
                        if selected {
                            c.text_secondary
                        } else {
                            c.text_muted
                        },
                        t.type_scale.caption,
                    ),
                ])
                .build(arena);

            let row = div()
                .row()
                .w_full()
                .items_center()
                .gap(8.0)
                .px(10.0)
                .py(8.0)
                .bg(if selected { c.elevated } else { c.surface })
                .hover_bg(c.hover)
                .border(1.0, if selected { c.border_strong } else { c.border })
                .rounded(t.radius.md)
                .translate(0.0, -1.5 * hover)
                .on_click(act)
                .children([info, spark])
                .build(arena);
            rows.push(row);
        }

        card_shell(arena, t, rows)
    }
}

trait PtLike {
    fn pt_like(self, pad_y: f32, children: [NodeId; 2], arena: &mut UiArena) -> NodeId;
}

impl PtLike for eayui_core::DivBuilder {
    fn pt_like(self, pad_y: f32, children: [NodeId; 2], arena: &mut UiArena) -> NodeId {
        self.py(pad_y).children(children).build(arena)
    }
}
