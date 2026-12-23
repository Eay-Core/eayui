//! Pinned first/last column pane layout for [`super::DataTable`] (#206).

use eayui_core::{ActionId, CursorStyle, EayTheme, FocusNav, NodeId, ScrollId, UiArena, div};

use super::super::helpers::{
    build_action_header_cell, build_action_row_cell, build_body_cell, build_checkbox_cell,
    build_header_cell, build_reorder_header_cell, build_reorder_row_cell, one_line_key,
    resolve_row_surface, row_identity_key,
};
use super::super::model::{
    REORDER_COL_W, ResolvedDataTableStyle, SELECT_COL_W, SelectionConfig, SortDirection,
    StickyScrollConfig, TableColumn, TableRow,
};
use crate::BORDER_W;

pub(super) type ResolvedColSpec = (Option<f32>, Option<(ActionId, bool)>);

pub(super) struct PinnedBuildCtx<'a> {
    pub table_id: u64,
    pub columns: &'a [TableColumn<'a>],
    pub resolved_cols: &'a [ResolvedColSpec],
    pub visible_rows: &'a [TableRow<'a>],
    pub s: ResolvedDataTableStyle,
    pub sort: Option<(usize, SortDirection)>,
    pub selection: Option<SelectionConfig>,
    pub sticky_scroll: Option<StickyScrollConfig>,
    pub h_scroll_id: ScrollId,
    pub striped: bool,
    pub is_rtl: bool,
    pub has_row_reorder: bool,
    pub has_row_actions: bool,
    pub action_col_w: f32,
    pub active_drag_row: Option<usize>,
    pub active_drag_col: Option<usize>,
    pub col_drag_enabled: bool,
}

