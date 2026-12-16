use eayui_components::{DismissDirection, RefreshState, SliverAppBarMode};
use eayui_core::{ActionId, ScrollId};

/// Vertical pointer drag action for `ReorderableListView` hero preview.
pub const ACT_SG_REORDER_DRAG: ActionId = 7150;
/// Base action ID for stepping a `ReorderableListView` item upward (`+0..5`).
pub const ACT_SG_REORDER_UP_BASE: ActionId = 7151;
/// Base action ID for stepping a `ReorderableListView` item downward (`+0..5`).
pub const ACT_SG_REORDER_DOWN_BASE: ActionId = 7156;
/// Reset `ReorderableListView` back to default order.
pub const ACT_SG_REORDER_RESET: ActionId = 7161;
/// Toggle 6-dot drag handles in `ReorderableListView` preview.
pub const ACT_SG_REORDER_HANDLES: ActionId = 7162;

/// Base action ID for switching `SliverAppBarMode` (`0=Pinned`, `1=Floating`, `2=Stretch`).
pub const ACT_SG_SLIVER_MODE_BASE: ActionId = 7164;
/// Base action ID for `SliverAppBar` scroll preview snap (`0=Live`, `1=0%`, `2=50%`, `3=100%`).
pub const ACT_SG_SLIVER_SNAP_BASE: ActionId = 7167;
/// Toggle tinted accent banner wash in `SliverAppBar` preview.
pub const ACT_SG_SLIVER_BANNER: ActionId = 7171;

/// Base action ID for horizontal drag on each of the 4 `Dismissible` rows (`+0..4`).
pub const ACT_SG_DISMISS_DRAG_BASE: ActionId = 7172;
/// Base action ID for quick-archive button on each `Dismissible` row (`+0..4`).
pub const ACT_SG_DISMISS_ARCHIVE_BASE: ActionId = 7176;
/// Base action ID for quick-delete button on each `Dismissible` row (`+0..4`).
pub const ACT_SG_DISMISS_DELETE_BASE: ActionId = 7180;
/// Restore all dismissed items in `Dismissible` preview.
pub const ACT_SG_DISMISS_RESTORE: ActionId = 7184;
/// Base action ID for switching `DismissDirection` (`0=Horizontal`, `1=StartToEnd`, `2=EndToStart`).
pub const ACT_SG_DISMISS_DIR_BASE: ActionId = 7185;

/// Trigger `RefreshState::Refreshing` in `RefreshIndicator` preview.
pub const ACT_SG_REFRESH_TRIGGER: ActionId = 7188;
/// Mark refresh as `RefreshState::Done` and bump sync count.
pub const ACT_SG_REFRESH_FINISH: ActionId = 7189;
/// Collapse `RefreshIndicator` back to `RefreshState::Idle`.
pub const ACT_SG_REFRESH_IDLE: ActionId = 7190;
/// Vertical pull-down drag action for `RefreshIndicator` preview.
pub const ACT_SG_REFRESH_PULL_DRAG: ActionId = 7191;
/// Reset `RefreshIndicator` feed counter and state.
pub const ACT_SG_REFRESH_RESET: ActionId = 7192;

/// Base action for jumping the `VirtualList` preview to a preset row (`+0..3`).
pub const ACT_SG_VIRTUAL_JUMP_BASE: ActionId = 7193;
/// Clears the `VirtualList` preview selection.
pub const ACT_SG_VIRTUAL_CLEAR: ActionId = 7196;
/// Base action for selecting row `i` of the 1,000,000-row `VirtualList` preview.
pub const ACT_SG_VIRTUAL_ROW_BASE: ActionId = 0x5649_0000_0000;
/// Rows in the `VirtualList` preview.
pub const VIRTUAL_PREVIEW_ROWS: usize = 1_000_000;
/// Jump presets of the `VirtualList` preview.
pub const VIRTUAL_JUMPS: [usize; 3] = [0, 500_000, 999_999];

