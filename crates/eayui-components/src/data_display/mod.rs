//! Data and display components: [`Avatar`], [`AvatarGroup`], [`AvatarDetailPopup`],
//! [`Skeleton`], [`DescriptionList`], and [`DataTable`].

mod avatar;
mod avatar_builder;
mod avatar_group;
mod description_list;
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
pub use description_list::{
    DESCRIPTION_MAX_COLUMNS, DescriptionItem, DescriptionList, DescriptionListStyle,
    DescriptionValue, ResolvedDescriptionListStyle, resolve_description_list_style,
};
pub use skeleton::{
    ResolvedSkeletonStyle, Skeleton, SkeletonShape, SkeletonStyle, resolve_skeleton_style,
};
