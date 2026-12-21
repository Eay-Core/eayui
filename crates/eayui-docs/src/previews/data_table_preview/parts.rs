//! Cell, row-action and Columns-dropdown builders for the `DataTable` preview.

use super::*;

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
    let raw_label = text_medium(
        arena,
        format!("Columns ({vis_count}/4)"),
        c.text,
        theme.type_scale.caption,
    );
    let label = text_no_wrap(arena, raw_label);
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
        .shrink_0()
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
        .on_click(crate::Msg::Preview(crate::PreviewMsg::TableColsMenu))
        .accessible(
            eayui_core::Accessible::new(
                eayui_core::AccessRole::Button,
                format!("Columns ({vis_count}/4)"),
            )
            .expanded(state.table_cols_menu_open),
        )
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
                .on_click(crate::Msg::Preview(crate::PreviewMsg::TableColVis(col_id)))
                .accessible(
                    eayui_core::Accessible::new(eayui_core::AccessRole::CheckBox, name)
                        .checked(checked),
                )
                .children([check_box, item_lbl])
                .build(arena);
            menu_items.push(row);
        }
        let popover = div()
            .col()
            .absolute()
            .inset(Some(32.0), Some(0.0), None, None)
            .w(166.0)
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

/// Builds the four rich object cells for an [`OrderRecord`].
pub(super) fn build_order_cells<'a>(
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
        div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .clip()
            .child(name_txt)
            .build(arena)
    } else {
        div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .clip()
            .gap(1.0)
            .children([name_txt, sub_txt])
            .build(arena)
    };
    let customer_node = div()
        .row()
        .w_full()
        .min_w(0.0)
        .clip()
        .items_center()
        .gap(8.0)
        .children([av, meta_col])
        .build(arena);

    let status_node = Badge::new(rec.status)
        .tone(status_tone(rec.status))
        .build(arena, theme);

    let pct_str = format!("{}%", (rec.quota_pct * 100.0).round() as u32);
    let raw_plan = text_medium(arena, rec.plan, c.text, 11.5);
    let plan_lbl = text_no_wrap(arena, raw_plan);
    let raw_pct = text_mono(arena, pct_str, c.text_muted, 10.5);
    let pct_lbl = text_no_wrap(arena, raw_pct);
    let plan_top = div()
        .row()
        .w(96.0)
        .items_center()
        .justify_between()
        .gap(4.0)
        .children([plan_lbl, pct_lbl])
        .build(arena);
    let plan_node = div()
        .col()
        .w(96.0)
        .gap(4.0)
        .children([
            plan_top,
            ProgressBar::new(96.0, rec.quota_pct).build(arena, theme),
        ])
        .build(arena);

    let raw_amt = text_mono(arena, rec.amount, c.text, theme.type_scale.small);
    let amt_txt = text_no_wrap(arena, raw_amt);
    let amount_node = if compact {
        amt_txt
    } else {
        let raw_method = text(arena, rec.method, c.text_muted, 10.5);
        let method_txt = text_no_wrap(arena, raw_method);
        div()
            .col()
            .items_end()
            .gap(1.0)
            .children([amt_txt, method_txt])
            .build(arena)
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
    let eye_icon = Icon::new(IconKind::Eye)
        .size(12.0)
        .color(if is_inspecting {
            c.on_accent
        } else {
            c.text_secondary
        })
        .build(arena, theme);
    let raw_lbl = text_medium(
        arena,
        if is_inspecting { "Open" } else { "View" },
        if is_inspecting { c.on_accent } else { c.text },
        11.5,
    );
    let lbl = text_no_wrap(arena, raw_lbl);
    let inspect_btn = div()
        .row()
        .h(26.0)
        .shrink_0()
        .items_center()
        .gap(5.0)
        .px(8.0)
        .bg(if is_inspecting { c.accent } else { c.surface })
        .hover_bg(if is_inspecting { c.accent } else { c.hover })
        .border(1.0, if is_inspecting { c.accent } else { c.border })
        .rounded(theme.radius.sm)
        .on_click(crate::Msg::Preview(crate::PreviewMsg::TableRowAction(
            row_id,
        )))
        .accessible(eayui_core::Accessible::new(
            eayui_core::AccessRole::Button,
            if is_inspecting {
                format!("Close details for {}", ORDERS[row_id].id)
            } else {
                format!("View {}", ORDERS[row_id].id)
            },
        ))
        .children([eye_icon, lbl])
        .build(arena);

    let copy_icon = Icon::new(IconKind::Copy)
        .size(12.0)
        .color(c.text_secondary)
        .build(arena, theme);
    let copy_btn = div()
        .row()
        .w(26.0)
        .h(26.0)
        .shrink_0()
        .items_center()
        .justify_center()
        .bg(c.surface)
        .hover_bg(c.hover)
        .border(1.0, c.border)
        .rounded(theme.radius.sm)
        .on_click(crate::Msg::Preview(crate::PreviewMsg::TableRowQuickCopy(
            row_id,
        )))
        .accessible(eayui_core::Accessible::new(
            eayui_core::AccessRole::Button,
            format!("Copy {}", ORDERS[row_id].id),
        ))
        .child(copy_icon)
        .build(arena);

    div()
        .row()
        .shrink_0()
        .items_center()
        .gap(5.0)
        .children([inspect_btn, copy_btn])
        .build(arena)
}