/// Persistent scroll ID for `ReorderableListView` hero preview.
pub const SCROLL_SG_REORDER_HERO: ScrollId = 9220;
/// Persistent scroll ID for `SliverAppBar` hero preview.
pub const SCROLL_SG_SLIVER_HERO: ScrollId = 9221;
/// Persistent scroll ID for `SliverAppBar` floating example.
pub const SCROLL_SG_SLIVER_EX1: ScrollId = 9222;
/// Persistent scroll ID for `SliverAppBar` stretch example.
pub const SCROLL_SG_SLIVER_EX2: ScrollId = 9223;
/// Persistent scroll ID for `RefreshIndicator` hero preview.
pub const SCROLL_SG_REFRESH_HERO: ScrollId = 9224;
/// Persistent scroll ID for `RefreshIndicator` example.
pub const SCROLL_SG_REFRESH_EX: ScrollId = 9225;

/// Interactive preview state for the 4 Flutter scroll & gesture primitives.
#[derive(Debug, Clone)]
pub struct ScrollGesturesDemoState {
    /// Current item order for the 5-row `ReorderableListView` preview.
    pub reorder_order: [usize; 5],
    /// Logical item ID actively being dragged vertically.
    pub reorder_drag_id: Option<usize>,
    /// Visual row index highlighted while dragging.
    pub reorder_drag_visual: Option<usize>,
    /// Whether leading 6-dot handles are shown in `ReorderableListView`.
    pub reorder_show_handles: bool,
    /// Active `SliverAppBarMode` in the hero preview.
    pub sliver_mode: SliverAppBarMode,
    /// Scroll override selector (`0=Live Wheel`, `1=Expanded`, `2=Half`, `3=Collapsed`).
    pub sliver_snap_idx: usize,
    /// Whether the tinted accent header wash is active in `SliverAppBar`.
    pub sliver_banner: bool,
    /// Allowed swipe direction for `Dismissible` preview.
    pub dismiss_dir: DismissDirection,
    /// Live horizontal swipe offsets (`-1.0..=1.0`) for each of the 4 rows.
    pub dismiss_offsets: [f32; 4],
    /// Starting `ratio_x` captured when a horizontal swipe drag begins.
    pub dismiss_drag_start_rx: f32,
    /// Which row (`0..4`) is currently being dragged horizontally.
    pub dismiss_drag_row: Option<usize>,
    /// Dismissal state per row (`Some(StartToEnd)` = Archived, `Some(EndToStart)` = Deleted).
    pub dismiss_removed: [Option<DismissDirection>; 4],
    /// Status banner message describing the latest swipe action.
    pub dismiss_last_event: String,
    /// Current lifecycle phase of `RefreshIndicator` hero preview.
    pub refresh_state: RefreshState,
    /// Completed refresh sync counter displayed in the feed header.
    pub refresh_count: u32,
    /// Current drag pull progress (`0.0..=1.0`) while dragging down.
    pub refresh_pull_progress: f32,
    /// Selected row of the `VirtualList` preview.
    pub virtual_selected: Option<usize>,
    /// Row the `VirtualList` preview should scroll into view on the next frame.
    pub virtual_jump: std::cell::Cell<Option<usize>>,
}

impl Default for ScrollGesturesDemoState {
    fn default() -> Self {
        Self {
            reorder_order: [0, 1, 2, 3, 4],
            reorder_drag_id: None,
            reorder_drag_visual: None,
            reorder_show_handles: true,
            sliver_mode: SliverAppBarMode::Pinned,
            sliver_snap_idx: 0,
            sliver_banner: true,
            dismiss_dir: DismissDirection::Horizontal,
            dismiss_offsets: [0.0; 4],
            dismiss_drag_start_rx: 0.5,
            dismiss_drag_row: None,
            dismiss_removed: [None; 4],
            dismiss_last_event: "Drag any row left to delete or right to archive.".to_string(),
            refresh_state: RefreshState::Idle,
            refresh_count: 1,
            refresh_pull_progress: 0.0,
            virtual_selected: None,
            virtual_jump: std::cell::Cell::new(None),
        }
    }
}
