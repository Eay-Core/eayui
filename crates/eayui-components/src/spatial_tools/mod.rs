//! Interactive GPU spatial and productivity widgets:
//! - [`FlowEditor`] — node-graph and workflow pipeline editor with GPU edge connectors
//! - [`GanttBoard`] — interactive project timeline and schedule planner
//! - [`Spreadsheet`] — editable cell grid with pure-Rust formula engine (`SUM`, `AVG`, `MIN`, `MAX`, `COUNT`)
//! - [`SignaturePad`] — GPU freehand vector drawing and signature capture canvas

mod flow_editor;
mod formula;
mod gantt_board;
mod signature_pad;
mod spreadsheet;

pub use flow_editor::{
    FLOW_GRID_STEP, FlowEdge, FlowEdgeAnim, FlowEdgeCurve, FlowEditor, FlowEditorStyle, FlowNode,
    FlowNodeMove, FlowNodeTone, FlowNodeVariant, ResolvedFlowEditorStyle, flow_node_move,
    hit_test_flow_node, resolve_flow_editor_style,
};
pub use formula::{col_index_to_label, evaluate_formula, parse_cell_ref};
pub use gantt_board::{
    GANTT_RESIZE_OFFSET, GanttBoard, GanttBoardStyle, GanttDragKind, GanttEdit, GanttTask,
    GanttTaskTone, GanttZoom, ResolvedGanttBoardStyle, gantt_edit, resolve_gantt_board_style,
};
pub use signature_pad::{
    ResolvedSignaturePadStyle, SignaturePad, SignaturePadStyle, SignatureStroke,
    resolve_signature_pad_style, sample_signature_strokes,
};
pub use spreadsheet::{
    ResolvedSpreadsheetStyle, Spreadsheet, SpreadsheetStyle, resolve_spreadsheet_style,
};
