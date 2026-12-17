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

/// Tracking keys for the sticky section header (sidebar viewport, last scroll
/// offset, and one per section header).
const STICKY_VIEW_KEY: u64 = 0x5EC7_1C00_0000_0000;
const STICKY_SCROLL_KEY: u64 = 0x5EC7_1C00_0000_0001;
const STICKY_HDR_KEY: u64 = 0x5EC7_1C00_0000_0100;

/// A section header as rendered in the sidebar, kept so it can be re-drawn
/// pinned at the top.
type HeaderSpec = (usize, &'static str, IconKind, bool, ActionId);

impl DocsApp {
    /// Renders the left documentation sidebar with iconed category groups.
    pub(crate) fn render_left_sidebar(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let mut nodes = Vec::new();

        let mut headers: Vec<HeaderSpec> = Vec::new();
        let gs_open = self.sidebar_sections_open[0];
        let spec = (
            0,
            "Getting Started",
            IconKind::Rocket,
            gs_open,
            ACT_SIDEBAR_SECTION_BASE,
        );
        nodes.push(tracked_header(arena, t, spec));
        headers.push(spec);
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
        let spec = (
            ai_sec_idx,
            "AI Components",
            IconKind::BrainCircuit,
            ai_open,
            ACT_SIDEBAR_SECTION_BASE + ai_sec_idx as u64,
        );
        nodes.push(tracked_header(arena, t, spec));
        headers.push(spec);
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
            let spec = (
                sec_idx,
                cat.label(),
                category_icon(cat),
                is_open,
                ACT_SIDEBAR_SECTION_BASE + sec_idx as u64,
            );
            nodes.push(tracked_header(arena, t, spec));
            headers.push(spec);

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

        let pinned = sticky_header(arena, t, &headers, 0.0);
        let list = div()
            .col()
            .w_full()
            .h_full()
            .min_h(0.0)
            .px(12.0)
            .py(t.space.md)
            .gap(2.0)
            .scroll_y(SCROLL_SIDEBAR)
            .track_bounds(STICKY_VIEW_KEY)
            .children(nodes)
            .build(arena);
        let mut outer = vec![list];
        outer.extend(pinned);
        let card = floating_panel(t)
            .h_full()
            .min_h(0.0)
            .children(outer)
            .build(arena);
        div()
            .col()
            .w(248.0)
            .min_w(248.0)
            .max_w(248.0)
            .shrink_0()
            .h_full()
            .min_h(0.0)
            .pl(PANEL_INSET)
            .py(PANEL_INSET)
            .pt(PANEL_INSET + self.glass_top())
            .child(card)
            .build(arena)
    }
}

/// Gap between the floating side panels and the header / window edges.
pub(crate) const PANEL_INSET: f32 = 12.0;

/// Rounded, bordered card that the docs side rails float in ("inset" sidebar).
pub(crate) fn floating_panel(theme: &EayTheme) -> eayui_core::DivBuilder {
    let c = &theme.colors;
    div()
        .col()
        .w_full()
        .clip()
        .rounded(theme.radius.lg.max(12.0))
        .bg(c
            .surface
            .with_alpha(if theme.is_dark() { 0.72 } else { 0.86 }))
        .border(1.0, c.border)
}

/// Section header wrapped so its bounds are tracked for the sticky copy.
fn tracked_header(arena: &mut UiArena, theme: &EayTheme, spec: HeaderSpec) -> NodeId {
    let (idx, label, icon, open, action) = spec;
    let hdr = section_header(arena, theme, label, icon, open, action);
    div()
        .w_full()
        .track_bounds(STICKY_HDR_KEY + idx as u64)
        .child(hdr)
        .build(arena)
}

/// Pinned copy of the section header whose section is scrolled under the top
/// edge, pushed up by the next header as it arrives (CSS `position: sticky`).
fn sticky_header(
    arena: &mut UiArena,
    theme: &EayTheme,
    headers: &[HeaderSpec],
    top_pad: f32,
) -> Option<NodeId> {
    let now = arena.visual_scroll_offset(SCROLL_SIDEBAR);
    // Header bounds are from last frame's layout, taken at last frame's scroll.
    let prev = arena.auto_f32(STICKY_SCROLL_KEY, now);
    arena.set_auto_f32(STICKY_SCROLL_KEY, now);
    let view_top = arena.tracked_bounds(STICKY_VIEW_KEY)?.y;
    let tops: Vec<Option<(f32, f32)>> = headers
        .iter()
        .map(|h| {
            arena
                .tracked_bounds(STICKY_HDR_KEY + h.0 as u64)
                .map(|r| (r.y - view_top - top_pad + prev - now, r.height))
        })
        .collect();
    let (i, h) = sticky_index(&tops)?;
    let push = tops[i + 1..]
        .iter()
        .flatten()
        .next()
        .map_or(0.0, |&(next_top, _)| (next_top - h).min(0.0));
    let (_, label, icon, open, action) = headers[i];
    let hdr = section_header(arena, theme, label, icon, open, action);
    let c = &theme.colors;
    Some(
        div()
            .absolute()
            .inset(Some(top_pad), Some(0.0), None, Some(0.0))
            .px(12.0)
            .translate(0.0, push)
            .bg(c.surface)
            .border_sides(eayui_core::BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
            .child(hdr)
            .build(arena),
    )
}

/// Index and height of the last header that has scrolled above the top edge
/// (`tops` are viewport-relative `(top, height)`).
fn sticky_index(tops: &[Option<(f32, f32)>]) -> Option<(usize, f32)> {
    tops.iter()
        .enumerate()
        .rev()
        .find_map(|(i, t)| t.filter(|&(top, _)| top < -0.5).map(|(_, h)| (i, h)))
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

#[cfg(test)]
mod tests {
    use super::sticky_index;

    #[test]
    fn sticky_should_pin_the_last_header_above_the_top() {
        assert_eq!(
            sticky_index(&[Some((10.0, 30.0)), Some((200.0, 30.0))]),
            None
        );
        let tops = [
            Some((-300.0, 30.0)),
            Some((-40.0, 28.0)),
            Some((90.0, 30.0)),
        ];
        assert_eq!(sticky_index(&tops), Some((1, 28.0)));
        assert_eq!(sticky_index(&[None, Some((-5.0, 30.0))]), Some((1, 30.0)));
    }
}
