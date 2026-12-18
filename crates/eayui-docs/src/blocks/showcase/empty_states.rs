//! Showcase empty-state blocks: new project and no search results.

use super::{act_tab, act_toggle, sc_pill};
use crate::DocsApp;
use eayui_components::{Button, ButtonVariant, ControlSize, Icon, IconKind};
use eayui_core::{NodeId, UiArena, div, text, text_semibold};

impl DocsApp {
    /// #59 `empty-project` — Starter empty state with template presets & instant create action.
    pub(super) fn render_sc_empty_project(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 59, max_w);
        let template = self.blocks.sc.tab(59) % 3;
        let created = self.blocks.sc.is_on(59, 1);

        let pills: Vec<NodeId> = ["SaaS Dashboard", "Desktop IDE", "Liquid Glass App"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| sc_pill(arena, t, lbl, template == i, act_tab(59, i)))
            .collect();

        let body = div()
            .col()
            .w_full()
            .items_center()
            .gap(14.0)
            .p(32.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                div()
                    .row()
                    .w(48.0)
                    .h(48.0)
                    .items_center()
                    .justify_center()
                    .rounded(t.radius.lg)
                    .bg(c.elevated)
                    .border(1.0, c.border_strong)
                    .child(Icon::new(IconKind::FolderOpen).size(22.0).color(c.accent).build(arena, t))
                    .build(arena),
                text_semibold(arena, "No workspaces yet", c.text, 18.0),
                text(
                    arena,
                    "Pick a starter blueprint below to scaffold your first pure-Rust eayui project.",
                    c.text_muted,
                    12.5,
                ),
                div().row().wrap().gap(6.0).children(pills).build(arena),
                div()
                    .row()
                    .gap(8.0)
                    .children([
                        Button::new(if created { "Workspace Created!" } else { "Create Workspace" })
                            .variant(ButtonVariant::Primary)
                            .size(ControlSize::Sm)
                            .leading_icon(IconKind::Rocket)
                            .on_click(act_toggle(59, 1))
                            .build(arena, t),
                        Button::new("Import Repository")
                            .variant(ButtonVariant::Outline)
                            .size(ControlSize::Sm)
                            .on_click(act_tab(59, (template + 1) % 3))
                            .build(arena, t),
                    ])
                    .build(arena),
            ])
            .build(arena);

        self.sc_wrap(
            arena,
            59,
            "empty-project",
            "Empty Workspace Starter",
            order,
            preview_w,
            max_w,
            body,
        )
    }

    /// #60 `empty-search` — Zero-results search recovery card with one-click filter reset.
    pub(super) fn render_sc_empty_search(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 60, max_w);
        let reset = self.blocks.sc.is_on(60, 1);

        let body = div()
            .col()
            .w_full()
            .items_center()
            .gap(12.0)
            .p(30.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                Icon::new(IconKind::Search).size(24.0).color(c.text_muted).build(arena, t),
                text_semibold(
                    arena,
                    if reset { "Showing all 63 blocks again" } else { "No blocks match \"quantum-grid\"" },
                    c.text,
                    17.0,
                ),
                text(
                    arena,
                    if reset {
                        "Your search filter was cleared. Pick any category or try a suggested tag."
                    } else {
                        "Try broadening your query, clearing active category filters, or jumping to a popular tag."
                    },
                    c.text_muted,
                    12.5,
                ),
                div()
                    .row()
                    .wrap()
                    .gap(6.0)
                    .children([
                        sc_pill(arena, t, "sidebar", self.blocks.sc.tab(60) == 0, act_tab(60, 0)),
                        sc_pill(arena, t, "liquid-glass", self.blocks.sc.tab(60) == 1, act_tab(60, 1)),
                        sc_pill(arena, t, "dashboard", self.blocks.sc.tab(60) == 2, act_tab(60, 2)),
                    ])
                    .build(arena),
                Button::new(if reset { "Restore Sample Query" } else { "Reset All Filters" })
                    .variant(if reset { ButtonVariant::Outline } else { ButtonVariant::Primary })
                    .size(ControlSize::Sm)
                    .on_click(act_toggle(60, 1))
                    .build(arena, t),
            ])
            .build(arena);

        self.sc_wrap(
            arena,
            60,
            "empty-search",
            "No Search Results State",
            order,
            preview_w,
            max_w,
            body,
        )
    }
}
