//! Interactive [`DataTable`] with column sorting, live filtering, column visibility,
//! row selection (including indeterminate state), row & column reordering, row actions,
//! sticky headers with fixed-height scrollable bodies, RTL mirroring, and pagination.

mod helpers;
mod model;
mod table;
mod table_virtual;
#[cfg(test)]
mod tests;

pub use helpers::{data_table_column_width, set_data_table_column_width};
pub use model::{
    ColumnAlign, DataTableStyle, ResolvedDataTableStyle, SortDirection, TableCell, TableColumn,
    TableDirection, TableRow, compare_cell_values, paginate_slice, resolve_column_widths,
    resolve_data_table_style, sort_table_rows,
};
pub use table::DataTable;
