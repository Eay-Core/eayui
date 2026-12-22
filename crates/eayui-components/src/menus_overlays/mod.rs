//! Menus and floating overlay components: [`AlertDialog`], [`DropdownMenu`],
//! [`ContextMenu`], [`Popover`], [`HoverCard`], [`Menubar`], [`NavigationMenu`], and [`NavLinks`].

mod alert_dialog;
mod context_menu;
mod context_menu_render;
mod menubar;
mod menus;
mod nav_links;
mod navigation_menu;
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
pub use menubar::{Menubar, MenubarMenu};
pub use menus::{DropdownMenu, MenuEntry, MenuItem};
pub use nav_links::{NavIndicator, NavLink, NavLinks};
pub use navigation_menu::{
    NavMenuItem, NavMenuOpen, NavigationMenu, NavigationMenuContent, NavigationMenuDirection,
    NavigationMenuItem, NavigationMenuLink, NavigationMenuList, NavigationMenuStyle,
    NavigationMenuTrigger, navigation_menu_trigger_style,
};
pub use popover::{
    HoverCard, POPOVER_Z_INDEX, Popover, PopoverAlign, PopoverContent, PopoverDescription,
    PopoverDirection, PopoverHeader, PopoverSide, PopoverStyle, PopoverTitle, PopoverTrigger,
    ResolvedPopoverStyle, resolve_popover_style,
};
