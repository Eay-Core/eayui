use eayui_components::{
    Avatar, Badge, BadgeTone, Button, ButtonVariant, ColumnAlign, ControlSize, DataTable, Icon,
    IconKind, ProgressBar, TableCell, TableColumn, TableRow,
};
use eayui_core::{EayTheme, NodeId, UiArena, div, text, text_medium, text_mono, text_no_wrap};

use super::actions::*;
use super::state::PreviewState;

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
    OrderRecord { id: "ORD-8419", name: "Nadia Kusuma", email: "nadia@eay.example", role: "Design Lead", status: "Success", plan: "Pro Studio", quota_pct: 0.82, amount: "$316.00", method: "Visa ••42" },
    OrderRecord { id: "ORD-8420", name: "Raka Pratama", email: "raka@eay.example", role: "Graphics Eng", status: "Success", plan: "Team GPU", quota_pct: 0.64, amount: "$242.00", method: "Apple Pay" },
    OrderRecord { id: "ORD-8421", name: "Clara Lindqvist", email: "clara@eay.example", role: "Product Ops", status: "Pending", plan: "Enterprise", quota_pct: 0.91, amount: "$837.00", method: "SEPA Wire" },
    OrderRecord { id: "ORD-8422", name: "Kenji Sato", email: "kenji@eay.example", role: "Shader Arch", status: "Success", plan: "Enterprise", quota_pct: 0.74, amount: "$874.00", method: "Amex ••09" },
    OrderRecord { id: "ORD-8423", name: "Tariq Al-Mansoor", email: "tariq@eay.example", role: "Systems Dev", status: "Failed", plan: "Team GPU", quota_pct: 0.38, amount: "$721.00", method: "Card ••18" },
    OrderRecord { id: "ORD-8424", name: "Maya Chen", email: "maya@eay.example", role: "UI Engineer", status: "Success", plan: "Pro Studio", quota_pct: 0.56, amount: "$490.00", method: "Visa ••77" },
    OrderRecord { id: "ORD-8425", name: "Devon Brooks", email: "devon@eay.example", role: "Indie Maker", status: "Pending", plan: "Starter", quota_pct: 0.29, amount: "$185.00", method: "PayPal" },
    OrderRecord { id: "ORD-8426", name: "Sora Takahashi", email: "sora@eay.example", role: "Core Maintainer", status: "Failed", plan: "Team GPU", quota_pct: 0.45, amount: "$640.00", method: "Visa ••31" },
];

const COL_META: [(&str, Option<f32>, ColumnAlign); 4] = [
    ("Customer", None, ColumnAlign::Left),
    ("Status", Some(86.0), ColumnAlign::Center),
    ("Plan & Quota", Some(122.0), ColumnAlign::Left),
    ("Amount", Some(96.0), ColumnAlign::Right),
];

const PAGE_SIZES: [usize; 3] = [4, 6, 8];

fn status_tone(status: &str) -> BadgeTone {
    match status {
        "Success" => BadgeTone::Success,
        "Pending" => BadgeTone::Warning,
        _ => BadgeTone::Danger,
    }
}

