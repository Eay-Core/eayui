//! `Sidebar -> Variants` subgroup (5 interactive blocks):
//! - [`custom_width`] — `sidebar-custom-width` (`Custom Width`)
//! - [`floating`] — `sidebar-floating` (`Floating Variant`)
//! - [`inset`] — `sidebar-inset` (`Inset Variant`)
//! - [`offcanvas`] — `sidebar-offcanvas` (`Offcanvas`)
//! - [`right_side`] — `sidebar-right` (`Right Side`)
//!
//! Dedicated ActionId band: `30_000..30_099`.

pub(crate) mod custom_width;
pub(crate) mod floating;
pub(crate) mod inset;
pub(crate) mod offcanvas;
pub(crate) mod right_side;

use crate::DocsApp;
use crate::blocks::catalog::{BlockCategory, BlockEntry};
use crate::code_syntax::CodeSyntax;
use eayui_components::{Icon, IconKind};
use eayui_core::{
    ActionId, CursorStyle, EayTheme, NodeId, UiArena, div, text, text_medium, text_no_wrap,
    text_semibold,
};

/// `sidebar-custom-width` (`index: 22`): width preset (`0..4`), nav item (`0..10`), collapse toggle.
pub const ACT_SV_CW_WIDTH_BASE: ActionId = 30_000; // +0..4
pub const ACT_SV_CW_ITEM_BASE: ActionId = 30_006; // +0..10
pub const ACT_SV_CW_COLLAPSE: ActionId = 30_018;

/// `sidebar-floating` (`index: 23`): nav item (`0..6`), collapse toggle, elevation preset (`0..3`).
pub const ACT_SV_FL_ITEM_BASE: ActionId = 30_020; // +0..6
pub const ACT_SV_FL_COLLAPSE: ActionId = 30_027;
pub const ACT_SV_FL_ELEV_BASE: ActionId = 30_028; // +0..3

/// `sidebar-inset` (`index: 24`): nav item (`0..5`), collapse toggle, gutter preset (`0..3`).
pub const ACT_SV_IN_ITEM_BASE: ActionId = 30_032; // +0..5
pub const ACT_SV_IN_COLLAPSE: ActionId = 30_038;
pub const ACT_SV_IN_PAD_BASE: ActionId = 30_039; // +0..3

/// `sidebar-offcanvas` (`index: 25`): open/close toggle, Push vs Overlay mode, nav item (`0..5`).
pub const ACT_SV_OC_TOGGLE: ActionId = 30_044;
pub const ACT_SV_OC_MODE_BASE: ActionId = 30_045; // +0..2 (Push, Overlay)
pub const ACT_SV_OC_ITEM_BASE: ActionId = 30_048; // +0..5

/// `sidebar-right` (`index: 26`): open/close toggle, Bordered vs Floating style, panel (`0..5`).
pub const ACT_SV_RT_TOGGLE: ActionId = 30_054;
pub const ACT_SV_RT_STYLE_BASE: ActionId = 30_055; // +0..2 (Bordered, Floating)
pub const ACT_SV_RT_ITEM_BASE: ActionId = 30_058; // +0..5

/// Interactive state for the 5 `Sidebar -> Variants` showcase blocks.
#[derive(Debug, Clone)]
pub(crate) struct SidebarVariantsState {
    /// Custom Width: `0=Narrow (224px)`, `1=Default (256px)`, `2=Wide (304px)`, `3=Roomy (352px)`.
    pub cw_width_idx: usize,
    pub cw_item: usize,
    pub cw_collapsed: bool,
    /// Floating Variant: active item, icon-rail collapse, elevation (`0=Subtle, 1=Elevated, 2=Glass`).
    pub fl_item: usize,
    pub fl_collapsed: bool,
    pub fl_elev: usize,
    /// Inset Variant: active item, collapse, outer gutter (`0=8px, 1=12px, 2=18px`).
    pub in_item: usize,
    pub in_collapsed: bool,
    pub in_pad_idx: usize,
    /// Offcanvas: drawer open, `false=Push` / `true=Overlay Scrim`, active item.
    pub oc_open: bool,
    pub oc_overlay: bool,
    pub oc_item: usize,
    /// Right Side: right rail open, `false=Bordered` / `true=Floating`, active panel.
    pub rt_open: bool,
    pub rt_floating: bool,
    pub rt_item: usize,
}

