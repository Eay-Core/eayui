//! Upgraded `/docs/components` directory with live search, category filters, and uniform GPU cards.

use crate::catalog::{COMPONENTS, Category, ComponentDoc};
use crate::previews::{
    ACT_COMP_CAT_ALL, ACT_COMP_CAT_BASE, ACT_COMP_SEARCH_CLEAR, ACT_COMP_SEARCH_FOCUS,
};
use crate::{ACT_NAV_HOME, ACT_SELECT_COMPONENT_BASE, ANCHOR_CAT_BASE, DocsApp, FocusedField};
use eayui_components::{Breadcrumb, BreadcrumbItem, Icon, IconKind};
use eayui_core::{
    ActionId, CursorStyle, EayTheme, NodeId, Rgba, UiArena, div, text, text_bold, text_medium,
    text_mono, text_semibold,
};

/// Returns the semantic accent colour and vector icon representing `cat`.
fn category_visuals(theme: &EayTheme, cat: Category) -> (Rgba, IconKind) {
    let c = &theme.colors;
    match cat {
        Category::FormControls => (c.accent, IconKind::Settings),
        Category::LayoutViews => (Rgba::hex(0x8B5CF6), IconKind::Grid),
        Category::Navigation => (Rgba::hex(0x0EA5E9), IconKind::Menu),
        Category::Overlays => (c.warning, IconKind::Sparkles),
        Category::DataDisplay => (c.success, IconKind::HardDrive),
    }
}

/// Returns `true` when `doc` matches the trimmed lowercase search `query`.
pub(crate) fn component_matches_query(doc: &ComponentDoc, query: &str) -> bool {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return true;
    }
    doc.name.to_ascii_lowercase().contains(&q)
        || doc.slug.to_ascii_lowercase().contains(&q)
        || doc.summary.to_ascii_lowercase().contains(&q)
        || doc.category.label().to_ascii_lowercase().contains(&q)
        || doc
            .props
            .iter()
            .any(|(p, _, d)| p.to_ascii_lowercase().contains(&q) || d.to_ascii_lowercase().contains(&q))
}

impl DocsApp {
    /// Returns the first matching component index for Enter-to-open from the Components search bar.
    pub(crate) fn first_filtered_component(&self) -> Option<usize> {
        COMPONENTS.iter().enumerate().find_map(|(idx, doc)| {
            let cat_ok = self
                .components_category
                .is_none_or(|active| doc.category == active);
            (cat_ok && component_matches_query(doc, &self.components_query)).then_some(idx)
        })
    }

