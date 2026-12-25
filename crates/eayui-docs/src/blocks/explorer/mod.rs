//! `/blocks` 3-column explorer shell: collapsible category & nested subgroup sidebar,
//! block stage frame (`Preview` / `Code`, responsive viewports), single-block detail view,
//! and Installation / Overview / FAQ / Related / All-Blocks sections.

pub(crate) mod chrome;
pub(crate) mod detail;
pub(crate) mod fullscreen;
mod miniature;
mod mobile_bar;
mod overview_grid;
pub(crate) mod sections;
pub(crate) mod sidebar;
mod sidebar_scroll;

pub(crate) use chrome::BlockMeta;
pub(crate) use detail::install_copy_payload;
