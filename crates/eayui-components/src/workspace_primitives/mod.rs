//! Workspace, developer, and productivity components: [`Sheet`], [`CodeBlock`],
//! [`TreeView`], [`Steps`], [`Timeline`], [`Rating`], [`ColorPicker`], and [`Meter`].

mod code_block;
mod code_diff;
mod code_editor;
mod code_editor_buffer;
mod code_editor_buffer_nav;
mod code_editor_chrome;
mod code_highlight;
mod code_surface;
mod color_picker;
mod meter;
mod rating;
mod sheet;
mod steps;
#[cfg(test)]
mod tests;
mod timeline;
mod timeline_parts;
mod tree_view;

pub use code_block::{CodeBlock, CodeBlockStyle, ResolvedCodeBlockStyle, resolve_code_block_style};
pub use code_diff::{
    CodeDiff, CodeDiffKind, CodeDiffLine, CodeDiffMode, compute_line_diff, format_unified_patch,
};
pub use code_editor::{
    CodeDiagnostic, CodeEditor, CodeEditorStyle, CodeEditorTab, ResolvedCodeEditorStyle,
    resolve_code_editor_style,
};
pub use code_editor_buffer::CodeEditorBuffer;
pub use code_highlight::{
    CodeSpan, CodeTokenKind, code_line_accessible, highlight_code, highlight_single_line,
    render_code_line_nodes, syntax_token_color,
};
pub use code_surface::syntax_runs;
pub use color_picker::{
    ColorPicker, ColorPickerStyle, ColorSwatch, ResolvedColorPickerStyle, format_rgba_hex,
    resolve_color_picker_style,
};
pub use meter::{
    Meter, MeterStyle, MeterTone, ResolvedMeterStyle, resolve_meter_style, resolve_meter_tone,
};
pub use rating::{Rating, RatingStyle, ResolvedRatingStyle, resolve_rating_style};
pub use sheet::{
    ResolvedSheetStyle, SHEET_DEFAULT_HEIGHT, SHEET_DEFAULT_WIDTH, SHEET_Z_INDEX, Sheet, SheetSide,
    SheetStyle, resolve_sheet_style,
};
pub use steps::{
    ResolvedStepsStyle, StepItem, StepStatus, Steps, StepsOrientation, StepsStyle,
    resolve_steps_style,
};
pub use timeline::{
    ResolvedTimelineStyle, Timeline, TimelineItem, TimelineMarker, TimelineOrientation,
    TimelineRailStyle, TimelineStatus, TimelineStyle, resolve_timeline_style,
};
pub use tree_view::{
    ResolvedTreeViewStyle, TreeCheckState, TreeNode, TreeView, TreeViewStyle,
    resolve_tree_view_style,
};
