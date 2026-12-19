//! Pro productivity & workspace components (`SegmentedControl`, `DockPanel`,
//! `MarkdownEditor`, `DateRangePicker`, and `KanbanBoard`).

mod date_range_picker;
mod dock_panel;
mod dock_panel_parts;
mod kanban;
mod markdown_editor;
mod markdown_editor_panes;
mod segmented_split;

pub use date_range_picker::{DateRangePicker, DateRangePreset, format_date_range};
pub use dock_panel::{DockPane, DockPanel, DockRegion};
pub use kanban::{KanbanBoard, KanbanCard, KanbanColumn, KanbanPriority};
pub use markdown_editor::{MarkdownEditor, MarkdownEditorMode, MarkdownEditorVariant};
pub use segmented_split::{SegmentOption, SegmentedControl, SegmentedSize, segmented_thumb};
