//! `Resizable` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Resizable` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ResizableMsg {
    /// Formerly `ACT_RESIZABLE_DEMO_H`.
    DemoH,
    /// Formerly `ACT_RESIZABLE_DEMO_RESET`.
    DemoReset,
    /// Formerly `ACT_RESIZABLE_DEMO_V`.
    DemoV,
    /// Formerly `ACT_RESIZABLE_HANDLE_DRAG`.
    HandleDrag,
    /// Formerly `ACT_RESIZABLE_RTL_DRAG`.
    RtlDrag,
    /// Formerly `ACT_RESIZABLE_VERT_DRAG`.
    VertDrag,
}

impl ResizableMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::DemoH => ACT_RESIZABLE_DEMO_H,
            Self::DemoReset => ACT_RESIZABLE_DEMO_RESET,
            Self::DemoV => ACT_RESIZABLE_DEMO_V,
            Self::HandleDrag => ACT_RESIZABLE_HANDLE_DRAG,
            Self::RtlDrag => ACT_RESIZABLE_RTL_DRAG,
            Self::VertDrag => ACT_RESIZABLE_VERT_DRAG,
        }
    }
}
