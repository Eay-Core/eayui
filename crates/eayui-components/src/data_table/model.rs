use std::borrow::Cow;
use std::cmp::Ordering;

#[cfg(doc)]
use super::DataTable;
use eayui_core::{Action, ActionId, EayTheme, NodeId, Rgba, ScrollId, TextCut};

/// Width of the leading checkbox column when row selection is enabled.
pub(super) const SELECT_COL_W: f32 = 36.0;
/// Width of the leading drag-and-drop grip rail when row dragging is enabled.
pub(super) const REORDER_COL_W: f32 = 28.0;
/// Default width of the trailing row-actions column for standard `•••` triggers.
pub(super) const ACTION_COL_W: f32 = 64.0;
/// Default width of the trailing row-actions column when custom inline action nodes are used.
pub(super) const ACTION_NODE_COL_W: f32 = 124.0;

/// Layout reading direction for [`DataTable`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TableDirection {
    /// Standard left-to-right column flow.
    #[default]
    Ltr,
    /// Mirrored right-to-left column flow (reverses column order, chrome rails, and Left/Right alignment).
    Rtl,
}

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

impl ColumnAlign {
    /// Mirrors `Left <-> Right` when `is_rtl` is `true`.
    #[must_use]
    pub const fn resolve_dir(self, is_rtl: bool) -> Self {
        if !is_rtl {
            return self;
        }
        match self {
            Self::Left => Self::Right,
            Self::Center => Self::Center,
            Self::Right => Self::Left,
        }
    }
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
    /// Renders body cells in monospace typography (ideal for prop names, types, and IDs).
    pub mono: bool,
    /// Renders body cells in secondary/muted foreground colour.
    pub muted: bool,
    /// Lets long text continue on more lines (default `true`), see [`TableColumn::wrap`].
    pub wrap: bool,
    /// Which part of text that is too wide gives way to `…`, see [`TableColumn::cut`].
    pub cut: TextCut,
    /// Whether this column is currently visible (default `true`).
    pub visible: bool,
    /// Optional action to move this column one position toward the start (`‹`).
    pub on_move_left: Option<ActionId>,
    /// Optional action to move this column one position toward the end (`›`).
    pub on_move_right: Option<ActionId>,
    /// Enables interactive drag-to-resize on the column header trailing edge.
    pub resizable: bool,
    /// Minimum column width in logical pixels when resizable (default `72.0`).
    pub min_width: f32,
    /// Maximum column width in logical pixels when resizable (default `480.0`).
    pub max_width: f32,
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
            mono: false,
            muted: false,
            wrap: true,
            cut: TextCut::End,
            visible: true,
            on_move_left: None,
            on_move_right: None,
            resizable: false,
            min_width: 72.0,
            max_width: 480.0,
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
    pub fn sortable(mut self, on_sort: impl Into<Action>) -> Self {
        self.on_sort = Some(on_sort.into().id());
        self
    }

    /// Toggles monospace typography for body cells in this column.
    #[must_use]
    pub fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }

    /// Toggles secondary/muted text colour for body cells in this column.
    #[must_use]
    pub fn muted(mut self, muted: bool) -> Self {
        self.muted = muted;
        self
    }

    /// Chooses what happens to [`TableCell::Text`] wider than the column: `true` (the default)
    /// continues on more lines, `false` cuts it with `…` and shows all of it in a tooltip.
    ///
    /// Rows of fixed height ([`DataTable::fixed_height`]) have room for one line, so text is
    /// always cut there.
    #[must_use]
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Keeps text on one line and chooses which part gives way to `…`, e.g.
    /// [`TextCut::Middle`] for file names.
    #[must_use]
    pub fn cut(mut self, cut: TextCut) -> Self {
        self.cut = cut;
        self.wrap(false)
    }

    /// Controls column visibility (`false` hides the column header and all its cells).
    #[must_use]
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// Attaches inline column-reorder controls (`‹` / `›`) inside this column's header.
    #[must_use]
    pub fn reorderable(
        mut self,
        on_move_left: Option<ActionId>,
        on_move_right: Option<ActionId>,
    ) -> Self {
        self.on_move_left = on_move_left;
        self.on_move_right = on_move_right;
        self
    }

    /// Enables interactive pointer drag-to-resize on the column header edge.
    #[must_use]
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// Clamps drag-resized width to `[min_w, max_w]` in logical pixels.
    #[must_use]
    pub fn resize_bounds(mut self, min_w: f32, max_w: f32) -> Self {
        self.min_width = min_w.max(48.0);
        self.max_width = max_w.max(self.min_width);
        self
    }
}

