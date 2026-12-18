//! Showcase minimal footer block.

use super::{act_tab, sc_pill};
use crate::DocsApp;
use eayui_components::{Badge, BadgeTone};
use eayui_core::{BorderSides, NodeId, UiArena, div, text, text_medium, text_semibold};

impl DocsApp {
    /// #44 `footer-minimal` — Minimal centered footer with live status indicator & locale switcher.
    pub(super) fn render_sc_footer_minimal(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 44, max_w);
        let locale = self.blocks.sc.tab(44) % 3;

        let links: Vec<NodeId> = [
            "Docs",
            "Components",
            "Blocks",
            "Changelog",
            "GitHub",
            "Security",
        ]
        .iter()
        .map(|&lbl| text_medium(arena, lbl, c.text_secondary, 12.0))
        .collect();

        let locales: Vec<NodeId> = ["EN", "ID", "JP"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| sc_pill(arena, t, lbl, locale == i, act_tab(44, i)))
            .collect();

        let body = div()
            .col()
            .w_full()
            .items_center()
            .gap(16.0)
            .p(24.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children([
                        text_semibold(arena, "eayui", c.text, 14.5),
                        Badge::new("All GPU Systems Operational")
                            .tone(BadgeTone::Success)
                            .build(arena, t),
                    ])
                    .build(arena),
                div()
                    .row()
                    .wrap()
                    .justify_center()
                    .gap(16.0)
                    .children(links)
                    .build(arena),
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .gap(10.0)
                    .pt(12.0)
                    .border_sides(BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border))
                    .children([
                        text(
                            arena,
                            "© 2026 Eay-Core. MIT / Apache-2.0.",
                            c.text_muted,
                            11.5,
                        ),
                        div().row().gap(4.0).children(locales).build(arena),
                    ])
                    .build(arena),
            ])
            .build(arena);

        self.sc_wrap(
            arena,
            44,
            "footer-minimal",
            "Minimal Centered Footer",
            order,
            preview_w,
            max_w,
            body,
        )
    }
}
