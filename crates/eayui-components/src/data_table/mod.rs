//! Interactive [`DataTable`] with column sorting, live filtering, row selection,
//! and pagination.

mod model;
mod table;
#[cfg(test)]
mod tests;

pub use model::{
    ColumnAlign, DataTableStyle, ResolvedDataTableStyle, SortDirection, TableColumn, TableRow,
    compare_cell_values, paginate_slice, resolve_column_widths, resolve_data_table_style,
    sort_table_rows,
};
pub use table::DataTable;
