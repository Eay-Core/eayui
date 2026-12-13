//! Live interactive preview builders for all 100 `eayui-components` doc pages.

mod actions;
mod app_chrome_preview;
pub(crate) mod app_chrome_state;
mod avatar_display;
mod calendar_state;
mod charts_state;
mod context_menu_state;
mod data_table_preview;
mod date_picker_actions;
pub(crate) mod decoration_preview;
mod extended;
mod form_nav;
mod forms_demo_state;
pub(crate) mod ft_state;
mod input_group_item_state;
mod layout_views_preview;
mod layout_views_state;
mod pro_widgets_preview;
pub(crate) mod pro_widgets_state;
mod productivity_preview;
mod productivity_state;
mod qpn_state;
mod scroll_gestures_preview;
mod scroll_gestures_state;
mod state;
mod visuals_shadcn;
mod workspace_a;
mod workspace_b;

pub use actions::*;
pub use app_chrome_state::*;
pub use calendar_state::*;
pub use charts_state::*;
pub use context_menu_state::*;
pub use date_picker_actions::*;
pub use forms_demo_state::*;
pub use ft_state::*;
pub use input_group_item_state::*;
pub use layout_views_state::*;
pub use pro_widgets_state::*;
pub use productivity_preview::build_productivity_preview;
pub use productivity_state::ProductivityDemoState;
pub use qpn_state::*;
pub use scroll_gestures_state::*;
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
        .or_else(|| layout_views_preview::build_layout_views_preview(arena, theme, id, state))
        .or_else(|| scroll_gestures_preview::build_scroll_gestures_preview(arena, theme, id, state))
        .or_else(|| app_chrome_preview::build_app_chrome_preview(arena, theme, id, state))
        .or_else(|| pro_widgets_preview::build_pro_widgets_preview(arena, theme, id, state))
        .or_else(|| decoration_preview::build_decoration_preview(arena, theme, id))
        .or_else(|| productivity_preview::build_productivity_preview(arena, theme, id, state))
        .expect("every ComponentId has a preview builder")
}
