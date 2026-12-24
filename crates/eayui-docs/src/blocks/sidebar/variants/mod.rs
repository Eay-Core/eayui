//! `Sidebar -> Variants` subgroup (5 interactive blocks):
//! - [`custom_width`] — `sidebar-custom-width` (`Custom Width`)
//! - [`floating`] — `sidebar-floating` (`Floating Variant`)
//! - [`inset`] — `sidebar-inset` (`Inset Variant`)
//! - [`offcanvas`] — `sidebar-offcanvas` (`Offcanvas`)
//! - [`right_side`] — `sidebar-right` (`Right Side`)

pub(crate) mod custom_width;
pub(crate) mod floating;
pub(crate) mod inset;
pub(crate) mod offcanvas;
pub(crate) mod right_side;

use crate::blocks::catalog::{BlockCategory, BlockEntry};
use eayui_components::{Icon, IconKind, ui};
use eayui_core::{CursorStyle, EayTheme, NodeId, UiArena};

const SV_FAQ_THEME: (&str, &str) = (
    "How do these sidebar variants adapt to Liquid Glass and NamedTheme presets?",
    "Every rail surface, inset frame, hairline border, and active highlight reads directly from EayTheme tokens. Switching Dark/Light mode, NamedTheme recipes, or Liquid Glass updates every variant automatically.",
);

const SV_FAQ_MOBILE: (&str, &str) = (
    "How does this sidebar behave on mobile or narrow viewports?",
    "Use arena.is_compact() or AppShell::compact_drawer to automatically transition any desktop sidebar width into an 18rem slide-over drawer below 768px while preserving full content width.",
);

/// Catalog entries for the 5 `Sidebar -> Variants` blocks (`indices 22..=26`).
pub(crate) const ENTRIES: &[BlockEntry] = &[
    BlockEntry {
        index: 22,
        slug: "sidebar-custom-width",
        short_name: "Custom Width",
        title: "Custom Width Sidebar",
        category: BlockCategory::Sidebar,
        subgroup: "Variants",
        summary: "Interactive width-calibrated settings console comparing Narrow (224px), Default (256px), Wide (304px), and Roomy (352px) rail widths with live truncation counters.",
        overview: "Long navigation labels silently clip when a sidebar is too narrow. This Spanbench Settings Console block lets you switch live between Narrow (14rem / 224px), Default (16rem / 256px), Wide (19rem / 304px), and Roomy (22rem / 352px) while spring-animating the rail width and reporting exactly how many of the 10 navigation labels get truncated at each preset.",
        widgets: &["sidebar", "app-shell", "avatar", "badge"],
        faqs: &[
            (
                "How do I set a custom width on eayui's Sidebar?",
                "Pass .width(px) (for example 224.0, 256.0, 304.0, or 352.0) to Sidebar::new(...) or drive the container width with arena.animate_spring(id, target_px) for silky 120 FPS resize transitions.",
            ),
            SV_FAQ_THEME,
            SV_FAQ_MOBILE,
        ],
    },
    BlockEntry {
        index: 23,
        slug: "sidebar-floating",
        short_name: "Floating Variant",
        title: "Floating Sidebar Variant",
        category: BlockCategory::Sidebar,
        subgroup: "Variants",
        summary: "Detached rounded sidebar card suspended with an outer canvas gutter, elevation presets, and smooth icon-rail collapse.",
        overview: "Instead of pinning flush to the window edge, the Floating Variant suspends the navigation rail inside a rounded, bordered card with a 12px outer gutter and tunable elevation (Subtle, Elevated shadow, or Liquid Glass tint). Ideal for modern SaaS workbenches and macOS-inspired desktop apps.",
        widgets: &["sidebar", "card", "badge", "button"],
        faqs: &[
            (
                "How is the detached floating card styled?",
                "Wrap the sidebar column in a container with p(12.0) outer gutter, rounded(14.0), border(1.0, c.border), and .shadow_lg() or .liquid_glass(...) for optical refraction.",
            ),
            SV_FAQ_THEME,
            SV_FAQ_MOBILE,
        ],
    },
    BlockEntry {
        index: 24,
        slug: "sidebar-inset",
        short_name: "Inset Variant",
        title: "Inset Canvas Sidebar Variant",
        category: BlockCategory::Sidebar,
        subgroup: "Variants",
        summary: "Flush navigation rail on a tinted frame paired with a rounded, bordered inset workspace card and tunable outer margin.",
        overview: "Modeled after Linear and shadcn's variant=\"inset\" layout: the sidebar blends seamlessly into the outer canvas frame while the main workspace elevates inside a rounded, bordered surface panel with configurable Compact (8px), Default (12px), or Spacious (18px) inset padding.",
        widgets: &["sidebar", "breadcrumb", "badge", "button"],
        faqs: &[
            (
                "What is the difference between Floating and Inset variants?",
                "Floating puts the rounded card around the sidebar while leaving the main canvas flush; Inset keeps the sidebar flush on the frame and elevates the main workspace inside a rounded bordered card.",
            ),
            SV_FAQ_THEME,
            SV_FAQ_MOBILE,
        ],
    },
    BlockEntry {
        index: 25,
        slug: "sidebar-offcanvas",
        short_name: "Offcanvas",
        title: "Offcanvas Collapsible Sidebar",
        category: BlockCategory::Sidebar,
        subgroup: "Variants",
        summary: "Zero-width collapsible sidebar that hides completely off-canvas in Push or Overlay Scrim mode to reclaim 100% workspace width.",
        overview: "When focus matters — SQL editors, data tables, or wide analytics canvases — shrinking to an icon rail still costs horizontal space. Offcanvas slides the rail completely out of view (0px) in Push mode or floats it over a backdrop scrim in Overlay mode so your main content spans edge to edge.",
        widgets: &["sidebar", "drawer", "badge", "button"],
        faqs: &[
            (
                "When should I choose Push vs. Overlay Scrim mode?",
                "Use Push mode on wide desktop monitors so the workspace smoothly reflows to fill reclaimed pixels; use Overlay Scrim on tablets, laptops, or fixed-grid editors where layout shifts are distracting.",
            ),
            SV_FAQ_THEME,
            SV_FAQ_MOBILE,
        ],
    },
    BlockEntry {
        index: 26,
        slug: "sidebar-right",
        short_name: "Right Side",
        title: "Right-Side Inspector Sidebar",
        category: BlockCategory::Sidebar,
        subgroup: "Variants",
        summary: "Right-docked collapsible navigation & inspector sidebar supporting Bordered or Floating dock styles synced with the main canvas.",
        overview: "Flips the classic shell axis by anchoring the collapsible sidebar to the right edge of the viewport. Perfect for document outlines, design property inspectors, activity feeds, and AI copilot rails that complement a primary left-hand canvas.",
        widgets: &["sidebar", "badge", "switch", "button"],
        faqs: &[
            (
                "How do I dock a sidebar on the right in eayui?",
                "Simply place the main workspace grow(1.0) column first inside your horizontal Row and mount the sidebar rail as the trailing child (with BorderSides::only(0.0, 0.0, 0.0, 1.0, c.border) for a crisp leading divider).",
            ),
            SV_FAQ_THEME,
            SV_FAQ_MOBILE,
        ],
    },
];

