use std::borrow::Cow;

use eayui_core::{Action, CursorStyle, EayTheme, FocusNav, NodeId, ScrollId, UiArena, div, text};

use super::helpers::{
    build_action_header_cell, build_action_row_cell, build_body_cell, build_checkbox_cell,
    build_header_cell, build_reorder_header_cell, build_reorder_row_cell, min_content_width,
    one_line_key, resolve_col_width, resolve_row_surface, row_identity_key,
};
use super::model::{
    ACTION_COL_W, ACTION_NODE_COL_W, ColDragConfig, DataTableStyle, PaginationConfig,
    REORDER_COL_W, RowDragConfig, SelectionConfig, SortDirection, StickyScrollConfig, TableColumn,
    TableDirection, TableRow, resolve_data_table_style,
};
use super::table_virtual::{self, IndexedRows, Page, PageSource};
use crate::BORDER_W;
use crate::virtual_rows::spacer;

#[path = "table_pinned.rs"]
mod pinned;
#[path = "table_setters.rs"]
mod setters;

/// Structured table with sortable/hideable columns, drag-and-drop row & column reordering,
/// live filtering, row selection (with indeterminate header checkbox), row actions,
/// sticky headers & fixed-height scrolling, horizontal scrolling & pinned columns,
/// RTL layout mirroring, and pagination.
#[derive(Debug, Clone)]
pub struct DataTable<'a> {
    id: Option<u64>,
    scroll_x_id: Option<ScrollId>,
    pin_first_column: bool,
    pin_last_column: bool,
    columns: Vec<TableColumn<'a>>,
    rows: Vec<TableRow<'a>>,
    indexed: Option<IndexedRows<'a>>,
    selected_hint: Option<usize>,
    loading: bool,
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
            id: None,
            scroll_x_id: None,
            pin_first_column: false,
            pin_last_column: false,
            columns: columns.into_iter().collect(),
            rows: rows.into_iter().collect(),
            indexed: None,
            selected_hint: None,
            loading: false,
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
    pub fn selectable(mut self, all_selected: bool, on_toggle_all: impl Into<Action>) -> Self {
        self.selection = Some(SelectionConfig {
            all_selected,
            indeterminate: false,
            on_toggle_all: on_toggle_all.into().id(),
        });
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

        // 1–3. Filter, sort, paginate, and window the rows (only visible rows are built, #213).
        let pinned_on =
            (self.pin_first_column || self.pin_last_column) && visible_col_indices.len() >= 2;
        let row_h = table_virtual::virtual_row_height(s.cell_pad_y, theme.type_scale.small);
        let window = self
            .sticky_scroll
            .filter(|_| !pinned_on)
            .map(|cfg| table_virtual::window_for(arena, &cfg, row_h));
        let Page {
            rows: visible_rows,
            first_index,
            filtered_total,
            selected_count,
            page_start,
            page_end,
            total_pages,
            clamped_page,
            top_pad,
            bottom_pad,
            row_h,
        } = table_virtual::prepare_page(PageSource {
            rows: self.rows,
            indexed: self.indexed.as_ref(),
            filter: self.filter_query.as_deref(),
            sort: self.sort,
            pagination: self.pagination,
            window,
            selected_hint: self.selected_hint,
        });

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

        let table_id = self
            .id
            .unwrap_or_else(|| arena.next_auto_id(0x4454_4944_0000_0001));
        let h_scroll_id = self
            .scroll_x_id
            .unwrap_or(0x4454_5800_0000_0000 ^ (table_id & 0xFFFF_FFFF));

        let resolved_cols: Vec<_> = self
            .columns
            .iter()
            .enumerate()
            .map(|(i, col)| resolve_col_width(arena, table_id, i, col, is_rtl))
            .collect();

        // Pinned first/last column layout when requested and >= 2 visible columns.
        if (self.pin_first_column || self.pin_last_column)
            && visible_col_indices.len() >= 2
            && !visible_rows.is_empty()
        {
            let ctx = pinned::PinnedBuildCtx {
                table_id,
                columns: &self.columns,
                resolved_cols: &resolved_cols,
                visible_rows: &visible_rows,
                s,
                sort: self.sort,
                selection: self.selection,
                sticky_scroll: self.sticky_scroll,
                h_scroll_id,
                striped: self.striped,
                is_rtl,
                has_row_reorder,
                has_row_actions,
                action_col_w,
                active_drag_row,
                active_drag_col,
                col_drag_enabled: self.col_drag.is_some(),
            };
            let pinned_content = pinned::build_pinned_table(
                arena,
                theme,
                &ctx,
                &visible_col_indices,
                self.pin_first_column,
                self.pin_last_column,
            );
            let table_box = div()
                .col()
                .w_full()
                .bg(s.bg)
                .border(BORDER_W, s.border)
                .rounded(s.radius)
                .clip()
                .child(pinned_content)
                .build(arena);
            return pinned::wrap_table_chrome(
                arena,
                theme,
                table_box,
                self.toolbar,
                self.footer_extra,
                self.pagination,
                self.selection.is_some(),
                selected_count,
                filtered_total,
                page_start,
                page_end,
                clamped_page,
                total_pages,
            );
        }

        let mut data_header_cells: Vec<NodeId> = Vec::with_capacity(visible_col_indices.len());
        for (visual_col, &col_idx) in visible_col_indices.iter().enumerate() {
            let col = &self.columns[col_idx];
            let (col_w, resize_h) = resolved_cols[col_idx];
            let active_dir = self.sort.and_then(|(idx, d)| (idx == col_idx).then_some(d));
            let is_dragging = active_drag_col == Some(visual_col);
            data_header_cells.push(build_header_cell(
                arena,
                theme,
                s,
                col,
                col_w,
                resize_h,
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
                .on_drag(Action::from_id(cd.action_id))
                .drag_after_hold()
                .accessible(eayui_core::Accessible::new(
                    eayui_core::AccessRole::Group,
                    "Reorder table columns",
                ))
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
            let message = if self.loading {
                Cow::Borrowed("Loading rows…")
            } else {
                self.empty_message
            };
            let empty_txt = text(arena, message, c.text_muted, theme.type_scale.small);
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
            if top_pad > 0.0 {
                body_rows.push(spacer(arena, top_pad));
            }
            for (row_idx, row) in visible_rows.into_iter().enumerate() {
                let abs_idx = first_index + row_idx;
                let is_dragging_row = active_drag_row == Some(row_idx);
                let row_key = row_identity_key(table_id, &row);
                let row_label = table_virtual::row_label(abs_idx, &row);
                let select_act = row.on_select;
                if let (Some(plain), Some(range)) = (row.on_select, row.on_select_range) {
                    arena.bind_shift_alternate(plain, range);
                }
                let (row_bg, row_border) = resolve_row_surface(
                    arena,
                    theme,
                    s,
                    abs_idx,
                    row_key,
                    row.selected,
                    self.striped,
                    is_dragging_row,
                );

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
                            select_act,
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
                    let col_w = resolved_cols[col_idx].0;
                    row_cells.push(build_body_cell(
                        arena,
                        theme,
                        s,
                        row.cells.get(col_idx),
                        s.fg,
                        theme.type_scale.small,
                        col,
                        col_w,
                        is_rtl,
                        one_line_key(col, row_h, table_id, abs_idx, col_idx),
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

                let mut row_builder = div()
                    .row()
                    .w_full()
                    .shrink_0()
                    .items_center()
                    .bg(row_bg)
                    .hover_bg(s.hover_bg)
                    .border(BORDER_W, row_border)
                    .accessible(
                        eayui_core::Accessible::new(eayui_core::AccessRole::Row, row_label)
                            .selected(row.selected),
                    )
                    .children(row_cells);
                if let Some(h) = row_h {
                    row_builder = row_builder.h(h).clip();
                }

                if let Some(action) = row.on_click {
                    row_builder = row_builder
                        .cursor(CursorStyle::Pointer)
                        .on_click(Action::from_id(action));
                }
                body_rows.push(row_builder.build(arena));
            }
            if bottom_pad > 0.0 {
                body_rows.push(spacer(arena, bottom_pad));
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
                .on_drag(Action::from_id(rd.action_id))
                .accessible(eayui_core::Accessible::new(
                    eayui_core::AccessRole::Region,
                    "Reorder table rows",
                ))
                .build(arena);
            div()
                .col()
                .w_full()
                .children([rows_col, drag_rail])
                .build(arena)
        } else {
            rows_col
        };

        // Compute minimum content width from fixed/resizable columns so wide tables overflow
        // cleanly inside the horizontal scroll viewport while keeping header and body aligned (#206).
        let min_content_w = min_content_width(
            &visible_col_indices,
            &resolved_cols,
            has_row_reorder,
            self.selection.is_some(),
            has_row_actions.then_some(action_col_w),
        );
        if min_content_w > 0.0 {
            arena.nodes[header_row].style.min_width = Some(min_content_w);
            arena.nodes[body_section].style.min_width = Some(min_content_w);
        }

        // 6. Assemble table frame (sticky header + scrollable body vs full fixed scroll vs standard)
        let table_children = match self.sticky_scroll {
            Some(cfg) if cfg.sticky_header => {
                let mut scroll_body_b = div()
                    .col()
                    .w_full()
                    .h(cfg.max_height)
                    .min_h(0.0)
                    .scroll_y(cfg.scroll_id)
                    .child(body_section);
                if min_content_w > 0.0 {
                    scroll_body_b = scroll_body_b.min_w(min_content_w);
                }
                vec![header_row, scroll_body_b.build(arena)]
            }
            Some(cfg) => {
                let mut scroll_all_b = div()
                    .col()
                    .w_full()
                    .h(cfg.max_height)
                    .min_h(0.0)
                    .scroll_y(cfg.scroll_id)
                    .children([header_row, body_section]);
                if min_content_w > 0.0 {
                    scroll_all_b = scroll_all_b.min_w(min_content_w);
                }
                vec![scroll_all_b.build(arena)]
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
            .scroll_x(h_scroll_id)
            .children(table_children)
            .build(arena);

        pinned::wrap_table_chrome(
            arena,
            theme,
            table_box,
            self.toolbar,
            self.footer_extra,
            self.pagination,
            self.selection.is_some(),
            selected_count,
            filtered_total,
            page_start,
            page_end,
            clamped_page,
            total_pages,
        )
    }
}
