//! Shared explorer state, scalable collision-free `ActionId` bands, and interactive state
//! for `/blocks`.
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
//! - `30_000..30_999` — `blocks/sidebar/*` category actions
//! - `31_000+`        — Reserved 1,000-ID bands per future category folder

use eayui_components::{CodeDiffMode, QueryCombinator, QueryOperator};
use eayui_core::{ActionId, ScrollId};

/// Scroll viewport ID for `media-feed-01` SliverAppBar.
pub const SCROLL_BLK_MEDIA_FEED: ScrollId = 9240;
/// Scroll viewport ID for `inbox-01` RefreshIndicator.
pub const SCROLL_BLK_INBOX: ScrollId = 9241;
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

/// `dashboard-01`: sidebar item click (`0..7`).
pub const ACT_BLOCKS_DASH_NAV_BASE: ActionId = 5070;
/// `dashboard-01`: toggle collapsible sidebar.
pub const ACT_BLOCKS_DASH_COLLAPSE: ActionId = 5078;
/// `dashboard-01`: chart time range (`0=3m, 1=30d, 2=7d`).
pub const ACT_BLOCKS_DASH_RANGE_BASE: ActionId = 5080;
/// `dashboard-01`: table status filter (`0=All, 1=Done, 2=In Process`).
pub const ACT_BLOCKS_DASH_FILTER_BASE: ActionId = 5084;
/// `dashboard-01`: Quick Create button click.
pub const ACT_BLOCKS_DASH_QUICK_CREATE: ActionId = 5088;

/// `sidebar-07`: toggle icon rail collapse.
pub const ACT_BLOCKS_S07_COLLAPSE: ActionId = 5090;
/// `sidebar-07`: toggle Playground children.
pub const ACT_BLOCKS_S07_TOGGLE_PLAYGROUND: ActionId = 5091;
/// `sidebar-07`: select any nav item (`0..8`).
pub const ACT_BLOCKS_S07_ITEM_BASE: ActionId = 5092;

/// `login-04`: switch auth mode (`0=Sign In, 1=Sign Up, 2=2FA`).
pub const ACT_BLOCKS_AUTH_MODE_BASE: ActionId = 5110;
/// `login-04`: toggle remember device checkbox.
pub const ACT_BLOCKS_AUTH_REMEMBER: ActionId = 5114;
/// `login-04`: toggle password visibility.
pub const ACT_BLOCKS_AUTH_SHOW_PW: ActionId = 5115;
/// `login-04`: submit form / verify OTP.
pub const ACT_BLOCKS_AUTH_SUBMIT: ActionId = 5116;
/// `login-04`: OAuth sign-in action.
pub const ACT_BLOCKS_AUTH_OAUTH: ActionId = 5117;
/// `login-04`: generate strong password in `PasswordInput`.
pub const ACT_BLOCKS_AUTH_GEN_PW: ActionId = 5118;
/// `login-04`: cycle phone country dial code in `PhoneInput`.
pub const ACT_BLOCKS_AUTH_PHONE_COUNTRY: ActionId = 5119;

/// `settings-01`: select settings tab (`0..4`).
pub const ACT_BLOCKS_SET_TAB_BASE: ActionId = 5120;
/// `settings-01`: toggle Hardware VSync switch.
pub const ACT_BLOCKS_SET_VSYNC: ActionId = 5125;
/// `settings-01`: select GPU backend (`0..3`).
pub const ACT_BLOCKS_SET_BACKEND_BASE: ActionId = 5126;
/// `settings-01`: toggle Vim keybindings.
pub const ACT_BLOCKS_SET_VIM: ActionId = 5130;
/// `settings-01`: toggle notification switches (`0..3`).
pub const ACT_BLOCKS_SET_ALERT_BASE: ActionId = 5131;
/// `settings-01`: save settings preferences.
pub const ACT_BLOCKS_SET_SAVE: ActionId = 5135;
/// `settings-01`: pick workspace accent colour preset (`0..4`).
pub const ACT_BLOCKS_SET_ACCENT_BASE: ActionId = 5136;

