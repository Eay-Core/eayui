//! Shared explorer state and scalable collision-free `ActionId` bands for `/blocks`.
//!
//! ## ActionId Allocation Map
//! - `20_000..20_999` — `ACT_BLOCKS_SELECT_BASE` (up to 1,000 blocks)
//! - `21_000..21_999` — `ACT_BLOCKS_CODE_BASE` (up to 1,000 blocks)
//! - `22_000..22_999` — `ACT_BLOCKS_COPY_BASE` (up to 1,000 blocks)
//! - `23_000..25_999` — `ACT_BLOCKS_VIEWPORT_BASE` (`block_idx * 3 + mode`, up to 1,000 blocks)
//! - `26_000..26_099` — Explorer chrome controls (sidebar, fullscreen, install, FAQ, prev/next)
//! - `26_100..26_199` — `ACT_BLOCKS_CAT_TOGGLE_BASE` (up to 100 categories)
//! - `26_200..26_299` — `ACT_BLOCKS_SHOW_CAT_BASE` (up to 100 categories)
//! - `26_300..26_499` — `ACT_BLOCKS_SUBGROUP_TOGGLE_BASE` (up to 200 subgroups)
//!
//! What a block itself needs is kept in the arena, see `blocks/navbar/mod.rs`.

use eayui_core::{ActionId, ScrollId};

/// Scroll viewport ID for the fullscreen `/blocks` preview lightbox modal.
pub const SCROLL_BLK_FULLSCREEN: ScrollId = 9245;

/// Maximum per-block action slots reserved in the shared explorer bands (`1_000` blocks).
pub const MAX_BLOCK_SLOTS: u64 = 1_000;

/// Category filter tabs on `/blocks` (`0..11`).
pub const ACT_BLOCKS_CAT_BASE: ActionId = 5000;

/// Select a single block by its stable `index` (`20_000..20_999`).
pub const ACT_BLOCKS_SELECT_BASE: ActionId = 20_000;
/// Toggle `Preview` vs `Code` on block `index` (`21_000..21_999`).
pub const ACT_BLOCKS_CODE_BASE: ActionId = 21_000;
/// Copy Rust snippet for block `index` (`22_000..22_999`).
pub const ACT_BLOCKS_COPY_BASE: ActionId = 22_000;
/// Set viewport mode (`block_idx * 3 + mode`, `0=Desktop, 1=Tablet, 2=Mobile`, `23_000..25_999`).
pub const ACT_BLOCKS_VIEWPORT_BASE: ActionId = 23_000;

/// Toggle the collapsible `/blocks` left explorer sidebar (`26_000`).
pub const ACT_BLOCKS_TOGGLE_SIDEBAR: ActionId = 26_000;
/// Switch `/blocks` to the "All blocks" overview grid (`26_001`).
pub const ACT_BLOCKS_SHOW_ALL: ActionId = 26_001;
/// Clear the `/blocks` sidebar search query (`26_002`).
pub const ACT_BLOCKS_CLEAR_SEARCH: ActionId = 26_002;
/// Step to the previous block in catalog order (`26_003`).
pub const ACT_BLOCKS_PREV: ActionId = 26_003;
/// Step to the next block in catalog order (`26_004`).
pub const ACT_BLOCKS_NEXT: ActionId = 26_004;
/// Toggle full-width preview expansion on the active block (`26_005`).
pub const ACT_BLOCKS_TOGGLE_FULLSCREEN: ActionId = 26_005;
/// Reset viewport and interactive state for the active block (`26_006`).
pub const ACT_BLOCKS_RESET_PREVIEW: ActionId = 26_006;
/// Switch Installation card tabs (`0 = Cargo, 1 = AI Prompt, 2 = Manual`, `26_010..26_013`).
pub const ACT_BLOCKS_INSTALL_TAB_BASE: ActionId = 26_010;
/// Copy the active Installation card command/prompt/snippet (`26_014`).
pub const ACT_BLOCKS_INSTALL_COPY: ActionId = 26_014;
/// Toggle an FAQ accordion item (`0..4`, `26_016..26_020`).
pub const ACT_BLOCKS_FAQ_BASE: ActionId = 26_016;
/// Toggle the top `Blocks` / `Components` explorer switcher dropdown (`26_022`).
pub const ACT_BLOCKS_TOGGLE_SWITCHER: ActionId = 26_022;
/// Open the active block's primary widget directly in the live Props Playground (`26_024`).
pub const ACT_BLOCKS_OPEN_PLAYGROUND: ActionId = 26_024;
/// Set global preview motion mode (`0 = 1×, 1 = 0.25× Slow-Mo, 2 = Reduced Motion`, `26_026..26_028`).
pub const ACT_BLOCKS_MOTION_MODE_BASE: ActionId = 26_026;

