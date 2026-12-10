use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_mono, text_semibold,
};

use super::model::{
    ACTION_COL_W, ColumnAlign, PaginationConfig, REORDER_COL_W, ResolvedDataTableStyle,
    SELECT_COL_W, SortDirection, TableColumn,
};
use crate::{BORDER_W, Button, ButtonVariant, ControlSize, Icon, IconKind};

/// Builds a pure GPU 2x3 dot grip handle (zero font glyph dependencies).
fn build_grip_dots(arena: &mut UiArena, color: Rgba, compact: bool) -> NodeId {
    let dot_sz = if compact { 2.0 } else { 2.5 };
    let gap = if compact { 2.0 } else { 2.5 };
    let rows_count = if compact { 2 } else { 3 };
    let mut rows = Vec::with_capacity(rows_count);
    for _ in 0..rows_count {
        let d1 = div()
            .w(dot_sz)
            .h(dot_sz)
            .bg(color)
            .rounded(99.0)
            .build(arena);
        let d2 = div()
            .w(dot_sz)
            .h(dot_sz)
            .bg(color)
            .rounded(99.0)
            .build(arena);
        rows.push(
            div()
                .row()
                .gap(gap)
                .items_center()
                .children([d1, d2])
                .build(arena),
        );
    }
    div()
        .col()
        .gap(gap)
        .items_center()
        .justify_center()
        .children(rows)
        .build(arena)
}

/// Builds a pure GPU 3-dot horizontal action icon (`MoreHorizontal`).
fn build_more_dots(arena: &mut UiArena, color: Rgba) -> NodeId {
    let d1 = div().w(3.0).h(3.0).bg(color).rounded(99.0).build(arena);
    let d2 = div().w(3.0).h(3.0).bg(color).rounded(99.0).build(arena);
    let d3 = div().w(3.0).h(3.0).bg(color).rounded(99.0).build(arena);
    div()
        .row()
        .gap(2.5)
        .items_center()
        .justify_center()
        .children([d1, d2, d3])
        .build(arena)
}

/// Builds a pure GPU sort chevron indicator (zero Unicode arrow glyphs).
fn build_sort_indicator(
    arena: &mut UiArena,
    theme: &EayTheme,
    active_dir: Option<SortDirection>,
) -> NodeId {
    let c = &theme.colors;
    match active_dir {
        Some(SortDirection::Asc) => Icon::new(IconKind::ChevronUp)
            .size(11.0)
            .color(c.text)
            .build(arena, theme),
        Some(SortDirection::Desc) => Icon::new(IconKind::ChevronDown)
            .size(11.0)
            .color(c.text)
            .build(arena, theme),
        None => {
            let up = Icon::new(IconKind::ChevronUp)
                .size(8.0)
                .color(c.text_muted.with_alpha(0.65))
                .build(arena, theme);
            let down = Icon::new(IconKind::ChevronDown)
                .size(8.0)
                .color(c.text_muted.with_alpha(0.65))
                .build(arena, theme);
            div()
                .col()
                .items_center()
                .justify_center()
                .children([up, down])
                .build(arena)
        }
    }
}

/// Builds a checkbox cell (checked, indeterminate, or unchecked) with locked `SELECT_COL_W`.
pub(super) fn build_checkbox_cell(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: ResolvedDataTableStyle,
    checked: bool,
    indeterminate: bool,
    on_click: Option<ActionId>,
) -> NodeId {
    let c = &theme.colors;
    let box_node = if checked || indeterminate {
        let kind = if checked {
            IconKind::Check
        } else {
            IconKind::Minus
        };
        let mark = Icon::new(kind)
            .size(10.0)
            .color(c.on_accent)
            .build(arena, theme);
        div()
            .row()
            .w(15.0)
            .h(15.0)
            .items_center()
            .justify_center()
            .bg(c.accent)
            .border(BORDER_W, c.accent)
            .rounded(theme.radius.sm)
            .child(mark)
            .build(arena)
    } else {
        div()
            .w(15.0)
            .h(15.0)
            .bg(c.canvas)
            .border(BORDER_W, c.border_strong)
            .rounded(theme.radius.sm)
            .build(arena)
    };
    let aligned_box = div()
        .row()
        .h(17.0)
        .items_center()
        .justify_center()
        .child(box_node)
        .build(arena);
    let mut cell = div()
        .row()
        .w(SELECT_COL_W)
        .shrink_0()
        .py(s.cell_pad_y)
        .items_start()
        .justify_center()
        .child(aligned_box);
    if let Some(act) = on_click {
        cell = cell.on_click(act);
    }
    cell.build(arena)
}

