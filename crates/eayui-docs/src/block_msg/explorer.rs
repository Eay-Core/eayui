//! Typed messages for the `explorer` blocks family.

/// Typed messages for this blocks family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs, clippy::enum_variant_names)]
pub enum ExplorerBlockMsg {
    BlocksAnAdd,
    BlocksAnClear,
    BlocksAnCopySql,
    BlocksAnCycleOpBase(usize),
    BlocksAnRemoveBase(usize),
    BlocksAnToggleBase(usize),
    BlocksAnToggleComb,
    BlocksAuthGenPw,
    BlocksAuthModeBase(usize),
    BlocksAuthOauth,
    BlocksAuthPhoneCountry,
    BlocksAuthRemember,
    BlocksAuthShowPw,
    BlocksAuthSubmit,
    BlocksBookConfirm,
    BlocksBookDayBase(usize),
    BlocksBookNextMonth,
    BlocksBookPrevMonth,
    BlocksBookSlotBase(usize),
    BlocksCatToggleBase(usize),
    BlocksChatAttach,
    BlocksChatNew,
    BlocksChatPromptBase(usize),
    BlocksChatThreadBase(usize),
    BlocksChkCcyBase(usize),
    BlocksChkQuickBase(usize),
    BlocksChkSignClear,
    BlocksChkSignSample,
    BlocksChkSubmit,
    BlocksClearSearch,
    BlocksCodeBase(usize),
    BlocksCopyBase(usize),
    BlocksDashCollapse,
    BlocksDashFilterBase(usize),
    BlocksDashNavBase(usize),
    BlocksDashQuickCreate,
    BlocksDashRangeBase(usize),
    BlocksFaqBase(usize),
    BlocksIdeCopy,
    BlocksIdeRun,
    BlocksIdeTabBase(usize),
    BlocksInboxArchiveBase(usize),
    BlocksInboxDeleteBase(usize),
    BlocksInboxRefresh,
    BlocksInboxReset,
    BlocksInboxTabBase(usize),
    BlocksInstallCopy,
    BlocksInstallTabBase(usize),
    BlocksKanbanAdd,
    BlocksKanbanLeftBase(usize),
    BlocksKanbanRightBase(usize),
    BlocksMediaFilterBase(usize),
    BlocksMediaLikeBase(usize),
    BlocksMotionModeBase(usize),
    BlocksNext,
    BlocksOnboardDotBase(usize),
    BlocksOnboardFab,
    BlocksOnboardNext,
    BlocksOnboardPrev,
    BlocksOnboardTagRmBase(usize),
    BlocksOnboardTagSugBase(usize),
    BlocksOpenPlayground,
    BlocksOpsCellBase(usize),
    BlocksOpsGanttAdvance,
    BlocksOpsGanttSelBase(usize),
    BlocksOpsViewBase(usize),
    BlocksPrev,
    BlocksPricingBilling,
    BlocksPricingTierBase(usize),
    BlocksPrioDownBase(usize),
    BlocksPrioExpBase(usize),
    BlocksPrioRailBase(usize),
    BlocksPrioRailExt,
    BlocksPrioUpBase(usize),
    BlocksResetPreview,
    BlocksRevApprove,
    BlocksRevCopyJson,
    BlocksRevCopyPatch,
    BlocksRevDiffSplit,
    BlocksRevDiffUnified,
    BlocksRevFileBase(usize),
    BlocksRevJsonCollapse,
    BlocksRevJsonExpand,
    BlocksRevJsonToggleBase(usize),
    BlocksRevRequestChanges,
    BlocksS07Collapse,
    BlocksS07ItemBase(usize),
    BlocksS07TogglePlayground,
    BlocksSelectBase(usize),
    BlocksSetAccentBase(usize),
    BlocksSetAlertBase(usize),
    BlocksSetBackendBase(usize),
    BlocksSetSave,
    BlocksSetTabBase(usize),
    BlocksSetVim,
    BlocksSetVsync,
    BlocksShowAll,
    BlocksShowCatBase(usize),
    BlocksStudioAspectBase(usize),
    BlocksStudioPlay,
    BlocksStudioSplitBase(usize),
    BlocksToggleFullscreen,
    BlocksToggleSidebar,
    BlocksToggleSwitcher,
    BlocksViewportBase(usize),
    BlocksWfNodeBase(usize),
    BlocksWfTraceToggle,
    BlocksWfZoomIn,
    BlocksWfZoomOut,
}

