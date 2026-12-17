use std::borrow::Cow;

use eayui_core::{ActionId, EayTheme, FocusNav, NodeId, ScrollId, UiArena, div, text};

use super::helpers::{
    build_action_header_cell, build_action_row_cell, build_body_cell, build_checkbox_cell,
    build_header_cell, build_pagination_footer, build_reorder_header_cell, build_reorder_row_cell,
};
use super::model::{
    ACTION_COL_W, ACTION_NODE_COL_W, ColDragConfig, DataTableStyle, PaginationConfig,
    REORDER_COL_W, RowDragConfig, SelectionConfig, SortDirection, StickyScrollConfig, TableColumn,
    TableDirection, TableRow, paginate_slice, resolve_data_table_style, sort_table_rows,
};
use crate::BORDER_W;

/// Structured table with sortable/hideable columns, drag-and-drop row & column reordering,
/// live filtering, row selection (with indeterminate header checkbox), row actions,
/// sticky headers & fixed-height scrolling, RTL layout mirroring, and pagination.
#[derive(Debug, Clone)]
pub struct DataTable<'a> {
    columns: Vec<TableColumn<'a>>,
    rows: Vec<TableRow<'a>>,
    striped: bool,
    compact: bool,
    empty_message: Cow<'a, str>,
    sort: Option<(usize, SortDirection)>,
    filter_query: Option<Cow<'a, str>>,
    selection: Option<SelectionConfig>,
    pagination: Option<PaginationConfig>,
    sticky_scroll: Option<StickyScrollConfig>,
    row_drag: Option<RowDragConfig>,
    col_drag: Option<ColDragConfig>,
    direction: TableDirection,
    toolbar: Option<NodeId>,
    footer_extra: Option<NodeId>,
    action_col_width: Option<f32>,
    style: DataTableStyle,
}

impl<'a> DataTable<'a> {
    /// Creates a new [`DataTable`] with `columns` and `rows`.
    #[must_use]
    pub fn new(
        columns: impl IntoIterator<Item = TableColumn<'a>>,
        rows: impl IntoIterator<Item = TableRow<'a>>,
    ) -> Self {
        Self {
            columns: columns.into_iter().collect(),
            rows: rows.into_iter().collect(),
            striped: true,
            compact: false,
            empty_message: Cow::Borrowed("No records found."),
            sort: None,
            filter_query: None,
            selection: None,
            pagination: None,
            sticky_scroll: None,
            row_drag: None,
            col_drag: None,
            direction: TableDirection::Ltr,
            toolbar: None,
            footer_extra: None,
            action_col_width: None,
            style: DataTableStyle::default(),
        }
    }

    /// Toggles alternating row background striping (default `true`).
    #[must_use]
    pub fn striped(mut self, striped: bool) -> Self {
        self.striped = striped;
        self
    }

    /// Enables compact vertical cell density (default `false`).
    #[must_use]
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// Sets the message displayed when `rows` is empty.
    #[must_use]
    pub fn empty_message(mut self, message: impl Into<Cow<'a, str>>) -> Self {
        self.empty_message = message.into();
        self
    }

    /// Sorts rows by `col_index` in `dir` order and highlights the active sort header.
    #[must_use]
    pub fn sort(mut self, col_index: usize, dir: SortDirection) -> Self {
        self.sort = Some((col_index, dir));
        self
    }

    /// Filters rows case-insensitively across all visible cells using `query`.
    #[must_use]
    pub fn filter_query(mut self, query: impl Into<Cow<'a, str>>) -> Self {
        self.filter_query = Some(query.into());
        self
    }

    /// Enables a leading checkbox selection column with a header toggle-all action.
    #[must_use]
    pub fn selectable(mut self, all_selected: bool, on_toggle_all: ActionId) -> Self {
        self.selection = Some(SelectionConfig {
            all_selected,
            indeterminate: false,
            on_toggle_all,
        });
        self
    }

    /// Enables checkbox selection with explicit `indeterminate` header state.
    #[must_use]
    pub fn selectable_indeterminate(
        mut self,
        all_selected: bool,
        indeterminate: bool,
        on_toggle_all: ActionId,
    ) -> Self {
        self.selection = Some(SelectionConfig {
            all_selected,
            indeterminate: indeterminate && !all_selected,
            on_toggle_all,
        });
        self
    }

