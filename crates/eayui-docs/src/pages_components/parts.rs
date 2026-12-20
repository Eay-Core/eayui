//! Continuation of `pages_components.rs` (split to stay under 600 lines).

use super::*;

impl DocsApp {
    pub(crate) fn render_component_card(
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
        let grad_top = if dark_mode {
            c.elevated.with_alpha(0.92)
        } else {
            c.surface
        };
        let grad_bot = if dark_mode {
            c.surface
        } else {
            c.canvas.with_alpha(0.65)
        };

        let top_stripe = div()
            .w_full()
            .h(2.5)
            .bg(cat_col.with_alpha(if dark_mode { 0.65 } else { 0.72 }))
            .build(arena);

        let icon_badge = div()
            .w(28.0)
            .h(28.0)
            .shrink_0()
            .row()
            .items_center()
            .justify_center()
            .rounded(t.radius.md)
            .bg(cat_col.with_alpha(if dark_mode { 0.16 } else { 0.12 }))
            .border(1.0, cat_col.with_alpha(0.28))
            .child(
                Icon::new(cat_icon)
                    .size(13.5)
                    .color(cat_col)
                    .build(arena, t),
            )
            .build(arena);

        let meta_pill = if doc.supports_control_matrix {
            div()
                .px(6.0)
                .py(2.0)
                .rounded(t.radius.sm)
                .bg(cat_col.with_alpha(0.14))
                .child(text_mono(arena, "Matrix", cat_col, 9.5))
                .build(arena)
        } else {
            div()
                .px(6.0)
                .py(2.0)
                .rounded(t.radius.sm)
                .bg(c.canvas)
                .border(1.0, c.border.with_alpha(0.75))
                .child(text_mono(
                    arena,
                    format!("{} props", doc.props.len()),
                    c.text_muted,
                    9.5,
                ))
                .build(arena)
        };

        let header = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .child(
                div()
                    .row()
                    .items_center()
                    .gap(9.0)
                    .min_w(0.0)
                    .child(icon_badge)
                    .child(text_semibold(arena, doc.name, c.text, 13.5))
                    .build(arena),
            )
            .child(meta_pill)
            .build(arena);

        let desc = div()
            .col()
            .w_full()
            .grow(1.0)
            .child(text(arena, doc.summary, c.text_muted, 11.5))
            .build(arena);

        let footer = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .pt(9.0)
            .border_top(1.0, c.border.with_alpha(0.55))
            .child(
                div()
                    .row()
                    .items_center()
                    .gap(5.0)
                    .child(
                        div()
                            .w(5.5)
                            .h(5.5)
                            .rounded(t.radius.full)
                            .bg(cat_col)
                            .build(arena),
                    )
                    .child(text_mono(arena, doc.slug, c.text_muted, 10.0))
                    .build(arena),
            )
            .child(
                div()
                    .row()
                    .items_center()
                    .gap(4.0)
                    .child(text_medium(arena, "Preview", cat_col, 10.5))
                    .child(
                        Icon::new(IconKind::ArrowRight)
                            .size(11.5)
                            .color(cat_col)
                            .build(arena, t),
                    )
                    .build(arena),
            )
            .build(arena);

        let body = div()
            .col()
            .w_full()
            .grow(1.0)
            .p(14.0)
            .gap(10.0)
            .children([header, desc, footer])
            .build(arena);

        div()
            .col()
            .basis_0()
            .grow(1.0)
            .min_w(0.0)
            .min_h(152.0)
            .clip()
            .bg_linear(155.0, grad_top, grad_bot)
            .hover_bg(c.hover)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .shadow_inset(0.0, 1.0, 0.0, 0.0, Rgba::rgba8(255, 255, 255, 14))
            .on_click(crate::Msg::SelectComponent(idx as ActionId as usize))
            .cursor(CursorStyle::Pointer)
            .children([top_stripe, body])
            .build(arena)
    }

    pub(crate) fn render_components_empty(&self, arena: &mut UiArena, query: &str) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let headline = if query.is_empty() {
            "No components in this category".to_string()
        } else {
            format!("No components match \"{query}\"")
        };
        let badge = div()
            .w(40.0)
            .h(40.0)
            .row()
            .items_center()
            .justify_center()
            .rounded(t.radius.full)
            .bg(c.canvas)
            .border(1.0, c.border)
            .child(
                Icon::new(IconKind::Search)
                    .size(18.0)
                    .color(c.text_muted)
                    .build(arena, t),
            )
            .build(arena);
        let reset_btn = div()
            .px(12.0)
            .py(7.0)
            .mt(4.0)
            .rounded(t.radius.md)
            .bg(c.accent)
            .hover_bg(c.accent.with_alpha(0.88))
            .on_click(crate::Msg::Preview(crate::PreviewMsg::SearchClear))
            .cursor(CursorStyle::Pointer)
            .child(text_medium(
                arena,
                "Reset Search & Filters",
                c.on_accent,
                11.5,
            ))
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