/// Builds the fixed-width header cell above the leading drag-reorder grip rail.
pub(super) fn build_reorder_header_cell(
    arena: &mut UiArena,
    _theme: &EayTheme,
    s: ResolvedDataTableStyle,
) -> NodeId {
    let grip = build_grip_dots(arena, s.header_fg.with_alpha(0.45), false);
    div()
        .row()
        .w(REORDER_COL_W)
        .shrink_0()
        .py(s.cell_pad_y)
        .items_center()
        .justify_center()
        .child(grip)
        .build(arena)
}

/// Builds the fixed-width drag grip cell for a data row (drag vertically on the rail to reorder).
pub(super) fn build_reorder_row_cell(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: ResolvedDataTableStyle,
    is_dragging: bool,
) -> NodeId {
    let c = &theme.colors;
    let dot_color = if is_dragging {
        c.accent
    } else {
        c.text_muted.with_alpha(0.75)
    };
    let grip = build_grip_dots(arena, dot_color, false);
    let handle = div()
        .row()
        .w(18.0)
        .h(18.0)
        .items_center()
        .justify_center()
        .rounded(theme.radius.sm)
        .child(grip)
        .build(arena);
    div()
        .row()
        .w(REORDER_COL_W)
        .shrink_0()
        .py(s.cell_pad_y)
        .items_start()
        .justify_center()
        .child(handle)
        .build(arena)
}

/// Builds the fixed-width header cell above the trailing row-actions column.
pub(super) fn build_action_header_cell(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: ResolvedDataTableStyle,
) -> NodeId {
    let lbl = text_medium(arena, "Act", s.header_fg, theme.type_scale.caption);
    div()
        .row()
        .w(ACTION_COL_W)
        .shrink_0()
        .py(s.cell_pad_y)
        .items_center()
        .justify_center()
        .child(lbl)
        .build(arena)
}

/// Builds the trailing 3-dot row-action button cell for a data row.
pub(super) fn build_action_row_cell(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: ResolvedDataTableStyle,
    on_action: Option<ActionId>,
) -> NodeId {
    let c = &theme.colors;
    let dots = build_more_dots(arena, c.text_secondary);
    let mut trigger = div()
        .row()
        .w(26.0)
        .h(20.0)
        .items_center()
        .justify_center()
        .rounded(theme.radius.sm)
        .child(dots);
    if let Some(act) = on_action {
        trigger = trigger.hover_bg(c.hover).on_click(act);
    }
    let btn = trigger.build(arena);
    div()
        .row()
        .w(ACTION_COL_W)
        .shrink_0()
        .py((s.cell_pad_y - 1.0).max(2.0))
        .items_start()
        .justify_center()
        .child(btn)
        .build(arena)
}

/// Builds a column header cell with pure GPU sort icons and optional horizontal drag-grip cue.
#[allow(clippy::too_many_arguments)]
pub(super) fn build_header_cell(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: ResolvedDataTableStyle,
    col: &TableColumn<'_>,
    active_dir: Option<SortDirection>,
    is_rtl: bool,
    col_draggable: bool,
    is_dragging: bool,
) -> NodeId {
    let c = &theme.colors;
    let fg = if is_dragging {
        c.accent
    } else if active_dir.is_some() {
        c.text
    } else {
        s.header_fg
    };
    let txt = if active_dir.is_some() || is_dragging {
        text_semibold(arena, col.header.as_ref(), fg, theme.type_scale.caption)
    } else {
        text_medium(arena, col.header.as_ref(), fg, theme.type_scale.caption)
    };

    let mut label_children = Vec::with_capacity(3);
    if col_draggable {
        let grip_col = if is_dragging {
            c.accent
        } else {
            c.text_muted.with_alpha(0.55)
        };
        label_children.push(build_grip_dots(arena, grip_col, true));
    }
    label_children.push(txt);
    if col.on_sort.is_some() || active_dir.is_some() {
        label_children.push(build_sort_indicator(arena, theme, active_dir));
    }
    let content_node = div()
        .row()
        .items_center()
        .gap(5.0)
        .children(label_children)
        .build(arena);

    let mut cell = div().col().px(s.cell_pad_x).py(s.cell_pad_y);
    if let Some(w) = col.width {
        cell = cell.w(w).shrink_0();
    } else {
        cell = cell.grow(1.0).basis_0().min_w(0.0);
    }
    cell = match col.align.resolve_dir(is_rtl) {
        ColumnAlign::Left => cell.items_start(),
        ColumnAlign::Center => cell.items_center(),
        ColumnAlign::Right => cell.items_end(),
    };
    if is_dragging {
        cell = cell.bg(c.accent.with_alpha(0.14));
    } else if col_draggable || col.on_sort.is_some() {
        cell = cell.hover_bg(s.hover_bg);
    }
    if !col_draggable && let Some(sort_act) = col.on_sort {
        cell = cell.on_click(sort_act);
    }
    cell.child(content_node).build(arena)
}

