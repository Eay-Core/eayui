//! Live interactive preview builders for all 100 `eayui-components` doc pages.

mod actions;
mod app_chrome_preview;
pub(crate) mod app_chrome_state;
pub(crate) mod attachment_state;
mod avatar_display;
mod calendar_state;
pub(crate) mod canvas_preview;
mod charts_state;
pub(crate) mod code_editor_state;
pub(crate) mod color_demo;
mod context_menu_state;
mod data_table_preview;
mod date_picker_actions;
pub(crate) mod decoration_preview;
pub(crate) mod drag_drop_demo;
pub(crate) mod drag_drop_view;
mod effects_view;
mod extended;
mod form_nav;
mod form_nav_button;
mod forms_demo_state;
pub(crate) mod ft_state;
mod glass_playground;
mod hardware_view;
pub(crate) mod image_state;
pub(crate) mod image_textures;
mod input_group_item_state;
mod kinetic_view;
mod layout_views_preview;
mod layout_views_state;
mod media_preview_crop_qr;
pub(crate) mod media_preview_state;
mod media_preview_view;
mod motion_fx_view;
pub(crate) mod music_view;
pub(crate) mod pagination_demo;
mod pro_widgets_preview;
pub(crate) mod pro_widgets_state;
mod productivity_preview;
mod productivity_state;
mod qpn_state;
pub(crate) mod rich_widgets_state;
mod rich_widgets_view;
mod rich_widgets_view_more;
mod scroll_gestures_preview;
mod scroll_gestures_state;
pub(crate) mod spatial_authoring_state;
mod spatial_authoring_view;
mod state;
pub(crate) mod studio_view;
mod visuals_shadcn;
mod workspace_controls;
mod workspace_editors;
mod workspace_editors_timeline;

pub use actions::*;
pub use app_chrome_state::*;
pub use attachment_state::*;
pub use calendar_state::*;
pub use charts_state::*;
pub use code_editor_state::*;
pub(crate) use color_demo::*;
pub use context_menu_state::*;
pub use date_picker_actions::*;
pub(crate) use effects_view::{feature_tile, glass_backdrop, glass_showcase, pattern_stage};
pub use forms_demo_state::*;
pub use ft_state::*;
pub use image_state::*;
pub use image_textures::*;
pub use input_group_item_state::*;
pub use layout_views_state::*;
pub(crate) use media_preview_state::*;
pub(crate) use media_preview_view::sample_doc_pages;
pub(crate) use motion_fx_view::{captioned, swap_toggle};
pub use pro_widgets_state::*;
pub use productivity_preview::build_productivity_preview;
pub use productivity_state::ProductivityDemoState;
pub use qpn_state::*;
pub(crate) use rich_widgets_state::*;
pub use scroll_gestures_state::*;
pub(crate) use spatial_authoring_state::*;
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
    if id == ComponentId::Attachment {
        return attachment_state::build_attachment_preview(arena, theme, &state.attachment);
    }
    if id == ComponentId::DragDrop {
        return drag_drop_view::board(arena, theme, &state.spatial_authoring.drag_drop);
    }
    if id == ComponentId::Image {
        return image_state::build_image_preview(arena, theme, &state.image_demo);
    }
    form_nav::build_form_nav_preview(arena, theme, id, state)
        .or_else(|| avatar_display::build_avatar_display_preview(arena, theme, id, state))
        .or_else(|| extended::build_extended_preview(arena, theme, id, state))
        .or_else(|| visuals_shadcn::build_visuals_shadcn_preview(arena, theme, id, state))
        .or_else(|| workspace_editors::build_workspace_editors_preview(arena, theme, id, state))
        .or_else(|| workspace_controls::build_workspace_controls_preview(arena, theme, id, state))
        .or_else(|| layout_views_preview::build_layout_views_preview(arena, theme, id, state))
        .or_else(|| scroll_gestures_preview::build_scroll_gestures_preview(arena, theme, id, state))
        .or_else(|| app_chrome_preview::build_app_chrome_preview(arena, theme, id, state))
        .or_else(|| pro_widgets_preview::build_pro_widgets_preview(arena, theme, id, state))
        .or_else(|| canvas_preview::build_canvas_preview(arena, theme, id))
        .or_else(|| decoration_preview::build_decoration_preview(arena, theme, id))
        .or_else(|| productivity_preview::build_productivity_preview(arena, theme, id, state))
        .or_else(|| media_preview_view::build_media_preview(arena, theme, id, state))
        .or_else(|| {
            spatial_authoring_view::build_spatial_authoring_preview(arena, theme, id, state)
        })
        .or_else(|| rich_widgets_view::build_rich_widgets_preview(arena, theme, id, state))
        .or_else(|| effects_view::build_effects_preview(arena, theme, id))
        .or_else(|| music_view::build_music_preview(arena, theme, id))
        .or_else(|| hardware_view::build_hardware_preview(arena, theme, id))
        .or_else(|| studio_view::build_studio_preview(arena, theme, id))
        .or_else(|| motion_fx_view::build_motion_fx_preview(arena, theme, id))
        .or_else(|| kinetic_view::build_kinetic_preview(arena, theme, id))
        .expect("every ComponentId has a preview builder")
}
