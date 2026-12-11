//! Action IDs and interactive demo state for `/docs/components/input-group`
//! and `/docs/components/item` (`5600..5740`).

use eayui_core::ActionId;

/// Focus interactive `InputGroup` slot `0..=5` (`5600..5606`).
pub const ACT_IG_FOCUS_BASE: ActionId = 5600;
/// Toggle the hero prompt composer mode dropdown (`Auto / Agent / Manual`).
pub const ACT_IG_MODE_TOGGLE: ActionId = 5610;
/// Select prompt mode `0..=2` (`5611..5614`).
pub const ACT_IG_MODE_OPT_BASE: ActionId = 5611;
/// Submit the hero prompt composer.
pub const ACT_IG_SEND_PROMPT: ActionId = 5615;
/// Toggle copy feedback in the `Button` example.
pub const ACT_IG_COPY_TOGGLE: ActionId = 5616;
/// Toggle favorite star in the `Button` example.
pub const ACT_IG_STAR_TOGGLE: ActionId = 5617;
/// Toggle the `Dropdown` example menu inside `InputGroup`.
pub const ACT_IG_DD_TOGGLE: ActionId = 5618;
/// Select option `0..=2` in the `Dropdown` example (`5620..5623`).
pub const ACT_IG_DD_OPT_BASE: ActionId = 5620;
/// Trigger "Run" inside the `Textarea` code-block example.
pub const ACT_IG_CODE_RUN: ActionId = 5625;
/// Copy snippet inside the `Textarea` code-block example.
pub const ACT_IG_CODE_COPY: ActionId = 5626;
/// Toggle expanded auto-resize height in the `Custom Input` example.
pub const ACT_IG_CUSTOM_EXPAND: ActionId = 5627;

/// Click the action button on the basic `Item` hero demo.
pub const ACT_ITEM_BASIC_ACTION: ActionId = 5660;
/// Click the verified profile link item in the `Item` hero demo.
pub const ACT_ITEM_VERIFIED_CLICK: ActionId = 5661;
/// Toggle the security alert action in the `Icon` example.
pub const ACT_ITEM_SECURITY_TOGGLE: ActionId = 5662;
/// Toggle invite status for avatar items `0..=2` (`5664..5667`).
pub const ACT_ITEM_INVITE_BASE: ActionId = 5664;
/// Play/select a track row `0..=2` in the `Image` example (`5670..5673`).
pub const ACT_ITEM_TRACK_BASE: ActionId = 5670;
/// Click link items `0..=2` in the `Link` example (`5675..5678`).
pub const ACT_ITEM_LINK_BASE: ActionId = 5675;
/// Toggle the `Item` inside `Dropdown` menu example.
pub const ACT_ITEM_DD_TOGGLE: ActionId = 5680;
/// Select user `0..=2` inside the `Item` Dropdown example (`5681..5684`).
pub const ACT_ITEM_DD_OPT_BASE: ActionId = 5681;

/// Interactive state for the `InputGroup` and `Item` documentation pages.
#[derive(Debug, Clone)]
pub struct InputGroupItemDemoState {
    /// Live search query for the `InputGroup` hero search field.
    pub ig_search: String,
    /// Live domain string for the `InputGroup` URL example.
    pub ig_url: String,
    /// Live prompt text for the AI composer `InputGroup`.
    pub ig_prompt: String,
    /// Active AI mode index (`0=Auto`, `1=Agent`, `2=Manual`).
    pub ig_mode_idx: usize,
    /// Whether the hero AI mode dropdown is open.
    pub ig_mode_open: bool,
    /// Count of sent prompts in the hero AI composer.
    pub ig_send_count: u32,
    /// Copy confirmation toggle in the `Button` example.
    pub ig_copied: bool,
    /// Starred toggle in the `Button` example.
    pub ig_starred: bool,
    /// Whether the `Dropdown` addon menu is open.
    pub ig_dropdown_open: bool,
    /// Active filter choice in the `Dropdown` addon menu.
    pub ig_dropdown_choice: &'static str,
    /// Editable code snippet in the `Textarea` example.
    pub ig_code_text: String,
    /// Feedback flag after pressing Run in the `Textarea` example.
    pub ig_code_ran: bool,
    /// Feedback flag after pressing Copy in the `Textarea` example.
    pub ig_code_copied: bool,
    /// Expanded toggle for the `Custom Input` autogrow textarea example.
    pub ig_custom_expanded: bool,
    /// Editable note in the `Custom Input` example.
    pub ig_custom_note: String,
    /// Editable query in the `RTL` example.
    pub ig_rtl_query: String,
    /// Currently focused `InputGroup` demo slot (`0..=5`).
    pub ig_focused_slot: Option<u8>,
    /// Click counter on the hero `Item` action button.
    pub item_basic_clicks: u32,
    /// Toggle feedback on the hero verified profile `Item`.
    pub item_verified_clicked: bool,
    /// Toggle feedback on the Security Alert `Item`.
    pub item_security_enabled: bool,
    /// Invited flags for the 3 team members in `Avatar` / `Group` examples.
    pub item_avatar_invited: [bool; 3],
    /// Currently active music track index (`0..3`) in the `Image` example.
    pub item_active_track: usize,
    /// Last clicked link title in the `Link` example.
    pub item_last_link: &'static str,
    /// Whether the `Item` Dropdown example menu is open.
    pub item_dropdown_open: bool,
    /// Active selected person index (`0..3`) in the `Item` Dropdown example.
    pub item_dropdown_selected: usize,
}

impl Default for InputGroupItemDemoState {
    fn default() -> Self {
        Self {
            ig_search: String::new(),
            ig_url: "example.com".to_string(),
            ig_prompt: String::new(),
            ig_mode_idx: 0,
            ig_mode_open: false,
            ig_send_count: 0,
            ig_copied: false,
            ig_starred: true,
            ig_dropdown_open: false,
            ig_dropdown_choice: "Search In...",
            ig_code_text: "console.log('hello eayui');".to_string(),
            ig_code_ran: false,
            ig_code_copied: false,
            ig_custom_expanded: false,
            ig_custom_note: "Pure Rust GPU autogrow textarea with block-end submit.".to_string(),
            ig_rtl_query: String::new(),
            ig_focused_slot: None,
            item_basic_clicks: 0,
            item_verified_clicked: false,
            item_security_enabled: false,
            item_avatar_invited: [false, true, false],
            item_active_track: 0,
            item_last_link: "",
            item_dropdown_open: false,
            item_dropdown_selected: 0,
        }
    }
}