    pub(crate) fn render_components_index(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let dark_mode = c.canvas.r < 0.5;
        let query = self.components_query.trim();
        let search_focused = self.focused_field == Some(FocusedField::ComponentsSearch);

        let crumb = Breadcrumb::new([
            BreadcrumbItem::link("Home", ACT_NAV_HOME),
            BreadcrumbItem::current("Components"),
        ])
        .build(arena, t);

        // Compute filtered counts across categories
        let total_matches = COMPONENTS
            .iter()
            .filter(|doc| {
                self.components_category.is_none_or(|cat| doc.category == cat)
                    && component_matches_query(doc, query)
            })
            .count();

        let hero_badge = div()
            .row()
            .items_center()
            .gap(6.0)
            .px(10.0)
            .py(4.0)
            .rounded(t.radius.full)
            .bg(c.accent.with_alpha(if dark_mode { 0.16 } else { 0.12 }))
            .border(1.0, c.accent.with_alpha(0.35))
            .child(div().w(6.0).h(6.0).rounded(t.radius.full).bg(c.accent).build(arena))
            .child(text_mono(
                arena,
                format!("{} GPU components", COMPONENTS.len()),
                c.accent,
                11.0,
            ))
            .build(arena);

        let title_row = div()
            .row()
            .w_full()
            .wrap()
            .items_center()
            .justify_between()
            .gap(t.space.sm)
            .child(text_bold(arena, "Components", c.text, t.type_scale.title))
            .child(hero_badge)
            .build(arena);

        let subtitle = text(
            arena,
            "Browse every GPU-instanced Rust widget in eayui-components. Search by name, slug, or prop, filter by category, and click any card for live interactive previews.",
            c.text_muted,
            t.type_scale.body,
        );

        let toolbar = self.render_components_toolbar(
            arena,
            query,
            search_focused,
            total_matches,
            dark_mode,
        );

        let mut sections = vec![crumb, title_row, subtitle, toolbar];

        if total_matches == 0 {
            sections.push(self.render_components_empty(arena, query));
        } else {
            let cols = if arena.viewport_width >= 1180.0 {
                3
            } else if arena.viewport_width >= 700.0 {
                2
            } else {
                1
            };

            for (cat_idx, cat) in Category::ALL.into_iter().enumerate() {
                if self.components_category.is_some_and(|active| active != cat) {
                    continue;
                }
                let cat_items: Vec<(usize, &ComponentDoc)> = COMPONENTS
                    .iter()
                    .enumerate()
                    .filter(|(_, doc)| doc.category == cat && component_matches_query(doc, query))
                    .collect();
                if cat_items.is_empty() {
                    continue;
                }

                let (cat_col, cat_icon) = category_visuals(t, cat);
                let cat_header = div()
                    .row()
                    .w_full()
                    .mt(if sections.len() > 4 { 10.0 } else { 2.0 })
                    .anchor(ANCHOR_CAT_BASE + cat_idx as u64)
                    .items_center()
                    .gap(10.0)
                    .child(
                        div()
                            .w(26.0)
                            .h(26.0)
                            .row()
                            .items_center()
                            .justify_center()
                            .rounded(t.radius.md)
                            .bg(cat_col.with_alpha(if dark_mode { 0.16 } else { 0.12 }))
                            .border(1.0, cat_col.with_alpha(0.32))
                            .child(Icon::new(cat_icon).size(13.0).color(cat_col).build(arena, t))
                            .build(arena),
                    )
                    .child(text_semibold(arena, cat.label(), c.text, t.type_scale.heading))
                    .child(
                        div()
                            .px(7.0)
                            .py(2.0)
                            .rounded(t.radius.full)
                            .bg(c.surface)
                            .border(1.0, c.border)
                            .child(text_mono(arena, format!("{}", cat_items.len()), c.text_muted, 10.5))
                            .build(arena),
                    )
                    .child(div().grow(1.0).h(1.0).bg(c.border.with_alpha(0.65)).build(arena))
                    .build(arena);
                sections.push(cat_header);

                for chunk in cat_items.chunks(cols) {
                    let mut row_cards = Vec::with_capacity(cols);
                    for &(idx, doc) in chunk {
                        row_cards.push(self.render_component_card(
                            arena,
                            idx,
                            doc,
                            cat_col,
                            cat_icon,
                            dark_mode,
                        ));
                    }
                    for _ in chunk.len()..cols {
                        row_cards.push(div().basis_0().grow(1.0).min_w(0.0).build(arena));
                    }
                    sections.push(
                        div()
                            .row()
                            .w_full()
                            .gap(14.0)
                            .children(row_cards)
                            .build(arena),
                    );
                }
            }
        }

        div()
            .col()
            .w_full()
            .gap(14.0)
            .children(sections)
            .build(arena)
    }

