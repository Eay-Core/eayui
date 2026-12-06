//! Interactive [`DataTable`] with column sorting, live filtering, row selection,
//! and pagination.

use std::borrow::Cow;
use std::cmp::Ordering;

use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_semibold,
};

use crate::{BORDER_W, Button, ButtonVariant, ControlSize};

/// Width of the leading checkbox column when row selection is enabled.
const SELECT_COL_W: f32 = 38.0;

/// Horizontal alignment of a [`DataTable`] column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColumnAlign {
    /// Align text to the left edge.
    #[default]
    Left,
    /// Center-align text within the cell.
    Center,
    /// Align text to the right edge (e.g. numeric columns).
    Right,
}

/// Active sort direction on a [`DataTable`] column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortDirection {
    /// Ascending order (`A -> Z`, `0 -> 9`).
    #[default]
    Asc,
    /// Descending order (`Z -> A`, `9 -> 0`).
    Desc,
}

impl SortDirection {
    /// Returns the opposite [`SortDirection`].
    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::Asc => Self::Desc,
            Self::Desc => Self::Asc,
        }
    }
}

/// Column specification for [`DataTable`].
#[derive(Debug, Clone)]
pub struct TableColumn<'a> {
    /// Column header text.
    pub header: Cow<'a, str>,
    /// Horizontal cell alignment.
    pub align: ColumnAlign,
    /// Optional fixed width in logical pixels (defaults to `flex_grow = 1.0`).
    pub width: Option<f32>,
    /// Optional action dispatched when the column header is clicked to sort.
    pub on_sort: Option<ActionId>,
}

impl<'a> TableColumn<'a> {
    /// Creates a left-aligned flexible [`TableColumn`].
    #[must_use]
    pub fn new(header: impl Into<Cow<'a, str>>) -> Self {
        Self {
            header: header.into(),
            align: ColumnAlign::Left,
            width: None,
            on_sort: None,
        }
    }

    /// Sets the horizontal alignment of this column.
    #[must_use]
    pub fn align(mut self, align: ColumnAlign) -> Self {
        self.align = align;
        self
    }

    /// Sets a fixed width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(24.0));
        self
    }

    /// Makes this column sortable, dispatching `on_sort` when the header is clicked.
    #[must_use]
    pub fn sortable(mut self, on_sort: ActionId) -> Self {
        self.on_sort = Some(on_sort);
        self
    }
}

/// A single data row inside a [`DataTable`].
#[derive(Debug, Clone)]
pub struct TableRow<'a> {
    /// Cell strings corresponding to each [`TableColumn`].
    pub cells: Vec<Cow<'a, str>>,
    /// Optional action dispatched when this row is clicked.
    pub on_click: Option<ActionId>,
    /// Whether this row is currently selected.
    pub selected: bool,
}

