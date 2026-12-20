//! "Related components" section of a component page.

use super::*;

impl DocsApp {
    /// Renders 3 clickable sibling component cards from the same category.
    pub(crate) fn render_comp_related_section(
        &self,
        arena: &mut UiArena,
        id: ComponentId,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let doc = find_by_id(id);
        let cur_idx = index_of(id);
        let heading = text_bold(arena, "Related Components", c.text, 20.0);

        let mut related: Vec<(usize, &ComponentDoc)> = COMPONENTS
            .iter()
            .enumerate()
            .filter(|(_, d)| d.id != id && d.category == doc.category)
            .take(3)
            .collect();
        for offset in 1..COMPONENTS.len() {
            if related.len() >= 3 {
                break;
            }
            let idx = (cur_idx + offset) % COMPONENTS.len();
            let cand = &COMPONENTS[idx];
            if cand.id != id && !related.iter().any(|&(ri, _)| ri == idx) {
                related.push((idx, cand));
            }
        }

        let cards: Vec<NodeId> = related
            .into_iter()
            .map(|(idx, rel)| {
                let ic = Icon::new(component_icon(rel.id))
                    .size(15.0)
                    .color(c.accent)
                    .build(arena, t);
                let top = div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(6.0)
                    .children([
                        div()
                            .row()
                            .items_center()
                            .gap(7.0)
                            .children([ic, text_semibold(arena, rel.name, c.text, 13.5)])
                            .build(arena),
                        Badge::new(rel.slug)
                            .tone(BadgeTone::Neutral)
                            .build(arena, t),
                    ])
                    .build(arena);
                div()
                    .col()
                    .grow(1.0)
                    .basis(0.0)
                    .min_w(0.0)
                    .gap(8.0)
                    .p(14.0)
                    .rounded(t.radius.lg)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .hover_bg(c.elevated)
                    .hover_lift(2.0)
                    .cursor(CursorStyle::Pointer)
                    .on_click(crate::Msg::SelectComponent(idx as u64 as usize))
                    .children([top, text(arena, rel.summary, c.text_muted, 12.0)])
                    .build(arena)
            })
            .collect();

        let grid = if arena.viewport_width >= 900.0 {
            div().row().w_full().gap(12.0).children(cards).build(arena)
        } else {
            div().col().w_full().gap(10.0).children(cards).build(arena)
        };

        div()
            .col()
            .w_full()
            .gap(12.0)
            .anchor(ANCHOR_COMP_RELATED)
            .children([heading, grid])
            .build(arena)
    }
}