/// `chat-01`: select conversation thread (`0..3`).
pub const ACT_BLOCKS_CHAT_THREAD_BASE: ActionId = 5140;
/// `chat-01`: toggle/remove composer attachment.
pub const ACT_BLOCKS_CHAT_ATTACH: ActionId = 5144;
/// `chat-01`: send quick prompt chip (`0..3`).
pub const ACT_BLOCKS_CHAT_PROMPT_BASE: ActionId = 5145;
/// `chat-01`: create/reset new chat thread.
pub const ACT_BLOCKS_CHAT_NEW: ActionId = 5149;

/// `kanban-01`: move task left (`5160..5175`).
pub const ACT_BLOCKS_KANBAN_LEFT_BASE: ActionId = 5160;
/// `kanban-01`: move task right (`5180..5195`).
pub const ACT_BLOCKS_KANBAN_RIGHT_BASE: ActionId = 5180;
/// `kanban-01`: add a new sprint task card.
pub const ACT_BLOCKS_KANBAN_ADD: ActionId = 5198;

/// `pricing-01`: toggle Monthly vs Annual billing.
pub const ACT_BLOCKS_PRICING_BILLING: ActionId = 5200;
/// `pricing-01`: select pricing tier (`0..3`).
pub const ACT_BLOCKS_PRICING_TIER_BASE: ActionId = 5201;

/// `booking-01`: navigate calendar prev/next month.
pub const ACT_BLOCKS_BOOK_PREV_MONTH: ActionId = 5210;
/// `booking-01`: navigate calendar next month.
pub const ACT_BLOCKS_BOOK_NEXT_MONTH: ActionId = 5211;
/// `booking-01`: select day (`1..=31`, `5212..5245`).
pub const ACT_BLOCKS_BOOK_DAY_BASE: ActionId = 5212;
/// `booking-01`: select time slot (`0..5`, `5250..5255`).
pub const ACT_BLOCKS_BOOK_SLOT_BASE: ActionId = 5250;
/// `booking-01`: confirm or reset booking.
pub const ACT_BLOCKS_BOOK_CONFIRM: ActionId = 5256;

/// `media-feed-01`: filter pills (`0..4`).
pub const ACT_BLOCKS_MEDIA_FILTER_BASE: ActionId = 5400;
/// `media-feed-01`: bookmark toggle on card (`0..6`).
pub const ACT_BLOCKS_MEDIA_LIKE_BASE: ActionId = 5405;

/// `inbox-01`: bottom nav tab (`0..4`).
pub const ACT_BLOCKS_INBOX_TAB_BASE: ActionId = 5412;
/// `inbox-01`: pull/click refresh trigger.
pub const ACT_BLOCKS_INBOX_REFRESH: ActionId = 5416;
/// `inbox-01`: archive row (`0..4`).
pub const ACT_BLOCKS_INBOX_ARCHIVE_BASE: ActionId = 5418;
/// `inbox-01`: delete row (`0..4`).
pub const ACT_BLOCKS_INBOX_DELETE_BASE: ActionId = 5422;
/// `inbox-01`: restore all inbox rows.
pub const ACT_BLOCKS_INBOX_RESET: ActionId = 5426;

/// `onboarding-01`: previous/next/dot page navigation.
pub const ACT_BLOCKS_ONBOARD_PREV: ActionId = 5428;
pub const ACT_BLOCKS_ONBOARD_NEXT: ActionId = 5429;
pub const ACT_BLOCKS_ONBOARD_DOT_BASE: ActionId = 5430;
/// `onboarding-01`: remove/add tag pills & FAB toggle.
pub const ACT_BLOCKS_ONBOARD_TAG_RM_BASE: ActionId = 5434;
pub const ACT_BLOCKS_ONBOARD_TAG_SUG_BASE: ActionId = 5442;
pub const ACT_BLOCKS_ONBOARD_FAB: ActionId = 5446;

/// `priority-01`: navigation rail + reorderable sprint queue + expansion tiles.
pub const ACT_BLOCKS_PRIO_RAIL_BASE: ActionId = 5448;
pub const ACT_BLOCKS_PRIO_RAIL_EXT: ActionId = 5451;
pub const ACT_BLOCKS_PRIO_UP_BASE: ActionId = 5452;
pub const ACT_BLOCKS_PRIO_DOWN_BASE: ActionId = 5456;
pub const ACT_BLOCKS_PRIO_EXP_BASE: ActionId = 5460;