    fn render_components_toolbar(
        &self,
        arena: &mut UiArena,
        query: &str,
        search_focused: bool,
        total_matches: usize,
        dark_mode: bool,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let has_filters = !query.is_empty() || self.components_category.is_some();

        // Left side of search box: magnifier + typed query or placeholder
        let text_node = if self.components_query.is_empty() && !search_focused {
            text(
                arena,
                "Search components by name, category, or prop (e.g. treemap, dialog, formula)...",
                c.text_muted,
                12.5,
            )
        } else if search_focused {
            text(arena, format!("{}|", self.components_query), c.text, 12.5)
        } else {
            text(arena, self.components_query.as_str(), c.text, 12.5)
        };

        let mut right_tools = Vec::new();
        let match_lbl = if has_filters {
            format!("{total_matches} / {}", COMPONENTS.len())
        } else {
            format!("{} total", COMPONENTS.len())
        };
        right_tools.push(
            div()
                .px(8.0)
                .py(3.0)
                .rounded(t.radius.sm)
                .bg(if has_filters {
                    c.accent.with_alpha(0.16)
                } else {
                    c.surface
                })
                .border(1.0, if has_filters { c.accent.with_alpha(0.4) } else { c.border })
                .child(text_mono(
                    arena,
                    match_lbl,
                    if has_filters { c.accent } else { c.text_muted },
                    10.5,
                ))
                .build(arena),
        );
        if !query.is_empty() && total_matches > 0 {
            right_tools.push(
                div()
                    .px(6.0)
                    .py(3.0)
                    .rounded(t.radius.sm)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .child(text_mono(arena, "Enter ↵", c.text_muted, 10.0))
                    .build(arena),
            );
        }
        if has_filters {
            right_tools.push(
                div()
                    .row()
                    .items_center()
                    .gap(4.0)
                    .px(8.0)
                    .py(3.0)
                    .rounded(t.radius.sm)
                    .bg(c.surface)
                    .hover_bg(c.hover)
                    .border(1.0, c.border)
                    .on_click(ACT_COMP_SEARCH_CLEAR)
                    .cursor(CursorStyle::Pointer)
                    .child(Icon::new(IconKind::Close).size(11.0).color(c.text_muted).build(arena, t))
                    .child(text_medium(arena, "Clear", c.text_muted, 10.5))
                    .build(arena),
            );
        }

        let search_box = div()
            .row()
            .w_full()
            .h(42.0)
            .px(12.0)
            .items_center()
            .justify_between()
            .gap(10.0)
            .rounded(t.radius.md)
            .bg(c.canvas)
            .border(
                if search_focused { 1.5 } else { 1.0 },
                if search_focused { c.accent } else { c.border },
            )
            .on_click(ACT_COMP_SEARCH_FOCUS)
            .cursor(CursorStyle::Text)
            .child(
                div()
                    .row()
                    .grow(1.0)
                    .min_w(0.0)
                    .items_center()
                    .gap(9.0)
                    .child(
                        Icon::new(IconKind::Search)
                            .size(15.0)
                            .color(if search_focused { c.accent } else { c.text_muted })
                            .build(arena, t),
                    )
                    .child(text_node)
                    .build(arena),
            )
            .child(div().row().items_center().gap(6.0).children(right_tools).build(arena))
            .build(arena);

        // Category filter chips with live search-filtered counts
        let all_query_count = COMPONENTS
            .iter()
            .filter(|doc| component_matches_query(doc, query))
            .count();
        let all_active = self.components_category.is_none();
        let mut chips = vec![
            div()
                .row()
                .items_center()
                .gap(6.0)
                .px(10.0)
                .py(5.0)
                .rounded(t.radius.full)
                .bg(if all_active { c.accent } else { c.canvas })
                .hover_bg(if all_active { c.accent } else { c.hover })
                .border(1.0, if all_active { c.accent } else { c.border })
                .on_click(ACT_COMP_CAT_ALL)
                .cursor(CursorStyle::Pointer)
                .child(text_medium(
                    arena,
                    "All",
                    if all_active { c.on_accent } else { c.text },
                    11.0,
                ))
                .child(text_mono(
                    arena,
                    format!("{all_query_count}"),
                    if all_active { c.on_accent.with_alpha(0.85) } else { c.text_muted },
                    10.0,
                ))
                .build(arena),
        ];

        for (idx, cat) in Category::ALL.into_iter().enumerate() {
            let count = COMPONENTS
                .iter()
                .filter(|doc| doc.category == cat && component_matches_query(doc, query))
                .count();
            let active = self.components_category == Some(cat);
            let (cat_col, _) = category_visuals(t, cat);
            chips.push(
                div()
                    .row()
                    .items_center()
                    .gap(6.0)
                    .px(10.0)
                    .py(5.0)
                    .rounded(t.radius.full)
                    .bg(if active {
                        cat_col.with_alpha(if dark_mode { 0.22 } else { 0.16 })
                    } else {
                        c.canvas
                    })
                    .hover_bg(if active {
                        cat_col.with_alpha(0.28)
                    } else {
                        c.hover
                    })
                    .border(1.0, if active { cat_col } else { c.border })
                    .on_click(ACT_COMP_CAT_BASE + idx as ActionId)
                    .cursor(CursorStyle::Pointer)
                    .child(div().w(6.0).h(6.0).rounded(t.radius.full).bg(cat_col).build(arena))
                    .child(text_medium(
                        arena,
                        cat.label(),
                        if active { c.text } else { c.text_secondary },
                        11.0,
                    ))
                    .child(text_mono(
                        arena,
                        format!("{count}"),
                        if active { cat_col } else { c.text_muted },
                        10.0,
                    ))
                    .build(arena),
            );
        }

        div()
            .col()
            .w_full()
            .p(12.0)
            .gap(10.0)
            .rounded(t.radius.lg)
            .bg(c.surface)
            .border(1.0, c.border)
            .child(search_box)
            .child(div().row().w_full().wrap().items_center().gap(6.0).children(chips).build(arena))
            .build(arena)
    }