impl Default for SidebarVariantsState {
    fn default() -> Self {
        Self {
            cw_width_idx: 1,
            cw_item: 0,
            cw_collapsed: false,
            fl_item: 0,
            fl_collapsed: false,
            fl_elev: 1,
            in_item: 0,
            in_collapsed: false,
            in_pad_idx: 1,
            oc_open: true,
            oc_overlay: false,
            oc_item: 0,
            rt_open: true,
            rt_floating: false,
            rt_item: 0,
        }
    }
}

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
        subgroup: Some("Variants"),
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
        subgroup: Some("Variants"),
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
        subgroup: Some("Variants"),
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
        subgroup: Some("Variants"),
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
        subgroup: Some("Variants"),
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

/// Returns the `ui!` Macro or Builder snippet for `Sidebar -> Variants` blocks (`22..=26`).
#[must_use]
pub(crate) fn snippet(index: usize, syntax: CodeSyntax) -> Option<&'static str> {
    let idx = index.checked_sub(22)?;
    if idx >= 5 {
        return None;
    }
    Some(match syntax {
        CodeSyntax::UiMacro => UI_SNIPPETS[idx],
        CodeSyntax::Builder => BUILDER_SNIPPETS[idx],
    })
}

const UI_SNIPPETS: [&str; 5] = [
    r#"use eayui_components::{Icon, IconKind, ui};

let widths = [224.0_f32, 256.0, 304.0, 352.0]; // Narrow, Default, Wide, Roomy
let rail_w = arena.animate_spring(0x5356_4357, widths[state.width_idx]);

let shell = ui!(arena, theme =>
    Row(
        w_full,
        bg: theme.colors.canvas,
        border: (1.0, theme.colors.border),
        rounded: theme.radius.lg,
        children: [
            Column(w: rail_w, min_w: rail_w, max_w: rail_w, bg: theme.colors.surface, p: 12.0, gap: 6.0, children: nav_groups),
            Column(grow: 1.0, min_w: 0.0, p: 18.0, gap: 14.0, children: [width_preset_header, cut_summary_table]),
        ],
    )
);"#,
    r#"use eayui_components::{Icon, IconKind, ui};

let floating_rail = div()
    .col()
    .w(if collapsed { 60.0 } else { 224.0 })
    .p(10.0)
    .rounded(14.0)
    .bg(theme.colors.surface)
    .border(1.0, theme.colors.border)
    .shadow_lg()
    .children(nav_items)
    .build(arena);

let shell = ui!(arena, theme => Row(w_full, p: 12.0, gap: 14.0, bg: theme.colors.canvas, children: [floating_rail, workspace_pane]));"#,
    r#"use eayui_components::{Badge, BadgeTone, ui};

let inset_card = ui!(arena, theme =>
    Column(
        grow: 1.0,
        min_w: 0.0,
        p: 18.0,
        gap: 14.0,
        bg: theme.colors.surface,
        border: (1.0, theme.colors.border),
        rounded: 14.0,
        children: [inset_header, task_rows],
    )
);

let shell = ui!(arena, theme =>
    Row(w_full, p: 12.0, gap: 12.0, bg: theme.colors.canvas, children: [flush_sidebar, inset_card])
);"#,
    r#"use eayui_components::{Button, ButtonVariant, ControlSize, ui};

let rail_w = arena.animate_spring(0x5356_4F43, if state.open { 244.0 } else { 0.0 });

let shell = ui!(arena, theme =>
    Row(
        w_full,
        bg: theme.colors.canvas,
        children: [
            if rail_w > 1.0 { Column(w: rail_w, clip, bg: theme.colors.surface, children: nav_items) },
            Column(grow: 1.0, min_w: 0.0, p: 18.0, children: [offcanvas_header, full_bleed_canvas]),
        ],
    )
);"#,
    r#"use eayui_components::{Icon, IconKind, ui};

let right_w = arena.animate_spring(0x5356_5254, if state.right_open { 252.0 } else { 0.0 });

let shell = ui!(arena, theme =>
    Row(
        w_full,
        bg: theme.colors.canvas,
        children: [
            Column(grow: 1.0, min_w: 0.0, p: 18.0, children: [doc_header, canvas_preview]),
            if right_w > 1.0 { Column(w: right_w, clip, bg: theme.colors.surface, p: 12.0, children: inspector_panels) },
        ],
    )
);"#,
];

