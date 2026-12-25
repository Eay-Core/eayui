//! Playgrounds for boards, editors and other large tools.

use super::{Knobs, play};
use crate::Msg;
use crate::catalog::ComponentId as Id;
use eayui_components::*;
use eayui_core::{NodeId, ScrollId, div, text_medium};

const SCROLL: ScrollId = 0x504C_0005;

pub(super) fn draw(k: &mut Knobs, id: Id) -> Option<NodeId> {
    Some(match id {
        Id::KanbanBoard => {
            let title = k.text("title", "Fix sign in");
            let priority = k.pick(
                "priority",
                &[
                    KanbanPriority::High,
                    KanbanPriority::Low,
                    KanbanPriority::Medium,
                    KanbanPriority::Urgent,
                ],
            );
            let progress = k.num("progress", 0.4, 0.0, 1.0);
            let limit = k.int("limit", 2, 1, 6);
            play!(k, KanbanBoard::new([
                    KanbanColumn::new("To do", [KanbanCard::new("Write the guide", "Docs", "Ada")]),
                    KanbanColumn::new("Doing", [
                        KanbanCard::new(&title, "Bug", "June")
                            .priority(priority)
                            .progress(progress),
                        KanbanCard::new("New icons", "Design", "Noor"),
                    ]).wip_limit(limit),
                ]);
                compact: flag(false))
        }
        Id::TransferList => {
            let ada = k.flag("ada", false);
            let june = k.flag("june", true);
            let noor_selected = k.flag("noor_selected", true);
            play!(k, TransferList::new(&[
                    TransferItem::new("Ada").meta("Design").in_target(ada),
                    TransferItem::new("June").meta("Support").in_target(june),
                    TransferItem::new("Noor").meta("Finance").selected(noor_selected),
                    TransferItem::new("Tomas").meta("Left in May").disabled(true),
                ])
                    .titles("Everyone", "On call");
                width: num(480.0, 380.0, 600.0),
                pane_height: num(200.0, 120.0, 320.0))
        }
        Id::FilterBar => {
            let status = k.flag("status", true);
            let owner = k.flag("owner", false);
            play!(k, FilterBar::new(&[
                    FilterChip::new("Status", "is", "Open").active(status),
                    FilterChip::new("Owner", "is", "June").active(owner),
                ])
                    .presets(&[FilterPreset::new("Mine", true), FilterPreset::new("Late", false)]);
                result_count: int(24, 0, 200),
                add_label: text("Add filter"),
                show_add_button: flag(true),
                width: num(520.0, 320.0, 640.0))
        }
        Id::QueryBuilder => {
            let combinator = k.pick("combinator", &[QueryCombinator::All, QueryCombinator::Any]);
            let operator = k.pick(
                "operator",
                &[
                    QueryOperator::Equals,
                    QueryOperator::NotEquals,
                    QueryOperator::Contains,
                    QueryOperator::GreaterThan,
                    QueryOperator::LessThan,
                    QueryOperator::In,
                ],
            );
            let value = k.text("value", "Lisbon");
            play!(k, QueryBuilder::new(combinator, &[
                    QueryRule::new("city", operator, value),
                    QueryRule::new("orders", QueryOperator::GreaterThan, "10"),
                ]);
                title: text("Audience"),
                match_count: int(182, 0, 500),
                show_sql_preview: flag(true),
                width: num(520.0, 380.0, 640.0))
        }
        Id::FlowEditor => {
            let selected = k.index("selected", 3);
            play!(k, FlowEditor::new(&[
                    FlowNode::new("form", "Form sent", "Trigger", 20.0, 30.0),
                    FlowNode::new("check", "Is it spam?", "Rule", 210.0, 110.0)
                        .tone(FlowNodeTone::Warning),
                    FlowNode::new("mail", "Send a reply", "Action", 400.0, 30.0)
                        .tone(FlowNodeTone::Success),
                ], &[FlowEdge::new(0, 1), FlowEdge::new(1, 2).label("no")])
                    .size(580.0, 280.0)
                    .selected(Some(selected))
                    .on_node_click(k.choose("selected"));
                edge_curve: pick(&[
                    FlowEdgeCurve::Smooth,
                    FlowEdgeCurve::Soft,
                    FlowEdgeCurve::Step,
                    FlowEdgeCurve::Orthogonal,
                    FlowEdgeCurve::Straight,
                ]),
                edge_anim: pick(&[
                    FlowEdgeAnim::Flow,
                    FlowEdgeAnim::Dash,
                    FlowEdgeAnim::Pulse,
                    FlowEdgeAnim::None,
                ]),
                node_variant: pick(&[
                    FlowNodeVariant::Card,
                    FlowNodeVariant::Compact,
                    FlowNodeVariant::Stripe,
                    FlowNodeVariant::Solid,
                    FlowNodeVariant::Outline,
                ]),
                zoom: num(1.0, 0.5, 1.6),
                show_grid: flag(true))
        }
        Id::GanttBoard => {
            let selected = k.index("selected", 3);
            let zoom = k.pick(
                "zoom",
                &[GanttZoom::Days, GanttZoom::Detailed, GanttZoom::Sprint],
            );
            let progress = k.num("progress", 0.5, 0.0, 1.0);
            play!(k, GanttBoard::new("Launch", &[
                    GanttTask::new("a", "Research", "Ada", 0.0, 4.0).progress(1.0),
                    GanttTask::new("b", "Build", "June", 3.0, 7.0).progress(progress),
                    GanttTask::new("c", "Go live", "Noor", 11.0, 1.0).milestone(true).depends_on("b"),
                ])
                    .scroll_x_id(SCROLL)
                    .selected(Some(selected))
                    .on_select(k.choose("selected"))
                    .zoom(zoom)
                    .on_zoom(k.choose("zoom"));
                total_days: int(14, 12, 40),
                today_day: num(5.0, 0.0, 12.0))
        }
        Id::Spreadsheet => {
            let row = k.int("row", 1, 0, 3);
            let col = k.int("col", 1, 0, 2);
            let rows = [
                ["Item", "Price", "Paid"],
                ["Desk", "240", "yes"],
                ["Lamp", "35", "no"],
                ["Sum", "=B2+B3", ""],
            ]
            .map(|row| row.map(String::from).to_vec());
            k.note("rows: &[Vec<String>], a value that starts with = is a formula");
            play!(k, Spreadsheet::new(&rows).scroll_x_id(SCROLL).active_cell(row, col);
                editing: flag(false),
                col_width: num(120.0, 70.0, 220.0))
        }
        Id::SignaturePad => {
            let ink = k.index("ink", 4);
            let line = k.num("line", 3.0, 1.0, 9.0);
            let points = (0..40).map(|i| {
                let t = i as f32 / 39.0;
                (
                    0.15 + 0.7 * t,
                    0.5 + 0.25 * (t * 19.0).sin() * (1.0 - t * 0.6),
                )
            });
            let strokes = [SignatureStroke {
                points: points.collect(),
                color_idx: ink,
                width: line,
            }];
            k.note("strokes: &[SignatureStroke { points, color_idx, width }]");
            play!(
                k,
                SignaturePad::new(&strokes)
                    .size(420.0, 200.0)
                    .active_color(ink)
                    .on_color(k.choose("ink"))
                    .active_width(line)
            )
        }
        Id::RichTextEditor => {
            let kind = k.pick(
                "kind",
                &[
                    RichBlockKind::Heading1,
                    RichBlockKind::Heading2,
                    RichBlockKind::Quote,
                    RichBlockKind::Bullet,
                    RichBlockKind::Code,
                ],
            );
            let words = k.text("words", "Plan for March");
            let checked = k.flag("checked", true);
            let slash = k.flag("slash", false);
            play!(k, RichTextEditor::new(&[
                    RichBlock::new(kind, words),
                    RichBlock::new(RichBlockKind::Paragraph, "Ship the new editor."),
                    RichBlock::new(RichBlockKind::Checklist, "Ask for feedback").checked(checked),
                ])
                    .slash_open(slash)
                    .on_slash_toggle(k.toggle("slash"));
                active_block: int(0, 0, 2),
                focused: flag(true))
        }
        Id::DragDrop => drag_drop(k),
        _ => return None,
    })
}