#[allow(clippy::too_many_arguments)]
fn build_pane(
    arena: &mut UiArena,
    theme: &EayTheme,
    ctx: &PinnedBuildCtx<'_>,
    col_indices: &[usize],
    include_leading: bool,
    include_trailing: bool,
    scrollable_x: bool,
) -> NodeId {
    let mut header_cells: Vec<NodeId> = Vec::with_capacity(col_indices.len() + 3);
    if include_leading {
        if !ctx.is_rtl {
            if ctx.has_row_reorder {
                header_cells.push(build_reorder_header_cell(arena, theme, ctx.s));
            }
            if let Some(sel) = ctx.selection {
                header_cells.push(build_checkbox_cell(
                    arena,
                    theme,
                    ctx.s,
                    sel.all_selected,
                    sel.indeterminate,
                    Some(sel.on_toggle_all),
                ));
            }
        } else if ctx.has_row_actions {
            header_cells.push(build_action_header_cell(
                arena,
                theme,
                ctx.s,
                ctx.action_col_w,
                ctx.is_rtl,
            ));
        }
    }
    for (i, &col_idx) in col_indices.iter().enumerate() {
        let col = &ctx.columns[col_idx];
        let (col_w, resize_h) = ctx.resolved_cols[col_idx];
        let effective_w = col_w.or_else(|| (!scrollable_x).then_some(140.0));
        let active_dir = ctx.sort.and_then(|(idx, d)| (idx == col_idx).then_some(d));
        header_cells.push(build_header_cell(
            arena,
            theme,
            ctx.s,
            col,
            effective_w,
            resize_h,
            active_dir,
            ctx.is_rtl,
            ctx.col_drag_enabled,
            ctx.active_drag_col == Some(i),
        ));
    }
    if include_trailing {
        if ctx.is_rtl {
            if ctx.has_row_reorder {
                header_cells.push(build_reorder_header_cell(arena, theme, ctx.s));
            }
            if let Some(sel) = ctx.selection {
                header_cells.push(build_checkbox_cell(
                    arena,
                    theme,
                    ctx.s,
                    sel.all_selected,
                    sel.indeterminate,
                    Some(sel.on_toggle_all),
                ));
            }
        } else if ctx.has_row_actions {
            header_cells.push(build_action_header_cell(
                arena,
                theme,
                ctx.s,
                ctx.action_col_w,
                ctx.is_rtl,
            ));
        }
    }

    let mut content_w = 0.0f32;
    let mut any_fixed = false;
    if include_leading {
        if !ctx.is_rtl {
            if ctx.has_row_reorder {
                content_w += REORDER_COL_W;
            }
            if ctx.selection.is_some() {
                content_w += SELECT_COL_W;
            }
        } else if ctx.has_row_actions {
            content_w += ctx.action_col_w;
        }
    }
    if include_trailing {
        if ctx.is_rtl {
            if ctx.has_row_reorder {
                content_w += REORDER_COL_W;
            }
            if ctx.selection.is_some() {
                content_w += SELECT_COL_W;
            }
        } else if ctx.has_row_actions {
            content_w += ctx.action_col_w;
        }
    }
    for &col_idx in col_indices {
        if let Some(w) = ctx.resolved_cols[col_idx].0 {
            content_w += w;
            any_fixed = true;
        } else {
            content_w += if scrollable_x { 120.0 } else { 140.0 };
        }
    }

    let mut header_row_b = div()
        .row()
        .w_full()
        .shrink_0()
        .items_center()
        .bg(ctx.s.header_bg)
        .border(BORDER_W, ctx.s.border)
        .children(header_cells);
    if any_fixed || !scrollable_x {
        header_row_b = header_row_b.min_w(content_w);
    }
    let header_row = header_row_b.build(arena);

    let mut body_rows = Vec::with_capacity(ctx.visible_rows.len());
    for (row_idx, row) in ctx.visible_rows.iter().enumerate() {
        let is_dragging = ctx.active_drag_row == Some(row_idx);
        let row_key = row_identity_key(ctx.table_id, row);
        let (row_bg, row_border) = resolve_row_surface(
            arena,
            theme,
            ctx.s,
            row_idx,
            row_key,
            row.selected,
            ctx.striped,
            is_dragging,
        );
        let mut cells: Vec<NodeId> = Vec::with_capacity(col_indices.len() + 3);
        if include_leading {
            if !ctx.is_rtl {
                if ctx.has_row_reorder {
                    cells.push(build_reorder_row_cell(arena, theme, ctx.s, is_dragging));
                }
                if ctx.selection.is_some() {
                    cells.push(build_checkbox_cell(
                        arena,
                        theme,
                        ctx.s,
                        row.selected,
                        false,
                        None,
                    ));
                }
            } else if ctx.has_row_actions {
                cells.push(build_action_row_cell(
                    arena,
                    theme,
                    ctx.s,
                    row.action_node,
                    row.on_action,
                    ctx.action_col_w,
                    ctx.is_rtl,
                ));
            }
        }
        for &col_idx in col_indices {
            let col = &ctx.columns[col_idx];
            let effective_w = ctx.resolved_cols[col_idx]
                .0
                .or_else(|| (!scrollable_x).then_some(140.0));
            cells.push(build_body_cell(
                arena,
                theme,
                ctx.s,
                row.cells.get(col_idx),
                ctx.s.fg,
                theme.type_scale.small,
                col,
                effective_w,
                ctx.is_rtl,
                one_line_key(col, None, ctx.table_id, row_idx, col_idx),
            ));
        }
        if include_trailing {
            if ctx.is_rtl {
                if ctx.has_row_reorder {
                    cells.push(build_reorder_row_cell(arena, theme, ctx.s, is_dragging));
                }
                if ctx.selection.is_some() {
                    cells.push(build_checkbox_cell(
                        arena,
                        theme,
                        ctx.s,
                        row.selected,
                        false,
                        None,
                    ));
                }
            } else if ctx.has_row_actions {
                cells.push(build_action_row_cell(
                    arena,
                    theme,
                    ctx.s,
                    row.action_node,
                    row.on_action,
                    ctx.action_col_w,
                    ctx.is_rtl,
                ));
            }
        }
        let mut rb = div()
            .row()
            .w_full()
            .shrink_0()
            .items_center()
            .bg(row_bg)
            .hover_bg(ctx.s.hover_bg)
            .border(BORDER_W, row_border)
            .children(cells);
        if any_fixed || !scrollable_x {
            rb = rb.min_w(content_w);
        }
        if let Some(act) = row.on_click {
            rb = rb
                .cursor(CursorStyle::Pointer)
                .on_click(eayui_core::Action::from_id(act));
        }
        body_rows.push(rb.build(arena));
    }

    let mut rows_col_b = div()
        .col()
        .w_full()
        .focus_nav(FocusNav::Vertical)
        .children(body_rows);
    if any_fixed || !scrollable_x {
        rows_col_b = rows_col_b.min_w(content_w);
    }
    let rows_col = rows_col_b.build(arena);

    let pane_children = match ctx.sticky_scroll {
        Some(cfg) if cfg.sticky_header => {
            let body = div()
                .col()
                .w_full()
                .h(cfg.max_height)
                .min_h(0.0)
                .scroll_y(cfg.scroll_id)
                .child(rows_col)
                .build(arena);
            vec![header_row, body]
        }
        Some(cfg) => {
            let all = div()
                .col()
                .w_full()
                .h(cfg.max_height)
                .min_h(0.0)
                .scroll_y(cfg.scroll_id)
                .children([header_row, rows_col])
                .build(arena);
            vec![all]
        }
        None => vec![header_row, rows_col],
    };

    if scrollable_x {
        let inner = div()
            .col()
            .w_full()
            .min_w(if any_fixed { content_w } else { 0.0 })
            .children(pane_children)
            .build(arena);
        div()
            .col()
            .grow(1.0)
            .basis_0()
            .min_w(0.0)
            .scroll_x(ctx.h_scroll_id)
            .child(inner)
            .build(arena)
    } else {
        div()
            .col()
            .shrink_0()
            .border(BORDER_W, ctx.s.border)
            .children(pane_children)
            .build(arena)
    }
}

