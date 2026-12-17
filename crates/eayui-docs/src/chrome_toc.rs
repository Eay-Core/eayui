//! Right-hand "On this page" sidebar of the docs portal.

//! Shared navigation chrome: top navbar, left/right sidebars, code blocks, and command palette items.

use crate::chrome_sidebar::PANEL_INSET;
use crate::{ACT_NAV_THEMES, ACT_TOC_SECTION_BASE, DocsApp};
use eayui_components::{Button, ButtonVariant, ControlSize};
use eayui_core::{NodeId, UiArena, div, text, text_medium, text_semibold};

impl DocsApp {
    pub(crate) fn render_right_sidebar(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let hdr = text_semibold(arena, "On This Page", c.text, t.type_scale.caption);

        let entries = self.current_toc_entries();
        let keys: Vec<u64> = entries.iter().map(|&(_, k)| k).collect();
        let active_idx = arena.active_anchor(self.current_main_scroll_id(), &keys);

        let mut links = Vec::with_capacity(entries.len() + 1);
        links.push(div().row().w_full().py(4.0).px(6.0).child(hdr).build(arena));

        for (idx, &(label, _)) in entries.iter().enumerate() {
            let is_active = idx == active_idx;
            let rail = div()
                .w(2.0)
                .min_w(2.0)
                .h(16.0)
                .shrink_0()
                .rounded(1.0)
                .bg(if is_active { c.text } else { c.border })
                .build(arena);
            let txt = if is_active {
                text_medium(arena, label, c.text, t.type_scale.caption)
            } else {
                text(arena, label, c.text_muted, t.type_scale.caption)
            };
            let item = div()
                .row()
                .w_full()
                .items_center()
                .gap(t.space.sm)
                .px(6.0)
                .py(5.0)
                .rounded(t.radius.sm)
                .hover_bg(c.elevated)
                .on_click(ACT_TOC_SECTION_BASE + idx as u64)
                .children([rail, txt])
                .build(arena);
            links.push(item);
        }

        // Feature highlight card in right rail
        let promo_title = text_semibold(arena, "Pure Rust GPU UI", c.text, t.type_scale.small);
        let promo_desc = text(
            arena,
            "Zero WebView. 120 FPS instanced SDF rendering across macOS, Windows, Linux & WASM.",
            c.text_muted,
            t.type_scale.caption,
        );
        let promo_cta = Button::new("Explore Themes")
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(ACT_NAV_THEMES)
            .build(arena, t);
        let promo_card = div()
            .col()
            .w_full()
            .gap(t.space.sm)
            .p(t.space.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([promo_title, promo_desc, promo_cta])
            .build(arena);

        let toc_col = crate::chrome_sidebar::floating_panel(t)
            .p(t.space.sm)
            .gap(2.0)
            .children(links)
            .build(arena);

        div()
            .col()
            .w(220.0)
            .min_w(220.0)
            .max_w(220.0)
            .shrink_0()
            .h_full()
            .min_h(0.0)
            .clip()
            .pr(PANEL_INSET)
            .pl(t.space.sm)
            .py(PANEL_INSET)
            .pt(PANEL_INSET + self.glass_top())
            .gap(PANEL_INSET)
            .children([toc_col, promo_card])
            .build(arena)
    }
}
