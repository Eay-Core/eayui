use std::borrow::Cow;

use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_semibold,
};

use crate::{BORDER_W, Button, ButtonVariant, ControlSize};
use super::model::{
    ColumnAlign, DataTableStyle, PaginationConfig, SELECT_COL_W, SelectionConfig, SortDirection,
    TableColumn, TableRow, paginate_slice, resolve_data_table_style, sort_table_rows,
};

/// Structured table with sortable columns, live filtering, row selection checkboxes,
/// striped/hoverable rows, empty state, and built-in pagination footer.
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
    toolbar: Option<NodeId>,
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
            toolbar: None,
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

    /// Filters rows case-insensitively across all cells using `query`.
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
            on_toggle_all,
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
        self.pagination = Some(PaginationConfig {
            page,
            page_size,
            on_prev,
            on_next,
        });
        self
    }

    /// Attaches a custom toolbar node (e.g. search input and action buttons) above the table.
    #[must_use]
    pub fn toolbar(mut self, node: NodeId) -> Self {
        self.toolbar = Some(node);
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

        // 1. Filter rows
        let mut rows = self.rows;
        if let Some(ref q) = self.filter_query {
            let needle = q.trim().to_lowercase();
            if !needle.is_empty() {
                rows.retain(|row| {
                    row.cells
                        .iter()
                        .any(|cell| cell.to_lowercase().contains(&needle))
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

        // Helper for compact checkbox glyph inside the selection column.
        let build_checkbox_cell =
            |arena: &mut UiArena, checked: bool, on_click: Option<ActionId>| -> NodeId {
                let box_node = if checked {
                    let mark = text_semibold(arena, "✓", c.on_accent, 10.0);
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
                let mut cell = div()
                    .row()
                    .w(SELECT_COL_W)
                    .py(s.cell_pad_y)
                    .items_center()
                    .justify_center()
                    .child(box_node);
                if let Some(act) = on_click {
                    cell = cell.on_click(act);
                }
                cell.build(arena)
            };

        let build_cell = |arena: &mut UiArena,
                          content: &str,
                          color: Rgba,
                          font_size: f32,
                          col: &TableColumn<'_>|
         -> NodeId {
            let txt = text(arena, content, color, font_size);
            let mut cell = div().row().items_center().px(s.cell_pad_x).py(s.cell_pad_y);
            if let Some(w) = col.width {
                cell = cell.w(w);
            } else {
                cell = cell.grow(1.0);
            }
            match col.align {
                ColumnAlign::Left => cell.child(txt).build(arena),
                ColumnAlign::Center => cell.justify_center().child(txt).build(arena),
                ColumnAlign::Right => cell.justify_end().child(txt).build(arena),
            }
        };

        // 4. Header row
        let mut header_cells: Vec<NodeId> = Vec::with_capacity(self.columns.len() + 1);
        if let Some(sel) = self.selection {
            header_cells.push(build_checkbox_cell(
                arena,
                sel.all_selected,
                Some(sel.on_toggle_all),
            ));
        }
        for (col_idx, col) in self.columns.iter().enumerate() {
            let active_dir = self.sort.and_then(|(idx, d)| (idx == col_idx).then_some(d));
            let label_str = match (active_dir, col.on_sort.is_some()) {
                (Some(SortDirection::Asc), _) => format!("{} ↑", col.header),
                (Some(SortDirection::Desc), _) => format!("{} ↓", col.header),
                (None, true) => format!("{} ↕", col.header),
                (None, false) => col.header.to_string(),
            };
            let fg = if active_dir.is_some() {
                c.text
            } else {
                s.header_fg
            };
            let txt = if active_dir.is_some() {
                text_semibold(arena, label_str, fg, theme.type_scale.caption)
            } else {
                text_medium(arena, label_str, fg, theme.type_scale.caption)
            };
            let mut cell = div().row().items_center().px(s.cell_pad_x).py(s.cell_pad_y);
            if let Some(w) = col.width {
                cell = cell.w(w);
            } else {
                cell = cell.grow(1.0);
            }
            cell = match col.align {
                ColumnAlign::Left => cell,
                ColumnAlign::Center => cell.justify_center(),
                ColumnAlign::Right => cell.justify_end(),
            };
            if let Some(sort_act) = col.on_sort {
                cell = cell.hover_bg(s.hover_bg).on_click(sort_act);
            }
            header_cells.push(cell.child(txt).build(arena));
        }

        let header_row = div()
            .row()
            .w_full()
            .bg(s.header_bg)
            .border(BORDER_W, s.border)
            .children(header_cells)
            .build(arena);

        let mut table_children = vec![header_row];

        // 5. Data rows or empty state
        if visible_rows.is_empty() {
            let empty_txt = text(
                arena,
                self.empty_message,
                c.text_muted,
                theme.type_scale.small,
            );
            let empty_box = div()
                .row()
                .w_full()
                .justify_center()
                .p(theme.space.lg)
                .child(empty_txt)
                .build(arena);
            table_children.push(empty_box);
        } else {
            for (row_idx, row) in visible_rows.into_iter().enumerate() {
                let row_bg = if row.selected {
                    c.accent.with_alpha(0.08)
                } else if self.striped && row_idx % 2 == 1 {
                    s.stripe_bg
                } else {
                    s.bg
                };

                let mut row_cells: Vec<NodeId> = Vec::with_capacity(self.columns.len() + 1);
                if self.selection.is_some() {
                    row_cells.push(build_checkbox_cell(arena, row.selected, None));
                }
                for (col_idx, col) in self.columns.iter().enumerate() {
                    let cell_str = row.cells.get(col_idx).map(Cow::as_ref).unwrap_or("");
                    row_cells.push(build_cell(
                        arena,
                        cell_str,
                        s.fg,
                        theme.type_scale.small,
                        col,
                    ));
                }

                let mut row_builder = div()
                    .row()
                    .w_full()
                    .items_center()
                    .bg(row_bg)
                    .hover_bg(s.hover_bg)
                    .border(BORDER_W, s.border)
                    .children(row_cells);

                if let Some(action) = row.on_click {
                    row_builder = row_builder.on_click(action);
                }

                table_children.push(row_builder.build(arena));
            }
        }

        let table_box = div()
            .col()
            .w_full()
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .clip()
            .children(table_children)
            .build(arena);

        // 6. Optional outer wrapper when toolbar or pagination footer is present
        if self.toolbar.is_none() && self.pagination.is_none() {
            return table_box;
        }

        let mut outer_children = Vec::with_capacity(3);
        if let Some(tb) = self.toolbar {
            outer_children.push(tb);
        }
        outer_children.push(table_box);

        if let Some(pg) = self.pagination {
            let summary = if self.selection.is_some() {
                format!("{selected_count} of {filtered_total} row(s) selected.")
            } else if filtered_total == 0 {
                "0 rows".to_string()
            } else {
                format!(
                    "Showing {}–{} of {filtered_total} row(s)",
                    page_start + 1,
                    page_end
                )
            };
            let left_info = text(arena, summary, c.text_muted, theme.type_scale.caption);

            let page_lbl = text_medium(
                arena,
                format!("Page {clamped_page} of {total_pages}"),
                c.text_secondary,
                theme.type_scale.caption,
            );
            let prev_btn = Button::new("Previous")
                .variant(ButtonVariant::Secondary)
                .size(ControlSize::Sm)
                .disabled(clamped_page <= 1)
                .on_click(pg.on_prev)
                .build(arena, theme);
            let next_btn = Button::new("Next")
                .variant(ButtonVariant::Secondary)
                .size(ControlSize::Sm)
                .disabled(clamped_page >= total_pages)
                .on_click(pg.on_next)
                .build(arena, theme);
            let right_controls = div()
                .row()
                .items_center()
                .gap(theme.space.sm)
                .children([page_lbl, prev_btn, next_btn])
                .build(arena);

            let footer = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(theme.space.sm)
                .children([left_info, right_controls])
                .build(arena);
            outer_children.push(footer);
        }

        div()
            .col()
            .w_full()
            .gap(theme.space.sm)
            .children(outer_children)
            .build(arena)
    }
}

