//! Interactive preview state and action IDs for the 5 `app_chrome` components:
//! `ExpansionTile`, `BottomNavigationBar`, `FloatingActionButton`, `NavigationRail`, and `TagInput`.

use eayui_components::{BottomNavStyle, FabSize, FabTone};
use eayui_core::ActionId;

/// Base action ID for toggling `ExpansionTile` demo rows (3 slots: `7200..7203`).
pub const ACT_AC_EXP_TOGGLE_BASE: ActionId = 7200;
/// Expand all `ExpansionTile` demo rows.
pub const ACT_AC_EXP_EXPAND_ALL: ActionId = 7204;
/// Collapse all `ExpansionTile` demo rows.
pub const ACT_AC_EXP_COLLAPSE_ALL: ActionId = 7205;

/// Base action ID for selecting `BottomNavigationBar` tabs (4 slots: `7206..7210`).
pub const ACT_AC_BNAV_SELECT_BASE: ActionId = 7206;
/// Base action ID for switching `BottomNavStyle` (3 slots: `7210..7213`).
pub const ACT_AC_BNAV_STYLE_BASE: ActionId = 7210;
/// Toggle text labels in `BottomNavigationBar`.
pub const ACT_AC_BNAV_LABELS: ActionId = 7213;

/// Primary click / Speed Dial toggle for `FloatingActionButton`.
pub const ACT_AC_FAB_CLICK: ActionId = 7214;
/// Base action ID for Speed Dial mini items (3 slots: `7215..7218`).
pub const ACT_AC_FAB_DIAL_BASE: ActionId = 7215;
/// Base action ID for `FabSize` toggles (4 slots: `7218..7222`).
pub const ACT_AC_FAB_SIZE_BASE: ActionId = 7218;
/// Base action ID for `FabTone` toggles (3 slots: `7222..7225`).
pub const ACT_AC_FAB_TONE_BASE: ActionId = 7222;

/// Base action ID for selecting `NavigationRail` destinations (4 slots: `7225..7229`).
pub const ACT_AC_RAIL_SELECT_BASE: ActionId = 7225;
/// Toggle compact / extended mode on `NavigationRail`.
pub const ACT_AC_RAIL_EXTENDED: ActionId = 7229;

/// Focus the interactive `TagInput` text box.
pub const ACT_AC_TAG_FOCUS: ActionId = 7230;
/// Base action ID for removing a tag chip by index (12 slots: `7231..7243`).
pub const ACT_AC_TAG_REMOVE_BASE: ActionId = 7231;
/// Base action ID for clicking a quick-add tag suggestion (4 slots: `7243..7247`).
pub const ACT_AC_TAG_SUG_BASE: ActionId = 7243;
/// Reset `TagInput` tags to defaults.
pub const ACT_AC_TAG_RESET: ActionId = 7247;

/// Quick-add suggestion pool for the interactive `TagInput` demo.
pub const TAG_INPUT_SUGGESTIONS: [&str; 4] = ["taffy", "sdf", "cosmic-text", "zero-webview"];

/// Interactive preview state for the 5 `app_chrome` primitives.
pub struct AppChromeDemoState {
    /// Open flags for the 3 `ExpansionTile` demo items.
    pub exp_open: [bool; 3],
    /// Active tab index in `BottomNavigationBar`.
    pub bnav_active: usize,
    /// Visual style of `BottomNavigationBar`.
    pub bnav_style: BottomNavStyle,
    /// Whether text labels are visible in `BottomNavigationBar`.
    pub bnav_show_labels: bool,
    /// Whether the `FloatingActionButton` Speed Dial stack is open.
    pub fab_dial_open: bool,
    /// Active size preset for `FloatingActionButton`.
    pub fab_size: FabSize,
    /// Active tone preset for `FloatingActionButton`.
    pub fab_tone: FabTone,
    /// Status message from the last `FloatingActionButton` or Speed Dial action.
    pub fab_last_action: &'static str,
    /// Active destination index in `NavigationRail`.
    pub rail_selected: usize,
    /// Whether `NavigationRail` is expanded to desktop label mode.
    pub rail_extended: bool,
    /// Current tags inside the interactive `TagInput` demo.
    pub tag_items: Vec<String>,
    /// Live keyboard typing buffer inside `TagInput`.
    pub tag_draft: String,
    /// Whether `TagInput` currently owns keyboard focus.
    pub tag_focused: bool,
}

impl Default for AppChromeDemoState {
    fn default() -> Self {
        Self {
            exp_open: [true, false, false],
            bnav_active: 0,
            bnav_style: BottomNavStyle::Fixed,
            bnav_show_labels: true,
            fab_dial_open: true,
            fab_size: FabSize::Regular,
            fab_tone: FabTone::Accent,
            fab_last_action: "Click the FAB to toggle Speed Dial actions",
            rail_selected: 0,
            rail_extended: false,
            tag_items: vec!["rust".to_string(), "wgpu".to_string(), "wasm".to_string()],
            tag_draft: String::new(),
            tag_focused: false,
        }
    }
}
