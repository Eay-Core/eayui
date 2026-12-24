//! Showcase minimal footer block.

use super::{act_tab, sc_pill, tab};
use crate::DocsApp;
use eayui_components::{Badge, BadgeTone, ui};
use eayui_core::{BorderSides, NodeId, UiArena};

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
        let locale = tab(arena, 44) % 3;

        let body = ui!(arena, t =>
            Column(
                w_full,
                items_center,
                gap: 16.0,
                p: 24.0,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                children: [
                    Row(
                        items_center,
                        gap: 8.0,
                        children: [
                            Text("eayui", color: c.text, size: 14.5, weight: SemiBold),
                            Badge("All GPU Systems Operational", tone: BadgeTone::Success),
                        ],
                    ),
                    Row(
                        wrap,
                        justify_center,
                        gap: 16.0,
                        children: [
                            for &lbl in [
                                "Docs",
                                "Components",
                                "Blocks",
                                "Changelog",
                                "GitHub",
                                "Security",
                            ]
                            .iter() {
                                Text(lbl, color: c.text_secondary, size: 12.0, weight: Medium)
                            }
                        ],
                    ),
                    Row(
                        wrap,
                        w_full,
                        justify_between,
                        items_center,
                        gap: 10.0,
                        pt: 12.0,
                        border_sides: BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border),
                        children: [
                            Text(
                                "© 2026 Eay-Core. MIT / Apache-2.0.",
                                color: c.text_muted,
                                size: 11.5,
                            ),
                            Row(
                                gap: 4.0,
                                children: [
                                    for (i, &lbl) in ["EN", "ID", "JP"].iter().enumerate() {
                                        sc_pill(arena, t, lbl, locale == i, act_tab(44, i))
                                    }
                                ],
                            ),
                        ],
                    ),
                ],
            )
        );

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