/// Builds a single data cell with locked geometry (`w().shrink_0()` or `grow(1).basis_0().min_w(0)`).
#[allow(clippy::too_many_arguments)]
pub(super) fn build_body_cell(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: ResolvedDataTableStyle,
    content: &str,
    color: Rgba,
    font_size: f32,
    col: &TableColumn<'_>,
    is_rtl: bool,
) -> NodeId {
    let c = &theme.colors;
    let fg = if col.muted { c.text_secondary } else { color };
    let txt = if col.mono {
        text_mono(arena, content, fg, theme.type_scale.caption)
    } else {
        text(arena, content, fg, font_size)
    };
    let mut cell = div().col().px(s.cell_pad_x).py(s.cell_pad_y);
    if let Some(w) = col.width {
        cell = cell.w(w).shrink_0();
    } else {
        cell = cell.grow(1.0).basis_0().min_w(0.0);
    }
    match col.align.resolve_dir(is_rtl) {
        ColumnAlign::Left => cell.items_start().child(txt).build(arena),
        ColumnAlign::Center => cell.items_center().child(txt).build(arena),
        ColumnAlign::Right => cell.items_end().child(txt).build(arena),
    }
}

/// Builds the shadcn-style pagination footer bar with selection summary and optional page-size chips.
#[allow(clippy::too_many_arguments)]
pub(super) fn build_pagination_footer(
    arena: &mut UiArena,
    theme: &EayTheme,
    pg: PaginationConfig,
    has_selection: bool,
    selected_count: usize,
    filtered_total: usize,
    page_start: usize,
    page_end: usize,
    clamped_page: usize,
    total_pages: usize,
) -> NodeId {
    let c = &theme.colors;
    let summary = if has_selection {
        format!("{selected_count} of {filtered_total} row(s) selected.")
    } else if filtered_total == 0 {
        "0 rows".to_string()
    } else {
        format!(
            "Showing {}-{} of {filtered_total} row(s)",
            page_start + 1,
            page_end
        )
    };
    let left_info = text(arena, summary, c.text_muted, theme.type_scale.caption);

    let mut right_items = Vec::new();
    if let Some((sizes, base_act)) = pg.page_sizes {
        right_items.push(text(arena, "Rows:", c.text_muted, theme.type_scale.caption));
        for (idx, &sz) in sizes.iter().enumerate() {
            let active = sz == pg.page_size;
            right_items.push(
                Button::new(sz.to_string())
                    .variant(if active {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ControlSize::Sm)
                    .on_click(base_act + idx as ActionId)
                    .build(arena, theme),
            );
        }
    }
    right_items.push(text_medium(
        arena,
        format!("Page {clamped_page} of {total_pages}"),
        c.text_secondary,
        theme.type_scale.caption,
    ));
    right_items.push(
        Button::new("Previous")
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .disabled(clamped_page <= 1)
            .on_click(pg.on_prev)
            .build(arena, theme),
    );
    right_items.push(
        Button::new("Next")
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .disabled(clamped_page >= total_pages)
            .on_click(pg.on_next)
            .build(arena, theme),
    );
    let right_controls = div()
        .row()
        .items_center()
        .gap(theme.space.xs)
        .children(right_items)
        .build(arena);

    div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .gap(theme.space.sm)
        .children([left_info, right_controls])
        .build(arena)
}