    /// Enables vertical drag-and-drop row reordering on a leading 6-dot GPU grip rail.
    ///
    /// Drag events emit `action_id` with normalized `ratio_y` spanning the visible data rows.
    #[must_use]
    pub fn row_drag(mut self, action_id: ActionId, active_visual_row: Option<usize>) -> Self {
        self.row_drag = Some(RowDragConfig {
            action_id,
            active_visual_row,
        });
        self
    }

    /// Enables horizontal drag-and-drop column reordering directly on the column header strip.
    ///
    /// Drag events emit `action_id` with normalized `ratio_x` spanning the visible data columns.
    #[must_use]
    pub fn col_drag(mut self, action_id: ActionId, active_visual_col: Option<usize>) -> Self {
        self.col_drag = Some(ColDragConfig {
            action_id,
            active_visual_col,
        });
        self
    }

    /// Enables built-in client-side pagination with a shadcn-style footer bar.
    #[must_use]
    pub fn pagination(
        mut self,
        page: usize,
        page_size: usize,
        on_prev: ActionId,
        on_next: ActionId,
    ) -> Self {
        let existing_sizes = self.pagination.and_then(|p| p.page_sizes);
        self.pagination = Some(PaginationConfig {
            page,
            page_size,
            on_prev,
            on_next,
            page_sizes: existing_sizes,
        });
        self
    }

    /// Adds interactive rows-per-page chips (`base_action + idx`) to the pagination footer.
    #[must_use]
    pub fn page_sizes(mut self, sizes: &'static [usize], base_action: ActionId) -> Self {
        if let Some(ref mut pg) = self.pagination {
            pg.page_sizes = Some((sizes, base_action));
        }
        self
    }

    /// Pins the header row at the top while scrolling data rows inside a fixed `body_height`.
    #[must_use]
    pub fn sticky_header(mut self, body_height: f32, scroll_id: ScrollId) -> Self {
        self.sticky_scroll = Some(StickyScrollConfig {
            max_height: body_height.max(80.0),
            scroll_id,
            sticky_header: true,
        });
        self
    }

    /// Scrolls the entire table (header + rows) inside a fixed viewport `height`.
    #[must_use]
    pub fn fixed_height(mut self, height: f32, scroll_id: ScrollId) -> Self {
        self.sticky_scroll = Some(StickyScrollConfig {
            max_height: height.max(96.0),
            scroll_id,
            sticky_header: false,
        });
        self
    }

