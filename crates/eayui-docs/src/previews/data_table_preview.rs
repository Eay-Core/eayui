use eayui_components::ui;
use eayui_components::{
    Avatar, Badge, BadgeTone, Button, ButtonVariant, ColumnAlign, ControlSize, DataTable, Icon,
    IconKind, ProgressBar, TableCell, TableColumn, TableRow,
};
use eayui_core::{EayTheme, NodeId, UiArena};

use super::actions::*;
use super::state::PreviewState;

mod parts;
use parts::*;

/// Structured domain object displayed in the interactive `DataTable` preview.
struct OrderRecord {
    id: &'static str,
    name: &'static str,
    email: &'static str,
    role: &'static str,
    status: &'static str,
    plan: &'static str,
    quota_pct: f32,
    amount: &'static str,
    method: &'static str,
}

const ORDERS: [OrderRecord; 8] = [
    OrderRecord {
        id: "ORD-8419",
        name: "Nadia Kusuma",
        email: "nadia@eay.example",
        role: "Design Lead",
        status: "Success",
        plan: "Pro Studio",
        quota_pct: 0.82,
        amount: "$316.00",
        method: "Visa ••42",
    },
    OrderRecord {
        id: "ORD-8420",
        name: "Raka Pratama",
        email: "raka@eay.example",
        role: "Graphics Eng",
        status: "Success",
        plan: "Team GPU",
        quota_pct: 0.64,
        amount: "$242.00",
        method: "Apple Pay",
    },
    OrderRecord {
        id: "ORD-8421",
        name: "Clara Lindqvist",
        email: "clara@eay.example",
        role: "Product Ops",
        status: "Pending",
        plan: "Enterprise",
        quota_pct: 0.91,
        amount: "$837.00",
        method: "SEPA Wire",
    },
    OrderRecord {
        id: "ORD-8422",
        name: "Kenji Sato",
        email: "kenji@eay.example",
        role: "Shader Arch",
        status: "Success",
        plan: "Enterprise",
        quota_pct: 0.74,
        amount: "$874.00",
        method: "Amex ••09",
    },
    OrderRecord {
        id: "ORD-8423",
        name: "Tariq Al-Mansoor",
        email: "tariq@eay.example",
        role: "Systems Dev",
        status: "Failed",
        plan: "Team GPU",
        quota_pct: 0.38,
        amount: "$721.00",
        method: "Card ••18",
    },
    OrderRecord {
        id: "ORD-8424",
        name: "Maya Chen",
        email: "maya@eay.example",
        role: "UI Engineer",
        status: "Success",
        plan: "Pro Studio",
        quota_pct: 0.56,
        amount: "$490.00",
        method: "Visa ••77",
    },
    OrderRecord {
        id: "ORD-8425",
        name: "Devon Brooks",
        email: "devon@eay.example",
        role: "Indie Maker",
        status: "Pending",
        plan: "Starter",
        quota_pct: 0.29,
        amount: "$185.00",
        method: "PayPal",
    },
    OrderRecord {
        id: "ORD-8426",
        name: "Sora Takahashi",
        email: "sora@eay.example",
        role: "Core Maintainer",
        status: "Failed",
        plan: "Team GPU",
        quota_pct: 0.45,
        amount: "$640.00",
        method: "Visa ••31",
    },
];

const COL_META: [(&str, Option<f32>, ColumnAlign); 4] = [
    ("Customer", None, ColumnAlign::Left),
    ("Status", Some(86.0), ColumnAlign::Center),
    ("Plan & Quota", Some(122.0), ColumnAlign::Left),
    ("Amount", Some(96.0), ColumnAlign::Right),
];

const PAGE_SIZES: [usize; 3] = [4, 6, 8];

