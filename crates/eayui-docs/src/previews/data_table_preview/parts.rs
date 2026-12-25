//! Cell, row-action and Columns-dropdown builders for the `DataTable` preview.

use super::*;
use eayui_components::ui;

pub(super) fn status_tone(status: &str) -> BadgeTone {
    match status {
        "Success" => BadgeTone::Success,
        "Pending" => BadgeTone::Warning,
        _ => BadgeTone::Danger,
    }
}

/// Builds the Columns visibility checklist dropdown trigger + floating popover (`z_index(45)`).
pub(super) fn build_columns_dropdown(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &PreviewState,
) -> NodeId {
    let c = &theme.colors;
    let vis_count = state.table_col_visible.iter().filter(|&&v| v).count();
    ui!(arena, theme =>
        Column(
            z_index: if state.table_cols_menu_open { 45 } else { 1 },
            children: [
                Row(
                    shrink_0,
                    items_center,
                    gap: 6.0,
                    px: 10.0,
                    py: 5.0,
                    bg: if state.table_cols_menu_open { c.hover } else { c.surface },
                    hover_bg: c.hover,
                    border: (1.0, c.border),
                    rounded: theme.radius.sm,
                    on_click: crate::Msg::Preview(crate::PreviewMsg::TableColsMenu),
                    accessible: eayui_core::Accessible::new(
                        eayui_core::AccessRole::Button,
                        format!("Columns ({vis_count}/4)"),
                    )
                    .expanded(state.table_cols_menu_open),
                    children: [
                        Text(
                            format!("Columns ({vis_count}/4)"),
                            color: c.text,
                            size: theme.type_scale.caption,
                            weight: Medium,
                            no_wrap,
                        ),
                        Icon(
                            if state.table_cols_menu_open {
                                IconKind::ChevronUp
                            } else {
                                IconKind::ChevronDown
                            },
                            size: 11.0,
                            color: c.text_muted,
                        ),
                    ],
                ),
                if state.table_cols_menu_open {
                    let popover = ui!(arena, theme =>
                        Column(
                            absolute,
                            inset: (Some(32.0), Some(0.0), None, None),
                            w: 166.0,
                            gap: 2.0,
                            p: 5.0,
                            bg: c.elevated,
                            border: (1.0, c.border_strong),
                            rounded: theme.radius.md,
                            shadow_lg,
                            z_index: 45,
                            children: [
                                Row(
                                    w_full,
                                    px: 8.0,
                                    py: 4.0,
                                    child: Text(
                                        "Toggle columns",
                                        color: c.text_muted,
                                        size: theme.type_scale.caption,
                                    ),
                                ),
                                for (col_id, &(name, _, _)) in COL_META.iter().enumerate() {
                                    let checked = state.table_col_visible[col_id];
                                    let row = ui!(arena, theme =>
                                        Row(
                                            w_full,
                                            items_center,
                                            gap: 8.0,
                                            px: 8.0,
                                            py: 5.0,
                                            rounded: theme.radius.sm,
                                            hover_bg: c.hover,
                                            on_click: crate::Msg::Preview(crate::PreviewMsg::TableColVis(
                                                col_id,
                                            )),
                                            accessible: eayui_core::Accessible::new(
                                                eayui_core::AccessRole::CheckBox,
                                                name,
                                            )
                                            .checked(checked),
                                            children: [
                                                if checked {
                                                    Row(
                                                        w: 14.0,
                                                        h: 14.0,
                                                        shrink_0,
                                                        items_center,
                                                        justify_center,
                                                        bg: c.accent,
                                                        border: (1.0, c.accent),
                                                        rounded: 3.0,
                                                        child: Icon(
                                                            IconKind::Check,
                                                            size: 9.0,
                                                            color: c.on_accent,
                                                        ),
                                                    )
                                                } else {
                                                    Container(
                                                        w: 14.0,
                                                        h: 14.0,
                                                        shrink_0,
                                                        bg: c.canvas,
                                                        border: (1.0, c.border_strong),
                                                        rounded: 3.0,
                                                    )
                                                }
                                                Text(
                                                    name,
                                                    color: c.text,
                                                    size: theme.type_scale.small,
                                                ),
                                            ],
                                        )
                                    );
                                    row
                                }
                            ],
                        )
                    );
                    popover
                }
            ],
        )
    )
}

