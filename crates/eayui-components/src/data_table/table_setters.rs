//! More `DataTable` builder setters (selection, drag, pagination, layout).

use super::*;

impl<'a> DataTable<'a> {
    /// Creates a table whose rows come from `make(i)` for `i` in `0..count` (#213).
    ///
    /// `make` runs only for rows inside the current window (see [`DataTable::fixed_height`]), so
    /// very large tables stay cheap. Filtering and sorting do not apply to indexed rows; report
    /// the selection total with [`DataTable::selected_count`].
    #[must_use]
    pub fn indexed(
        columns: impl IntoIterator<Item = TableColumn<'a>>,
        count: usize,
        make: impl Fn(usize) -> TableRow<'a> + 'a,
    ) -> Self {
        let mut table = Self::new(columns, std::iter::empty::<TableRow<'a>>());
        table.indexed = Some(IndexedRows {
            count,
            make: std::rc::Rc::new(make),
        });
        table
    }

    /// Shows a loading row instead of the empty message while rows are arriving (#213).
    #[must_use]
    pub const fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Sets the selected-row total for an [`DataTable::indexed`] table, whose rows are not all built.
    #[must_use]
    pub const fn selected_count(mut self, count: usize) -> Self {
        self.selected_hint = Some(count);
        self
    }

    /// Sets a stable identifier for this table's column-width, scroll, and animation state (#207).
    ///
    /// When omitted, a unique per-frame default ID is assigned automatically so two identical
    /// tables never share column widths or resize handles.
    #[must_use]
    pub const fn id(mut self, id: u64) -> Self {
        self.id = Some(id);
        self
    }

    /// Sets an explicit [`ScrollId`] for horizontal scrolling when columns exceed viewport width.
    #[must_use]
    pub const fn scroll_x(mut self, scroll_id: ScrollId) -> Self {
        self.scroll_x_id = Some(scroll_id);
        self
    }

    /// Pins the first visible column to the leading edge while middle columns scroll horizontally (#206).
    #[must_use]
    pub const fn pin_first_column(mut self, pin: bool) -> Self {
        self.pin_first_column = pin;
        self
    }

    /// Pins the last visible column to the trailing edge while middle columns scroll horizontally (#206).
    #[must_use]
    pub const fn pin_last_column(mut self, pin: bool) -> Self {
        self.pin_last_column = pin;
        self
    }

    /// Enables checkbox selection with explicit `indeterminate` header state.
    #[must_use]
    pub fn selectable_indeterminate(
        mut self,
        all_selected: bool,
        indeterminate: bool,
        on_toggle_all: impl Into<eayui_core::Action>,
    ) -> Self {
        self.selection = Some(SelectionConfig {
            all_selected,
            indeterminate: indeterminate && !all_selected,
            on_toggle_all: on_toggle_all.into().id(),
        });
        self
    }

    /// Enables vertical drag-and-drop row reordering on a leading 6-dot GPU grip rail.
    ///
    /// Drag events emit `action_id` with normalized `ratio_y` spanning the visible data rows.
    #[must_use]
    pub fn row_drag(
        mut self,
        action_id: impl Into<eayui_core::Action>,
        active_visual_row: Option<usize>,
    ) -> Self {
        self.row_drag = Some(RowDragConfig {
            action_id: action_id.into().id(),
            active_visual_row,
        });
        self
    }

    /// Enables horizontal drag-and-drop column reordering directly on the column header strip.
    ///
    /// Drag events emit `action_id` with normalized `ratio_x` spanning the visible data columns.
    #[must_use]
    pub fn col_drag(
        mut self,
        action_id: impl Into<eayui_core::Action>,
        active_visual_col: Option<usize>,
    ) -> Self {
        self.col_drag = Some(ColDragConfig {
            action_id: action_id.into().id(),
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
        on_prev: impl Into<eayui_core::Action>,
        on_next: impl Into<eayui_core::Action>,
    ) -> Self {
        let existing_sizes = self.pagination.and_then(|p| p.page_sizes);
        self.pagination = Some(PaginationConfig {
            page,
            page_size,
            on_prev: on_prev.into().id(),
            on_next: on_next.into().id(),
            page_sizes: existing_sizes,
        });
        self
    }

    /// Adds interactive rows-per-page chips (`make(idx)` for each size) to the pagination footer.
    #[must_use]
    pub fn page_sizes<M: eayui_core::Message>(
        mut self,
        sizes: &'static [usize],
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        if let Some(ref mut pg) = self.pagination {
            pg.page_sizes = Some((sizes, eayui_core::indexed(make)));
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
}
