//! Left documentation sidebar with section icons and active rails.

use crate::catalog::{COMPONENTS, Category};
use crate::sidebar_icons::{category_icon, component_icon};
use crate::{
    ACT_NAV_BENCHMARKS, ACT_NAV_CHANGELOG, ACT_NAV_COMPONENTS, ACT_NAV_DOCS, ACT_NAV_HOME,
    ACT_NAV_MOTION, ACT_NAV_THEMES, ACT_NAV_TYPESET, ACT_SELECT_COMPONENT_BASE,
    ACT_SIDEBAR_SECTION_BASE, DocsApp, Route, SCROLL_SIDEBAR,
};
use eayui_components::{Icon, IconKind};
use eayui_core::{ActionId, EayTheme, NodeId, UiArena, div, text, text_medium, text_semibold};

impl DocsApp {
    /// Renders the left documentation sidebar with iconed category groups.
    pub(crate) fn render_left_sidebar(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let mut nodes = Vec::new();

        let gs_open = self.sidebar_sections_open[0];
        nodes.push(section_header(
            arena,
            t,
            "Getting Started",
            IconKind::Rocket,
            gs_open,
            ACT_SIDEBAR_SECTION_BASE,
        ));
        if let Some(gs_box) = arena.collapsible_box(0xD0C5_5EC0_0000_0000, gs_open, |arena| {
            let items = [
                sidebar_link(
                    arena,
                    t,
                    "Overview",
                    IconKind::Home,
                    self.route == Route::Home,
                    ACT_NAV_HOME,
                ),
                sidebar_link(
                    arena,
                    t,
                    "Introduction",
                    IconKind::BookOpen,
                    self.route == Route::Docs,
                    ACT_NAV_DOCS,
                ),
                sidebar_link(
                    arena,
                    t,
                    &format!("All Components ({})", COMPONENTS.len()),
                    IconKind::Blocks,
                    self.route == Route::ComponentsIndex,
                    ACT_NAV_COMPONENTS,
                ),
                sidebar_link(
                    arena,
                    t,
                    "Typeset",
                    IconKind::TypeOutline,
                    self.route == Route::Typeset,
                    ACT_NAV_TYPESET,
                ),
                sidebar_link(
                    arena,
                    t,
                    "Motion & Transitions",
                    IconKind::Orbit,
                    self.route == Route::Motion,
                    ACT_NAV_MOTION,
                ),
                sidebar_link(
                    arena,
                    t,
                    "Theming",
                    IconKind::Palette,
                    self.route == Route::Themes,
                    ACT_NAV_THEMES,
                ),
                sidebar_link(
                    arena,
                    t,
                    "Benchmarks",
                    IconKind::Zap,
                    self.route == Route::Benchmarks,
                    ACT_NAV_BENCHMARKS,
                ),
                sidebar_link(
                    arena,
                    t,
                    "Changelog",
                    IconKind::History,
                    self.route == Route::Changelog,
                    ACT_NAV_CHANGELOG,
                ),
            ];
            div().col().w_full().gap(2.0).children(items).build(arena)
        }) {
            nodes.push(gs_box);
        }

        let ai_sec_idx = Category::ALL.len() + 1;
        let ai_open = self.sidebar_sections_open[ai_sec_idx] || self.route == Route::Ai;
        nodes.push(section_header(
            arena,
            t,
            "AI Components",
            IconKind::BrainCircuit,
            ai_open,
            ACT_SIDEBAR_SECTION_BASE + ai_sec_idx as u64,
        ));
        if let Some(ai_box) = arena.collapsible_box(
            0xD0C5_5EC0_0000_0000 + ai_sec_idx as u64,
            ai_open,
            |arena| self.render_ai_sidebar_links(arena),
        ) {
            nodes.push(ai_box);
        }

        for (cat_idx, cat) in Category::ALL.into_iter().enumerate() {
            let sec_idx = cat_idx + 1;
            let is_open = self.sidebar_sections_open[sec_idx];
            nodes.push(section_header(
                arena,
                t,
                cat.label(),
                category_icon(cat),
                is_open,
                ACT_SIDEBAR_SECTION_BASE + sec_idx as u64,
            ));

            if let Some(cat_box) =
                arena.collapsible_box(0xD0C5_5EC0_0000_0000 + sec_idx as u64, is_open, |arena| {
                    let mut cat_items = Vec::new();
                    for (idx, doc) in COMPONENTS.iter().enumerate() {
                        if doc.category == cat {
                            let is_active = self.route == Route::ComponentDetail(doc.id);
                            cat_items.push(sidebar_link(
                                arena,
                                t,
                                doc.name,
                                component_icon(doc.id),
                                is_active,
                                ACT_SELECT_COMPONENT_BASE + idx as u64,
                            ));
                        }
                    }
                    div()
                        .col()
                        .w_full()
                        .gap(2.0)
                        .children(cat_items)
                        .build(arena)
                })
            {
                nodes.push(cat_box);
            }
        }

        div()
            .col()
            .w(236.0)
            .min_w(236.0)
            .max_w(236.0)
            .shrink_0()
            .h_full()
            .min_h(0.0)
            .px(12.0)
            .py(t.space.lg)
            .gap(2.0)
            .bg(c.canvas)
            .scroll_y(SCROLL_SIDEBAR)
            .children(nodes)
            .build(arena)
    }
}

/// Section header row with leading icon + chevron toggle.
fn section_header(
    arena: &mut UiArena,
    theme: &EayTheme,
    label: &str,
    icon: IconKind,
    open: bool,
    action: ActionId,
) -> NodeId {
    let c = &theme.colors;
    let glyph = Icon::new(icon)
        .size(13.0)
        .color(c.text_muted)
        .build(arena, theme);
    let title = text_semibold(arena, label, c.text, theme.type_scale.small);
    let left = div()
        .row()
        .items_center()
        .gap(8.0)
        .children([glyph, title])
        .build(arena);
    let chev = Icon::new(if open {
        IconKind::ChevronDown
    } else {
        IconKind::ChevronRight
    })
    .size(12.0)
    .color(c.text_muted)
    .build(arena, theme);
    div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .gap(6.0)
        .px(theme.space.sm)
        .py(6.0)
        .rounded(theme.radius.sm)
        .hover_bg(c.elevated)
        .on_click(action)
        .children([left, chev])
        .build(arena)
}

/// Sidebar nav link with leading icon and an accent rail when active.
pub(crate) fn sidebar_link(
    arena: &mut UiArena,
    theme: &EayTheme,
    label: &str,
    icon: IconKind,
    active: bool,
    action: ActionId,
) -> NodeId {
    let c = &theme.colors;
    let icon_color = if active { c.accent } else { c.text_muted };
    let glyph = Icon::new(icon)
        .size(13.0)
        .color(icon_color)
        .build(arena, theme);
    let lbl = if active {
        text_medium(arena, label, c.text, theme.type_scale.small)
    } else {
        text(arena, label, c.text_muted, theme.type_scale.small)
    };
    let rail = div()
        .w(2.0)
        .h(14.0)
        .rounded(1.0)
        .bg(if active { c.accent } else { c.canvas })
        .build(arena);
    let mut row = div()
        .row()
        .w_full()
        .items_center()
        .gap(8.0)
        .px(theme.space.sm)
        .py(5.0)
        .rounded(theme.radius.sm)
        .hover_bg(c.elevated)
        .on_click(action)
        .children([rail, glyph, lbl]);
    if active {
        row = row.bg(c.elevated);
    }
    row.build(arena)
}
