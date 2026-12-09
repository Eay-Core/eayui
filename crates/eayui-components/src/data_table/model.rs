use std::borrow::Cow;
use std::cmp::Ordering;

use eayui_core::{ActionId, EayTheme, Rgba};

/// Width of the leading checkbox column when row selection is enabled.
pub(super) const SELECT_COL_W: f32 = 38.0;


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
pub(super) struct PaginationConfig {
    pub(super) page: usize,
    pub(super) page_size: usize,
    pub(super) on_prev: ActionId,
    pub(super) on_next: ActionId,
}

/// Selection configuration attached to a [`DataTable`].
#[derive(Debug, Clone, Copy)]
pub(super) struct SelectionConfig {
    pub(super) all_selected: bool,
    pub(super) on_toggle_all: ActionId,
}

