//! Pro productivity & workspace components (`SegmentedControl`, `DockPanel`,
//! `MarkdownEditor`, `DateRangePicker`, and `KanbanBoard`).

mod kanban;
mod markdown_date;
mod segmented_split;

pub use kanban::{KanbanBoard, KanbanCard, KanbanColumn, KanbanPriority};
pub use markdown_date::{
    DateRangePicker, DateRangePreset, MarkdownEditor, MarkdownEditorMode, format_date_range,
};
pub use segmented_split::{
    DockPane, DockPanel, DockRegion, SegmentOption, SegmentedControl, SegmentedSize,
};