    /// Sets horizontal reading direction (`TableDirection::Ltr` or `TableDirection::Rtl`).
    #[must_use]
    pub fn direction(mut self, direction: TableDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Attaches a custom toolbar node (e.g. filter chips, columns dropdown) above the table.
    #[must_use]
    pub fn toolbar(mut self, node: NodeId) -> Self {
        self.toolbar = Some(node);
        self
    }

    /// Attaches an optional extra bar beneath the table (e.g. active row action inspector).
    #[must_use]
    pub fn footer_extra(mut self, node: NodeId) -> Self {
        self.footer_extra = Some(node);
        self
    }

    /// Overrides the width of the trailing `Actions` column in logical pixels.
    #[must_use]
    pub fn action_col_width(mut self, width: f32) -> Self {
        self.action_col_width = Some(width.max(48.0));
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: DataTableStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the data table node tree into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let mut s = resolve_data_table_style(theme, self.style);
        if self.compact {
            s.cell_pad_y = (s.cell_pad_y * 0.65).max(4.0);
        }
        let c = &theme.colors;
        let is_rtl = self.direction == TableDirection::Rtl;

        // Visible column indices in rendering order (mirrored when RTL).
        let mut visible_col_indices: Vec<usize> = self
            .columns
            .iter()
            .enumerate()
            .filter(|(_, col)| col.visible)
            .map(|(idx, _)| idx)
            .collect();
        if is_rtl {
            visible_col_indices.reverse();
        }

        // 1. Filter rows
        let mut rows = self.rows;
        if let Some(ref q) = self.filter_query {
            let needle = q.trim().to_lowercase();
            if !needle.is_empty() {
                rows.retain(|row| {
                    row.cells
                        .iter()
                        .any(|cell| cell.as_sort_key().to_lowercase().contains(&needle))
                });
            }
        }

        // 2. Sort rows
        if let Some((col_idx, dir)) = self.sort {
            sort_table_rows(&mut rows, col_idx, dir);
        }

        let filtered_total = rows.len();
        let selected_count = rows.iter().filter(|r| r.selected).count();

        // 3. Paginate rows
        let (page_start, page_end, total_pages, clamped_page) = if let Some(pg) = self.pagination {
            let (st, en, tp) = paginate_slice(filtered_total, pg.page, pg.page_size);
            (st, en, tp, pg.page.clamp(1, tp))
        } else {
            (0, filtered_total, 1, 1)
        };

        let visible_rows: Vec<TableRow<'a>> = rows
            .into_iter()
            .skip(page_start)
            .take(page_end.saturating_sub(page_start))
            .collect();

        let has_row_reorder = self.row_drag.is_some();
        let has_custom_actions = visible_rows.iter().any(|r| r.action_node.is_some());
        let has_row_actions =
            has_custom_actions || visible_rows.iter().any(|r| r.on_action.is_some());
        let action_col_w = self.action_col_width.unwrap_or(if has_custom_actions {
            ACTION_NODE_COL_W
        } else {
            ACTION_COL_W
        });
        let active_drag_row = self.row_drag.and_then(|d| d.active_visual_row);
        let active_drag_col = self.col_drag.and_then(|d| d.active_visual_col);

        // 4. Header row
        let mut header_cells: Vec<NodeId> = Vec::with_capacity(visible_col_indices.len() + 3);
        let push_leading_header = |cells: &mut Vec<NodeId>, arena: &mut UiArena| {
            if has_row_reorder {
                cells.push(build_reorder_header_cell(arena, theme, s));
            }
            if let Some(sel) = self.selection {
                cells.push(build_checkbox_cell(
                    arena,
                    theme,
                    s,
                    sel.all_selected,
                    sel.indeterminate,
                    Some(sel.on_toggle_all),
                ));
            }
        };
        if !is_rtl {
            push_leading_header(&mut header_cells, arena);
        } else if has_row_actions {
            header_cells.push(build_action_header_cell(
                arena,
                theme,
                s,
                action_col_w,
                is_rtl,
            ));
        }

        let mut data_header_cells: Vec<NodeId> = Vec::with_capacity(visible_col_indices.len());
        for (visual_col, &col_idx) in visible_col_indices.iter().enumerate() {
            let col = &self.columns[col_idx];
            let active_dir = self.sort.and_then(|(idx, d)| (idx == col_idx).then_some(d));
            let is_dragging = active_drag_col == Some(visual_col);
            data_header_cells.push(build_header_cell(
                arena,
                theme,
                s,
                col,
                active_dir,
                is_rtl,
                self.col_drag.is_some(),
                is_dragging,
            ));
        }
        if let Some(cd) = self.col_drag {
            let drag_header_strip = div()
                .row()
                .grow(1.0)
                .basis_0()
                .min_w(0.0)
                .items_center()
                .on_drag(cd.action_id)
                .children(data_header_cells)
                .build(arena);
            header_cells.push(drag_header_strip);
        } else {
            header_cells.extend(data_header_cells);
        }

        if is_rtl {
            push_leading_header(&mut header_cells, arena);
        } else if has_row_actions {
            header_cells.push(build_action_header_cell(
                arena,
                theme,
                s,
                action_col_w,
                is_rtl,
            ));
        }

        let header_row = div()
            .row()
            .w_full()
            .shrink_0()
            .items_center()
            .bg(s.header_bg)
            .border(BORDER_W, s.border)
            .children(header_cells)
            .build(arena);

        // 5. Data rows or empty state
        let mut body_rows: Vec<NodeId> = Vec::with_capacity(visible_rows.len().max(1));
        let has_rows = !visible_rows.is_empty();
        if !has_rows {
            let empty_txt = text(
                arena,
                self.empty_message,
                c.text_muted,
                theme.type_scale.small,
            );
            body_rows.push(
                div()
                    .row()
                    .w_full()
                    .justify_center()
                    .p(theme.space.lg)
                    .child(empty_txt)
                    .build(arena),
            );
        } else {
            for (row_idx, row) in visible_rows.into_iter().enumerate() {
                let is_dragging_row = active_drag_row == Some(row_idx);
                let row_bg = if is_dragging_row {
                    c.accent.with_alpha(0.16)
                } else if row.selected {
                    c.accent.with_alpha(0.08)
                } else if self.striped && row_idx % 2 == 1 {
                    s.stripe_bg
                } else {
                    s.bg
                };

                let mut row_cells: Vec<NodeId> = Vec::with_capacity(visible_col_indices.len() + 3);
                let push_leading_row = |cells: &mut Vec<NodeId>, arena: &mut UiArena| {
                    if has_row_reorder {
                        cells.push(build_reorder_row_cell(arena, theme, s, is_dragging_row));
                    }
                    if self.selection.is_some() {
                        cells.push(build_checkbox_cell(
                            arena,
                            theme,
                            s,
                            row.selected,
                            false,
                            None,
                        ));
                    }
                };
                if !is_rtl {
                    push_leading_row(&mut row_cells, arena);
                } else if has_row_actions {
                    row_cells.push(build_action_row_cell(
                        arena,
                        theme,
                        s,
                        row.action_node,
                        row.on_action,
                        action_col_w,
                        is_rtl,
                    ));
                }

                for &col_idx in &visible_col_indices {
                    let col = &self.columns[col_idx];
                    row_cells.push(build_body_cell(
                        arena,
                        theme,
                        s,
                        row.cells.get(col_idx),
                        s.fg,
                        theme.type_scale.small,
                        col,
                        is_rtl,
                    ));
                }

                if is_rtl {
                    push_leading_row(&mut row_cells, arena);
                } else if has_row_actions {
                    row_cells.push(build_action_row_cell(
                        arena,
                        theme,
                        s,
                        row.action_node,
                        row.on_action,
                        action_col_w,
                        is_rtl,
                    ));
                }

                let row_border = if is_dragging_row { c.accent } else { s.border };
                let mut row_builder = div()
                    .row()
                    .w_full()
                    .shrink_0()
                    .items_center()
                    .bg(row_bg)
                    .hover_bg(s.hover_bg)
                    .border(BORDER_W, row_border)
                    .children(row_cells);

                if let Some(action) = row.on_click {
                    row_builder = row_builder.on_click(action);
                }
                body_rows.push(row_builder.build(arena));
            }
        }

        let rows_col = div()
            .col()
            .w_full()
            .focus_nav(FocusNav::Vertical)
            .children(body_rows)
            .build(arena);
        // Wrap body rows with a transparent vertical drag rail overlay when row_drag is enabled.
        let body_section = if let (Some(rd), true) = (self.row_drag, has_rows) {
            let (right_in, left_in) = if is_rtl {
                (Some(0.0), None)
            } else {
                (None, Some(0.0))
            };
            let drag_rail = div()
                .absolute()
                .inset(Some(0.0), right_in, Some(0.0), left_in)
                .w(REORDER_COL_W)
                .z_index(4)
                .on_drag(rd.action_id)
                .build(arena);
            div()
                .col()
                .w_full()
                .children([rows_col, drag_rail])
                .build(arena)
        } else {
            rows_col
        };

        // 6. Assemble table frame (sticky header + scrollable body vs full fixed scroll vs standard)
        let table_children = match self.sticky_scroll {
            Some(cfg) if cfg.sticky_header => {
                let scroll_body = div()
                    .col()
                    .w_full()
                    .h(cfg.max_height)
                    .min_h(0.0)
                    .scroll_y(cfg.scroll_id)
                    .child(body_section)
                    .build(arena);
                vec![header_row, scroll_body]
            }
            Some(cfg) => {
                let scroll_all = div()
                    .col()
                    .w_full()
                    .h(cfg.max_height)
                    .min_h(0.0)
                    .scroll_y(cfg.scroll_id)
                    .children([header_row, body_section])
                    .build(arena);
                vec![scroll_all]
            }
            None => vec![header_row, body_section],
        };

        let table_box = div()
            .col()
            .w_full()
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .clip()
            .children(table_children)
            .build(arena);

        if self.toolbar.is_none() && self.pagination.is_none() && self.footer_extra.is_none() {
            return table_box;
        }

        let mut outer_children = Vec::with_capacity(4);
        if let Some(tb) = self.toolbar {
            outer_children.push(tb);
        }
        outer_children.push(table_box);
        if let Some(extra) = self.footer_extra {
            outer_children.push(extra);
        }
        if let Some(pg) = self.pagination {
            outer_children.push(build_pagination_footer(
                arena,
                theme,
                pg,
                self.selection.is_some(),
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
}