/// `ide-01`: Developer IDE & API Inspector (`5470..5479`).
pub const ACT_BLOCKS_IDE_TAB_BASE: ActionId = 5470;
pub const ACT_BLOCKS_IDE_RUN: ActionId = 5474;
pub const ACT_BLOCKS_IDE_COPY: ActionId = 5475;

/// `workflow-01`: AI Agent Pipeline & Trace Studio (`5480..5489`).
pub const ACT_BLOCKS_WF_NODE_BASE: ActionId = 5480;
pub const ACT_BLOCKS_WF_TRACE_TOGGLE: ActionId = 5485;
pub const ACT_BLOCKS_WF_ZOOM_OUT: ActionId = 5486;
pub const ACT_BLOCKS_WF_ZOOM_IN: ActionId = 5487;

/// `studio-01`: Media & Post-Production Studio (`5490..5499`).
pub const ACT_BLOCKS_STUDIO_PLAY: ActionId = 5490;
pub const ACT_BLOCKS_STUDIO_SPLIT_BASE: ActionId = 5491;
pub const ACT_BLOCKS_STUDIO_ASPECT_BASE: ActionId = 5495;

/// `checkout-01`: Multi-Currency Checkout & Contract Sign-Off (`5500..5511`).
pub const ACT_BLOCKS_CHK_CCY_BASE: ActionId = 5500;
pub const ACT_BLOCKS_CHK_QUICK_BASE: ActionId = 5504;
pub const ACT_BLOCKS_CHK_SIGN_SAMPLE: ActionId = 5508;
pub const ACT_BLOCKS_CHK_SIGN_CLEAR: ActionId = 5509;
pub const ACT_BLOCKS_CHK_SUBMIT: ActionId = 5510;

/// `data-ops-01`: Data Ops, Spreadsheet & Release Gantt (`5512..5539`).
pub const ACT_BLOCKS_OPS_VIEW_BASE: ActionId = 5512;
pub const ACT_BLOCKS_OPS_CELL_BASE: ActionId = 5516;
pub const ACT_BLOCKS_OPS_GANTT_SEL_BASE: ActionId = 5532;
pub const ACT_BLOCKS_OPS_GANTT_ADVANCE: ActionId = 5538;

/// `analytics-01`: Revenue & Query Console (`19_000..19_039`).
pub const ACT_BLOCKS_AN_TOGGLE_COMB: ActionId = 19_000;
pub const ACT_BLOCKS_AN_ADD: ActionId = 19_001;
pub const ACT_BLOCKS_AN_CLEAR: ActionId = 19_002;
pub const ACT_BLOCKS_AN_COPY_SQL: ActionId = 19_003;
pub const ACT_BLOCKS_AN_TOGGLE_BASE: ActionId = 19_004; // +0..8
pub const ACT_BLOCKS_AN_CYCLE_OP_BASE: ActionId = 19_014; // +0..8
pub const ACT_BLOCKS_AN_REMOVE_BASE: ActionId = 19_024; // +0..8

/// `review-01`: PR Code Review & AST Inspector (`19_040..19_070`).
pub const ACT_BLOCKS_REV_FILE_BASE: ActionId = 19_040; // +0..3
pub const ACT_BLOCKS_REV_DIFF_UNIFIED: ActionId = 19_044;
pub const ACT_BLOCKS_REV_DIFF_SPLIT: ActionId = 19_045;
pub const ACT_BLOCKS_REV_COPY_PATCH: ActionId = 19_046;
pub const ACT_BLOCKS_REV_JSON_EXPAND: ActionId = 19_047;
pub const ACT_BLOCKS_REV_JSON_COLLAPSE: ActionId = 19_048;
pub const ACT_BLOCKS_REV_COPY_JSON: ActionId = 19_049;
pub const ACT_BLOCKS_REV_APPROVE: ActionId = 19_050;
pub const ACT_BLOCKS_REV_REQUEST_CHANGES: ActionId = 19_051;
pub const ACT_BLOCKS_REV_JSON_TOGGLE_BASE: ActionId = 19_054; // +0..16

/// Single task item in the interactive Kanban board block.
#[derive(Debug, Clone)]
pub(crate) struct KanbanTask {
    pub title: &'static str,
    pub tag: &'static str,
    pub assignee: &'static str,
    /// `0` = Backlog, `1` = In Progress, `2` = Done.
    pub col: u8,
    pub progress: f32,
}

