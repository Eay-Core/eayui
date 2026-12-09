use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ColumnAlign, ControlSize, DataTable, Icon, IconKind,
    TableColumn, TableRow,
};
use eayui_core::{EayTheme, NodeId, UiArena, div, text, text_medium};

use super::actions::*;
use super::state::PreviewState;

const PAYMENTS: [(&str, &str, &str, &str); 8] = [
    ("m5gr84i9", "Success", "ken99@example.com", "$316.00"),
    ("3u1reuv4", "Success", "abe45@example.com", "$242.00"),
    ("derv1ws0", "Pending", "monserrat44@example.com", "$837.00"),
    ("5kma53ae", "Success", "silas22@example.com", "$874.00"),
    ("bhqecj4p", "Failed", "carmella@example.com", "$721.00"),
    ("9x4p2k7m", "Success", "devon88@example.com", "$490.00"),
    ("7w2c9v1n", "Pending", "nina.r@example.com", "$185.00"),
    ("4q8z6b3t", "Failed", "tariq@example.com", "$640.00"),
];

const COL_META: [(&str, Option<f32>, ColumnAlign); 4] = [
    ("ID", Some(88.0), ColumnAlign::Left),
    ("Status", Some(84.0), ColumnAlign::Center),
    ("Email", None, ColumnAlign::Left),
    ("Amount", Some(88.0), ColumnAlign::Right),
];

const PAGE_SIZES: [usize; 3] = [4, 6, 8];

/// Builds the Columns visibility checklist dropdown trigger + floating popover (`z_index(45)`).
fn build_columns_dropdown(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &PreviewState,
) -> NodeId {
    let c = &theme.colors;
    let vis_count = state.table_col_visible.iter().filter(|&&v| v).count();
    let label = text_medium(
        arena,
        format!("Columns ({vis_count}/4)"),
        c.text,
        theme.type_scale.caption,
    );
    let chevron = Icon::new(if state.table_cols_menu_open {
        IconKind::ChevronUp
    } else {
        IconKind::ChevronDown
    })
    .size(11.0)
    .color(c.text_muted)
    .build(arena, theme);

    let trigger = div()
        .row()
        .items_center()
        .gap(6.0)
        .px(10.0)
        .py(5.0)
        .bg(if state.table_cols_menu_open {
            c.hover
        } else {
            c.surface
        })
        .hover_bg(c.hover)
        .border(1.0, c.border)
        .rounded(theme.radius.sm)
        .on_click(ACT_PREVIEW_TABLE_COLS_MENU)
        .children([label, chevron])
        .build(arena);

    let mut wrapper_children = vec![trigger];
    if state.table_cols_menu_open {
        let mut menu_items = Vec::with_capacity(5);
        menu_items.push(
            div()
                .row()
                .w_full()
                .px(8.0)
                .py(4.0)
                .child(text(
                    arena,
                    "Toggle columns",
                    c.text_muted,
                    theme.type_scale.caption,
                ))
                .build(arena),
        );
        for (col_id, &(name, _, _)) in COL_META.iter().enumerate() {
            let checked = state.table_col_visible[col_id];
            let check_box = if checked {
                let mark = Icon::new(IconKind::Check)
                    .size(9.0)
                    .color(c.on_accent)
                    .build(arena, theme);
                div()
                    .row()
                    .w(14.0)
                    .h(14.0)
                    .shrink_0()
                    .items_center()
                    .justify_center()
                    .bg(c.accent)
                    .border(1.0, c.accent)
                    .rounded(3.0)
                    .child(mark)
                    .build(arena)
            } else {
                div()
                    .w(14.0)
                    .h(14.0)
                    .shrink_0()
                    .bg(c.canvas)
                    .border(1.0, c.border_strong)
                    .rounded(3.0)
                    .build(arena)
            };
            let item_lbl = text(arena, name, c.text, theme.type_scale.small);
            let row = div()
                .row()
                .w_full()
                .items_center()
                .gap(8.0)
                .px(8.0)
                .py(5.0)
                .rounded(theme.radius.sm)
                .hover_bg(c.hover)
                .on_click(ACT_PREVIEW_TABLE_COL_VIS_BASE + col_id as u64)
                .children([check_box, item_lbl])
                .build(arena);
            menu_items.push(row);
        }
        let popover = div()
            .col()
            .absolute()
            .inset(Some(32.0), Some(0.0), None, None)
            .w(158.0)
            .gap(2.0)
            .p(5.0)
            .bg(c.elevated)
            .border(1.0, c.border_strong)
            .rounded(theme.radius.md)
            .shadow_lg()
            .z_index(45)
            .children(menu_items)
            .build(arena);
        wrapper_children.push(popover);
    }

    div()
        .col()
        .z_index(if state.table_cols_menu_open { 45 } else { 1 })
        .children(wrapper_children)
        .build(arena)
}

