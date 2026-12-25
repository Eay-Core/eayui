//! `Liquid Glass` category blocks & shared optical tuning helpers (`glass-01`).

pub(crate) mod desktop;
pub(crate) mod saved;
mod tuning;
pub(crate) mod widgets;
pub(crate) mod windows;

pub(crate) use tuning::{GLASS_PRESETS, KNOBS, RESET, SLIDER, Tune, tuning_card_body};

use crate::DocsApp;
use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};
use eayui_core::{NodeId, UiArena};

/// Catalog entries for all `Liquid Glass` showcase blocks.
pub(crate) const ENTRIES: &[BlockEntry] = &[BlockEntry {
    index: 19,
    slug: "glass-01",
    short_name: "Liquid Glass Desktop",
    title: "Liquid Glass Desktop",
    category: BlockCategory::LiquidGlass,
    subgroup: "Desktops",
    summary: "Interactive refracting liquid-glass desktop with magnifying IconDock, floating app windows, and live optical sliders.",
    overview: "Showcases eayui's GPU multi-pass LiquidGlass material over a dusk mountain backdrop. Hover the bottom IconDock for spring magnification, launch Music, Weather, Reminders, Notifications, and Settings windows, and tune Refraction, Edge Depth, Dispersion, Blur, Rim Light, and Saturation in real time.",
    widgets: &["glass-panel", "icon-dock", "slider", "switch"],
    faqs: &[
        (
            "How do I apply Liquid Glass to any custom card or container?",
            "Attach .liquid_glass(LiquidGlass::REGULAR) on any div() or BoxDecoration::new().liquid_glass(...). You can also open the floating Glass Studio popover from the Navbar droplet button to copy tuned Rust code.",
        ),
        STD_FAQ_THEME,
        STD_FAQ_RESPONSIVE,
    ],
}];

impl DocsApp {
    /// Dispatches rendering for `Liquid Glass` category blocks.
    pub(crate) fn render_liquid_glass_block(
        &self,
        arena: &mut UiArena,
        index: usize,
        max_w: f32,
        order: usize,
    ) -> Option<NodeId> {
        match index {
            19 => Some(self.render_block_glass_01(arena, max_w, order)),
            _ => None,
        }
    }
}
