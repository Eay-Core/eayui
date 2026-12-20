//! Messages for the `ui! Macro | Builder` code-syntax switcher.

use crate::anchors::{ACT_CODE_SYNTAX_BUILDER, ACT_CODE_SYNTAX_UI};
use eayui_core::ActionId;

/// Code-syntax switcher segments.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SyntaxMsg {
    /// Show `ui!` macro snippets.
    Ui,
    /// Show builder snippets.
    Builder,
}

impl SyntaxMsg {
    /// The numeric routing id this message maps to.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::Ui => ACT_CODE_SYNTAX_UI,
            Self::Builder => ACT_CODE_SYNTAX_BUILDER,
        }
    }
}