/// Builds the Columns visibility checklist dropdown trigger + floating popover (`z_index(45)`).
fn build_columns_dropdown(arena: &mut UiArena, theme: &EayTheme, state: &PreviewState) -> NodeId {
    let c = &theme.colors;
    let vis_count = state.table_col_visible.iter().filter(|&&v| v).count();
    let raw_label = text_medium(arena, format!("Columns ({vis_count}/4)"), c.text, theme.type_scale.caption);
    let label = text_no_wrap(arena, raw_label);
    let chevron = Icon::new(if state.table_cols_menu_open { IconKind::ChevronUp } else { IconKind::ChevronDown })
        .size(11.0).color(c.text_muted).build(arena, theme);
    let trigger = div().row().shrink_0().items_center().gap(6.0).px(10.0).py(5.0)
        .bg(if state.table_cols_menu_open { c.hover } else { c.surface }).hover_bg(c.hover)
        .border(1.0, c.border).rounded(theme.radius.sm).on_click(ACT_PREVIEW_TABLE_COLS_MENU)
        .children([label, chevron]).build(arena);

    let mut wrapper_children = vec![trigger];
    if state.table_cols_menu_open {
        let mut menu_items = Vec::with_capacity(5);
        menu_items.push(
            div().row().w_full().px(8.0).py(4.0)
                .child(text(arena, "Toggle columns", c.text_muted, theme.type_scale.caption)).build(arena),
        );
        for (col_id, &(name, _, _)) in COL_META.iter().enumerate() {
            let checked = state.table_col_visible[col_id];
            let check_box = if checked {
                let mark = Icon::new(IconKind::Check).size(9.0).color(c.on_accent).build(arena, theme);
                div().row().w(14.0).h(14.0).shrink_0().items_center().justify_center()
                    .bg(c.accent).border(1.0, c.accent).rounded(3.0).child(mark).build(arena)
            } else {
                div().w(14.0).h(14.0).shrink_0().bg(c.canvas).border(1.0, c.border_strong).rounded(3.0).build(arena)
            };
            let item_lbl = text(arena, name, c.text, theme.type_scale.small);
            let row = div().row().w_full().items_center().gap(8.0).px(8.0).py(5.0)
                .rounded(theme.radius.sm).hover_bg(c.hover)
                .on_click(ACT_PREVIEW_TABLE_COL_VIS_BASE + col_id as u64)
                .children([check_box, item_lbl]).build(arena);
            menu_items.push(row);
        }
        let popover = div().col().absolute().inset(Some(32.0), Some(0.0), None, None)
            .w(166.0).gap(2.0).p(5.0).bg(c.elevated).border(1.0, c.border_strong)
            .rounded(theme.radius.md).shadow_lg().z_index(45).children(menu_items).build(arena);
        wrapper_children.push(popover);
    }
    div().col().z_index(if state.table_cols_menu_open { 45 } else { 1 }).children(wrapper_children).build(arena)
}

/// Builds the four rich object cells for an [`OrderRecord`].
fn build_order_cells<'a>(
    arena: &mut UiArena,
    theme: &EayTheme,
    rec: &'a OrderRecord,
    compact: bool,
) -> [TableCell<'a>; 4] {
    let c = &theme.colors;
    let av = Avatar::new(rec.name)
        .size(ControlSize::Sm)
        .build(arena, theme);
    let raw_name = text_medium(arena, rec.name, c.text, theme.type_scale.small);
    let name_txt = text_no_wrap(arena, raw_name);
    let raw_sub = text(arena, rec.email, c.text_muted, 11.0);
    let sub_txt = text_no_wrap(arena, raw_sub);
    let meta_col = if compact {
        div().col().grow(1.0).min_w(0.0).clip().child(name_txt).build(arena)
    } else {
        div().col().grow(1.0).min_w(0.0).clip().gap(1.0).children([name_txt, sub_txt]).build(arena)
    };
    let customer_node = div().row().w_full().min_w(0.0).clip().items_center().gap(8.0)
        .children([av, meta_col]).build(arena);

    let status_node = Badge::new(rec.status).tone(status_tone(rec.status)).build(arena, theme);

    let pct_str = format!("{}%", (rec.quota_pct * 100.0).round() as u32);
    let raw_plan = text_medium(arena, rec.plan, c.text, 11.5);
    let plan_lbl = text_no_wrap(arena, raw_plan);
    let raw_pct = text_mono(arena, pct_str, c.text_muted, 10.5);
    let pct_lbl = text_no_wrap(arena, raw_pct);
    let plan_top = div().row().w(96.0).items_center().justify_between().gap(4.0)
        .children([plan_lbl, pct_lbl])
        .build(arena);
    let plan_node = div().col().w(96.0).gap(4.0)
        .children([plan_top, ProgressBar::new(96.0, rec.quota_pct).build(arena, theme)]).build(arena);

    let raw_amt = text_mono(arena, rec.amount, c.text, theme.type_scale.small);
    let amt_txt = text_no_wrap(arena, raw_amt);
    let amount_node = if compact {
        amt_txt
    } else {
        let raw_method = text(arena, rec.method, c.text_muted, 10.5);
        let method_txt = text_no_wrap(arena, raw_method);
        div().col().items_end().gap(1.0)
            .children([amt_txt, method_txt]).build(arena)
    };

    [
        TableCell::node(customer_node, format!("{} {} {}", rec.name, rec.email, rec.id)),
        TableCell::node(status_node, rec.status),
        TableCell::node(plan_node, rec.plan),
        TableCell::node(amount_node, rec.amount),
    ]
}