const BUILDER_SNIPPETS: [&str; 5] = [
    r#"let widths = [224.0_f32, 256.0, 304.0, 352.0];
let rail_w = arena.animate_spring(0x5356_4357, widths[state.width_idx]);
let rail = div().col().w(rail_w).min_w(rail_w).max_w(rail_w).bg(c.surface).p(12.0).children(groups).build(arena);
let main = div().col().grow(1.0).min_w(0.0).p(18.0).children([header, table]).build(arena);
div().row().w_full().bg(c.canvas).border(1.0, c.border).rounded(t.radius.lg).children([rail, main]).build(arena)"#,
    r#"let rail = div()
    .col()
    .w(if collapsed { 58.0 } else { 236.0 })
    .p(10.0)
    .rounded(14.0)
    .bg(c.surface)
    .border(1.0, c.border)
    .shadow_lg()
    .children(nav_items)
    .build(arena);
div().row().w_full().p(12.0).gap(14.0).bg(c.canvas).children([rail, main_workspace]).build(arena)"#,
    r#"let inset_card = div()
    .col()
    .grow(1.0)
    .min_w(0.0)
    .p(18.0)
    .rounded(14.0)
    .bg(c.surface)
    .border(1.0, c.border)
    .children([header, rows])
    .build(arena);
div().row().w_full().p(12.0).gap(12.0).bg(c.canvas).children([flush_rail, inset_card]).build(arena)"#,
    r#"let rail_w = arena.animate_spring(0x5356_4F43, if open { 244.0 } else { 0.0 });
let mut cols = Vec::new();
if rail_w > 1.0 {
    cols.push(div().col().w(rail_w).clip().bg(c.surface).children(nav_items).build(arena));
}
cols.push(div().col().grow(1.0).min_w(0.0).p(18.0).children([header, workspace]).build(arena));
div().row().w_full().bg(c.canvas).children(cols).build(arena)"#,
    r#"let right_w = arena.animate_spring(0x5356_5254, if right_open { 252.0 } else { 0.0 });
let mut cols = vec![div().col().grow(1.0).min_w(0.0).p(18.0).children([header, canvas]).build(arena)];
if right_w > 1.0 {
    cols.push(div().col().w(right_w).clip().bg(c.surface).p(12.0).children(inspector).build(arena));
}
div().row().w_full().bg(c.canvas).children(cols).build(arena)"#,
];

