//! Typed messages for the `misc` blocks family.

/// Typed messages for this blocks family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs, clippy::enum_variant_names)]
pub enum MiscBlockMsg {
    CodeSyntaxBuilder,
    CodeSyntaxUi,
    FtCgGroupBase(usize),
    FtCgItemBase(usize),
    FtCgToggleAll,
    FtGmCompact,
    FtGmItemBase(usize),
    FtGmStarBase(usize),
    FtNtDirBase(usize),
    FtNtFileBase(usize),
    FtStFilterBase(usize),
    FtStItemBase(usize),
    HsSbItemBase(usize),
    HsSbMarkAll,
    HsSbRestore,
    HsScDismissCta,
    HsScItemBase(usize),
    HsScUpgrade,
    HsShItemBase(usize),
    HsShScopeBase(usize),
    HsWsItemBase(usize),
    HsWsOrgBase(usize),
    HsWsToggle,
    IrDcDomainBase(usize),
    IrDcItemBase(usize),
    IrDcToggleSec,
    IrPpItemBase(usize),
    IrPpModeBase(usize),
    IrPpTogglePeek,
    IrPpTogglePin,
    IrTmChildBase(usize),
    IrTmDismiss,
    IrTmIconBase(usize),
    IrTmStyleBase(usize),
    ScTabBase(usize),
    ScToggleBase(usize),
    SvCwCollapse,
    SvCwItemBase(usize),
    SvCwWidthBase(usize),
    SvFlCollapse,
    SvFlElevBase(usize),
    SvFlItemBase(usize),
    SvInCollapse,
    SvInItemBase(usize),
    SvInPadBase(usize),
    SvOcItemBase(usize),
    SvOcModeBase(usize),
    SvOcToggle,
    SvRtItemBase(usize),
    SvRtStyleBase(usize),
    SvRtToggle,
}

