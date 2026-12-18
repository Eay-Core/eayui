//! Left documentation sidebar with section icons and active rails.

use crate::blocks::explorer_sidebar::render_sidebar_search_pill;
use crate::catalog::{COMPONENTS, Category};
use crate::detail_sections::render_explorer_switcher_menu;
use crate::fields::FIELD_SIDEBAR_SEARCH;
use crate::pages_components::component_matches_query;
use crate::sidebar_icons::{category_icon, component_icon};
use crate::{
    ACT_NAV_BENCHMARKS, ACT_NAV_CHANGELOG, ACT_NAV_COMPONENTS, ACT_NAV_DOCS, ACT_NAV_HOME,
    ACT_NAV_MOTION, ACT_NAV_SKILLS, ACT_NAV_THEMES, ACT_NAV_TYPESET, ACT_SELECT_COMPONENT_BASE,
    ACT_SIDEBAR_CLEAR_SEARCH, ACT_SIDEBAR_SECTION_BASE, ACT_TOGGLE_DOCS_SIDEBAR,
    ACT_TOGGLE_SIDEBAR_SWITCHER, DocsApp, Route, SCROLL_SIDEBAR,
};
use eayui_components::{
    Icon, IconKind, SidebarResizeState, SidebarSide, build_sidebar_resize_handle,
};
use eayui_core::{
    ActionId, CursorStyle, EayTheme, NodeId, UiArena, div, text, text_medium, text_mono,
    text_no_wrap, text_semibold,
};

/// Tracking keys for the sticky section header (sidebar viewport, last scroll
/// offset, and one per section header).
const STICKY_VIEW_KEY: u64 = 0x5EC7_1C00_0000_0000;
const STICKY_SCROLL_KEY: u64 = 0x5EC7_1C00_0000_0001;
const STICKY_HDR_KEY: u64 = 0x5EC7_1C00_0000_0100;

