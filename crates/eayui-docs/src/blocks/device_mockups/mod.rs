//! 3D Device Mockups showcase blocks (`iPhone`, `Android`, `Tablet`, `Laptop`).

mod screens;
mod snippets;
mod views;

use crate::DocsApp;
use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};
use crate::code_syntax::CodeSyntax;
use eayui_core::{NodeId, UiArena};

/// Catalog metadata for the 3 interactive 3D Device Mockup blocks (`indices 71..=73`).
pub(crate) const ENTRIES: &[BlockEntry] = &[
    BlockEntry {
        index: 71,
        slug: "device-studio-3d",
        short_name: "3D Device Studio",
        title: "3D Device Mockup Studio",
        category: BlockCategory::DeviceMockups,
        subgroup: None,
        summary: "Interactive 3D hardware studio switching live between iPhone, Android, Tablet, and Laptop with brushed metallic finishes, spring-damped pointer parallax, orientation toggle, and a live interactive app inside the screen.",
        overview: "Combines `DeviceMockup` with `AnimatedSwitcher` and uncontrolled `UiArena` state to let product teams preview any `eayui` screen inside extruded 3D iPhone, Android, Tablet, and Laptop frames. Move your pointer across the chassis to tilt the 3D depth walls and sweep the specular glass reflection while every button inside the screen stays clickable.",
        widgets: &[
            "device-mockup",
            "button",
            "badge",
            "progress-bar",
            "status",
            "switch",
        ],
        faqs: &[
            (
                "Can users interact with buttons and controls inside the 3D device screen?",
                "Yes. Both the glass specular sheen overlay and the hardware camera cutout are non-pointer-blocking layers, so every button, tab, toggle, and scroll container inside the mocked screen receives pointer events normally.",
            ),
            STD_FAQ_THEME,
            STD_FAQ_RESPONSIVE,
        ],
    },
    BlockEntry {
        index: 72,
        slug: "device-showcase-trio",
        short_name: "Cross-Platform Hero",
        title: "3D Cross-Platform Hero Stage",
        category: BlockCategory::DeviceMockups,
        subgroup: None,
        summary: "Coordinated 3D hardware hero stage pairing Laptop, Tablet, and iPhone with synced live app views (Analytics, Storefront, Chat) and shared metallic finish controls.",
        overview: "Built for SaaS launch heroes and release notes, this composition mounts three `DeviceMockup` instances side by side in complementary 3D angles (`AngleRight`, `Interactive3d`, `AngleLeft`). Switching the top app view or metallic finish updates all three live screens in lockstep.",
        widgets: &[
            "device-mockup",
            "badge",
            "button",
            "progress-bar",
            "stat-tile",
            "status",
        ],
        faqs: &[
            (
                "How do the three devices stay responsive across narrower viewports?",
                "Each device accepts `.scale(f32)` computed from the available stage width and sits inside a wrapping flex row, gracefully reflowing from a 3-up hero showcase on desktop to stacked 3D frames on tablet and mobile.",
            ),
            STD_FAQ_THEME,
            STD_FAQ_RESPONSIVE,
        ],
    },
    BlockEntry {
        index: 73,
        slug: "device-mobile-compare",
        short_name: "iPhone vs Android 3D",
        title: "iPhone vs Android 3D Comparator",
        category: BlockCategory::DeviceMockups,
        subgroup: None,
        summary: "Side-by-side 3D comparison of iPhone Pro (Dynamic Island, Titanium/Gold) and Android Flagship (Punch-Hole, Space Black/Silver) running synced interactive mobile screens.",
        overview: "Ideal for mobile design QA and dual-platform landing pages. Toggle between Hero V-Angle (`AngleRight` + `AngleLeft`), dual `Interactive3d` pointer parallax, or `Flat` inspection, rotate into landscape, and flip between a live Now Playing audio screen and a Mobile Pay checkout screen.",
        widgets: &[
            "device-mockup",
            "badge",
            "button",
            "progress-bar",
            "status",
        ],
        faqs: &[
            (
                "What hardware differences are modeled between iPhone and Android?",
                "iPhone renders a deep squircle titanium chassis with left Action/Volume + right Side buttons, Dynamic Island with sapphire lens glint, and iOS status bar. Android renders sharper architectural corners, slim symmetrical bezels, right volume rocker + power key, and a centered punch-hole camera.",
            ),
            STD_FAQ_THEME,
            STD_FAQ_RESPONSIVE,
        ],
    },
];

/// Returns copyable Rust code snippets for Device Mockup blocks (`71..=73`).
pub(crate) fn snippet(index: usize, syntax: CodeSyntax) -> Option<&'static str> {
    snippets::device_snippet(index, syntax)
}

impl DocsApp {
    /// Dispatches rendering for Device Mockup blocks (`71..=73`).
    pub(crate) fn render_device_mockups_block(
        &self,
        arena: &mut UiArena,
        index: usize,
        max_w: f32,
        order: usize,
    ) -> Option<NodeId> {
        let node = match index {
            71 => views::render_device_studio_3d(self, arena, max_w, order),
            72 => views::render_device_showcase_trio(self, arena, max_w, order),
            73 => views::render_device_mobile_compare(self, arena, max_w, order),
            _ => return None,
        };
        Some(node)
    }
}