    fn render_component_card(
        &self,
        arena: &mut UiArena,
        idx: usize,
        doc: &ComponentDoc,
        cat_col: Rgba,
        cat_icon: IconKind,
        dark_mode: bool,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let grad_top = if dark_mode { c.elevated.with_alpha(0.92) } else { c.surface };
        let grad_bot = if dark_mode { c.surface } else { c.canvas.with_alpha(0.65) };

        let top_stripe = div()
            .w_full().h(2.5)
            .bg(cat_col.with_alpha(if dark_mode { 0.65 } else { 0.72 }))
            .build(arena);

        let icon_badge = div()
            .w(28.0).h(28.0).shrink_0().row().items_center().justify_center()
            .rounded(t.radius.md)
            .bg(cat_col.with_alpha(if dark_mode { 0.16 } else { 0.12 }))
            .border(1.0, cat_col.with_alpha(0.28))
            .child(Icon::new(cat_icon).size(13.5).color(cat_col).build(arena, t))
            .build(arena);

        let meta_pill = if doc.supports_control_matrix {
            div().px(6.0).py(2.0).rounded(t.radius.sm).bg(cat_col.with_alpha(0.14))
                .child(text_mono(arena, "Matrix", cat_col, 9.5))
                .build(arena)
        } else {
            div().px(6.0).py(2.0).rounded(t.radius.sm).bg(c.canvas).border(1.0, c.border.with_alpha(0.75))
                .child(text_mono(arena, format!("{} props", doc.props.len()), c.text_muted, 9.5))
                .build(arena)
        };

        let header = div()
            .row().w_full().items_center().justify_between().gap(8.0)
            .child(
                div().row().items_center().gap(9.0).min_w(0.0)
                    .child(icon_badge)
                    .child(text_semibold(arena, doc.name, c.text, 13.5))
                    .build(arena),
            )
            .child(meta_pill)
            .build(arena);

        let desc = div()
            .col().w_full().grow(1.0)
            .child(text(arena, doc.summary, c.text_muted, 11.5))
            .build(arena);

        let footer = div()
            .row().w_full().items_center().justify_between().pt(9.0)
            .border_top(1.0, c.border.with_alpha(0.55))
            .child(
                div().row().items_center().gap(5.0)
                    .child(div().w(5.5).h(5.5).rounded(t.radius.full).bg(cat_col).build(arena))
                    .child(text_mono(arena, doc.slug, c.text_muted, 10.0))
                    .build(arena),
            )
            .child(
                div().row().items_center().gap(4.0)
                    .child(text_medium(arena, "Preview", cat_col, 10.5))
                    .child(Icon::new(IconKind::ArrowRight).size(11.5).color(cat_col).build(arena, t))
                    .build(arena),
            )
            .build(arena);

        let body = div().col().w_full().grow(1.0).p(14.0).gap(10.0).children([header, desc, footer]).build(arena);

        div()
            .col().basis_0().grow(1.0).min_w(0.0).min_h(152.0).clip()
            .bg_linear(155.0, grad_top, grad_bot)
            .hover_bg(c.hover)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .shadow_inset(0.0, 1.0, 0.0, 0.0, Rgba::rgba8(255, 255, 255, 14))
            .on_click(ACT_SELECT_COMPONENT_BASE + idx as ActionId)
            .cursor(CursorStyle::Pointer)
            .children([top_stripe, body])
            .build(arena)
    }

    fn render_components_empty(&self, arena: &mut UiArena, query: &str) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let headline = if query.is_empty() {
            "No components in this category".to_string()
        } else {
            format!("No components match \"{query}\"")
        };
        let badge = div()
            .w(40.0).h(40.0).row().items_center().justify_center().rounded(t.radius.full)
            .bg(c.canvas).border(1.0, c.border)
            .child(Icon::new(IconKind::Search).size(18.0).color(c.text_muted).build(arena, t))
            .build(arena);
        let reset_btn = div()
            .px(12.0).py(7.0).mt(4.0).rounded(t.radius.md)
            .bg(c.accent).hover_bg(c.accent.with_alpha(0.88))
            .on_click(ACT_COMP_SEARCH_CLEAR).cursor(CursorStyle::Pointer)
            .child(text_medium(arena, "Reset Search & Filters", c.on_accent, 11.5))
            .build(arena);
        div()
            .col().w_full().items_center().justify_center().py(40.0).px(20.0).gap(10.0)
            .rounded(t.radius.lg).bg(c.surface).border(1.0, c.border)
            .child(badge)
            .child(text_semibold(arena, headline, c.text, 14.0))
            .child(text(
                arena,
                "Try a different keyword (like button, treemap, calendar, table) or reset your category filter.",
                c.text_muted,
                12.0,
            ))
            .child(reset_btn)
            .build(arena)
    }
}