/// Builds a crisp, zero-ambiguity inline row action cluster (`View` + one-click `Copy`).
fn build_row_action_cluster(
    arena: &mut UiArena,
    theme: &EayTheme,
    row_id: usize,
    is_inspecting: bool,
) -> NodeId {
    let c = &theme.colors;
    let eye_icon = Icon::new(IconKind::Eye).size(12.0)
        .color(if is_inspecting { c.on_accent } else { c.text_secondary }).build(arena, theme);
    let raw_lbl = text_medium(
        arena,
        if is_inspecting { "Open" } else { "View" },
        if is_inspecting { c.on_accent } else { c.text },
        11.5,
    );
    let lbl = text_no_wrap(arena, raw_lbl);
    let inspect_btn = div().row().h(26.0).shrink_0().items_center().gap(5.0).px(8.0)
        .bg(if is_inspecting { c.accent } else { c.surface })
        .hover_bg(if is_inspecting { c.accent } else { c.hover })
        .border(1.0, if is_inspecting { c.accent } else { c.border })
        .rounded(theme.radius.sm)
        .on_click(ACT_PREVIEW_TABLE_ROW_ACTION_BASE + row_id as u64)
        .children([eye_icon, lbl]).build(arena);

    let copy_icon = Icon::new(IconKind::Copy).size(12.0).color(c.text_secondary).build(arena, theme);
    let copy_btn = div().row().w(26.0).h(26.0).shrink_0().items_center().justify_center()
        .bg(c.surface).hover_bg(c.hover).border(1.0, c.border).rounded(theme.radius.sm)
        .on_click(ACT_PREVIEW_TABLE_ROW_QUICK_COPY_BASE + row_id as u64)
        .child(copy_icon).build(arena);

    div().row().shrink_0().items_center().gap(5.0).children([inspect_btn, copy_btn]).build(arena)
}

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
    let filter_query = if state.table_filter_idx == 0 { "" } else { filter_labels[state.table_filter_idx] };

    let filter_btns: Vec<NodeId> = filter_labels.iter().enumerate().map(|(idx, lbl)| {
        Button::new(*lbl)
            .variant(if state.table_filter_idx == idx { ButtonVariant::Primary } else { ButtonVariant::Ghost })
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_TABLE_FILTER_BASE + idx as u64)
            .build(arena, theme)
    }).collect();
    let filter_row = div().row().items_center().gap(4.0).children(filter_btns).build(arena);
    let cols_dropdown = build_columns_dropdown(arena, theme, state);

    let mode_lbl = match state.table_sticky_mode { 1 => "Sticky", 2 => "Scroll", _ => "Paged" };
    let mode_btn = Button::new(mode_lbl)
        .variant(if state.table_sticky_mode == 0 { ButtonVariant::Outline } else { ButtonVariant::Secondary })
        .size(ControlSize::Sm).on_click(ACT_PREVIEW_TABLE_STICKY_MODE).build(arena, theme);
    let compact_btn = Button::new(if state.table_compact { "Compact" } else { "Default" })
        .variant(ButtonVariant::Outline).size(ControlSize::Sm)
        .on_click(ACT_PREVIEW_TABLE_COMPACT).build(arena, theme);
    let reset_btn = Button::new("Reset").variant(ButtonVariant::Ghost).size(ControlSize::Sm)
        .on_click(ACT_PREVIEW_TABLE_RESET).build(arena, theme);
    let right_controls = div().row().wrap().items_center().gap(4.0)
        .children([cols_dropdown, mode_btn, compact_btn, reset_btn]).build(arena);

    let toolbar_row = div().row().wrap().w_full().items_center().justify_between().gap(theme.space.sm)
        .children([filter_row, right_controls]).build(arena);
    let drag_hint = text(
        arena,
        "Rich object cells via TableCell::node  •  Click View or Copy directly on any row  •  Drag 6-dot rail or headers to reorder",
        c.text_muted,
        theme.type_scale.caption,
    );
    let toolbar = div().col().w_full().gap(6.0)
        .z_index(if state.table_cols_menu_open { 45 } else { 1 })
        .children([toolbar_row, drag_hint]).build(arena);

    let columns: Vec<TableColumn<'_>> = state.table_col_order.iter().map(|&col_id| {
        let (title, width, align) = COL_META[col_id];
        let mut col = TableColumn::new(title).align(align)
            .visible(state.table_col_visible[col_id])
            .sortable(ACT_PREVIEW_TABLE_SORT_BASE + col_id as u64);
        if let Some(w) = width { col = col.width(w); }
        col
    }).collect();

    let rows: Vec<TableRow<'_>> = state.table_row_order.iter().map(|&row_id| {
        let base = build_order_cells(arena, theme, &ORDERS[row_id], state.table_compact);
        let ordered = [
            base[state.table_col_order[0]].clone(),
            base[state.table_col_order[1]].clone(),
            base[state.table_col_order[2]].clone(),
            base[state.table_col_order[3]].clone(),
        ];
        let actions = build_row_action_cluster(arena, theme, row_id, state.table_active_action_row == Some(row_id));
        TableRow::new(ordered)
            .selected(state.table_selected[row_id])
            .on_click(ACT_PREVIEW_TABLE_ROW_BASE + row_id as u64)
            .action_node(actions)
    }).collect();

    let all_selected = state.table_selected.iter().all(|&s| s);
    let any_selected = state.table_selected.iter().any(|&s| s);
    let mut dt = DataTable::new(columns, rows)
        .filter_query(filter_query)
        .selectable_indeterminate(all_selected, any_selected && !all_selected, ACT_PREVIEW_TABLE_TOGGLE_ALL)
        .row_drag(ACT_PREVIEW_TABLE_ROW_DRAG, state.table_drag_row_visual)
        .col_drag(ACT_PREVIEW_TABLE_COL_DRAG, state.table_drag_col_visual)
        .action_col_width(114.0)
        .compact(state.table_compact)
        .toolbar(toolbar)
        .empty_message("No orders match the active filter.");

    if state.table_sort_enabled
        && let Some(visual_col) = state.table_col_order.iter().position(|&c_id| c_id == state.table_sort_col)
    {
        dt = dt.sort(visual_col, state.table_sort_dir);
    }

    dt = match state.table_sticky_mode {
        1 => dt.sticky_header(224.0, SCROLL_PREVIEW_TABLE_MAIN),
        2 => dt.fixed_height(246.0, SCROLL_PREVIEW_TABLE_MAIN),
        _ => dt
            .pagination(state.table_page, state.table_page_size, ACT_PREVIEW_TABLE_PAGE_PREV, ACT_PREVIEW_TABLE_PAGE_NEXT)
            .page_sizes(&PAGE_SIZES, ACT_PREVIEW_TABLE_PAGE_SIZE_BASE),
    };

    if let Some(row_id) = state.table_active_action_row {
        let rec = &ORDERS[row_id];
        let av = Avatar::new(rec.name).size(ControlSize::Md).build(arena, theme);
        let title_row = div().row().items_center().gap(8.0).children([
            text_medium(arena, rec.name, c.text, theme.type_scale.small),
            Badge::new(rec.id).tone(BadgeTone::Accent).build(arena, theme),
            Badge::new(rec.status).tone(status_tone(rec.status)).build(arena, theme),
        ]).build(arena);
        let meta = text(
            arena,
            format!("{}  •  {}  •  {} ({})  •  {}", rec.role, rec.email, rec.plan, rec.method, rec.amount),
            c.text_muted,
            theme.type_scale.caption,
        );
        let left_info = div().row().items_center().gap(10.0)
            .children([av, div().col().gap(2.0).children([title_row, meta]).build(arena)]).build(arena);

        let btns = div().row().shrink_0().items_center().gap(4.0).children([
            Button::new("Copy ID").leading_icon(IconKind::Copy).variant(ButtonVariant::Secondary)
                .size(ControlSize::Sm).on_click(ACT_PREVIEW_TABLE_ROW_ACTION_COPY).build(arena, theme),
            Button::new("Invoice Ledger").variant(ButtonVariant::Outline)
                .size(ControlSize::Sm).on_click(ACT_PREVIEW_TABLE_ROW_ACTION_VIEW).build(arena, theme),
            Button::new("Dismiss").variant(ButtonVariant::Ghost)
                .size(ControlSize::Sm).on_click(ACT_PREVIEW_TABLE_ROW_ACTION_CLOSE).build(arena, theme),
        ]).build(arena);

        let top_bar = div().row().w_full().items_center().justify_between().gap(theme.space.sm)
            .children([left_info, btns]).build(arena);
        let mut bar_children = vec![top_bar];
        if !state.table_last_action_msg.is_empty() {
            let ok = Icon::new(IconKind::Check).size(12.0).color(c.success).build(arena, theme);
            let msg = text(arena, state.table_last_action_msg.as_str(), c.success, theme.type_scale.caption);
            bar_children.push(div().row().items_center().gap(6.0).children([ok, msg]).build(arena));
        }
        let inspector = div().col().w_full().gap(6.0).px(theme.space.md).py(10.0)
            .bg(c.elevated).border(1.0, c.border_strong).rounded(theme.radius.md)
            .children(bar_children).build(arena);
        dt = dt.footer_extra(inspector);
    }

    let _ = stage_w;
    let table_node = dt.build(arena, theme);
    div().col().w_full().max_w(820.0).min_w(0.0).child(table_node).build(arena)
}