fn drag_drop(k: &mut Knobs) -> NodeId {
    let feedback = k.pick(
        "feedback",
        &[
            DragFeedback::Lift,
            DragFeedback::Tilt,
            DragFeedback::Ghost,
            DragFeedback::Plain,
        ],
    );
    let placeholder = k.pick(
        "placeholder",
        &[
            DragPlaceholder::Ghost,
            DragPlaceholder::Outline,
            DragPlaceholder::Hidden,
            DragPlaceholder::Keep,
        ],
    );
    let axis = k.pick(
        "axis",
        &[DragAxis::Free, DragAxis::Horizontal, DragAxis::Vertical],
    );
    let variant = k.pick(
        "variant",
        &[
            DropZoneVariant::Outline,
            DropZoneVariant::Fill,
            DropZoneVariant::Glow,
            DropZoneVariant::Bare,
        ],
    );
    k.start(
        "Draggable::new(Msg::Card, |arena, theme| card(arena, theme)).feedback_variant(feedback)\
         .placeholder(placeholder).axis(axis)",
    );
    k.given(
        "zone",
        "DragTarget::new(Msg::Zone, |arena, theme, state| page(arena)).variant(variant).build(arena, theme)",
    );
    let zones = [0, 1].map(|i| {
        let here = k.dropped == i;
        DragTarget::new(Msg::Pick(i), |arena, theme, _| {
            let content = if here {
                Draggable::new(Msg::Press, |arena, theme| {
                    let label = text_medium(arena, "Drag me", theme.colors.on_accent, 13.0);
                    div()
                        .px(16.0)
                        .py(12.0)
                        .bg(theme.colors.accent)
                        .rounded(theme.radius.md)
                        .child(label)
                        .build(arena)
                })
                .feedback_variant(feedback)
                .placeholder(placeholder)
                .axis(axis)
                .build(arena, theme)
            } else {
                text_medium(arena, "Drop here", theme.colors.text_muted, 13.0)
            };
            div()
                .w(170.0)
                .h(120.0)
                .items_center()
                .justify_center()
                .child(content)
                .build(arena)
        })
        .variant(variant)
        .build(k.arena, k.theme)
    });
    div().row().gap(16.0).children(zones).build(k.arena)
}
