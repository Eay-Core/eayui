//! `Label` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Label` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LabelMsg {
    /// Formerly `ACT_LABEL_DEMO_TERMS`.
    DemoTerms,
    /// Formerly `ACT_LABEL_FIELD_MONTH_NEXT`.
    FieldMonthNext,
    /// Formerly `ACT_LABEL_FIELD_RESET`.
    FieldReset,
    /// Formerly `ACT_LABEL_FIELD_SAME_ADDR`.
    FieldSameAddr,
    /// Formerly `ACT_LABEL_FIELD_SUBMIT`.
    FieldSubmit,
    /// Formerly `ACT_LABEL_FIELD_YEAR_NEXT`.
    FieldYearNext,
    /// Formerly `ACT_LABEL_FOCUS_BASE`.
    Focus(usize),
    /// Formerly `ACT_LABEL_RTL_TERMS`.
    RtlTerms,
}

impl LabelMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::DemoTerms => ACT_LABEL_DEMO_TERMS,
            Self::FieldMonthNext => ACT_LABEL_FIELD_MONTH_NEXT,
            Self::FieldReset => ACT_LABEL_FIELD_RESET,
            Self::FieldSameAddr => ACT_LABEL_FIELD_SAME_ADDR,
            Self::FieldSubmit => ACT_LABEL_FIELD_SUBMIT,
            Self::FieldYearNext => ACT_LABEL_FIELD_YEAR_NEXT,
            Self::Focus(i) => ACT_LABEL_FOCUS_BASE + i as ActionId,
            Self::RtlTerms => ACT_LABEL_RTL_TERMS,
        }
    }
}
