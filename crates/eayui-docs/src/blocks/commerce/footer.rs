//! Footer block (`footer-01`).

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use eayui_components::{Badge, BadgeTone, LayoutGrid, Separator, Status, StatusKind, ui};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    /// Renders `footer-01`: Multi-column responsive SaaS/OSS application footer block.
    pub(crate) fn render_block_footer_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 8, max_w);

        let col_list = |arena: &mut UiArena, title: &str, links: &[&str]| {
            ui!(arena, t =>
                Column(
                    gap: 6.0,
                    children: [
                        Text(title, size: t.type_scale.small, weight: SemiBold),
                        for &l in links {
                            Text(l, color: c.text_muted, size: t.type_scale.caption)
                        }
                    ],
                )
            )
        };

        // `LayoutGrid::responsive` takes its children up front, so the columns are built first.
        let columns = [
            ui!(arena, t =>
                Column(
                    gap: 6.0,
                    children: [
                        Text("eayui", size: t.type_scale.label, weight: Bold),
                        Text(
                            "82 Pure Rust GPU components for Native Desktop & WebAssembly.",
                            color: c.text_muted,
                            size: t.type_scale.caption,
                        ),
                        Status("v0.11.0 Stable", StatusKind::Online),
                    ],
                )
            ),
            col_list(
                arena,
                "Documentation",
                &[
                    "Getting Started",
                    "Components (82)",
                    "Blocks",
                    "Charts",
                    "Themes",
                ],
            ),
            col_list(
                arena,
                "Engine",
                &[
                    "wgpu SDF Pipeline",
                    "Taffy Flexbox",
                    "Cosmic-Text Atlas",
                    "WASM Target",
                ],
            ),
            col_list(
                arena,
                "Ecosystem",
                &[
                    "Eay-Core/eayui",
                    "eay-workspace",
                    "eay-sweep",
                    "MIT License",
                ],
            ),
        ];

        let preview = ui!(arena, t =>
            Column(
                w_full,
                gap: t.space.md,
                p: t.space.lg,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                children: [
                    LayoutGrid::responsive((preview_w - 40.0).max(240.0), 180.0, 4, columns).gap(t.space.lg),
                    Separator::horizontal(),
                    Row(
                        wrap,
                        w_full,
                        items_center,
                        justify_between,
                        gap: 8.0,
                        children: [
                            Text("© 2026 EAY Corp. Built 100% in Rust.", color: c.text_muted, size: t.type_scale.caption),
                            Badge("Zero HTML / CSS", tone: BadgeTone::Neutral),
                        ],
                    ),
                ],
            )
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 8,
                slug: "footer-01",
                title: "Multi-Column SaaS Footer",
                description: "Responsive 4-column application footer that gracefully collapses across Desktop, Tablet, and Mobile viewports.",
                code: "LayoutGrid::responsive(avail_w, 180.0, 4, [brand, docs, engine, ecosystem])\n    .gap(theme.space.lg)\n    .build(arena, theme)",
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }
}