/// Cell payload for [`TableRow`] and [`crate::Table`]: either plain text or a custom
/// GPU widget subtree (e.g. avatar + name/subtitle, status badge, progress bar) paired
/// with a plain-text `sort_key` for sorting and filtering.
#[derive(Debug, Clone)]
pub enum TableCell<'a> {
    /// Plain text rendered with column typography (`mono`, `muted`, `align`).
    Text(Cow<'a, str>),
    /// Rich widget/object cell paired with a sortable/searchable `sort_key`.
    Node {
        /// Pre-built GPU subtree rendered inside the cell.
        node: NodeId,
        /// Plain-text key used by sorting and live search filtering.
        sort_key: Cow<'a, str>,
    },
}

impl<'a> TableCell<'a> {
    /// Creates a plain-text [`TableCell`].
    #[must_use]
    pub fn text(value: impl Into<Cow<'a, str>>) -> Self {
        Self::Text(value.into())
    }

    /// Creates a rich widget/object [`TableCell`] backed by `node` and `sort_key`.
    #[must_use]
    pub fn node(node: NodeId, sort_key: impl Into<Cow<'a, str>>) -> Self {
        Self::Node {
            node,
            sort_key: sort_key.into(),
        }
    }

    /// Returns the plain-text key used for sorting and live filtering.
    #[must_use]
    pub fn as_sort_key(&self) -> &str {
        match self {
            Self::Text(s) => s.as_ref(),
            Self::Node { sort_key, .. } => sort_key.as_ref(),
        }
    }
}

impl<'a> From<&'a str> for TableCell<'a> {
    fn from(s: &'a str) -> Self {
        Self::Text(Cow::Borrowed(s))
    }
}

impl<'a> From<String> for TableCell<'a> {
    fn from(s: String) -> Self {
        Self::Text(Cow::Owned(s))
    }
}

impl<'a> From<Cow<'a, str>> for TableCell<'a> {
    fn from(s: Cow<'a, str>) -> Self {
        Self::Text(s)
    }
}

/// A single data row inside a [`DataTable`].
#[derive(Debug, Clone)]
pub struct TableRow<'a> {
    /// Optional stable row identity used to key row selection animations across sorting/pagination.
    pub id: Option<u64>,
    /// Cells (plain text or rich widget subtrees) corresponding to each [`TableColumn`].
    pub cells: Vec<TableCell<'a>>,
    /// Optional action dispatched when this row is clicked.
    pub on_click: Option<ActionId>,
    /// Whether this row is currently selected.
    pub selected: bool,
    /// Optional action to move this row one slot up (`↑`).
    pub on_move_up: Option<ActionId>,
    /// Optional action to move this row one slot down (`↓`).
    pub on_move_down: Option<ActionId>,
    /// Optional trailing row-action trigger (`•••`).
    pub on_action: Option<ActionId>,
    /// Optional custom inline row-action widget subtree rendered in the `Actions` column.
    pub action_node: Option<NodeId>,
    /// Action for this row's selection checkbox (plain click / Space).
    pub on_select: Option<ActionId>,
    /// Action used instead of `on_select` while Shift is held (range selection, #213).
    pub on_select_range: Option<ActionId>,
}

