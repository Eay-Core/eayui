//! Row supply for [`super::DataTable`] (#213): index-based sources, filtering, sorting,
//! pagination, and fixed-height windowing so only visible body rows are built.

use std::fmt;
use std::rc::Rc;

use crate::virtual_rows::{RowWindow, window_range};

use eayui_core::UiArena;

use super::model::{
    PaginationConfig, SortDirection, StickyScrollConfig, TableRow, paginate_slice, sort_table_rows,
};

/// Index-based row supply: `make(i)` builds row `i` only when it is inside the window (#213).
#[derive(Clone)]
pub(super) struct IndexedRows<'a> {
    /// Total number of rows, before pagination.
    pub(super) count: usize,
    /// Builds the row at absolute index `i` (`0..count`).
    pub(super) make: Rc<dyn Fn(usize) -> TableRow<'a> + 'a>,
}

impl fmt::Debug for IndexedRows<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("IndexedRows")
            .field("count", &self.count)
            .finish_non_exhaustive()
    }
}

/// Inputs that decide which rows of the table are built this frame.
pub(super) struct PageSource<'a, 'q> {
    /// Materialised rows (ignored when `indexed` is set).
    pub(super) rows: Vec<TableRow<'a>>,
    /// Index-based source; filtering and sorting do not apply to it.
    pub(super) indexed: Option<&'q IndexedRows<'a>>,
    /// Case-insensitive filter over all cells.
    pub(super) filter: Option<&'q str>,
    /// Sort column and direction.
    pub(super) sort: Option<(usize, SortDirection)>,
    /// Pagination window.
    pub(super) pagination: Option<PaginationConfig>,
    /// Fixed-height window; `None` builds every row of the page.
    pub(super) window: Option<RowWindow>,
    /// Selected-row count for indexed sources (materialised sources count their own rows).
    pub(super) selected_hint: Option<usize>,
}

/// Rows to build for this frame plus the metrics the table chrome needs.
pub(super) struct Page<'a> {
    /// Body rows inside the window, in display order.
    pub(super) rows: Vec<TableRow<'a>>,
    /// Page-relative index of `rows[0]`.
    pub(super) first_index: usize,
    /// Rows after filtering and before pagination.
    pub(super) filtered_total: usize,
    /// Selected rows across the filtered set.
    pub(super) selected_count: usize,
    /// First filtered row index on the current page.
    pub(super) page_start: usize,
    /// One past the last filtered row index on the current page.
    pub(super) page_end: usize,
    /// Total number of pages.
    pub(super) total_pages: usize,
    /// Page number after clamping to `1..=total_pages`.
    pub(super) clamped_page: usize,
    /// Spacer above the window (`0` when every row is built).
    pub(super) top_pad: f32,
    /// Spacer below the window.
    pub(super) bottom_pad: f32,
    /// Fixed body row height when windowing is active.
    pub(super) row_h: Option<f32>,
}

/// Filters, sorts, paginates, and windows the rows selected by `src`.
#[must_use]
pub(super) fn prepare_page<'a>(src: PageSource<'a, '_>) -> Page<'a> {
    let (rows, filtered_total, selected_count) = match src.indexed {
        Some(ix) => (Vec::new(), ix.count, src.selected_hint.unwrap_or(0)),
        None => {
            let mut rows = src.rows;
            if let Some(q) = src.filter {
                let needle = q.trim().to_lowercase();
                if !needle.is_empty() {
                    rows.retain(|row| {
                        row.cells
                            .iter()
                            .any(|cell| cell.as_sort_key().to_lowercase().contains(&needle))
                    });
                }
            }
            if let Some((col_idx, dir)) = src.sort {
                sort_table_rows(&mut rows, col_idx, dir);
            }
            let total = rows.len();
            let selected = rows.iter().filter(|r| r.selected).count();
            (rows, total, selected)
        }
    };

    let (page_start, page_end, total_pages, clamped_page) = if let Some(pg) = src.pagination {
        let (st, en, tp) = paginate_slice(filtered_total, pg.page, pg.page_size);
        (st, en, tp, pg.page.clamp(1, tp))
    } else {
        (0, filtered_total, 1, 1)
    };
    let page_len = page_end.saturating_sub(page_start);
    let (w0, w1) = match src.window {
        Some(win) => window_range(win, page_len),
        None => (0, page_len),
    };
    let rows = match src.indexed {
        Some(ix) => (w0..w1).map(|i| (ix.make)(page_start + i)).collect(),
        None => rows
            .into_iter()
            .skip(page_start + w0)
            .take(w1 - w0)
            .collect(),
    };
    let row_h = src.window.map(|w| w.row_h);
    let pad_unit = row_h.unwrap_or(0.0);
    Page {
        rows,
        first_index: w0,
        filtered_total,
        selected_count,
        page_start,
        page_end,
        total_pages,
        clamped_page,
        top_pad: w0 as f32 * pad_unit,
        bottom_pad: (page_len - w1) as f32 * pad_unit,
        row_h,
    }
}

/// Screen-reader label for the body row at `index` (1-based in the text), including its cells.
#[must_use]
pub(super) fn row_label(index: usize, row: &TableRow<'_>) -> String {
    let content = row
        .cells
        .iter()
        .map(|cell| cell.as_sort_key())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(", ");
    if content.is_empty() {
        format!("Row {}", index + 1)
    } else {
        format!("Row {}: {content}", index + 1)
    }
}

/// Window for a fixed-height table: the scroll offset is shifted past the header when the header
/// scrolls with the body (`sticky_header == false`).
#[must_use]
pub(super) fn window_for(arena: &UiArena, cfg: &StickyScrollConfig, row_h: f32) -> RowWindow {
    let scroll = arena.scroll_offset(cfg.scroll_id);
    if cfg.sticky_header {
        RowWindow {
            offset: scroll,
            viewport: cfg.max_height,
            row_h,
        }
    } else {
        RowWindow {
            offset: (scroll - row_h).max(0.0),
            viewport: (cfg.max_height - row_h).max(0.0),
            row_h,
        }
    }
}

/// Fixed body row height used while windowing (cells must fit inside it).
#[must_use]
pub(super) fn virtual_row_height(cell_pad_y: f32, small_font: f32) -> f32 {
    (cell_pad_y * 2.0 + small_font * 1.6).ceil().max(28.0)
}
