//! Typed messages for the `typeset` docs page.

/// Typed messages for this docs page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs, clippy::enum_variant_names)]
pub enum TypesetPageMsg {
    TypesetContextBase(usize),
    TypesetCopyCode,
    TypesetFontToggle,
    TypesetMeasureBase(usize),
    TypesetPresetBase(usize),
    TypesetSliderFlow,
    TypesetSliderLeading,
    TypesetSliderSize,
    TypesetStreamNext,
    TypesetStreamReset,
    TypesetTabBuilder,
    TypesetTabDocs,
}

impl TypesetPageMsg {
    pub(crate) fn action_id(self) -> u64 {
        match self {
            Self::TypesetContextBase(i) => crate::anchors::ACT_TYPESET_CONTEXT_BASE + i as u64,
            Self::TypesetCopyCode => crate::anchors::ACT_TYPESET_COPY_CODE,
            Self::TypesetFontToggle => crate::anchors::ACT_TYPESET_FONT_TOGGLE,
            Self::TypesetMeasureBase(i) => crate::anchors::ACT_TYPESET_MEASURE_BASE + i as u64,
            Self::TypesetPresetBase(i) => crate::anchors::ACT_TYPESET_PRESET_BASE + i as u64,
            Self::TypesetSliderFlow => crate::anchors::ACT_TYPESET_SLIDER_FLOW,
            Self::TypesetSliderLeading => crate::anchors::ACT_TYPESET_SLIDER_LEADING,
            Self::TypesetSliderSize => crate::anchors::ACT_TYPESET_SLIDER_SIZE,
            Self::TypesetStreamNext => crate::anchors::ACT_TYPESET_STREAM_NEXT,
            Self::TypesetStreamReset => crate::anchors::ACT_TYPESET_STREAM_RESET,
            Self::TypesetTabBuilder => crate::anchors::ACT_TYPESET_TAB_BUILDER,
            Self::TypesetTabDocs => crate::anchors::ACT_TYPESET_TAB_DOCS,
        }
    }
}