/// Builds the four rich object cells for an [`OrderRecord`].
pub(super) fn build_order_cells<'a>(
    arena: &mut UiArena,
    theme: &EayTheme,
    rec: &'a OrderRecord,
    compact: bool,
) -> [TableCell<'a>; 4] {
    let c = &theme.colors;
    let name_txt = ui!(arena, theme =>
        Text(rec.name, color: c.text, size: theme.type_scale.small, weight: Medium, no_wrap)
    );
    let customer_node = ui!(arena, theme =>
        Row(
            w_full,
            min_w: 0.0,
            clip,
            items_center,
            gap: 8.0,
            children: [
                Avatar(rec.name, size: ControlSize::Sm),
                if compact {
                    Column(grow: 1.0, min_w: 0.0, clip, child: name_txt)
                } else {
                    Column(
                        grow: 1.0,
                        min_w: 0.0,
                        clip,
                        gap: 1.0,
                        children: [
                            name_txt,
                            Text(rec.email, color: c.text_muted, size: 11.0, no_wrap),
                        ],
                    )
                }
            ],
        )
    );

    let status_node = ui!(arena, theme => Badge(rec.status, tone: status_tone(rec.status)));

    let pct_str = format!("{}%", (rec.quota_pct * 100.0).round() as u32);
    let plan_node = ui!(arena, theme =>
        Column(
            w: 96.0,
            gap: 4.0,
            children: [
                Row(
                    w: 96.0,
                    items_center,
                    justify_between,
                    gap: 4.0,
                    children: [
                        Text(rec.plan, color: c.text, size: 11.5, weight: Medium, no_wrap),
                        Text(pct_str, color: c.text_muted, size: 10.5, family: Mono, no_wrap),
                    ],
                ),
                ProgressBar(96.0, rec.quota_pct),
            ],
        )
    );
    let amt_txt = ui!(arena, theme =>
        Text(rec.amount, color: c.text, size: theme.type_scale.small, family: Mono, no_wrap)
    );
    let amount_node = if compact {
        amt_txt
    } else {
        ui!(arena, theme =>
            Column(
                items_end,
                gap: 1.0,
                children: [
                    amt_txt,
                    Text(rec.method, color: c.text_muted, size: 10.5, no_wrap),
                ],
            )
        )
    };

    [
        TableCell::node(
            customer_node,
            format!("{} {} {}", rec.name, rec.email, rec.id),
        ),
        TableCell::node(status_node, rec.status),
        TableCell::node(plan_node, rec.plan),
        TableCell::node(amount_node, rec.amount),
    ]
}

/// Builds a crisp, zero-ambiguity inline row action cluster (`View` + one-click `Copy`).
pub(super) fn build_row_action_cluster(
    arena: &mut UiArena,
    theme: &EayTheme,
    row_id: usize,
    is_inspecting: bool,
) -> NodeId {
    let c = &theme.colors;

    ui!(arena, theme =>
        Row(
            shrink_0,
            items_center,
            gap: 5.0,
            children: [
                Row(
                    h: 26.0,
                    shrink_0,
                    items_center,
                    gap: 5.0,
                    px: 8.0,
                    bg: if is_inspecting { c.accent } else { c.surface },
                    hover_bg: if is_inspecting { c.accent } else { c.hover },
                    border: (1.0, if is_inspecting { c.accent } else { c.border }),
                    rounded: theme.radius.sm,
                    on_click: crate::Msg::Preview(crate::PreviewMsg::TableRowAction(row_id)),
                    accessible: eayui_core::Accessible::new(
                        eayui_core::AccessRole::Button,
                        if is_inspecting {
                            format!("Close details for {}", ORDERS[row_id].id)
                        } else {
                            format!("View {}", ORDERS[row_id].id)
                        },
                    ),
                    children: [
                        Icon(
                            IconKind::Eye,
                            size: 12.0,
                            color: if is_inspecting { c.on_accent } else { c.text_secondary },
                        ),
                        Text(
                            if is_inspecting { "Open" } else { "View" },
                            color: if is_inspecting { c.on_accent } else { c.text },
                            size: 11.5,
                            weight: Medium,
                            no_wrap,
                        ),
                    ],
                ),
                Row(
                    w: 26.0,
                    h: 26.0,
                    shrink_0,
                    items_center,
                    justify_center,
                    bg: c.surface,
                    hover_bg: c.hover,
                    border: (1.0, c.border),
                    rounded: theme.radius.sm,
                    on_click: crate::Msg::Preview(crate::PreviewMsg::TableRowQuickCopy(row_id)),
                    accessible: eayui_core::Accessible::new(
                        eayui_core::AccessRole::Button,
                        format!("Copy {}", ORDERS[row_id].id),
                    ),
                    child: Icon(IconKind::Copy, size: 12.0, color: c.text_secondary),
                ),
            ],
        )
    )
}
