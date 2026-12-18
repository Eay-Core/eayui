use eayui_core::{
    ActionId, CursorStyle, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_mono,
    text_no_wrap, text_semibold,
};

use super::model::{
    ColumnAlign, PaginationConfig, REORDER_COL_W, ResolvedDataTableStyle, SELECT_COL_W,
    SortDirection, TableCell, TableColumn,
};
use crate::{BORDER_W, Button, ButtonVariant, ControlSize, Icon, IconKind};

/// Resolves live/persisted drag-resized column width for resizable columns.
pub(super) fn resolve_col_width(
    arena: &mut UiArena,
    col_idx: usize,
    col: &TableColumn<'_>,
    is_rtl: bool,
) -> (Option<f32>, Option<(ActionId, bool)>) {
    if !col.resizable {
        return (col.width, None);
    }
    let mut h: u64 = 0x4454_4352_9E37_79B9 ^ (col_idx as u64);
    for b in col.header.as_bytes() {
        h = h.wrapping_mul(0x100_0000_01B3) ^ u64::from(*b);
    }
    let lo = col.min_width.max(48.0);
    let hi = col.max_width.max(lo);
    let base = col.width.unwrap_or(160.0).clamp(lo, hi);
    let w_key = h ^ 0x1111;
    let l_key = h ^ 0x2222;
    let act = 0x4454_C010_0000_0000 ^ (h & 0xFFFF_FFFF);
    let committed = arena.auto_f32(w_key, base).clamp(lo, hi);
    if let Some(drag) = arena.drag.filter(|d| d.source == act) {
        let (dx, _) = drag.delta();
        let live = (committed + if is_rtl { -dx } else { dx }).clamp(lo, hi);
        arena.set_auto_f32(l_key, live);
        return (Some(live), Some((act, true)));
    }
    if let Some(live) = arena.take_auto_f32(l_key) {
        let clamped = live.clamp(lo, hi);
        arena.set_auto_f32(w_key, clamped);
        return (Some(clamped), Some((act, false)));
    }
    (Some(committed), Some((act, false)))
}

/// Computes spring-interpolated row background and border for selection & drag feedback.
pub(super) fn resolve_row_surface(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: ResolvedDataTableStyle,
    row_idx: usize,
    selected: bool,
    striped: bool,
    is_dragging: bool,
) -> (Rgba, Rgba) {
    let c = &theme.colors;
    let base = if striped && row_idx % 2 == 1 { s.stripe_bg } else { s.bg };
    if is_dragging {
        return (c.accent.with_alpha(0.16), c.accent);
    }
    let sel_t = arena
        .animate_spring(0x4454_5257_0000_0000 ^ (row_idx as u64), if selected { 1.0 } else { 0.0 })
        .clamp(0.0, 1.0);
    let bg = base.lerp(c.accent.with_alpha(0.11), sel_t);
    let border = s.border.lerp(c.accent.with_alpha(0.42), sel_t);
    (bg, border)
}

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

