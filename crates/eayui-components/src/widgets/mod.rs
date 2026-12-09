//! Composable interactive widget module providing [`InteractiveTabs`] and [`ModalDialog`].

mod modal_dialog;
mod tabs;
#[cfg(test)]
mod tests;

pub use modal_dialog::{
    DialogDirection, DialogSize, DialogTone, MODAL_DIALOG_Z_INDEX, ModalDialog, ModalDialogStyle,
    ResolvedModalDialogStyle, resolve_modal_dialog_style,
};
pub use tabs::{
    InteractiveTabItem, InteractiveTabs, InteractiveTabsStyle, ResolvedInteractiveTabsStyle,
    TabVariant, clamp_active_tab, resolve_interactive_tabs_style,
};