/// Interactive state for all composable UI blocks on `/blocks`.
#[derive(Debug, Clone)]
pub(crate) struct BlocksState {
    pub active_category: usize,
    pub selected_block: Option<usize>,
    pub filter_category: Option<super::catalog::BlockCategory>,
    pub sidebar_open: bool,
    pub switcher_open: bool,
    pub sidebar_query: String,
    pub cats_open: [bool; 64],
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

    pub dash_nav: usize,
    pub dash_sidebar_collapsed: bool,
    pub dash_range: usize,
    pub dash_status_filter: usize,
    pub dash_quick_created: u32,

    pub side07_collapsed: bool,
    pub side07_playground_open: bool,
    pub side07_active_item: usize,

    pub auth_mode: usize,
    pub auth_remember: bool,
    pub auth_show_pw: bool,
    pub auth_pw: String,
    pub auth_phone_country: usize,
    pub auth_submitted: Option<&'static str>,

    pub settings_tab: usize,
    pub settings_vsync: bool,
    pub settings_backend: usize,
    pub settings_accent_idx: usize,
    pub settings_vim_mode: bool,
    pub settings_alerts: [bool; 3],
    pub settings_saved_count: u32,

    pub chat_thread: usize,
    pub chat_has_attachment: bool,
    pub chat_replies: Vec<(usize, &'static str, &'static str)>,

    pub kanban_tasks: Vec<KanbanTask>,
    pub kanban_next_seed: usize,

    pub pricing_annual: bool,
    pub pricing_selected_tier: usize,

    pub booking_year: i32,
    pub booking_month: u32,
    pub booking_day: u32,
    pub booking_slot: usize,
    pub booking_confirmed: bool,

    pub media_filter: usize,
    pub media_saved: [bool; 6],

    pub inbox_tab: usize,
    pub inbox_refresh_stage: u8,
    pub inbox_status: [u8; 4],

    pub onboard_step: usize,
    pub onboard_tags: Vec<String>,
    pub onboard_fab_open: bool,

    pub prio_rail_sel: usize,
    pub prio_rail_ext: bool,
    pub prio_order: [usize; 4],
    pub prio_expanded: [bool; 4],

    pub ide_tab: usize,
    pub ide_runs: u32,
    pub ide_copied: bool,

    pub wf_selected_node: usize,
    pub wf_trace_open: bool,
    pub wf_zoom: f32,

    pub studio_playing: bool,
    pub studio_split: f32,
    pub studio_aspect: usize,

    pub chk_ccy_idx: usize,
    pub chk_amount: String,
    pub chk_signed: bool,
    pub chk_submitted: bool,

    pub ops_view: usize,
    pub ops_cell_row: usize,
    pub ops_cell_col: usize,
    pub ops_gantt_sel: usize,
    pub ops_gantt_progress: [f32; 5],

    pub an_combinator: QueryCombinator,
    pub an_rules: Vec<(String, QueryOperator, String, bool)>,
    pub an_add_cursor: usize,
    pub an_copied_sql: bool,

    pub rev_file: usize,
    pub rev_diff_mode: CodeDiffMode,
    pub rev_json_mask: u64,
    pub rev_approval: u8,
    pub rev_copied_patch: bool,
    pub rev_copied_json: bool,

    /// Interactive state for `blocks/sidebar/variants/*`.
    pub sv: super::sidebar::SidebarVariantsState,
    /// Interactive state for `blocks/sidebar/icon_rails/*`.
    pub ir: super::sidebar::IconRailsState,
    /// Interactive state for `blocks/sidebar/folds_trees/*`.
    pub ft: super::sidebar::FoldsTreesState,
    /// Interactive state for `blocks/sidebar/headers_sections/*`.
    pub hs: super::sidebar::HeadersSectionsState,
    /// Interactive state for the showcase packs (`blocks/showcase/*`).
    pub sc: super::showcase::ShowcaseState,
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
        match index {
            1 => {
                self.side07_collapsed = false;
                self.side07_playground_open = true;
                self.side07_active_item = 0;
            }
            22..=26 => self.sv = super::sidebar::SidebarVariantsState::default(),
            27..=29 => self.ir = super::sidebar::IconRailsState::default(),
            30..=62 => self.sc.reset_slot(index),
            63..=66 => self.ft = super::sidebar::FoldsTreesState::default(),
            67..=70 => self.hs = super::sidebar::HeadersSectionsState::default(),
            _ => {}
        }
    }
}

