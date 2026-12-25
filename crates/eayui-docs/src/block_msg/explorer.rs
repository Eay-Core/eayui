//! Typed messages for the `explorer` blocks family.

/// Typed messages for this blocks family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs, clippy::enum_variant_names)]
pub enum ExplorerBlockMsg {
    BlocksCatToggleBase(usize),
    BlocksClearSearch,
    BlocksCodeBase(usize),
    BlocksCopyBase(usize),
    BlocksFaqBase(usize),
    BlocksInstallCopy,
    BlocksInstallTabBase(usize),
    BlocksMotionModeBase(usize),
    BlocksNext,
    BlocksOpenPlayground,
    BlocksPrev,
    BlocksResetPreview,
    BlocksSelectBase(usize),
    BlocksShowAll,
    BlocksShowCatBase(usize),
    BlocksToggleFullscreen,
    BlocksToggleSidebar,
    BlocksToggleSwitcher,
    BlocksViewportBase(usize),
}

impl ExplorerBlockMsg {
    pub(crate) fn action_id(self) -> u64 {
        match self {
            Self::BlocksCatToggleBase(i) => {
                crate::blocks::state::ACT_BLOCKS_CAT_TOGGLE_BASE + i as u64
            }
            Self::BlocksClearSearch => crate::blocks::state::ACT_BLOCKS_CLEAR_SEARCH,
            Self::BlocksCodeBase(i) => crate::blocks::state::ACT_BLOCKS_CODE_BASE + i as u64,
            Self::BlocksCopyBase(i) => crate::blocks::state::ACT_BLOCKS_COPY_BASE + i as u64,
            Self::BlocksFaqBase(i) => crate::blocks::state::ACT_BLOCKS_FAQ_BASE + i as u64,
            Self::BlocksInstallCopy => crate::blocks::state::ACT_BLOCKS_INSTALL_COPY,
            Self::BlocksInstallTabBase(i) => {
                crate::blocks::state::ACT_BLOCKS_INSTALL_TAB_BASE + i as u64
            }
            Self::BlocksMotionModeBase(i) => {
                crate::blocks::state::ACT_BLOCKS_MOTION_MODE_BASE + i as u64
            }
            Self::BlocksNext => crate::blocks::state::ACT_BLOCKS_NEXT,
            Self::BlocksOpenPlayground => crate::blocks::state::ACT_BLOCKS_OPEN_PLAYGROUND,
            Self::BlocksPrev => crate::blocks::state::ACT_BLOCKS_PREV,
            Self::BlocksResetPreview => crate::blocks::state::ACT_BLOCKS_RESET_PREVIEW,
            Self::BlocksSelectBase(i) => crate::blocks::state::ACT_BLOCKS_SELECT_BASE + i as u64,
            Self::BlocksShowAll => crate::blocks::state::ACT_BLOCKS_SHOW_ALL,
            Self::BlocksShowCatBase(i) => crate::blocks::state::ACT_BLOCKS_SHOW_CAT_BASE + i as u64,
            Self::BlocksToggleFullscreen => crate::blocks::state::ACT_BLOCKS_TOGGLE_FULLSCREEN,
            Self::BlocksToggleSidebar => crate::blocks::state::ACT_BLOCKS_TOGGLE_SIDEBAR,
            Self::BlocksToggleSwitcher => crate::blocks::state::ACT_BLOCKS_TOGGLE_SWITCHER,
            Self::BlocksViewportBase(i) => {
                crate::blocks::state::ACT_BLOCKS_VIEWPORT_BASE + i as u64
            }
        }
    }
}
