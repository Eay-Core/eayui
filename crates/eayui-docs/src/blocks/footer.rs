//! Footer block (`footer-01`).

use super::chrome::BlockMeta;
use crate::DocsApp;
use eayui_components::{Badge, BadgeTone, LayoutGrid, Separator, Status, StatusKind};
use eayui_core::{NodeId, UiArena, div, text, text_bold, text_semibold};

impl DocsApp {
    /// Renders `footer-01`: Multi-column responsive SaaS/OSS application footer block.
    pub(super) fn render_block_footer_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 8, max_w);

        let col_list = |title: &str, links: &[&str], arena: &mut UiArena| -> NodeId {
            let mut items = vec![text_semibold(arena, title, c.text, t.type_scale.small)];
            for &l in links {
                items.push(text(arena, l, c.text_muted, t.type_scale.caption));
            }
            div().col().gap(6.0).children(items).build(arena)
        };

        let brand = div()
            .col()
            .gap(6.0)
            .children([
                text_bold(arena, "eayui", c.text, t.type_scale.label),
                text(
                    arena,
                    "82 Pure Rust GPU components for Native Desktop & WebAssembly.",
                    c.text_muted,
                    t.type_scale.caption,
                ),
                Status::new("v0.11.0 Stable", StatusKind::Online).build(arena, t),
            ])
            .build(arena);

        let grid = LayoutGrid::responsive(
            (preview_w - 40.0).max(240.0),
            180.0,
            4,
            [
                brand,
                col_list(
                    "Documentation",
                    &[
                        "Getting Started",
                        "Components (82)",
                        "Blocks",
                        "Charts",
                        "Themes",
                    ],
                    arena,
                ),
                col_list(
                    "Engine",
                    &[
                        "wgpu SDF Pipeline",
                        "Taffy Flexbox",
                        "Cosmic-Text Atlas",
                        "WASM Target",
                    ],
                    arena,
                ),
                col_list(
                    "Ecosystem",
                    &[
                        "Eay-Core/eayui",
                        "eay-workspace",
                        "eay-sweep",
                        "MIT License",
                    ],
                    arena,
                ),
            ],
        )
        .gap(t.space.lg)
        .build(arena, t);

        let bottom = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .children([
                text(
                    arena,
                    "© 2026 EAY Corp. Built 100% in Rust.",
                    c.text_muted,
                    t.type_scale.caption,
                ),
                Badge::new("Zero HTML / CSS")
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
            ])
            .build(arena);

        let preview = div()
            .col()
            .w_full()
            .gap(t.space.md)
            .p(t.space.lg)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([grid, Separator::horizontal().build(arena, t), bottom])
            .build(arena);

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