impl DocsApp {
    /// Handles interactive clicks originating from the 5 `Sidebar -> Variants` blocks.
    pub(crate) fn handle_sidebar_variants_action(&mut self, action_id: ActionId) -> bool {
        let sv = &mut self.blocks.sv;
        match action_id {
            id if (ACT_SV_CW_WIDTH_BASE..ACT_SV_CW_WIDTH_BASE + 4).contains(&id) => {
                sv.cw_width_idx = (id - ACT_SV_CW_WIDTH_BASE) as usize;
                sv.cw_collapsed = false;
                true
            }
            id if (ACT_SV_CW_ITEM_BASE..ACT_SV_CW_ITEM_BASE + 10).contains(&id) => {
                sv.cw_item = (id - ACT_SV_CW_ITEM_BASE) as usize;
                true
            }
            ACT_SV_CW_COLLAPSE => {
                sv.cw_collapsed = !sv.cw_collapsed;
                true
            }
            id if (ACT_SV_FL_ITEM_BASE..ACT_SV_FL_ITEM_BASE + 6).contains(&id) => {
                sv.fl_item = (id - ACT_SV_FL_ITEM_BASE) as usize;
                true
            }
            ACT_SV_FL_COLLAPSE => {
                sv.fl_collapsed = !sv.fl_collapsed;
                true
            }
            id if (ACT_SV_FL_ELEV_BASE..ACT_SV_FL_ELEV_BASE + 3).contains(&id) => {
                sv.fl_elev = (id - ACT_SV_FL_ELEV_BASE) as usize;
                true
            }
            id if (ACT_SV_IN_ITEM_BASE..ACT_SV_IN_ITEM_BASE + 5).contains(&id) => {
                sv.in_item = (id - ACT_SV_IN_ITEM_BASE) as usize;
                true
            }
            ACT_SV_IN_COLLAPSE => {
                sv.in_collapsed = !sv.in_collapsed;
                true
            }
            id if (ACT_SV_IN_PAD_BASE..ACT_SV_IN_PAD_BASE + 3).contains(&id) => {
                sv.in_pad_idx = (id - ACT_SV_IN_PAD_BASE) as usize;
                true
            }
            ACT_SV_OC_TOGGLE => {
                sv.oc_open = !sv.oc_open;
                true
            }
            id if (ACT_SV_OC_MODE_BASE..ACT_SV_OC_MODE_BASE + 2).contains(&id) => {
                sv.oc_overlay = (id - ACT_SV_OC_MODE_BASE) == 1;
                sv.oc_open = true;
                true
            }
            id if (ACT_SV_OC_ITEM_BASE..ACT_SV_OC_ITEM_BASE + 5).contains(&id) => {
                sv.oc_item = (id - ACT_SV_OC_ITEM_BASE) as usize;
                true
            }
            ACT_SV_RT_TOGGLE => {
                sv.rt_open = !sv.rt_open;
                true
            }
            id if (ACT_SV_RT_STYLE_BASE..ACT_SV_RT_STYLE_BASE + 2).contains(&id) => {
                sv.rt_floating = (id - ACT_SV_RT_STYLE_BASE) == 1;
                sv.rt_open = true;
                true
            }
            id if (ACT_SV_RT_ITEM_BASE..ACT_SV_RT_ITEM_BASE + 5).contains(&id) => {
                sv.rt_item = (id - ACT_SV_RT_ITEM_BASE) as usize;
                true
            }
            _ => false,
        }
    }
}

pub(in crate::blocks::sidebar) fn pill_btn(
    arena: &mut UiArena,
    t: &EayTheme,
    label: &str,
    active: bool,
    action: impl Into<eayui_core::Action>,
) -> NodeId {
    let c = &t.colors;
    let lbl = text_medium(
        arena,
        label,
        if active { c.text } else { c.text_muted },
        11.5,
    );
    let mut btn = div()
        .row()
        .items_center()
        .px(9.0)
        .py(4.5)
        .rounded(t.radius.sm)
        .hover_bg(c.elevated)
        .cursor(CursorStyle::Pointer)
        .on_click(action)
        .child(text_no_wrap(arena, lbl));
    if active {
        btn = btn.bg(c.elevated).border(1.0, c.border);
    }
    btn.build(arena)
}

pub(in crate::blocks::sidebar) fn icon_toggle_btn(
    arena: &mut UiArena,
    t: &EayTheme,
    icon: IconKind,
    action: impl Into<eayui_core::Action>,
) -> NodeId {
    let c = &t.colors;
    div()
        .row()
        .w(26.0)
        .h(26.0)
        .shrink_0()
        .items_center()
        .justify_center()
        .rounded(t.radius.sm)
        .border(1.0, c.border)
        .hover_bg(c.elevated)
        .cursor(CursorStyle::Pointer)
        .on_click(action)
        .child(
            Icon::new(icon)
                .size(13.5)
                .color(c.text_muted)
                .build(arena, t),
        )
        .build(arena)
}

pub(in crate::blocks::sidebar) fn mini_metric(
    arena: &mut UiArena,
    t: &EayTheme,
    k: &str,
    v: &str,
    sub: &str,
) -> NodeId {
    let c = &t.colors;
    div()
        .col()
        .grow(1.0)
        .basis(0.0)
        .min_w(130.0)
        .gap(4.0)
        .p(12.0)
        .rounded(t.radius.md)
        .bg(c.surface)
        .border(1.0, c.border)
        .children([
            text(arena, k, c.text_muted, 11.0),
            text_semibold(arena, v, c.text, 16.0),
            text(arena, sub, c.text_muted, 10.5),
        ])
        .build(arena)
}
