//! Menus and floating overlay components: [`AlertDialog`], [`DropdownMenu`],
//! [`ContextMenu`], [`Popover`], [`HoverCard`], [`Menubar`], and [`NavigationMenu`].

mod alert_dialog;
mod context_menu;
mod context_menu_render;
mod menubar;
mod menus;
mod popover;
#[cfg(test)]
mod tests;

pub use alert_dialog::{
    AlertDialog, AlertDialogStyle, ResolvedAlertDialogStyle, resolve_alert_dialog_style,
};
pub use context_menu::{
    ContextMenu, ContextMenuAlign, ContextMenuDirection, ContextMenuEntry, ContextMenuItem,
    ContextMenuSide,
};
pub use menubar::{Menubar, MenubarMenu, NavMenuItem, NavigationMenu};
pub use menus::{DropdownMenu, MenuItem};
pub use popover::{
    HoverCard, POPOVER_Z_INDEX, Popover, PopoverStyle, ResolvedPopoverStyle, resolve_popover_style,
};