/// Builds the full-featured interactive shadcn/TanStack-style `DataTable` preview
/// with drag-and-drop row & column reordering and a floating Columns visibility dropdown.
pub(super) fn build_data_table_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &PreviewState,
    stage_w: f32,
) -> NodeId {
    let c = &theme.colors;

    // 1. Single-row sleek toolbar: Status filter chips on left; Columns dropdown + View + Compact + Reset on right
    let filter_labels = ["All", "Success", "Pending", "Failed"];
    let filter_query = if state.table_filter_idx == 0 {
        ""
    } else {
        filter_labels[state.table_filter_idx]
    };

    let filter_btns: Vec<NodeId> = filter_labels
        .iter()
        .enumerate()
        .map(|(idx, lbl)| {
            Button::new(*lbl)
                .variant(if state.table_filter_idx == idx {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Ghost
                })
                .size(ControlSize::Sm)
                .on_click(ACT_PREVIEW_TABLE_FILTER_BASE + idx as u64)
                .build(arena, theme)
        })
        .collect();
    let filter_row = div()
        .row()
        .items_center()
        .gap(4.0)
        .children(filter_btns)
        .build(arena);

    let cols_dropdown = build_columns_dropdown(arena, theme, state);

    let mode_lbl = match state.table_sticky_mode {
        1 => "Sticky",
        2 => "Scroll",
        _ => "Paged",
    };
    let mode_btn = Button::new(mode_lbl)
        .variant(if state.table_sticky_mode == 0 {
            ButtonVariant::Outline
        } else {
            ButtonVariant::Secondary
        })
        .size(ControlSize::Sm)
        .on_click(ACT_PREVIEW_TABLE_STICKY_MODE)
        .build(arena, theme);

    let compact_btn = Button::new(if state.table_compact {
        "Compact"
    } else {
        "Normal"
    })
    .variant(ButtonVariant::Outline)
    .size(ControlSize::Sm)
    .on_click(ACT_PREVIEW_TABLE_COMPACT)
    .build(arena, theme);

    let reset_btn = Button::new("Reset")
        .variant(ButtonVariant::Ghost)
        .size(ControlSize::Sm)
        .on_click(ACT_PREVIEW_TABLE_RESET)
        .build(arena, theme);

    let right_controls = div()
        .row()
        .items_center()
        .gap(4.0)
        .children([cols_dropdown, mode_btn, compact_btn, reset_btn])
        .build(arena);

    let toolbar_row = div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .gap(theme.space.sm)
        .children([filter_row, right_controls])
        .build(arena);

    let drag_hint = text(
        arena,
        "Drag 6-dot rail to reorder rows  •  Drag headers horizontally to reorder columns  •  Click header to sort",
        c.text_muted,
        theme.type_scale.caption,
    );

    let toolbar = div()
        .col()
        .w_full()
        .gap(6.0)
        .z_index(if state.table_cols_menu_open { 45 } else { 1 })
        .children([toolbar_row, drag_hint])
        .build(arena);

    // 2. Build columns in current visual order (sortable + horizontal drag-and-drop)
    let columns: Vec<TableColumn<'_>> = state
        .table_col_order
        .iter()
        .map(|&col_id| {
            let (title, width, align) = COL_META[col_id];
            let mut col = TableColumn::new(title)
                .align(align)
                .visible(state.table_col_visible[col_id])
                .sortable(ACT_PREVIEW_TABLE_SORT_BASE + col_id as u64);
            if let Some(w) = width {
                col = col.width(w);
            }
            col
        })
        .collect();

    // 3. Build rows in current visual order with cells mapped to current column order
    let rows: Vec<TableRow<'_>> = state
        .table_row_order
        .iter()
        .map(|&row_id| {
            let (pid, st, email, amt) = PAYMENTS[row_id];
            let base_cells = [pid, st, email, amt];
            let ordered_cells = [
                base_cells[state.table_col_order[0]],
                base_cells[state.table_col_order[1]],
                base_cells[state.table_col_order[2]],
                base_cells[state.table_col_order[3]],
            ];
            TableRow::new(ordered_cells)
                .selected(state.table_selected[row_id])
                .on_click(ACT_PREVIEW_TABLE_ROW_BASE + row_id as u64)
                .row_action(ACT_PREVIEW_TABLE_ROW_ACTION_BASE + row_id as u64)
        })
        .collect();

    let all_selected = state.table_selected.iter().all(|&s| s);
    let any_selected = state.table_selected.iter().any(|&s| s);

    let mut dt = DataTable::new(columns, rows)
        .filter_query(filter_query)
        .selectable_indeterminate(
            all_selected,
            any_selected && !all_selected,
            ACT_PREVIEW_TABLE_TOGGLE_ALL,
        )
        .row_drag(ACT_PREVIEW_TABLE_ROW_DRAG, state.table_drag_row_visual)
        .col_drag(ACT_PREVIEW_TABLE_COL_DRAG, state.table_drag_col_visual)
        .compact(state.table_compact)
        .toolbar(toolbar)
        .empty_message("No payments match the active filter.");

    if state.table_sort_enabled {
        if let Some(visual_col) = state
            .table_col_order
            .iter()
            .position(|&c_id| c_id == state.table_sort_col)
        {
            dt = dt.sort(visual_col, state.table_sort_dir);
        }
    }

    dt = match state.table_sticky_mode {
        1 => dt.sticky_header(188.0, SCROLL_PREVIEW_TABLE_MAIN),
        2 => dt.fixed_height(206.0, SCROLL_PREVIEW_TABLE_MAIN),
        _ => dt
            .pagination(
                state.table_page,
                state.table_page_size,
                ACT_PREVIEW_TABLE_PAGE_PREV,
                ACT_PREVIEW_TABLE_PAGE_NEXT,
            )
            .page_sizes(&PAGE_SIZES, ACT_PREVIEW_TABLE_PAGE_SIZE_BASE),
    };

    // 4. Optional row action inspector bar beneath the table
    if let Some(row_id) = state.table_active_action_row {
        let (pid, st, email, amt) = PAYMENTS[row_id];
        let info = div()
            .row()
            .items_center()
            .gap(theme.space.sm)
            .children([
                Badge::new(pid).tone(BadgeTone::Accent).build(arena, theme),
                text_medium(arena, email, c.text, theme.type_scale.small),
                text(
                    arena,
                    format!("{st}  •  {amt}"),
                    c.text_muted,
                    theme.type_scale.caption,
                ),
            ])
            .build(arena);

        let copy_btn = Button::new("Copy payment ID")
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_TABLE_ROW_ACTION_COPY)
            .build(arena, theme);
        let view_btn = Button::new("View customer")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_TABLE_ROW_ACTION_VIEW)
            .build(arena, theme);
        let close_btn = Button::new("Close")
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_TABLE_ROW_ACTION_CLOSE)
            .build(arena, theme);
        let btns = div()
            .row()
            .items_center()
            .gap(4.0)
            .children([copy_btn, view_btn, close_btn])
            .build(arena);

        let top_bar = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(theme.space.sm)
            .children([info, btns])
            .build(arena);

        let mut bar_children = vec![top_bar];
        if !state.table_last_action_msg.is_empty() {
            bar_children.push(text(
                arena,
                state.table_last_action_msg.as_str(),
                c.success,
                theme.type_scale.caption,
            ));
        }

        let action_bar = div()
            .col()
            .w_full()
            .gap(4.0)
            .px(theme.space.md)
            .py(theme.space.sm)
            .bg(c.elevated)
            .border(1.0, c.border)
            .rounded(theme.radius.sm)
            .children(bar_children)
            .build(arena);
        dt = dt.footer_extra(action_bar);
    }

    let table_node = dt.build(arena, theme);
    div()
        .col()
        .w(stage_w.max(540.0))
        .child(table_node)
        .build(arena)
}
