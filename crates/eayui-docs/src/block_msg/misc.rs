//! Typed messages for the `misc` blocks family.

/// Typed messages for this blocks family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs, clippy::enum_variant_names)]
pub enum MiscBlockMsg {
    CodeSyntaxBuilder,
    CodeSyntaxUi,
}

impl MiscBlockMsg {
    pub(crate) fn action_id(self) -> u64 {
        match self {
            Self::CodeSyntaxBuilder => crate::anchors::ACT_CODE_SYNTAX_BUILDER,
            Self::CodeSyntaxUi => crate::anchors::ACT_CODE_SYNTAX_UI,
        }
    }
}