impl MiscBlockMsg {
    pub(crate) fn action_id(self) -> u64 {
        match self {
            Self::CodeSyntaxBuilder => crate::anchors::ACT_CODE_SYNTAX_BUILDER,
            Self::CodeSyntaxUi => crate::anchors::ACT_CODE_SYNTAX_UI,
            Self::FtCgGroupBase(i) => {
                crate::blocks::sidebar::folds_trees::ACT_FT_CG_GROUP_BASE + i as u64
            }
            Self::FtCgItemBase(i) => {
                crate::blocks::sidebar::folds_trees::ACT_FT_CG_ITEM_BASE + i as u64
            }
            Self::FtCgToggleAll => crate::blocks::sidebar::folds_trees::ACT_FT_CG_TOGGLE_ALL,
            Self::FtGmCompact => crate::blocks::sidebar::folds_trees::ACT_FT_GM_COMPACT,
            Self::FtGmItemBase(i) => {
                crate::blocks::sidebar::folds_trees::ACT_FT_GM_ITEM_BASE + i as u64
            }
            Self::FtGmStarBase(i) => {
                crate::blocks::sidebar::folds_trees::ACT_FT_GM_STAR_BASE + i as u64
            }
            Self::FtNtDirBase(i) => {
                crate::blocks::sidebar::folds_trees::ACT_FT_NT_DIR_BASE + i as u64
            }
            Self::FtNtFileBase(i) => {
                crate::blocks::sidebar::folds_trees::ACT_FT_NT_FILE_BASE + i as u64
            }
            Self::FtStFilterBase(i) => {
                crate::blocks::sidebar::folds_trees::ACT_FT_ST_FILTER_BASE + i as u64
            }
            Self::FtStItemBase(i) => {
                crate::blocks::sidebar::folds_trees::ACT_FT_ST_ITEM_BASE + i as u64
            }
            Self::HsSbItemBase(i) => {
                crate::blocks::sidebar::headers_sections::ACT_HS_SB_ITEM_BASE + i as u64
            }
            Self::HsSbMarkAll => crate::blocks::sidebar::headers_sections::ACT_HS_SB_MARK_ALL,
            Self::HsSbRestore => crate::blocks::sidebar::headers_sections::ACT_HS_SB_RESTORE,
            Self::HsScDismissCta => crate::blocks::sidebar::headers_sections::ACT_HS_SC_DISMISS_CTA,
            Self::HsScItemBase(i) => {
                crate::blocks::sidebar::headers_sections::ACT_HS_SC_ITEM_BASE + i as u64
            }
            Self::HsScUpgrade => crate::blocks::sidebar::headers_sections::ACT_HS_SC_UPGRADE,
            Self::HsShItemBase(i) => {
                crate::blocks::sidebar::headers_sections::ACT_HS_SH_ITEM_BASE + i as u64
            }
            Self::HsShScopeBase(i) => {
                crate::blocks::sidebar::headers_sections::ACT_HS_SH_SCOPE_BASE + i as u64
            }
            Self::HsWsItemBase(i) => {
                crate::blocks::sidebar::headers_sections::ACT_HS_WS_ITEM_BASE + i as u64
            }
            Self::HsWsOrgBase(i) => {
                crate::blocks::sidebar::headers_sections::ACT_HS_WS_ORG_BASE + i as u64
            }
            Self::HsWsToggle => crate::blocks::sidebar::headers_sections::ACT_HS_WS_TOGGLE,
            Self::IrDcDomainBase(i) => {
                crate::blocks::sidebar::icon_rails::ACT_IR_DC_DOMAIN_BASE + i as u64
            }
            Self::IrDcItemBase(i) => {
                crate::blocks::sidebar::icon_rails::ACT_IR_DC_ITEM_BASE + i as u64
            }
            Self::IrDcToggleSec => crate::blocks::sidebar::icon_rails::ACT_IR_DC_TOGGLE_SEC,
            Self::IrPpItemBase(i) => {
                crate::blocks::sidebar::icon_rails::ACT_IR_PP_ITEM_BASE + i as u64
            }
            Self::IrPpModeBase(i) => {
                crate::blocks::sidebar::icon_rails::ACT_IR_PP_MODE_BASE + i as u64
            }
            Self::IrPpTogglePeek => crate::blocks::sidebar::icon_rails::ACT_IR_PP_TOGGLE_PEEK,
            Self::IrPpTogglePin => crate::blocks::sidebar::icon_rails::ACT_IR_PP_TOGGLE_PIN,
            Self::IrTmChildBase(i) => {
                crate::blocks::sidebar::icon_rails::ACT_IR_TM_CHILD_BASE + i as u64
            }
            Self::IrTmDismiss => crate::blocks::sidebar::icon_rails::ACT_IR_TM_DISMISS,
            Self::IrTmIconBase(i) => {
                crate::blocks::sidebar::icon_rails::ACT_IR_TM_ICON_BASE + i as u64
            }
            Self::IrTmStyleBase(i) => {
                crate::blocks::sidebar::icon_rails::ACT_IR_TM_STYLE_BASE + i as u64
            }
            Self::ScTabBase(i) => crate::blocks::showcase::ACT_SC_TAB_BASE + i as u64,
            Self::ScToggleBase(i) => crate::blocks::showcase::ACT_SC_TOGGLE_BASE + i as u64,
            Self::SvCwCollapse => crate::blocks::sidebar::variants::ACT_SV_CW_COLLAPSE,
            Self::SvCwItemBase(i) => {
                crate::blocks::sidebar::variants::ACT_SV_CW_ITEM_BASE + i as u64
            }
            Self::SvCwWidthBase(i) => {
                crate::blocks::sidebar::variants::ACT_SV_CW_WIDTH_BASE + i as u64
            }
            Self::SvFlCollapse => crate::blocks::sidebar::variants::ACT_SV_FL_COLLAPSE,
            Self::SvFlElevBase(i) => {
                crate::blocks::sidebar::variants::ACT_SV_FL_ELEV_BASE + i as u64
            }
            Self::SvFlItemBase(i) => {
                crate::blocks::sidebar::variants::ACT_SV_FL_ITEM_BASE + i as u64
            }
            Self::SvInCollapse => crate::blocks::sidebar::variants::ACT_SV_IN_COLLAPSE,
            Self::SvInItemBase(i) => {
                crate::blocks::sidebar::variants::ACT_SV_IN_ITEM_BASE + i as u64
            }
            Self::SvInPadBase(i) => crate::blocks::sidebar::variants::ACT_SV_IN_PAD_BASE + i as u64,
            Self::SvOcItemBase(i) => {
                crate::blocks::sidebar::variants::ACT_SV_OC_ITEM_BASE + i as u64
            }
            Self::SvOcModeBase(i) => {
                crate::blocks::sidebar::variants::ACT_SV_OC_MODE_BASE + i as u64
            }
            Self::SvOcToggle => crate::blocks::sidebar::variants::ACT_SV_OC_TOGGLE,
            Self::SvRtItemBase(i) => {
                crate::blocks::sidebar::variants::ACT_SV_RT_ITEM_BASE + i as u64
            }
            Self::SvRtStyleBase(i) => {
                crate::blocks::sidebar::variants::ACT_SV_RT_STYLE_BASE + i as u64
            }
            Self::SvRtToggle => crate::blocks::sidebar::variants::ACT_SV_RT_TOGGLE,
        }
    }
}
