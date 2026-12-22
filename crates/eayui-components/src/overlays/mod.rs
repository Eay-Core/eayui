//! Overlay and feedback components: [`Modal`], [`Toast`], and [`Tooltip`].

mod anchored;
mod modal;
#[cfg(test)]
mod tests;
mod toast;
mod tooltip;
mod tooltip_types;

pub(crate) use anchored::overlay_anchor_key;
pub use anchored::{
    AnchorPlacement, AnchoredOverlay, build_window_dismiss_scrim, compute_anchored_offset,
    wrap_anchored_overlay,
};

pub use modal::{
    MODAL_DEFAULT_WIDTH, MODAL_Z_INDEX, Modal, ModalStyle, ResolvedModalStyle, resolve_modal_style,
};
pub use toast::{ResolvedToastStyle, Toast, ToastStyle, ToastTone, resolve_toast_style};
pub use tooltip::Tooltip;
pub use tooltip_types::{
    ResolvedTooltipStyle, TOOLTIP_Z_INDEX, TooltipContent, TooltipDirection, TooltipPlacement,
    TooltipProvider, TooltipStyle, TooltipTrigger, resolve_tooltip_style,
};