impl ExplorerBlockMsg {
    pub(crate) fn action_id(self) -> u64 {
        match self {
            Self::BlocksAnAdd => crate::blocks::state::ACT_BLOCKS_AN_ADD,
            Self::BlocksAnClear => crate::blocks::state::ACT_BLOCKS_AN_CLEAR,
            Self::BlocksAnCopySql => crate::blocks::state::ACT_BLOCKS_AN_COPY_SQL,
            Self::BlocksAnCycleOpBase(i) => {
                crate::blocks::state::ACT_BLOCKS_AN_CYCLE_OP_BASE + i as u64
            }
            Self::BlocksAnRemoveBase(i) => {
                crate::blocks::state::ACT_BLOCKS_AN_REMOVE_BASE + i as u64
            }
            Self::BlocksAnToggleBase(i) => {
                crate::blocks::state::ACT_BLOCKS_AN_TOGGLE_BASE + i as u64
            }
            Self::BlocksAnToggleComb => crate::blocks::state::ACT_BLOCKS_AN_TOGGLE_COMB,
            Self::BlocksAuthGenPw => crate::blocks::state::ACT_BLOCKS_AUTH_GEN_PW,
            Self::BlocksAuthModeBase(i) => {
                crate::blocks::state::ACT_BLOCKS_AUTH_MODE_BASE + i as u64
            }
            Self::BlocksAuthOauth => crate::blocks::state::ACT_BLOCKS_AUTH_OAUTH,
            Self::BlocksAuthPhoneCountry => crate::blocks::state::ACT_BLOCKS_AUTH_PHONE_COUNTRY,
            Self::BlocksAuthRemember => crate::blocks::state::ACT_BLOCKS_AUTH_REMEMBER,
            Self::BlocksAuthShowPw => crate::blocks::state::ACT_BLOCKS_AUTH_SHOW_PW,
            Self::BlocksAuthSubmit => crate::blocks::state::ACT_BLOCKS_AUTH_SUBMIT,
            Self::BlocksBookConfirm => crate::blocks::state::ACT_BLOCKS_BOOK_CONFIRM,
            Self::BlocksBookDayBase(i) => crate::blocks::state::ACT_BLOCKS_BOOK_DAY_BASE + i as u64,
            Self::BlocksBookNextMonth => crate::blocks::state::ACT_BLOCKS_BOOK_NEXT_MONTH,
            Self::BlocksBookPrevMonth => crate::blocks::state::ACT_BLOCKS_BOOK_PREV_MONTH,
            Self::BlocksBookSlotBase(i) => {
                crate::blocks::state::ACT_BLOCKS_BOOK_SLOT_BASE + i as u64
            }
            Self::BlocksCatToggleBase(i) => {
                crate::blocks::state::ACT_BLOCKS_CAT_TOGGLE_BASE + i as u64
            }
            Self::BlocksChatAttach => crate::blocks::state::ACT_BLOCKS_CHAT_ATTACH,
            Self::BlocksChatNew => crate::blocks::state::ACT_BLOCKS_CHAT_NEW,
            Self::BlocksChatPromptBase(i) => {
                crate::blocks::state::ACT_BLOCKS_CHAT_PROMPT_BASE + i as u64
            }
            Self::BlocksChatThreadBase(i) => {
                crate::blocks::state::ACT_BLOCKS_CHAT_THREAD_BASE + i as u64
            }
            Self::BlocksChkCcyBase(i) => crate::blocks::state::ACT_BLOCKS_CHK_CCY_BASE + i as u64,
            Self::BlocksChkQuickBase(i) => {
                crate::blocks::state::ACT_BLOCKS_CHK_QUICK_BASE + i as u64
            }
            Self::BlocksChkSignClear => crate::blocks::state::ACT_BLOCKS_CHK_SIGN_CLEAR,
            Self::BlocksChkSignSample => crate::blocks::state::ACT_BLOCKS_CHK_SIGN_SAMPLE,
            Self::BlocksChkSubmit => crate::blocks::state::ACT_BLOCKS_CHK_SUBMIT,
            Self::BlocksClearSearch => crate::blocks::state::ACT_BLOCKS_CLEAR_SEARCH,
            Self::BlocksCodeBase(i) => crate::blocks::state::ACT_BLOCKS_CODE_BASE + i as u64,
            Self::BlocksCopyBase(i) => crate::blocks::state::ACT_BLOCKS_COPY_BASE + i as u64,
            Self::BlocksDashCollapse => crate::blocks::state::ACT_BLOCKS_DASH_COLLAPSE,
            Self::BlocksDashFilterBase(i) => {
                crate::blocks::state::ACT_BLOCKS_DASH_FILTER_BASE + i as u64
            }
            Self::BlocksDashNavBase(i) => crate::blocks::state::ACT_BLOCKS_DASH_NAV_BASE + i as u64,
            Self::BlocksDashQuickCreate => crate::blocks::state::ACT_BLOCKS_DASH_QUICK_CREATE,
            Self::BlocksDashRangeBase(i) => {
                crate::blocks::state::ACT_BLOCKS_DASH_RANGE_BASE + i as u64
            }
            Self::BlocksFaqBase(i) => crate::blocks::state::ACT_BLOCKS_FAQ_BASE + i as u64,
            Self::BlocksIdeCopy => crate::blocks::state::ACT_BLOCKS_IDE_COPY,
            Self::BlocksIdeRun => crate::blocks::state::ACT_BLOCKS_IDE_RUN,
            Self::BlocksIdeTabBase(i) => crate::blocks::state::ACT_BLOCKS_IDE_TAB_BASE + i as u64,
            Self::BlocksInboxArchiveBase(i) => {
                crate::blocks::state::ACT_BLOCKS_INBOX_ARCHIVE_BASE + i as u64
            }
            Self::BlocksInboxDeleteBase(i) => {
                crate::blocks::state::ACT_BLOCKS_INBOX_DELETE_BASE + i as u64
            }
            Self::BlocksInboxRefresh => crate::blocks::state::ACT_BLOCKS_INBOX_REFRESH,
            Self::BlocksInboxReset => crate::blocks::state::ACT_BLOCKS_INBOX_RESET,
            Self::BlocksInboxTabBase(i) => {
                crate::blocks::state::ACT_BLOCKS_INBOX_TAB_BASE + i as u64
            }
            Self::BlocksInstallCopy => crate::blocks::state::ACT_BLOCKS_INSTALL_COPY,
            Self::BlocksInstallTabBase(i) => {
                crate::blocks::state::ACT_BLOCKS_INSTALL_TAB_BASE + i as u64
            }
            Self::BlocksKanbanAdd => crate::blocks::state::ACT_BLOCKS_KANBAN_ADD,
            Self::BlocksKanbanLeftBase(i) => {
                crate::blocks::state::ACT_BLOCKS_KANBAN_LEFT_BASE + i as u64
            }
            Self::BlocksKanbanRightBase(i) => {
                crate::blocks::state::ACT_BLOCKS_KANBAN_RIGHT_BASE + i as u64
            }
            Self::BlocksMediaFilterBase(i) => {
                crate::blocks::state::ACT_BLOCKS_MEDIA_FILTER_BASE + i as u64
            }
            Self::BlocksMediaLikeBase(i) => {
                crate::blocks::state::ACT_BLOCKS_MEDIA_LIKE_BASE + i as u64
            }
            Self::BlocksMotionModeBase(i) => {
                crate::blocks::state::ACT_BLOCKS_MOTION_MODE_BASE + i as u64
            }
            Self::BlocksNext => crate::blocks::state::ACT_BLOCKS_NEXT,
            Self::BlocksOnboardDotBase(i) => {
                crate::blocks::state::ACT_BLOCKS_ONBOARD_DOT_BASE + i as u64
            }
            Self::BlocksOnboardFab => crate::blocks::state::ACT_BLOCKS_ONBOARD_FAB,
            Self::BlocksOnboardNext => crate::blocks::state::ACT_BLOCKS_ONBOARD_NEXT,
            Self::BlocksOnboardPrev => crate::blocks::state::ACT_BLOCKS_ONBOARD_PREV,
            Self::BlocksOnboardTagRmBase(i) => {
                crate::blocks::state::ACT_BLOCKS_ONBOARD_TAG_RM_BASE + i as u64
            }
            Self::BlocksOnboardTagSugBase(i) => {
                crate::blocks::state::ACT_BLOCKS_ONBOARD_TAG_SUG_BASE + i as u64
            }
            Self::BlocksOpenPlayground => crate::blocks::state::ACT_BLOCKS_OPEN_PLAYGROUND,
            Self::BlocksOpsCellBase(i) => crate::blocks::state::ACT_BLOCKS_OPS_CELL_BASE + i as u64,
            Self::BlocksOpsGanttAdvance => crate::blocks::state::ACT_BLOCKS_OPS_GANTT_ADVANCE,
            Self::BlocksOpsGanttSelBase(i) => {
                crate::blocks::state::ACT_BLOCKS_OPS_GANTT_SEL_BASE + i as u64
            }
            Self::BlocksOpsViewBase(i) => crate::blocks::state::ACT_BLOCKS_OPS_VIEW_BASE + i as u64,
            Self::BlocksPrev => crate::blocks::state::ACT_BLOCKS_PREV,
            Self::BlocksPricingBilling => crate::blocks::state::ACT_BLOCKS_PRICING_BILLING,
            Self::BlocksPricingTierBase(i) => {
                crate::blocks::state::ACT_BLOCKS_PRICING_TIER_BASE + i as u64
            }
            Self::BlocksPrioDownBase(i) => {
                crate::blocks::state::ACT_BLOCKS_PRIO_DOWN_BASE + i as u64
            }
            Self::BlocksPrioExpBase(i) => crate::blocks::state::ACT_BLOCKS_PRIO_EXP_BASE + i as u64,
            Self::BlocksPrioRailBase(i) => {
                crate::blocks::state::ACT_BLOCKS_PRIO_RAIL_BASE + i as u64
            }
            Self::BlocksPrioRailExt => crate::blocks::state::ACT_BLOCKS_PRIO_RAIL_EXT,
            Self::BlocksPrioUpBase(i) => crate::blocks::state::ACT_BLOCKS_PRIO_UP_BASE + i as u64,
            Self::BlocksResetPreview => crate::blocks::state::ACT_BLOCKS_RESET_PREVIEW,
            Self::BlocksRevApprove => crate::blocks::state::ACT_BLOCKS_REV_APPROVE,
            Self::BlocksRevCopyJson => crate::blocks::state::ACT_BLOCKS_REV_COPY_JSON,
            Self::BlocksRevCopyPatch => crate::blocks::state::ACT_BLOCKS_REV_COPY_PATCH,
            Self::BlocksRevDiffSplit => crate::blocks::state::ACT_BLOCKS_REV_DIFF_SPLIT,
            Self::BlocksRevDiffUnified => crate::blocks::state::ACT_BLOCKS_REV_DIFF_UNIFIED,
            Self::BlocksRevFileBase(i) => crate::blocks::state::ACT_BLOCKS_REV_FILE_BASE + i as u64,
            Self::BlocksRevJsonCollapse => crate::blocks::state::ACT_BLOCKS_REV_JSON_COLLAPSE,
            Self::BlocksRevJsonExpand => crate::blocks::state::ACT_BLOCKS_REV_JSON_EXPAND,
            Self::BlocksRevJsonToggleBase(i) => {
                crate::blocks::state::ACT_BLOCKS_REV_JSON_TOGGLE_BASE + i as u64
            }
            Self::BlocksRevRequestChanges => crate::blocks::state::ACT_BLOCKS_REV_REQUEST_CHANGES,
            Self::BlocksS07Collapse => crate::blocks::state::ACT_BLOCKS_S07_COLLAPSE,
            Self::BlocksS07ItemBase(i) => crate::blocks::state::ACT_BLOCKS_S07_ITEM_BASE + i as u64,
            Self::BlocksS07TogglePlayground => {
                crate::blocks::state::ACT_BLOCKS_S07_TOGGLE_PLAYGROUND
            }
            Self::BlocksSelectBase(i) => crate::blocks::state::ACT_BLOCKS_SELECT_BASE + i as u64,
            Self::BlocksSetAccentBase(i) => {
                crate::blocks::state::ACT_BLOCKS_SET_ACCENT_BASE + i as u64
            }
            Self::BlocksSetAlertBase(i) => {
                crate::blocks::state::ACT_BLOCKS_SET_ALERT_BASE + i as u64
            }
            Self::BlocksSetBackendBase(i) => {
                crate::blocks::state::ACT_BLOCKS_SET_BACKEND_BASE + i as u64
            }
            Self::BlocksSetSave => crate::blocks::state::ACT_BLOCKS_SET_SAVE,
            Self::BlocksSetTabBase(i) => crate::blocks::state::ACT_BLOCKS_SET_TAB_BASE + i as u64,
            Self::BlocksSetVim => crate::blocks::state::ACT_BLOCKS_SET_VIM,
            Self::BlocksSetVsync => crate::blocks::state::ACT_BLOCKS_SET_VSYNC,
            Self::BlocksShowAll => crate::blocks::state::ACT_BLOCKS_SHOW_ALL,
            Self::BlocksShowCatBase(i) => crate::blocks::state::ACT_BLOCKS_SHOW_CAT_BASE + i as u64,
            Self::BlocksStudioAspectBase(i) => {
                crate::blocks::state::ACT_BLOCKS_STUDIO_ASPECT_BASE + i as u64
            }
            Self::BlocksStudioPlay => crate::blocks::state::ACT_BLOCKS_STUDIO_PLAY,
            Self::BlocksStudioSplitBase(i) => {
                crate::blocks::state::ACT_BLOCKS_STUDIO_SPLIT_BASE + i as u64
            }
            Self::BlocksToggleFullscreen => crate::blocks::state::ACT_BLOCKS_TOGGLE_FULLSCREEN,
            Self::BlocksToggleSidebar => crate::blocks::state::ACT_BLOCKS_TOGGLE_SIDEBAR,
            Self::BlocksToggleSwitcher => crate::blocks::state::ACT_BLOCKS_TOGGLE_SWITCHER,
            Self::BlocksViewportBase(i) => {
                crate::blocks::state::ACT_BLOCKS_VIEWPORT_BASE + i as u64
            }
            Self::BlocksWfNodeBase(i) => crate::blocks::state::ACT_BLOCKS_WF_NODE_BASE + i as u64,
            Self::BlocksWfTraceToggle => crate::blocks::state::ACT_BLOCKS_WF_TRACE_TOGGLE,
            Self::BlocksWfZoomIn => crate::blocks::state::ACT_BLOCKS_WF_ZOOM_IN,
            Self::BlocksWfZoomOut => crate::blocks::state::ACT_BLOCKS_WF_ZOOM_OUT,
        }
    }
}