/// Builds a 2- or 3-pane table with pinned leading/trailing columns and horizontally scrollable middle.
pub(super) fn build_pinned_table(
    arena: &mut UiArena,
    theme: &EayTheme,
    ctx: &PinnedBuildCtx<'_>,
    visible_col_indices: &[usize],
    pin_first: bool,
    pin_last: bool,
) -> NodeId {
    let mut start = 0usize;
    let mut end = visible_col_indices.len();
    let left_cols = if pin_first && end - start >= 2 {
        start = 1;
        &visible_col_indices[..1]
    } else {
        &[]
    };
    let right_cols = if pin_last && end - start >= 2 {
        end -= 1;
        &visible_col_indices[end..]
    } else {
        &[]
    };
    let mid_cols = &visible_col_indices[start..end];

    let mut panes = Vec::with_capacity(3);
    if !left_cols.is_empty() {
        panes.push(build_pane(arena, theme, ctx, left_cols, true, false, false));
    }
    panes.push(build_pane(
        arena,
        theme,
        ctx,
        mid_cols,
        left_cols.is_empty(),
        right_cols.is_empty(),
        true,
    ));
    if !right_cols.is_empty() {
        panes.push(build_pane(
            arena, theme, ctx, right_cols, false, true, false,
        ));
    }

    div().row().w_full().children(panes).build(arena)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn wrap_table_chrome(
    arena: &mut UiArena,
    theme: &EayTheme,
    table_box: NodeId,
    toolbar: Option<NodeId>,
    footer_extra: Option<NodeId>,
    pagination: Option<super::super::model::PaginationConfig>,
    has_selection: bool,
    selected_count: usize,
    filtered_total: usize,
    page_start: usize,
    page_end: usize,
    clamped_page: usize,
    total_pages: usize,
) -> NodeId {
    if toolbar.is_none() && pagination.is_none() && footer_extra.is_none() {
        return table_box;
    }
    let mut outer_children = Vec::with_capacity(4);
    if let Some(tb) = toolbar {
        outer_children.push(tb);
    }
    outer_children.push(table_box);
    if let Some(extra) = footer_extra {
        outer_children.push(extra);
    }
    if let Some(pg) = pagination {
        outer_children.push(super::super::helpers::build_pagination_footer(
            arena,
            theme,
            pg,
            has_selection,
            selected_count,
            filtered_total,
            page_start,
            page_end,
            clamped_page,
            total_pages,
        ));
    }
    div()
        .col()
        .w_full()
        .gap(theme.space.sm)
        .children(outer_children)
        .build(arena)
}