pub(in crate::blocks::sidebar) fn pill_btn(
    arena: &mut UiArena,
    t: &EayTheme,
    label: &str,
    active: bool,
    action: impl Into<eayui_core::Action>,
) -> NodeId {
    let c = &t.colors;
    ui!(arena, t =>
        Row(
            items_center,
            px: 9.0,
            py: 4.5,
            rounded: t.radius.sm,
            hover_bg: c.elevated,
            cursor: CursorStyle::Pointer,
            on_click: action,
            if active { bg: c.elevated, border: (1.0, c.border) },
            child: Text(
                label,
                color: if active { c.text } else { c.text_muted },
                size: 11.5,
                weight: Medium,
                no_wrap,
            ),
        )
    )
}

pub(in crate::blocks::sidebar) fn icon_toggle_btn(
    arena: &mut UiArena,
    t: &EayTheme,
    icon: IconKind,
    action: impl Into<eayui_core::Action>,
) -> NodeId {
    let c = &t.colors;
    ui!(arena, t =>
        Row(
            w: 26.0,
            h: 26.0,
            shrink_0,
            items_center,
            justify_center,
            rounded: t.radius.sm,
            border: (1.0, c.border),
            hover_bg: c.elevated,
            cursor: CursorStyle::Pointer,
            on_click: action,
            child: Icon(icon, size: 13.5, color: c.text_muted),
        )
    )
}

pub(in crate::blocks::sidebar) fn mini_metric(
    arena: &mut UiArena,
    t: &EayTheme,
    k: &str,
    v: &str,
    sub: &str,
) -> NodeId {
    let c = &t.colors;
    ui!(arena, t =>
        Column(
            grow: 1.0,
            basis: 0.0,
            min_w: 130.0,
            gap: 4.0,
            p: 12.0,
            rounded: t.radius.md,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                Text(k, color: c.text_muted, size: 11.0),
                Text(v, color: c.text, size: 16.0, weight: SemiBold),
                Text(sub, color: c.text_muted, size: 10.5),
            ],
        )
    )
}