/// Builds the interactive `DataTable` preview with rich structured data objects,
/// inline row actions, drag-and-drop row & column reordering, and a Columns dropdown.
pub(super) fn build_data_table_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &PreviewState,
    stage_w: f32,
) -> NodeId {
    let c = &theme.colors;
    let filter_labels = ["All", "Success", "Pending", "Failed"];
    let filter_query = if state.table_filter_idx == 0 {
        ""
    } else {
        filter_labels[state.table_filter_idx]
    };

    let mode_lbl = match state.table_sticky_mode {
        1 => "Sticky",
        2 => "Scroll",
        _ => "Paged",
    };
    let toolbar = ui!(arena, theme =>
        Column(
            w_full,
            gap: 6.0,
            z_index: if state.table_cols_menu_open { 45 } else { 1 },
            children: [
                Row(
                    wrap,
                    w_full,
                    items_center,
                    justify_between,
                    gap: theme.space.sm,
                    children: [
                        Row(
                            items_center,
                            gap: 4.0,
                            children: [
                                for (idx, lbl) in filter_labels.iter().enumerate() {
                                    Button(
                                        *lbl,
                                        variant: if state.table_filter_idx == idx {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Ghost
                                        },
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Preview(crate::PreviewMsg::TableFilter(idx)),
                                    )
                                }
                            ],
                        ),
                        Row(
                            wrap,
                            items_center,
                            gap: 4.0,
                            children: [
                                build_columns_dropdown(arena, theme, state),
                                Button(
                                    mode_lbl,
                                    variant: if state.table_sticky_mode == 0 {
                                        ButtonVariant::Outline
                                    } else {
                                        ButtonVariant::Secondary
                                    },
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Preview(crate::PreviewMsg::TableStickyMode),
                                ),
                                Button(
                                    if state.table_compact { "Compact" } else { "Default" },
                                    variant: ButtonVariant::Outline,
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Preview(crate::PreviewMsg::TableCompact),
                                ),
                                Button(
                                    "Reset",
                                    variant: ButtonVariant::Ghost,
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Preview(crate::PreviewMsg::TableReset),
                                ),
                            ],
                        ),
                    ],
                ),
                Text(
                    "Rich object cells via TableCell::node  •  Drag header edges to resize columns  •  Drag 6-dot rail or headers to reorder",
                    color: c.text_muted,
                    size: theme.type_scale.caption,
                ),
            ],
        )
    );

    let columns: Vec<TableColumn<'_>> = state
        .table_col_order
        .iter()
        .map(|&col_id| {
            let (title, width, align) = COL_META[col_id];
            let mut col = TableColumn::new(title)
                .align(align)
                .visible(state.table_col_visible[col_id])
                .sortable(crate::Msg::Preview(crate::PreviewMsg::TableSort(col_id)))
                .resizable(true);
            if let Some(w) = width {
                col = col.width(w);
            }
            col
        })
        .collect();

    let rows: Vec<TableRow<'_>> = state
        .table_row_order
        .iter()
        .map(|&row_id| {
            let base = build_order_cells(arena, theme, &ORDERS[row_id], state.table_compact);
            let ordered = [
                base[state.table_col_order[0]].clone(),
                base[state.table_col_order[1]].clone(),
                base[state.table_col_order[2]].clone(),
                base[state.table_col_order[3]].clone(),
            ];
            let actions = build_row_action_cluster(
                arena,
                theme,
                row_id,
                state.table_active_action_row == Some(row_id),
            );
            TableRow::new(ordered)
                .selected(state.table_selected[row_id])
                .on_click(crate::Msg::Preview(crate::PreviewMsg::TableRow(row_id)))
                .action_node(actions)
        })
        .collect();

    let all_selected = state.table_selected.iter().all(|&s| s);
    let any_selected = state.table_selected.iter().any(|&s| s);
    let mut dt = DataTable::new(columns, rows)
        .filter_query(filter_query)
        .selectable_indeterminate(
            all_selected,
            any_selected && !all_selected,
            crate::Msg::Preview(crate::PreviewMsg::TableToggleAll),
        )
        .row_drag(
            crate::Msg::Preview(crate::PreviewMsg::TableRowDrag),
            state.table_drag_row_visual,
        )
        .col_drag(
            crate::Msg::Preview(crate::PreviewMsg::TableColDrag),
            state.table_drag_col_visual,
        )
        .action_col_width(114.0)
        .compact(state.table_compact)
        .toolbar(toolbar)
        .empty_message("No orders match the active filter.");

    if state.table_sort_enabled
        && let Some(visual_col) = state
            .table_col_order
            .iter()
            .position(|&c_id| c_id == state.table_sort_col)
    {
        dt = dt.sort(visual_col, state.table_sort_dir);
    }

    dt = match state.table_sticky_mode {
        1 => dt.sticky_header(224.0, SCROLL_PREVIEW_TABLE_MAIN),
        2 => dt.fixed_height(246.0, SCROLL_PREVIEW_TABLE_MAIN),
        _ => dt
            .pagination(
                state.table_page,
                state.table_page_size,
                crate::Msg::Preview(crate::PreviewMsg::TablePagePrev),
                crate::Msg::Preview(crate::PreviewMsg::TablePageNext),
            )
            .page_sizes(&PAGE_SIZES, |i| {
                crate::Msg::Preview(crate::PreviewMsg::TablePageSize(i))
            }),
    };

    if let Some(row_id) = state.table_active_action_row {
        let rec = &ORDERS[row_id];
        let inspector = ui!(arena, theme =>
            Column(
                w_full,
                gap: 6.0,
                px: theme.space.md,
                py: 10.0,
                bg: c.elevated,
                border: (1.0, c.border_strong),
                rounded: theme.radius.md,
                children: [
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        gap: theme.space.sm,
                        children: [
                            Row(
                                items_center,
                                gap: 10.0,
                                children: [
                                    Avatar(rec.name, size: ControlSize::Md),
                                    Column(
                                        gap: 2.0,
                                        children: [
                                            Row(
                                                items_center,
                                                gap: 8.0,
                                                children: [
                                                    Text(
                                                        rec.name,
                                                        color: c.text,
                                                        size: theme.type_scale.small,
                                                        weight: Medium,
                                                    ),
                                                    Badge(rec.id, tone: BadgeTone::Accent),
                                                    Badge(
                                                        rec.status,
                                                        tone: status_tone(rec.status),
                                                    ),
                                                ],
                                            ),
                                            Text(
                                                format!(
                                                    "{}  •  {}  •  {} ({})  •  {}",
                                                    rec.role,
                                                    rec.email,
                                                    rec.plan,
                                                    rec.method,
                                                    rec.amount
                                                ),
                                                color: c.text_muted,
                                                size: theme.type_scale.caption,
                                            ),
                                        ],
                                    ),
                                ],
                            ),
                            Row(
                                shrink_0,
                                items_center,
                                gap: 4.0,
                                children: [
                                    Button(
                                        "Copy ID",
                                        leading_icon: IconKind::Copy,
                                        variant: ButtonVariant::Secondary,
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Preview(
                                            crate::PreviewMsg::TableRowActionCopy,
                                        ),
                                    ),
                                    Button(
                                        "Invoice Ledger",
                                        variant: ButtonVariant::Outline,
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Preview(
                                            crate::PreviewMsg::TableRowActionView,
                                        ),
                                    ),
                                    Button(
                                        "Dismiss",
                                        variant: ButtonVariant::Ghost,
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Preview(
                                            crate::PreviewMsg::TableRowActionClose,
                                        ),
                                    ),
                                ],
                            ),
                        ],
                    ),
                    if !state.table_last_action_msg.is_empty() {
                        Row(
                            items_center,
                            gap: 6.0,
                            children: [
                                Icon(IconKind::Check, size: 12.0, color: c.success),
                                Text(
                                    state.table_last_action_msg.as_str(),
                                    color: c.success,
                                    size: theme.type_scale.caption,
                                ),
                            ],
                        )
                    }
                ],
            )
        );
        dt = dt.footer_extra(inspector);
    }

    let _ = stage_w;
    ui!(arena, theme => Column(w_full, max_w: 820.0, min_w: 0.0, child: dt))
}
