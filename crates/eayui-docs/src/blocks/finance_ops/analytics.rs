//! `analytics-01`: Revenue & Query Console block composing `QueryBuilder`,
//! `Sparkline`, `Badge`, and `DataTable` with live client-side rule evaluation.

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::navbar::{ask, ask_each, asked, list, pick, put, put_list, set};
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, DataTable, QueryBuilder, QueryCombinator,
    QueryOperator, QueryRule, Sparkline, SparklineTone, SparklineVariant, TableCell, TableColumn,
    TableRow, format_query_sql,
};
use eayui_core::{NodeId, UiArena, div, text, text_bold, text_mono, text_semibold};

struct AccountRow {
    account: &'static str,
    plan: &'static str,
    region: &'static str,
    mrr: u32,
    seats: u32,
    status: &'static str,
}

const ACCOUNTS: &[AccountRow] = &[
    AccountRow {
        account: "Acme Cloud",
        plan: "enterprise",
        region: "us-east",
        mrr: 6400,
        seats: 84,
        status: "active",
    },
    AccountRow {
        account: "Nusantara Fin",
        plan: "enterprise",
        region: "ap-southeast",
        mrr: 4800,
        seats: 52,
        status: "active",
    },
    AccountRow {
        account: "Nordic Compute",
        plan: "growth",
        region: "eu-west",
        mrr: 1950,
        seats: 24,
        status: "active",
    },
    AccountRow {
        account: "Kinetix Labs",
        plan: "enterprise",
        region: "us-west",
        mrr: 9200,
        seats: 120,
        status: "active",
    },
    AccountRow {
        account: "Vertex Bio",
        plan: "growth",
        region: "eu-central",
        mrr: 2800,
        seats: 31,
        status: "trial",
    },
    AccountRow {
        account: "Solstice Media",
        plan: "starter",
        region: "ap-southeast",
        mrr: 640,
        seats: 9,
        status: "churned",
    },
    AccountRow {
        account: "Orbit Robotics",
        plan: "enterprise",
        region: "eu-west",
        mrr: 5300,
        seats: 64,
        status: "active",
    },
];

/// Field and value of the rules a visitor can have. One in the filter is kept as the number
/// `place here * 12 + operator * 2 + (1 when on) + 1`.
const RULES: [(&str, &str); 6] = [
    ("plan", "enterprise"),
    ("mrr", "4000"),
    ("status", "active"),
    ("seats", "50"),
    ("region", "eu"),
    ("plan", "starter"),
];

const OPERATORS: [QueryOperator; 6] = [
    QueryOperator::Equals,
    QueryOperator::NotEquals,
    QueryOperator::Contains,
    QueryOperator::GreaterThan,
    QueryOperator::LessThan,
    QueryOperator::In,
];

/// What "Add rule" puts in, in turn: status is, seats >, region contains, plan is not.
const FIRST_OF_POOL: [usize; 4] = [26, 44, 54, 64];

fn eval_rule(row: &AccountRow, field: &str, op: QueryOperator, value: &str) -> bool {
    let val_lower = value.to_ascii_lowercase();
    match field {
        "plan" => match_str(row.plan, op, &val_lower),
        "region" => match_str(row.region, op, &val_lower),
        "status" => match_str(row.status, op, &val_lower),
        "account" => match_str(&row.account.to_ascii_lowercase(), op, &val_lower),
        "mrr" => match_num(row.mrr, op, value),
        "seats" => match_num(row.seats, op, value),
        _ => true,
    }
}

fn match_str(actual: &str, op: QueryOperator, target: &str) -> bool {
    match op {
        QueryOperator::Equals => actual == target,
        QueryOperator::NotEquals => actual != target,
        QueryOperator::Contains => actual.contains(target),
        QueryOperator::GreaterThan => actual > target,
        QueryOperator::LessThan => actual < target,
        QueryOperator::In => target.split(',').any(|p| p.trim() == actual),
    }
}

fn match_num(actual: u32, op: QueryOperator, target: &str) -> bool {
    let Ok(rhs) = target.trim().parse::<u32>() else {
        return true;
    };
    match op {
        QueryOperator::Equals => actual == rhs,
        QueryOperator::NotEquals => actual != rhs,
        QueryOperator::Contains => actual.to_string().contains(target),
        QueryOperator::GreaterThan => actual > rhs,
        QueryOperator::LessThan => actual < rhs,
        QueryOperator::In => target
            .split(',')
            .filter_map(|p| p.trim().parse::<u32>().ok())
            .any(|v| v == actual),
    }
}