/// Builds a pure GPU sort chevron indicator with accent pill highlight when sorted.
fn build_sort_indicator(
    arena: &mut UiArena,
    theme: &EayTheme,
    active_dir: Option<SortDirection>,
) -> NodeId {
    let c = &theme.colors;
    match active_dir {
        Some(dir) => {
            let icon = match dir {
                SortDirection::Asc => IconKind::ChevronUp,
                SortDirection::Desc => IconKind::ChevronDown,
            };
            div()
                .row()
                .w(16.0)
                .h(16.0)
                .items_center()
                .justify_center()
                .rounded(theme.radius.sm)
                .bg(c.accent.with_alpha(0.16))
                .child(Icon::new(icon).size(10.0).color(c.accent).build(arena, theme))
                .build(arena)
        }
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
            .w(16.0)
            .h(16.0)
            .items_center()
            .justify_center()
            .bg(c.accent)
            .border(BORDER_W, c.accent)
            .rounded(theme.radius.sm)
            .child(mark)
            .build(arena)
    } else {
        div()
            .w(16.0)
            .h(16.0)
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
        .items_center()
        .justify_center()
        .child(aligned_box);
    if let Some(act) = on_click {
        cell = cell.hover_bg(c.hover).cursor(CursorStyle::Pointer).on_click(act);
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
        .items_center()
        .justify_center()
        .child(handle)
        .build(arena)
}

/// Builds the fixed-width header cell above the trailing row-actions column.
pub(super) fn build_action_header_cell(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: ResolvedDataTableStyle,
    col_w: f32,
    is_rtl: bool,
) -> NodeId {
    let raw_lbl = text_medium(arena, "Actions", s.header_fg, theme.type_scale.caption);
    let lbl = text_no_wrap(arena, raw_lbl);
    let mut cell = div()
        .row()
        .w(col_w)
        .shrink_0()
        .clip()
        .px(s.cell_pad_x)
        .py(s.cell_pad_y)
        .items_center();
    cell = if col_w >= 88.0 {
        if is_rtl {
            cell.justify_start()
        } else {
            cell.justify_end()
        }
    } else {
        cell.justify_center()
    };
    cell.child(lbl).build(arena)
}

/// Builds the trailing row-actions cell (either a custom inline action cluster or a crisp `•••` button).
pub(super) fn build_action_row_cell(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: ResolvedDataTableStyle,
    action_node: Option<NodeId>,
    on_action: Option<ActionId>,
    col_w: f32,
    is_rtl: bool,
) -> NodeId {
    let c = &theme.colors;
    let inner = if let Some(node) = action_node {
        node
    } else {
        let dots = build_more_dots(arena, c.text_secondary);
        let mut trigger = div()
            .row()
            .w(28.0)
            .h(26.0)
            .items_center()
            .justify_center()
            .border(BORDER_W, c.border)
            .bg(c.surface)
            .rounded(theme.radius.sm)
            .child(dots);
        if let Some(act) = on_action {
            trigger = trigger.hover_bg(c.hover).on_click(act);
        }
        trigger.build(arena)
    };
    let mut cell = div()
        .row()
        .w(col_w)
        .shrink_0()
        .px(s.cell_pad_x)
        .py((s.cell_pad_y - 2.0).max(2.0))
        .items_center();
    cell = if action_node.is_some() || col_w >= 88.0 {
        if is_rtl {
            cell.justify_start()
        } else {
            cell.justify_end()
        }
    } else {
        cell.justify_center()
    };
    cell.child(inner).build(arena)
}

/// Builds a column header cell with pure GPU sort icons, drag-grip cue, and optional resize grip.
#[allow(clippy::too_many_arguments)]
pub(super) fn build_header_cell(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: ResolvedDataTableStyle,
    col: &TableColumn<'_>,
    resolved_width: Option<f32>,
    resize_handle: Option<(ActionId, bool)>,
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
    let raw_txt = if active_dir.is_some() || is_dragging {
        text_semibold(arena, col.header.as_ref(), fg, theme.type_scale.caption)
    } else {
        text_medium(arena, col.header.as_ref(), fg, theme.type_scale.caption)
    };
    let txt = text_no_wrap(arena, raw_txt);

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
        .min_w(0.0)
        .children(label_children)
        .build(arena);

    let mut cell = div().col().clip().px(s.cell_pad_x).py(s.cell_pad_y);
    if let Some(w) = resolved_width {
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
        cell = cell.bg(c.accent.with_alpha(0.14)).cursor(CursorStyle::Grabbing);
    } else if active_dir.is_some() {
        cell = cell.bg(c.accent.with_alpha(0.06)).hover_bg(s.hover_bg);
    } else if col_draggable || col.on_sort.is_some() {
        cell = cell.hover_bg(s.hover_bg);
    }
    if col_draggable && !is_dragging {
        cell = cell.cursor(CursorStyle::Grab);
    } else if !col_draggable && let Some(sort_act) = col.on_sort {
        cell = cell.cursor(CursorStyle::Pointer).on_click(sort_act);
    }

    let mut cell_kids = vec![content_node];
    if let Some((act, resizing)) = resize_handle {
        let (right_in, left_in) = if is_rtl { (None, Some(0.0)) } else { (Some(0.0), None) };
        let line = div()
            .w(if resizing { 2.0 } else { 1.0 })
            .h(16.0)
            .rounded(1.0)
            .bg(if resizing { c.accent } else { c.border_strong.with_alpha(0.7) })
            .build(arena);
        cell_kids.push(
            div()
                .absolute()
                .inset(Some(0.0), right_in, Some(0.0), left_in)
                .w(8.0)
                .row()
                .items_center()
                .justify_center()
                .cursor(CursorStyle::ColResize)
                .hover_bg(c.accent.with_alpha(0.12))
                .on_drag(act)
                .z_index(3)
                .child(line)
                .build(arena),
        );
    }
    cell.children(cell_kids).build(arena)
}

/// Builds a single data cell (plain text or custom widget node) with locked column geometry.
#[allow(clippy::too_many_arguments)]
pub(super) fn build_body_cell(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: ResolvedDataTableStyle,
    cell_data: Option<&TableCell<'_>>,
    color: Rgba,
    font_size: f32,
    col: &TableColumn<'_>,
    resolved_width: Option<f32>,
    is_rtl: bool,
) -> NodeId {
    let c = &theme.colors;
    let content_node = match cell_data {
        Some(TableCell::Node { node, .. }) => *node,
        Some(TableCell::Text(content)) => {
            let fg = if col.muted { c.text_secondary } else { color };
            if col.mono {
                text_mono(arena, content.as_ref(), fg, theme.type_scale.caption)
            } else {
                text(arena, content.as_ref(), fg, font_size)
            }
        }
        None => text(arena, "", color, font_size),
    };
    let mut cell = div()
        .col()
        .justify_center()
        .clip()
        .px(s.cell_pad_x)
        .py(s.cell_pad_y);
    if let Some(w) = resolved_width {
        cell = cell.w(w).shrink_0();
    } else {
        cell = cell.grow(1.0).basis_0().min_w(0.0);
    }
    match col.align.resolve_dir(is_rtl) {
        ColumnAlign::Left => cell.items_start().child(content_node).build(arena),
        ColumnAlign::Center => cell.items_center().child(content_node).build(arena),
        ColumnAlign::Right => cell.items_end().child(content_node).build(arena),
    }
}

/// Builds the pagination footer bar with selection summary and optional page-size chips.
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
