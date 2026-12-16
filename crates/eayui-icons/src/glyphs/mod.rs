//! Modular GPU SDF glyph builders organized by descriptive domain.

use crate::prim::Ctx;
use crate::{IconKind, kinds, prim};
use eayui_core::NodeId;

mod accessibility_animals;
mod actions;
mod ai;
mod arrows;
mod arrows_buildings;
mod brands_cloud_ai;
mod brands_dev_social;
mod charts_communication;
mod commerce_messaging;
mod dev_design;
mod dev_media;
mod devices;
mod education_medical_nature;
mod files_documents;
mod files_folders;
mod files_ui;
mod finance;
mod food_beverage;
mod frameworks;
mod gaming;
mod home;
mod languages;
mod layout_chrome;
mod layout_grids;
mod letters_digits;
mod media_world;
mod misc_domains;
mod navigation_actions;
mod people_emoji_home;
mod science_transport_time;
mod social;
mod sports_travel_tools;
mod system;

/// Dispatches `kind` to the matching glyph module and returns its SDF primitives.
pub(crate) fn dispatch(ctx: &mut Ctx<'_>, kind: IconKind) -> Vec<NodeId> {
    let builders: [fn(&mut Ctx<'_>, IconKind) -> Vec<NodeId>; 33] = [
        arrows::build,
        actions::build,
        brands_cloud_ai::build,
        brands_dev_social::build,
        languages::build,
        frameworks::build,
        layout_chrome::build,
        social::build,
        system::build,
        dev_media::build,
        navigation_actions::build,
        files_ui::build,
        commerce_messaging::build,
        dev_design::build,
        media_world::build,
        misc_domains::build,
        accessibility_animals::build,
        ai::build,
        arrows_buildings::build,
        charts_communication::build,
        devices::build,
        files_documents::build,
        files_folders::build,
        finance::build,
        food_beverage::build,
        gaming::build,
        home::build,
        layout_grids::build,
        letters_digits::build,
        people_emoji_home::build,
        sports_travel_tools::build,
        education_medical_nature::build,
        science_transport_time::build,
    ];
    for f in builders {
        let parts = f(ctx, kind);
        if !parts.is_empty() {
            return parts;
        }
    }
    Vec::new()
}