impl DocsApp {
    /// Renders `analytics-01`: live SQL-style `QueryBuilder` wired directly to
    /// KPI `Sparkline` cards and a filtered `DataTable` of revenue accounts.
    pub(crate) fn render_block_analytics_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        const INDEX: usize = 20;
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, INDEX, max_w);

        // Every change of the filter takes the "Copied" mark away.
        let mut chosen = list(arena, INDEX, 10..16, 72, &[2, 20]);
        let clicked = [3, 4, 5, 6, 7, 8].map(|slot| asked(arena, INDEX, slot, 6));
        if clicked.iter().any(Option::is_some) {
            put(arena, INDEX, 1, 0);
        }
        let any = pick(arena, INDEX, 0, 2, 0);
        let added = pick(arena, INDEX, 2, 4, 0);
        match clicked {
            [Some(_), ..] => put(arena, INDEX, 0, 1 - any),
            [_, Some(i), ..] if i < chosen.len() => chosen[i] = ((chosen[i] - 1) ^ 1) + 1,
            [_, _, Some(i), ..] if i < chosen.len() => {
                let rule = chosen[i] - 1;
                chosen[i] = rule / 12 * 12 + (rule + 2) % 12 + 1;
            }
            [_, _, _, Some(i), ..] if i < chosen.len() => {
                chosen.remove(i);
            }
            [.., Some(_), _] if chosen.len() < 6 => {
                chosen.push(FIRST_OF_POOL[added]);
                put(arena, INDEX, 2, (added + 1) % 4);
            }
            [.., Some(_)] => chosen.clear(),
            _ => {}
        }
        put_list(arena, INDEX, 10..16, &chosen);
        let combinator = if pick(arena, INDEX, 0, 2, 0) == 0 {
            QueryCombinator::All
        } else {
            QueryCombinator::Any
        };
        let rules: Vec<QueryRule<'_>> = chosen
            .iter()
            .map(|rule| rule - 1)
            .map(|rule| {
                let (field, value) = RULES[rule / 12];
                QueryRule::new(field, OPERATORS[rule % 12 / 2], value).enabled(rule % 2 == 1)
            })
            .collect();
        let copied = pick(arena, INDEX, 1, 2, 0) == 1;
        let copy = set(INDEX, 1, 1);
        arena.copy_on_action(copy.id(), format_query_sql(combinator, &rules));
        let active_rules: Vec<&QueryRule<'_>> = rules.iter().filter(|r| r.enabled).collect();

        let matched: Vec<&AccountRow> = ACCOUNTS
            .iter()
            .filter(|row| {
                if active_rules.is_empty() {
                    return true;
                }
                match combinator {
                    QueryCombinator::All => active_rules
                        .iter()
                        .all(|r| eval_rule(row, &r.field, r.operator, &r.value)),
                    QueryCombinator::Any => active_rules
                        .iter()
                        .any(|r| eval_rule(row, &r.field, r.operator, &r.value)),
                }
            })
            .collect();

        let total_mrr: u32 = matched.iter().map(|r| r.mrr).sum();
        let total_seats: u32 = matched.iter().map(|r| r.seats).sum();
        let avg_mrr: u32 = total_mrr.checked_div(matched.len() as u32).unwrap_or(0);

        let preview = arena.with_viewport_width(preview_w, |arena| {
            let compact = arena.is_compact();
            let kpi_card = |arena: &mut UiArena,
                            title: &str,
                            value: String,
                            series: &[f32],
                            tone: SparklineTone|
             -> NodeId {
                let spark = Sparkline::new(series)
                    .variant(SparklineVariant::Area)
                    .tone(tone)
                    .size(92.0, 28.0)
                    .build(arena, t);
                div()
                    .row()
                    .grow(1.0)
                    .min_w(if compact { 200.0 } else { 180.0 })
                    .items_center()
                    .justify_between()
                    .gap(8.0)
                    .p(12.0)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .rounded(t.radius.md)
                    .children([
                        div()
                            .col()
                            .gap(2.0)
                            .children([
                                text(arena, title, c.text_muted, t.type_scale.caption),
                                text_bold(arena, value, c.text, 18.0),
                            ])
                            .build(arena),
                        spark,
                    ])
                    .build(arena)
            };

            let anim_mrr = arena.animate_spring(0xB20_0001, total_mrr as f32).max(0.0);
            let anim_seats = arena
                .animate_spring(0xB20_0002, total_seats as f32)
                .max(0.0);
            let anim_avg = arena.animate_spring(0xB20_0003, avg_mrr as f32).max(0.0);

            let mrr_trend = [12.0, 14.5, 13.8, 17.2, 19.6, (anim_mrr / 1000.0).max(1.0)];
            let seats_trend = [140.0, 165.0, 180.0, 210.0, 240.0, anim_seats];
            let avg_trend = [2.4, 2.8, 3.1, 3.4, 3.9, (anim_avg / 1000.0).max(0.5)];

            let kpis = div()
                .row()
                .wrap()
                .w_full()
                .gap(10.0)
                .children([
                    kpi_card(
                        arena,
                        "Matched MRR",
                        format!("${}", anim_mrr.round() as u32),
                        &mrr_trend,
                        SparklineTone::Accent,
                    ),
                    kpi_card(
                        arena,
                        "Matched Seats",
                        format!("{} seats", anim_seats.round() as u32),
                        &seats_trend,
                        SparklineTone::Success,
                    ),
                    kpi_card(
                        arena,
                        "Avg Deal MRR",
                        format!("${}", anim_avg.round() as u32),
                        &avg_trend,
                        SparklineTone::Warning,
                    ),
                ])
                .build(arena);

            let qb = QueryBuilder::new(combinator, &rules)
                .title("Live Revenue Segment Filter")
                .match_count(matched.len())
                .copied_sql(copied)
                .on_toggle_combinator(ask(INDEX, 3, 0))
                .on_toggle_rule(ask_each(INDEX, 4))
                .on_cycle_op(ask_each(INDEX, 5))
                .on_remove_rule(ask_each(INDEX, 6))
                .on_add_rule(ask(INDEX, 7, 0))
                .on_clear_all(ask(INDEX, 8, 0))
                .on_copy_sql(copy)
                .build(arena, t);

            let cols = if compact {
                vec![
                    TableColumn::new("Account"),
                    TableColumn::new("Plan").width(90.0),
                    TableColumn::new("MRR").width(80.0),
                ]
            } else {
                vec![
                    TableColumn::new("Account"),
                    TableColumn::new("Plan").width(100.0),
                    TableColumn::new("Region").width(110.0),
                    TableColumn::new("Seats").width(70.0),
                    TableColumn::new("MRR").width(90.0),
                    TableColumn::new("Status").width(86.0),
                ]
            };

            let rows: Vec<TableRow<'_>> = matched
                .iter()
                .map(|r| {
                    let cells: Vec<TableCell<'_>> = if compact {
                        vec![
                            TableCell::node(
                                text_semibold(arena, r.account, c.text, t.type_scale.small),
                                r.account,
                            ),
                            TableCell::node(
                                Badge::new(r.plan).tone(BadgeTone::Accent).build(arena, t),
                                r.plan,
                            ),
                            TableCell::node(
                                text_mono(arena, format!("${}", r.mrr), c.text, t.type_scale.small),
                                format!("{:06}", r.mrr),
                            ),
                        ]
                    } else {
                        let status_tone = match r.status {
                            "active" => BadgeTone::Success,
                            "trial" => BadgeTone::Info,
                            _ => BadgeTone::Warning,
                        };
                        vec![
                            TableCell::node(
                                text_semibold(arena, r.account, c.text, t.type_scale.small),
                                r.account,
                            ),
                            TableCell::node(
                                Badge::new(r.plan).tone(BadgeTone::Accent).build(arena, t),
                                r.plan,
                            ),
                            TableCell::node(
                                text_mono(arena, r.region, c.text_muted, t.type_scale.caption),
                                r.region,
                            ),
                            TableCell::node(
                                text_mono(arena, r.seats.to_string(), c.text, t.type_scale.small),
                                format!("{:04}", r.seats),
                            ),
                            TableCell::node(
                                text_mono(arena, format!("${}", r.mrr), c.text, t.type_scale.small),
                                format!("{:06}", r.mrr),
                            ),
                            TableCell::node(
                                Badge::new(r.status).tone(status_tone).build(arena, t),
                                r.status,
                            ),
                        ]
                    };
                    TableRow::new(cells)
                })
                .collect();

            let table_raw = DataTable::new(cols, rows)
                .compact(true)
                .empty_message("No customer accounts match the current query rules.")
                .build(arena, t);
            let table_key =
                ((matched.len() as u64) << 24) ^ (total_mrr as u64) ^ ((combinator as u64) << 40);
            let table = AnimatedSwitcher::new(0xB20_0010, table_key, table_raw)
                .preset(AnimatePreset::Fade)
                .motion(t.motion)
                .build(arena);

            div()
                .col()
                .w_full()
                .gap(12.0)
                .p(14.0)
                .bg(c.canvas)
                .children([kpis, qb, table])
                .build(arena)
        });

        self.block_frame(
            arena,
            BlockMeta {
                index: INDEX,
                slug: "analytics-01",
                title: "Revenue & Query Console",
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }
}
