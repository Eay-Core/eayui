//! `Media Studio` category blocks (`studio-01`).

pub(crate) mod post_studio;

use crate::DocsApp;
use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};
use eayui_core::{NodeId, UiArena};

/// Catalog entries for all `Media Studio` showcase blocks.
pub(crate) const ENTRIES: &[BlockEntry] = &[BlockEntry {
    index: 15,
    slug: "studio-01",
    short_name: "Media Post Studio",
    title: "Media & Post-Production Studio",
    category: BlockCategory::Workspace,
    subgroup: "Content studios",
    summary: "Before/After ImageCompare split stage, aspect-ratio controls, and interactive timeline playback bar.",
    overview: "Combines split-screen visual comparison, aspect-ratio frame presets, and transport playback controls for creative editors, photo grading tools, and video review apps running natively on the GPU.",
    widgets: &["image-compare", "aspect-ratio", "slider", "button"],
    faqs: &[
        (
            "Can users drag or preset the comparison split?",
            "Yes. ImageCompare accepts both direct pointer drag splits and controlled split ratios (25%, 50%, 75%) via buttons or shortcuts.",
        ),
        STD_FAQ_THEME,
        STD_FAQ_RESPONSIVE,
    ],
}];

impl DocsApp {
    /// Dispatches rendering for `Media Studio` category blocks.
    pub(crate) fn render_media_studio_block(
        &self,
        arena: &mut UiArena,
        index: usize,
        max_w: f32,
        order: usize,
    ) -> Option<NodeId> {
        match index {
            15 => Some(self.render_block_studio_01(arena, max_w, order)),
            _ => None,
        }
    }
}