impl<'a> TableRow<'a> {
    /// Creates a [`TableRow`] from an iterator of strings or [`TableCell`] items.
    #[must_use]
    pub fn new<I, C>(cells: I) -> Self
    where
        I: IntoIterator<Item = C>,
        C: Into<TableCell<'a>>,
    {
        Self {
            id: None,
            cells: cells.into_iter().map(Into::into).collect(),
            on_click: None,
            selected: false,
            on_move_up: None,
            on_move_down: None,
            on_action: None,
            action_node: None,
            on_select: None,
            on_select_range: None,
        }
    }

    /// Attaches the selection checkbox action and the Shift-click range action (#213).
    ///
    /// The core runner delivers `shift` instead of `toggle` while Shift is held, so an app
    /// can select every row between its anchor and this row.
    #[must_use]
    pub fn select_actions(mut self, toggle: impl Into<Action>, shift: impl Into<Action>) -> Self {
        self.on_select = Some(toggle.into().id());
        self.on_select_range = Some(shift.into().id());
        self
    }

    /// Assigns a stable identity to this row so selection animations follow the row across
    /// sorting, filtering, and pagination (#207).
    #[must_use]
    pub const fn id(mut self, id: u64) -> Self {
        self.id = Some(id);
        self
    }

    /// Attaches a click action ID to this row.
    #[must_use]
    pub fn on_click(mut self, action: impl Into<Action>) -> Self {
        self.on_click = Some(action.into().id());
        self
    }

    /// Marks whether this row is currently selected.
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Attaches inline up/down row-reordering handle controls (`↑` / `↓`).
    #[must_use]
    pub fn reorderable(
        mut self,
        on_move_up: Option<ActionId>,
        on_move_down: Option<ActionId>,
    ) -> Self {
        self.on_move_up = on_move_up;
        self.on_move_down = on_move_down;
        self
    }

    /// Attaches a trailing row-action trigger (`•••`) to this row.
    #[must_use]
    pub fn row_action(mut self, action: impl Into<Action>) -> Self {
        self.on_action = Some(action.into().id());
        self
    }

    /// Attaches a custom inline action cluster node (e.g. Inspect + Copy buttons) in the `Actions` column.
    #[must_use]
    pub fn action_node(mut self, node: NodeId) -> Self {
        self.action_node = Some(node);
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
        if !col.visible {
            continue;
        }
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
        .filter(|col| col.visible)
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
        let sa = a
            .cells
            .get(col_idx)
            .map(TableCell::as_sort_key)
            .unwrap_or("");
        let sb = b
            .cells
            .get(col_idx)
            .map(TableCell::as_sort_key)
            .unwrap_or("");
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
pub(super) struct PaginationConfig {
    pub(super) page: usize,
    pub(super) page_size: usize,
    pub(super) on_prev: ActionId,
    pub(super) on_next: ActionId,
    pub(super) page_sizes: Option<(&'static [usize], ActionId)>,
}

/// Selection configuration attached to a [`DataTable`].
#[derive(Debug, Clone, Copy)]
pub(super) struct SelectionConfig {
    pub(super) all_selected: bool,
    pub(super) indeterminate: bool,
    pub(super) on_toggle_all: ActionId,
}

/// Fixed-height scrollable viewport & sticky-header configuration for [`DataTable`].
#[derive(Debug, Clone, Copy)]
pub(super) struct StickyScrollConfig {
    pub(super) max_height: f32,
    pub(super) scroll_id: ScrollId,
    pub(super) sticky_header: bool,
}

/// Vertical drag-and-drop row reordering configuration for [`DataTable`].
#[derive(Debug, Clone, Copy)]
pub(super) struct RowDragConfig {
    pub(super) action_id: ActionId,
    pub(super) active_visual_row: Option<usize>,
}

/// Horizontal drag-and-drop column reordering configuration for [`DataTable`].
#[derive(Debug, Clone, Copy)]
pub(super) struct ColDragConfig {
    pub(super) action_id: ActionId,
    pub(super) active_visual_col: Option<usize>,
}