/// Toggle expand/collapse of a sidebar block category (`26_100..26_199`).
pub const ACT_BLOCKS_CAT_TOGGLE_BASE: ActionId = 26_100;
/// Open the "All <category> blocks" filtered overview grid (`26_200..26_299`).
pub const ACT_BLOCKS_SHOW_CAT_BASE: ActionId = 26_200;

/// Interactive state for all composable UI blocks on `/blocks`.
#[derive(Debug, Clone)]
pub(crate) struct BlocksState {
    pub active_category: usize,
    pub selected_block: Option<usize>,
    pub filter_category: Option<super::catalog::BlockCategory>,
    pub sidebar_open: bool,
    pub switcher_open: bool,
    pub sidebar_query: String,
    pub cats_open: [bool; super::catalog::BlockCategory::ALL.len()],
    pub install_tab: usize,
    pub install_copied: bool,
    pub faq_open: u8,
    pub fullscreen_preview: bool,
    /// Set while a gallery card draws a block: only the block, without its frame.
    pub miniature: std::cell::Cell<bool>,
    /// Global animation inspection mode (`0 = 1×, 1 = 0.25× Slow-Mo, 2 = Off / Reduced Motion`).
    pub motion_mode: u8,
    show_code: Vec<bool>,
    viewport_mode: Vec<u8>,
    pub copied_block: Option<usize>,

    /// The block whose arena state is forgotten before it is drawn again.
    pub reset: std::cell::Cell<Option<usize>>,
}

impl BlocksState {
    /// Returns `true` when block `index` is currently showing its Rust code pane.
    #[must_use]
    pub(crate) fn is_showing_code(&self, index: usize) -> bool {
        self.show_code.get(index).copied().unwrap_or(false)
    }

    /// Toggles `Preview` vs `Code` for block `index`, growing storage automatically.
    pub(crate) fn toggle_show_code(&mut self, index: usize) {
        if index >= self.show_code.len() {
            self.show_code.resize(index + 1, false);
        }
        self.show_code[index] = !self.show_code[index];
    }

    /// Returns the active viewport preset for block `index` (`0=Desktop, 1=Tablet, 2=Mobile`).
    #[must_use]
    pub(crate) fn viewport_mode_for(&self, index: usize) -> u8 {
        self.viewport_mode.get(index).copied().unwrap_or(0)
    }

    /// Sets viewport preset `mode` for block `index` and switches back to `Preview`.
    pub(crate) fn set_viewport_mode(&mut self, index: usize, mode: u8) {
        if index >= self.viewport_mode.len() {
            self.viewport_mode.resize(index + 1, 0);
        }
        if index >= self.show_code.len() {
            self.show_code.resize(index + 1, false);
        }
        self.viewport_mode[index] = mode;
        self.show_code[index] = false;
    }

    /// Resets block `index` viewport, code toggle, and interactive state back to defaults.
    pub(crate) fn reset_block_view(&mut self, index: usize) {
        if let Some(m) = self.viewport_mode.get_mut(index) {
            *m = 0;
        }
        if let Some(c) = self.show_code.get_mut(index) {
            *c = false;
        }
        self.reset.set(Some(index));
    }
}

impl Default for BlocksState {
    fn default() -> Self {
        let mut cats_open = [false; super::catalog::BlockCategory::ALL.len()];
        cats_open[super::catalog::BlockCategory::Sidebar.index()] = true;
        Self {
            active_category: 0,
            selected_block: None,
            filter_category: None,
            sidebar_open: true,
            switcher_open: false,
            sidebar_query: String::new(),
            cats_open,
            install_tab: 0,
            install_copied: false,
            faq_open: 1,
            fullscreen_preview: false,
            miniature: std::cell::Cell::new(false),
            motion_mode: 0,
            show_code: Vec::new(),
            viewport_mode: Vec::new(),
            copied_block: None,
            reset: Default::default(),
        }
    }
}
