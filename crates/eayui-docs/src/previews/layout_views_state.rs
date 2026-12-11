use eayui_components::{PageAxis, StackAlignment, WrapAlignment};
use eayui_core::{ActionId, ScrollId};

/// Base action ID for switching `ListView` hero preview mode (`0=Standard`, `1=Separated`, `2=Builder`, `3=Horizontal`).
pub const ACT_LV_LIST_MODE_BASE: ActionId = 7100;
/// Toggle reverse item order in `ListView` preview.
pub const ACT_LV_LIST_REVERSE: ActionId = 7104;
/// Toggle `GridView::count` vs `GridView::extent` delegate in `GridView` preview.
pub const ACT_LV_GRID_DELEGATE: ActionId = 7105;
/// Base action ID for `GridView` column count selector (`2`, `3`, `4` columns).
pub const ACT_LV_GRID_COLS_BASE: ActionId = 7106;
/// Base action ID for `Wrap` alignment selector (`Start`, `Center`, `End`, `SpaceBetween`).
pub const ACT_LV_WRAP_ALIGN_BASE: ActionId = 7110;
/// Base action ID for `Stack` badge corner selector (`TopLeft`, `TopRight`, `BottomLeft`, `BottomRight`).
pub const ACT_LV_STACK_POS_BASE: ActionId = 7115;
/// Step `PageView` hero preview backward.
pub const ACT_LV_PAGE_PREV: ActionId = 7120;
/// Step `PageView` hero preview forward.
pub const ACT_LV_PAGE_NEXT: ActionId = 7121;
/// Base action ID for `PageView` hero dot clicks (`0..4`).
pub const ACT_LV_PAGE_DOT_BASE: ActionId = 7122;
/// Toggle Horizontal vs Vertical axis on `PageView` hero preview.
pub const ACT_LV_PAGE_AXIS_TOGGLE: ActionId = 7127;
/// Toggle `viewport_fraction` (`1.0` full vs `0.84` peek) on `PageView` hero preview.
pub const ACT_LV_PAGE_PEEK_TOGGLE: ActionId = 7128;
/// Step vertical `PageView` example backward.
pub const ACT_LV_PAGE_VERT_PREV: ActionId = 7129;
/// Step vertical `PageView` example forward.
pub const ACT_LV_PAGE_VERT_NEXT: ActionId = 7130;
/// Base action ID for `MasonryGrid` column count selector (`2`, `3`, `4` columns).
pub const ACT_LV_MASONRY_COLS_BASE: ActionId = 7132;

/// Persistent scroll IDs for `Layout & Views` live previews & examples.
pub const SCROLL_LV_LIST_HERO: ScrollId = 9201;
/// Persistent scroll ID for `ListView::builder` virtualized demo.
pub const SCROLL_LV_LIST_BUILDER: ScrollId = 9202;
/// Persistent scroll ID for `ListView::separated` example.
pub const SCROLL_LV_LIST_EX_SEP: ScrollId = 9203;
/// Persistent scroll ID for `GridView` hero preview.
pub const SCROLL_LV_GRID_HERO: ScrollId = 9204;
/// Persistent scroll ID for `GridView::extent` example.
pub const SCROLL_LV_GRID_EX: ScrollId = 9205;
/// Persistent scroll ID for scrollable `MasonryGrid` example.
pub const SCROLL_LV_MASONRY_EX: ScrollId = 9206;

/// Interactive preview state for the 6 Flutter-inspired `Layout & Views` components.
#[derive(Debug, Clone)]
pub struct LayoutViewsDemoState {
    /// Active `ListView` mode (`0=Standard`, `1=Separated`, `2=Builder 5k`, `3=Horizontal`).
    pub list_mode: usize,
    /// Whether `ListView` items render in reverse order.
    pub list_reverse: bool,
    /// Whether `GridView` preview uses responsive `MaxCrossAxisExtent` instead of `FixedCount`.
    pub grid_use_extent: bool,
    /// Fixed column count for `GridView::count` (`2`, `3`, or `4`).
    pub grid_columns: usize,
    /// Active main-axis alignment for `Wrap` preview.
    pub wrap_align: WrapAlignment,
    /// Active corner anchor for the badge overlay in `Stack` preview.
    pub stack_badge_pos: StackAlignment,
    /// Current 0-based page index for the main `PageView` preview.
    pub page_current: usize,
    /// Active axis for the main `PageView` preview.
    pub page_axis: PageAxis,
    /// Whether the main `PageView` peeks adjacent pages (`0.84` vs `1.0`).
    pub page_peek: bool,
    /// Current 0-based page index for the vertical `PageView` example.
    pub page_vert_current: usize,
    /// Column count for `MasonryGrid` preview (`2`, `3`, or `4`).
    pub masonry_cols: usize,
}

impl Default for LayoutViewsDemoState {
    fn default() -> Self {
        Self {
            list_mode: 1,
            list_reverse: false,
            grid_use_extent: false,
            grid_columns: 3,
            wrap_align: WrapAlignment::Start,
            stack_badge_pos: StackAlignment::TopRight,
            page_current: 0,
            page_axis: PageAxis::Horizontal,
            page_peek: false,
            page_vert_current: 0,
            masonry_cols: 3,
        }
    }
}
