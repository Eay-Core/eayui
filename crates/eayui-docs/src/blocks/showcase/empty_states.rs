//! Showcase empty-state blocks: new project and no search results.

use super::{act_tab, act_toggle, is_on, sc_pill, tab};
use crate::DocsApp;
use eayui_components::{Button, ButtonVariant, ControlSize, Icon, IconKind, ui};
use eayui_core::{NodeId, UiArena};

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
        let template = tab(arena, 59) % 3;
        let created = is_on(arena, 59, 1);

        let body = ui!(arena, t =>
            Column(
                w_full,
                items_center,
                gap: 14.0,
                p: 32.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                children: [
                    Row(
                        w: 48.0,
                        h: 48.0,
                        items_center,
                        justify_center,
                        rounded: t.radius.lg,
                        bg: c.elevated,
                        border: (1.0, c.border_strong),
                        child: Icon(IconKind::FolderOpen, size: 22.0, color: c.accent),
                    ),
                    Text("No workspaces yet", color: c.text, size: 18.0, weight: SemiBold),
                    Text(
                        "Pick a starter blueprint below to scaffold your first pure-Rust eayui project.",
                        color: c.text_muted,
                        size: 12.5,
                    ),
                    Row(
                        wrap,
                        gap: 6.0,
                        children: [
                            for (i, &lbl) in ["SaaS Dashboard", "Desktop IDE", "Liquid Glass App"]
                                .iter()
                                .enumerate()
                            {
                                sc_pill(arena, t, lbl, template == i, act_tab(59, i))
                            }
                        ],
                    ),
                    Row(
                        gap: 8.0,
                        children: [
                            Button(
                                if created { "Workspace Created!" } else { "Create Workspace" },
                                variant: ButtonVariant::Primary,
                                size: ControlSize::Sm,
                                leading_icon: IconKind::Rocket,
                                on_click: act_toggle(59, 1),
                            ),
                            Button(
                                "Import Repository",
                                variant: ButtonVariant::Outline,
                                size: ControlSize::Sm,
                                on_click: act_tab(59, (template + 1) % 3),
                            ),
                        ],
                    ),
                ],
            )
        );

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
        let reset = is_on(arena, 60, 1);
        let query = tab(arena, 60);

        let body = ui!(arena, t =>
            Column(
                w_full,
                items_center,
                gap: 12.0,
                p: 30.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                children: [
                    Icon(IconKind::Search, size: 24.0, color: c.text_muted),
                    Text(
                        if reset {
                            "Showing every block again"
                        } else {
                            "No blocks match \"quantum-grid\""
                        },
                        color: c.text,
                        size: 17.0,
                        weight: SemiBold,
                    ),
                    Text(
                        if reset {
                            "Your search filter was cleared. Pick any category or try a suggested tag."
                        } else {
                            "Try broadening your query, clearing active category filters, or jumping to a popular tag."
                        },
                        color: c.text_muted,
                        size: 12.5,
                    ),
                    Row(
                        wrap,
                        gap: 6.0,
                        children: [
                            sc_pill(arena, t, "sidebar", query == 0, act_tab(60, 0)),
                            sc_pill(arena, t, "liquid-glass", query == 1, act_tab(60, 1)),
                            sc_pill(arena, t, "dashboard", query == 2, act_tab(60, 2)),
                        ],
                    ),
                    Button(
                        if reset { "Restore Sample Query" } else { "Reset All Filters" },
                        variant: if reset {
                            ButtonVariant::Outline
                        } else {
                            ButtonVariant::Primary
                        },
                        size: ControlSize::Sm,
                        on_click: act_toggle(60, 1),
                    ),
                ],
            )
        );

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
