//! Live interactive preview builders for all 83 `eayui-components` doc pages.

mod actions;
mod avatar_display;
mod calendar_state;
mod charts_state;
mod context_menu_state;
mod data_table_preview;
mod date_picker_actions;
mod extended;
mod form_nav;
mod forms_demo_state;
mod state;
mod visuals_shadcn;
mod workspace_a;
mod workspace_b;

pub use actions::*;
pub use calendar_state::*;
pub use charts_state::*;
pub use context_menu_state::*;
pub use date_picker_actions::*;
pub use forms_demo_state::*;
pub use state::PreviewState;

use crate::catalog::ComponentId;
use eayui_core::{EayTheme, NodeId, UiArena};

/// Builds the live interactive preview widget for `id` using `state`.
pub fn build_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    id: ComponentId,
    state: &PreviewState,
) -> NodeId {
    form_nav::build_form_nav_preview(arena, theme, id, state)
        .or_else(|| avatar_display::build_avatar_display_preview(arena, theme, id, state))
        .or_else(|| extended::build_extended_preview(arena, theme, id, state))
        .or_else(|| visuals_shadcn::build_visuals_shadcn_preview(arena, theme, id, state))
        .or_else(|| workspace_a::build_workspace_a_preview(arena, theme, id, state))
        .or_else(|| workspace_b::build_workspace_b_preview(arena, theme, id, state))
        .expect("every ComponentId has a preview builder")
}
