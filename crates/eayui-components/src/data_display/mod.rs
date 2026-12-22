//! Data and display components: [`Avatar`], [`AvatarGroup`], [`AvatarDetailPopup`],
//! [`Skeleton`], and [`DataTable`].

mod avatar;
mod avatar_builder;
mod avatar_group;
mod skeleton;
#[cfg(test)]
mod tests;

pub use crate::data_table::{
    ColumnAlign, DataTable, DataTableStyle, ResolvedDataTableStyle, SortDirection, TableCell,
    TableColumn, TableDirection, TableRow, compare_cell_values, data_table_column_width,
    paginate_slice, resolve_column_widths, resolve_data_table_style, set_data_table_column_width,
    sort_table_rows,
};
pub use avatar::{
    AvatarBadge, AvatarDirection, AvatarFallback, AvatarImage, AvatarShape, AvatarSize,
    AvatarStatus, AvatarStyle, ResolvedAvatarStyle, avatar_initials, resolve_avatar_style,
};
pub use avatar_builder::Avatar;
pub use avatar_group::{AVATAR_POPUP_Z_INDEX, AvatarDetailPopup, AvatarGroup, AvatarGroupCount};
pub use skeleton::{
    ResolvedSkeletonStyle, Skeleton, SkeletonShape, SkeletonStyle, resolve_skeleton_style,
};