impl<'a> TableRow<'a> {
    /// Creates a [`TableRow`] from an iterator of cell strings.
    #[must_use]
    pub fn new<I, S>(cells: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<Cow<'a, str>>,
    {
        Self {
            cells: cells.into_iter().map(Into::into).collect(),
            on_click: None,
            selected: false,
        }
    }

    /// Attaches a click action ID to this row.
    #[must_use]
    pub fn on_click(mut self, action: ActionId) -> Self {
        self.on_click = Some(action);
        self
    }

    /// Marks whether this row is currently selected.
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

/// Computes resolved pixel widths for `columns` inside `total_width`.
///
/// Columns with explicit `width` keep their width; remaining space is split
/// evenly across flexible (`width == None`) columns with a minimum of `48.0`.
#[must_use]
pub fn resolve_column_widths(columns: &[TableColumn<'_>], total_width: f32) -> Vec<f32> {
    let mut fixed_sum = 0.0_f32;
    let mut flex_count = 0usize;
    for col in columns {
        if let Some(w) = col.width {
            fixed_sum += w;
        } else {
            flex_count += 1;
        }
    }
    let flex_w = if flex_count > 0 {
        ((total_width - fixed_sum) / flex_count as f32).max(48.0)
    } else {
        0.0
    };
    columns
        .iter()
        .map(|col| col.width.unwrap_or(flex_w))
        .collect()
}

/// Attempts to parse a formatted numeric cell string (e.g. `"$1,250.50"`, `"14.2 ms"`, `"98.5%"`).
fn parse_numeric_cell(s: &str) -> Option<f64> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return None;
    }
    let stripped = trimmed
        .trim_start_matches('$')
        .trim_end_matches('%')
        .trim_end_matches("ms")
        .trim_end_matches("GB")
        .trim_end_matches("MB")
        .trim_end_matches("KB")
        .trim_end_matches('s')
        .trim();
    if stripped.is_empty() {
        return None;
    }
    let cleaned: String = stripped.chars().filter(|&ch| ch != ',').collect();
    cleaned.parse::<f64>().ok()
}

/// Compares two cell values using numeric-aware ordering when both parse as numbers,
/// falling back to case-insensitive lexicographical comparison.
#[must_use]
pub fn compare_cell_values(a: &str, b: &str) -> Ordering {
    if let (Some(na), Some(nb)) = (parse_numeric_cell(a), parse_numeric_cell(b)) {
        return na.total_cmp(&nb);
    }
    a.to_lowercase().cmp(&b.to_lowercase())
}

/// Stably sorts `rows` in place by column `col_idx` in `dir` order.
pub fn sort_table_rows(rows: &mut [TableRow<'_>], col_idx: usize, dir: SortDirection) {
    rows.sort_by(|a, b| {
        let sa = a.cells.get(col_idx).map(Cow::as_ref).unwrap_or("");
        let sb = b.cells.get(col_idx).map(Cow::as_ref).unwrap_or("");
        let ord = compare_cell_values(sa, sb);
        match dir {
            SortDirection::Asc => ord,
            SortDirection::Desc => ord.reverse(),
        }
    });
}

/// Computes `(start, end, total_pages)` for a 1-indexed `page` over `total` items.
#[must_use]
pub fn paginate_slice(total: usize, page: usize, page_size: usize) -> (usize, usize, usize) {
    let size = page_size.max(1);
    let total_pages = total.div_ceil(size).max(1);
    let clamped_page = page.clamp(1, total_pages);
    let start = (clamped_page - 1) * size;
    let end = (start + size).min(total);
    (start, end, total_pages)
}

/// Per-instance style overrides for [`DataTable`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DataTableStyle {
    /// Override table outer background colour.
    pub bg: Option<Rgba>,
    /// Override header row background colour.
    pub header_bg: Option<Rgba>,
    /// Override header label text colour.
    pub header_fg: Option<Rgba>,
    /// Override alternating striped row background colour.
    pub stripe_bg: Option<Rgba>,
    /// Override row hover background colour.
    pub hover_bg: Option<Rgba>,
    /// Override table and row divider border colour.
    pub border: Option<Rgba>,
    /// Override data cell text colour.
    pub fg: Option<Rgba>,
    /// Override outer corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override cell horizontal padding in logical pixels.
    pub cell_pad_x: Option<f32>,
    /// Override cell vertical padding in logical pixels.
    pub cell_pad_y: Option<f32>,
}

/// Fully resolved visual properties for [`DataTable`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedDataTableStyle {
    /// Outer container background colour.
    pub bg: Rgba,
    /// Header row background colour.
    pub header_bg: Rgba,
    /// Header label text colour.
    pub header_fg: Rgba,
    /// Alternating striped row background colour.
    pub stripe_bg: Rgba,
    /// Row hover background colour.
    pub hover_bg: Rgba,
    /// Border and row divider colour.
    pub border: Rgba,
    /// Cell text colour.
    pub fg: Rgba,
    /// Outer corner radius in logical pixels.
    pub radius: f32,
    /// Cell horizontal padding in logical pixels.
    pub cell_pad_x: f32,
    /// Cell vertical padding in logical pixels.
    pub cell_pad_y: f32,
}

