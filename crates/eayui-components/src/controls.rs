//! Interactive controls: [`Switch`] and [`Tabs`] (alongside [`crate::Button`]
//! and [`crate::TextInput`]).

pub use crate::switch::{
    ResolvedSwitchStyle, Switch, SwitchDirection, SwitchStyle, resolve_switch_style,
    resolve_switch_style_ex,
};
pub use crate::tabs::{
    ResolvedTabsStyle, Tabs, TabsContent, TabsDirection, TabsList, TabsOrientation, TabsRoot,
    TabsStyle, TabsTrigger, TabsVariant, resolve_tabs_style,
};