impl Default for BlocksState {
    fn default() -> Self {
        let mut cats_open = [false; 64];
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

            dash_nav: 0,
            dash_sidebar_collapsed: false,
            dash_range: 0,
            dash_status_filter: 0,
            dash_quick_created: 0,

            side07_collapsed: false,
            side07_playground_open: true,
            side07_active_item: 0,

            auth_mode: 0,
            auth_remember: true,
            auth_show_pw: false,
            auth_pw: "Wgpu#120fps!Rust".to_string(),
            auth_phone_country: 0,
            auth_submitted: None,

            settings_tab: 0,
            settings_vsync: true,
            settings_backend: 2,
            settings_accent_idx: 0,
            settings_vim_mode: false,
            settings_alerts: [true, true, false],
            settings_saved_count: 0,

            chat_thread: 0,
            chat_has_attachment: true,
            chat_replies: Vec::new(),

            kanban_tasks: vec![
                KanbanTask {
                    title: "Subpixel glyph atlas caching",
                    tag: "Core",
                    assignee: "Ada Lovelace",
                    col: 0,
                    progress: 0.25,
                },
                KanbanTask {
                    title: "Chart hover crosshair polish",
                    tag: "Charts",
                    assignee: "Alan Turing",
                    col: 0,
                    progress: 0.15,
                },
                KanbanTask {
                    title: "Soft SDF drop-shadow pass",
                    tag: "Shader",
                    assignee: "Grace Hopper",
                    col: 1,
                    progress: 0.68,
                },
                KanbanTask {
                    title: "Spring viewport reflow transitions",
                    tag: "Motion",
                    assignee: "Margaret Hamilton",
                    col: 1,
                    progress: 0.82,
                },
                KanbanTask {
                    title: "82 Pure Rust GPU components",
                    tag: "Shipped",
                    assignee: "Linus Torvalds",
                    col: 2,
                    progress: 1.0,
                },
            ],
            kanban_next_seed: 0,

            pricing_annual: true,
            pricing_selected_tier: 1,

            booking_year: 2026,
            booking_month: 12,
            booking_day: 14,
            booking_slot: 1,
            booking_confirmed: false,

            media_filter: 0,
            media_saved: [true, false, true, false, false, true],

            inbox_tab: 0,
            inbox_refresh_stage: 0,
            inbox_status: [0, 0, 0, 0],

            onboard_step: 0,
            onboard_tags: vec!["rust".to_string(), "wgpu".to_string()],
            onboard_fab_open: false,

            prio_rail_sel: 0,
            prio_rail_ext: false,
            prio_order: [0, 1, 2, 3],
            prio_expanded: [true, false, false, false],

            ide_tab: 0,
            ide_runs: 1,
            ide_copied: false,

            wf_selected_node: 1,
            wf_trace_open: true,
            wf_zoom: 1.0,

            studio_playing: false,
            studio_split: 0.5,
            studio_aspect: 0,

            chk_ccy_idx: 0,
            chk_amount: "199.00".to_string(),
            chk_signed: true,
            chk_submitted: false,

            ops_view: 0,
            ops_cell_row: 1,
            ops_cell_col: 1,
            ops_gantt_sel: 1,
            ops_gantt_progress: [1.0, 0.72, 0.45, 0.2, 0.0],

            an_combinator: QueryCombinator::All,
            an_rules: vec![
                (
                    "plan".into(),
                    QueryOperator::Equals,
                    "enterprise".into(),
                    true,
                ),
                (
                    "mrr".into(),
                    QueryOperator::GreaterThan,
                    "4000".into(),
                    true,
                ),
            ],
            an_add_cursor: 0,
            an_copied_sql: false,

            rev_file: 0,
            rev_diff_mode: CodeDiffMode::Split,
            rev_json_mask: u64::MAX,
            rev_approval: 0,
            rev_copied_patch: false,
            rev_copied_json: false,

            sv: super::sidebar::SidebarVariantsState::default(),
            ir: super::sidebar::IconRailsState::default(),
            ft: super::sidebar::FoldsTreesState::default(),
            hs: super::sidebar::HeadersSectionsState::default(),
            sc: super::showcase::ShowcaseState::default(),
        }
    }
}