/// A section header as rendered in the sidebar, kept so it can be re-drawn
/// pinned at the top.
type HeaderSpec = (usize, &'static str, IconKind, bool, usize, ActionId);

impl DocsApp {
    /// Renders the left documentation sidebar with spring collapse, drag-to-resize,
    /// pinned top search filter, and iconed collapsible category groups.
    pub(crate) fn render_left_sidebar(
        &self,
        arena: &mut UiArena,
        anim_w: f32,
        open_t: f32,
        resize: SidebarResizeState,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let query = self.sidebar_query.trim();
        let searching = !query.is_empty();
        let q_lower = query.to_ascii_lowercase();

        // Pinned top switcher: [Components | 161 ^v] + [PanelLeftClose] + live "Filter components" pill
        let hdr_ic = Icon::new(IconKind::Blocks)
            .size(14.0)
            .color(c.text)
            .build(arena, t);
        let hdr_lbl = text_semibold(arena, "Components", c.text, 13.0);
        let cnt_lbl = text_mono(arena, format!("{}", COMPONENTS.len()), c.text_muted, 11.0);
        let hdr_pill = div()
            .row()
            .grow(1.0)
            .min_w(0.0)
            .items_center()
            .justify_between()
            .px(10.0)
            .py(7.0)
            .rounded(t.radius.md)
            .bg(c.elevated.with_alpha(if self.nav.glass { 0.36 } else { 0.65 }))
            .border(1.0, c.border.with_alpha(if self.nav.glass { 0.55 } else { 1.0 }))
            .hover_bg(c.hover)
            .cursor(CursorStyle::Pointer)
            .on_click(ACT_TOGGLE_SIDEBAR_SWITCHER)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children([hdr_ic, text_no_wrap(arena, hdr_lbl)])
                    .build(arena),
                div()
                    .row()
                    .items_center()
                    .gap(5.0)
                    .children([
                        text_no_wrap(arena, cnt_lbl),
                        Icon::new(IconKind::ChevronsUpDown)
                            .size(12.0)
                            .color(c.text_muted)
                            .build(arena, t),
                    ])
                    .build(arena),
            ])
            .build(arena);

        let collapse_btn = div()
            .row()
            .w(30.0)
            .h(30.0)
            .shrink_0()
            .items_center()
            .justify_center()
            .rounded(t.radius.md)
            .border(1.0, c.border)
            .hover_bg(c.hover)
            .cursor(CursorStyle::Pointer)
            .on_click(ACT_TOGGLE_DOCS_SIDEBAR)
            .child(
                Icon::new(IconKind::PanelLeftClose)
                    .size(14.0)
                    .color(c.text_muted)
                    .build(arena, t),
            )
            .build(arena);

        let top_row = div()
            .row()
            .w_full()
            .items_center()
            .gap(6.0)
            .children([hdr_pill, collapse_btn])
            .build(arena);

        let search_pill = render_sidebar_search_pill(
            arena,
            t,
            FIELD_SIDEBAR_SEARCH,
            &self.sidebar_query,
            "Filter components",
            ACT_SIDEBAR_CLEAR_SEARCH,
        );

        let mut pinned_kids = vec![top_row];
        if let Some(menu) = arena.collapsible_box(
            0xD0C5_5017_0001,
            self.detail_ui.switcher_open,
            |arena| render_explorer_switcher_menu(arena, t, true),
        ) {
            pinned_kids.push(menu);
        }
        pinned_kids.push(search_pill);

        let pinned_top = div()
            .col()
            .w_full()
            .gap(8.0)
            .px(10.0)
            .pt(10.0)
            .pb(8.0)
            .border_sides(eayui_core::BorderSides::only(
                0.0,
                0.0,
                1.0,
                0.0,
                c.border.with_alpha(if self.nav.glass { 0.5 } else { 1.0 }),
            ))
            .children(pinned_kids)
            .build(arena);

        let mut nodes = Vec::new();
        let mut headers: Vec<HeaderSpec> = Vec::new();
        let mut matched_any = false;

        let gs_entries: [(&str, IconKind, bool, ActionId); 9] = [
            ("Overview", IconKind::Home, self.route == Route::Home, ACT_NAV_HOME),
            ("Introduction", IconKind::BookOpen, self.route == Route::Docs, ACT_NAV_DOCS),
            (
                "All Components",
                IconKind::Blocks,
                self.route == Route::ComponentsIndex,
                ACT_NAV_COMPONENTS,
            ),
            ("Typeset", IconKind::TypeOutline, self.route == Route::Typeset, ACT_NAV_TYPESET),
            ("Motion & Transitions", IconKind::Orbit, self.route == Route::Motion, ACT_NAV_MOTION),
            ("Theming", IconKind::Palette, self.route == Route::Themes, ACT_NAV_THEMES),
            ("Benchmarks", IconKind::Zap, self.route == Route::Benchmarks, ACT_NAV_BENCHMARKS),
            ("AI Agent Skills", IconKind::Sparkles, self.route == Route::Skills, ACT_NAV_SKILLS),
            ("Changelog", IconKind::History, self.route == Route::Changelog, ACT_NAV_CHANGELOG),
        ];
        let gs_filtered: Vec<_> = gs_entries
            .into_iter()
            .filter(|(lbl, _, _, _)| !searching || lbl.to_ascii_lowercase().contains(&q_lower))
            .collect();
        if !gs_filtered.is_empty() {
            matched_any = true;
            let gs_open = searching || self.sidebar_sections_open[0];
            let spec = (
                0,
                "Getting Started",
                IconKind::Rocket,
                gs_open,
                gs_filtered.len(),
                ACT_SIDEBAR_SECTION_BASE,
            );
            nodes.push(tracked_header(arena, t, spec));
            headers.push(spec);
            if let Some(gs_box) = arena.collapsible_box(0xD0C5_5EC0_0000_0000, gs_open, |arena| {
                let items: Vec<NodeId> = gs_filtered
                    .iter()
                    .map(|&(lbl, ic, active, act)| {
                        let display = if lbl == "All Components" {
                            format!("All Components ({})", COMPONENTS.len())
                        } else {
                            lbl.to_string()
                        };
                        sidebar_link(arena, t, &display, ic, active, act)
                    })
                    .collect();
                div().col().w_full().gap(2.0).children(items).build(arena)
            }) {
                nodes.push(gs_box);
            }
        }

        if !searching || "ai components chat prompt agent".contains(&q_lower) {
            matched_any = true;
            let ai_sec_idx = Category::ALL.len() + 1;
            let ai_open = searching || self.sidebar_sections_open[ai_sec_idx] || self.route == Route::Ai;
            let spec = (
                ai_sec_idx,
                "AI Components",
                IconKind::BrainCircuit,
                ai_open,
                6,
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
        }

        for (cat_idx, cat) in Category::ALL.into_iter().enumerate() {
            let matching_docs: Vec<(usize, &_)> = COMPONENTS
                .iter()
                .enumerate()
                .filter(|(_, doc)| {
                    doc.category == cat && (!searching || component_matches_query(doc, query))
                })
                .collect();
            if searching && matching_docs.is_empty() {
                continue;
            }
            matched_any = true;
            let sec_idx = cat_idx + 1;
            let is_open = searching || self.sidebar_sections_open[sec_idx];
            let spec = (
                sec_idx,
                cat.label(),
                category_icon(cat),
                is_open,
                matching_docs.len(),
                ACT_SIDEBAR_SECTION_BASE + sec_idx as u64,
            );
            nodes.push(tracked_header(arena, t, spec));
            headers.push(spec);

            if let Some(cat_box) =
                arena.collapsible_box(0xD0C5_5EC0_0000_0000 + sec_idx as u64, is_open, |arena| {
                    let cat_items: Vec<NodeId> = matching_docs
                        .iter()
                        .map(|&(idx, doc)| {
                            let is_active = self.route == Route::ComponentDetail(doc.id);
                            sidebar_link(
                                arena,
                                t,
                                doc.name,
                                component_icon(doc.id),
                                is_active,
                                ACT_SELECT_COMPONENT_BASE + idx as u64,
                            )
                        })
                        .collect();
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

        if !matched_any {
            let msg = text(
                arena,
                format!("No components matching \"{}\"", query),
                c.text_muted,
                12.0,
            );
            let clear_lbl = text_medium(arena, "Clear filter", c.accent, 11.5);
            let clear_btn = div()
                .row()
                .px(10.0)
                .py(4.0)
                .rounded(t.radius.sm)
                .border(1.0, c.border)
                .hover_bg(c.hover)
                .cursor(CursorStyle::Pointer)
                .on_click(ACT_SIDEBAR_CLEAR_SEARCH)
                .child(text_no_wrap(arena, clear_lbl))
                .build(arena);
            nodes.push(
                div()
                    .col()
                    .w_full()
                    .items_center()
                    .gap(8.0)
                    .py(20.0)
                    .px(8.0)
                    .children([msg, clear_btn])
                    .build(arena),
            );
        }

        let pinned = if searching {
            None
        } else {
            sticky_header(arena, t, &headers, 0.0, self.nav.glass)
        };
        let list = div()
            .col()
            .w_full()
            .h_full()
            .min_h(0.0)
            .px(10.0)
            .py(10.0)
            .gap(2.0)
            .scroll_y(SCROLL_SIDEBAR)
            .track_bounds(STICKY_VIEW_KEY)
            .children(nodes)
            .build(arena);
        let mut scroll_layer = vec![list];
        scroll_layer.extend(pinned);
        let scroll_host = div()
            .col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .clip()
            .children(scroll_layer)
            .build(arena);

        let mut card_kids = vec![pinned_top, scroll_host];
        if open_t > 0.85 {
            card_kids.push(build_sidebar_resize_handle(
                arena,
                t,
                SidebarSide::Left,
                resize.action,
                resize.dragging,
            ));
        }
        let card = floating_panel(arena, t, self.nav.glass)
            .h_full()
            .min_h(0.0)
            .children(card_kids)
            .build(arena);
        div()
            .col()
            .w(anim_w)
            .min_w(anim_w)
            .max_w(anim_w)
            .shrink_0()
            .h_full()
            .min_h(0.0)
            .clip()
            .opacity(open_t)
            .pl(PANEL_INSET * open_t)
            .py(PANEL_INSET)
            .pt(PANEL_INSET + self.glass_top())
            .child(card)
            .build(arena)
    }
}

/// Gap between the floating side panels and the header / window edges.
pub(crate) const PANEL_INSET: f32 = 12.0;

/// Rounded, bordered card that the docs side rails float in ("inset" sidebar).
/// Automatically switches to tuned Liquid Glass when app-wide `glass` mode is enabled.
pub(crate) fn floating_panel(
    arena: &mut UiArena,
    theme: &EayTheme,
    glass: bool,
) -> eayui_core::DivBuilder {
    let c = &theme.colors;
    let base = div()
        .col()
        .w_full()
        .clip()
        .rounded(theme.radius.lg.max(12.0));
    if glass {
        let opt = crate::blocks::Tune::read(arena).tuned(
            eayui_components::LiquidGlass::REGULAR.dark(theme.is_dark()),
            false,
        );
        return base
            .bg(c
                .surface
                .with_alpha(if theme.is_dark() { 0.20 } else { 0.36 }))
            .border(1.0, c.border_strong.with_alpha(0.50))
            .liquid_glass(opt);
    }
    base.bg(c
        .surface
        .with_alpha(if theme.is_dark() { 0.72 } else { 0.86 }))
        .border(1.0, c.border)
}

/// Section header wrapped so its bounds are tracked for the sticky copy.
fn tracked_header(arena: &mut UiArena, theme: &EayTheme, spec: HeaderSpec) -> NodeId {
    let (idx, label, icon, open, count, action) = spec;
    let hdr = section_header(arena, theme, label, icon, open, count, action);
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
    glass: bool,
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
    let (_, label, icon, open, count, action) = headers[i];
    let hdr = section_header(arena, theme, label, icon, open, count, action);
    let c = &theme.colors;
    let mut box_b = div()
        .absolute()
        .inset(Some(top_pad), Some(0.0), None, Some(0.0))
        .px(12.0)
        .translate(0.0, push)
        .bg(if glass {
            c.surface.with_alpha(if theme.is_dark() { 0.45 } else { 0.62 })
        } else {
            c.surface
        })
        .border_sides(eayui_core::BorderSides::only(
            0.0,
            0.0,
            1.0,
            0.0,
            c.border.with_alpha(if glass { 0.5 } else { 1.0 }),
        ))
        .child(hdr);
    if glass {
        box_b = box_b.backdrop_blur(10.0);
    }
    Some(box_b.build(arena))
}

/// Index and height of the last header that has scrolled above the top edge
/// (`tops` are viewport-relative `(top, height)`).
fn sticky_index(tops: &[Option<(f32, f32)>]) -> Option<(usize, f32)> {
    tops.iter()
        .enumerate()
        .rev()
        .find_map(|(i, t)| t.filter(|&(top, _)| top < -0.5).map(|(_, h)| (i, h)))
}

/// Section header row with leading chevron/icon and right-aligned item count.
fn section_header(
    arena: &mut UiArena,
    theme: &EayTheme,
    label: &str,
    icon: IconKind,
    open: bool,
    count: usize,
    action: ActionId,
) -> NodeId {
    let c = &theme.colors;
    let chev = Icon::new(if open {
        IconKind::ChevronDown
    } else {
        IconKind::ChevronRight
    })
    .size(11.5)
    .color(c.text_muted)
    .build(arena, theme);
    let glyph = Icon::new(icon)
        .size(12.5)
        .color(c.text_muted)
        .build(arena, theme);
    let title = text_semibold(arena, label, c.text, theme.type_scale.small);
    let left = div()
        .row()
        .items_center()
        .gap(6.0)
        .min_w(0.0)
        .children([chev, glyph, text_no_wrap(arena, title)])
        .build(arena);
    let cnt = text_mono(arena, format!("{count}"), c.text_muted, 10.5);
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
        .cursor(CursorStyle::Pointer)
        .on_click(action)
        .children([left, text_no_wrap(arena, cnt)])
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
