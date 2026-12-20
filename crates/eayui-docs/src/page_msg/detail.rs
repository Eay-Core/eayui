//! Typed messages for the `detail` docs page.

/// Typed messages for this docs page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs, clippy::enum_variant_names)]
pub enum DetailPageMsg {
    CodeSyntaxBuilder,
    CodeSyntaxUi,
    DetailTabCode,
    DetailTabPlayground,
    DetailTabPreview,
}

impl DetailPageMsg {
    pub(crate) fn action_id(self) -> u64 {
        match self {
            Self::CodeSyntaxBuilder => crate::anchors::ACT_CODE_SYNTAX_BUILDER,
            Self::CodeSyntaxUi => crate::anchors::ACT_CODE_SYNTAX_UI,
            Self::DetailTabCode => crate::anchors::ACT_DETAIL_TAB_CODE,
            Self::DetailTabPlayground => crate::anchors::ACT_DETAIL_TAB_PLAYGROUND,
            Self::DetailTabPreview => crate::anchors::ACT_DETAIL_TAB_PREVIEW,
        }
    }
}
