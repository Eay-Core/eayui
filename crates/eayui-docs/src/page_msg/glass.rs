//! Typed messages for the `glass` docs page.

/// Typed messages for this docs page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs, clippy::enum_variant_names)]
pub enum GlassPageMsg {
    GlassBackdropBase(usize),
    GlassCopyCode,
    GlassCopyShare,
    GlassPresetBase(usize),
}

impl GlassPageMsg {
    pub(crate) fn action_id(self) -> u64 {
        match self {
            Self::GlassBackdropBase(i) => crate::glass_popover::ACT_GLASS_BACKDROP_BASE + i as u64,
            Self::GlassCopyCode => crate::glass_popover::ACT_GLASS_COPY_CODE,
            Self::GlassCopyShare => crate::glass_popover::ACT_GLASS_COPY_SHARE,
            Self::GlassPresetBase(i) => crate::glass_popover::ACT_GLASS_PRESET_BASE + i as u64,
        }
    }
}