/// Pure style-resolution function for [`DataTable`].
#[must_use]
pub fn resolve_data_table_style(
    theme: &EayTheme,
    overrides: DataTableStyle,
) -> ResolvedDataTableStyle {
    let c = &theme.colors;
    ResolvedDataTableStyle {
        bg: overrides.bg.unwrap_or(c.surface),
        header_bg: overrides.header_bg.unwrap_or(c.elevated),
        header_fg: overrides.header_fg.unwrap_or(c.text_secondary),
        stripe_bg: overrides.stripe_bg.unwrap_or(c.canvas),
        hover_bg: overrides.hover_bg.unwrap_or(c.hover),
        border: overrides.border.unwrap_or(c.border),
        fg: overrides.fg.unwrap_or(c.text),
        radius: overrides.radius.unwrap_or(theme.radius.md),
        cell_pad_x: overrides.cell_pad_x.unwrap_or(theme.space.md),
        cell_pad_y: overrides.cell_pad_y.unwrap_or(theme.space.sm),
    }
}

/// Pagination configuration attached to a [`DataTable`].
#[derive(Debug, Clone, Copy)]
struct PaginationConfig {
    page: usize,
    page_size: usize,
    on_prev: ActionId,
    on_next: ActionId,
}

/// Selection configuration attached to a [`DataTable`].
#[derive(Debug, Clone, Copy)]
struct SelectionConfig {
    all_selected: bool,
    on_toggle_all: ActionId,
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_table_should_resolve_column_widths_and_render_empty_state() {
        let cols = [
            TableColumn::new("Name").width(120.0),
            TableColumn::new("Role"),
            TableColumn::new("Latency").align(ColumnAlign::Right),
        ];
        let widths = resolve_column_widths(&cols, 520.0);
        assert_eq!(widths, vec![120.0, 200.0, 200.0]);

        let mut arena = UiArena::default();
        let t = EayTheme::dark();
        let empty = DataTable::new(cols, Vec::<TableRow<'_>>::new())
            .empty_message("Nothing here")
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[empty].children.len(), 2);
    }

    #[test]
    fn compare_cell_values_should_sort_numbers_and_currency_naturally() {
        assert_eq!(compare_cell_values("$95.00", "$1,250.00"), Ordering::Less);
        assert_eq!(compare_cell_values("12.5 ms", "4.2 ms"), Ordering::Greater);
        assert_eq!(compare_cell_values("alpha", "Beta"), Ordering::Less);
    }

    #[test]
    fn sort_and_paginate_should_order_and_clamp_pages() {
        let mut rows = vec![
            TableRow::new(["INV-003", "$450.00"]),
            TableRow::new(["INV-001", "$120.00"]),
            TableRow::new(["INV-002", "$990.00"]),
        ];
        sort_table_rows(&mut rows, 1, SortDirection::Desc);
        assert_eq!(rows[0].cells[0], "INV-002");
        assert_eq!(rows[2].cells[0], "INV-001");

        assert_eq!(paginate_slice(7, 1, 3), (0, 3, 3));
        assert_eq!(paginate_slice(7, 3, 3), (6, 7, 3));
        assert_eq!(paginate_slice(7, 99, 3), (6, 7, 3));
        assert_eq!(paginate_slice(0, 1, 5), (0, 0, 1));
    }

    #[test]
    fn data_table_with_selection_and_pagination_should_render_footer() {
        let cols = [
            TableColumn::new("ID").sortable(1),
            TableColumn::new("Amount")
                .align(ColumnAlign::Right)
                .sortable(2),
        ];
        let rows = [
            TableRow::new(["A", "$100"]).selected(true).on_click(10),
            TableRow::new(["B", "$200"]).on_click(11),
            TableRow::new(["C", "$50"]).on_click(12),
        ];
        let mut arena = UiArena::default();
        let t = EayTheme::dark();
        let root = DataTable::new(cols, rows)
            .sort(1, SortDirection::Asc)
            .selectable(false, 9)
            .pagination(1, 2, 20, 21)
            .build(&mut arena, &t);
        // Outer wrapper has [table_box, footer]
        assert_eq!(arena.nodes[root].children.len(), 2);
    }
}
