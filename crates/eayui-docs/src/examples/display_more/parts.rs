//! Continuation of `display_more.rs` (split to stay under 600 lines).

use super::*;
use eayui_components::ui;

impl DocsApp {
    pub(crate) fn examples_kbd(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let chords = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.lg,
                children: [
                    Row(
                        items_center,
                        gap: 4.0,
                        children: [
                            Kbd("Cmd"),
                            Text("+", color: c.text_muted, size: t.type_scale.caption),
                            Kbd("K"),
                        ],
                    ),
                    Row(
                        items_center,
                        gap: 4.0,
                        children: [
                            Kbd("Shift"),
                            Text("+", color: c.text_muted, size: t.type_scale.caption),
                            Kbd("Cmd"),
                            Text("+", color: c.text_muted, size: t.type_scale.caption),
                            Kbd("P"),
                        ],
                    ),
                    Kbd("Esc"),
                ],
            )
        );

        let legend = ui!(arena, t =>
            Column(
                w: 320.0,
                gap: t.space.xs,
                children: [
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        children: [
                            Text("Open Command Palette", color: c.text, size: t.type_scale.small),
                            Kbd("Cmd+K"),
                        ],
                    ),
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        children: [
                            Text("Toggle Sidebar", color: c.text, size: t.type_scale.small),
                            Kbd("Cmd+B"),
                        ],
                    ),
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        children: [
                            Text("Save Workspace", color: c.text, size: t.type_scale.small),
                            Kbd("Cmd+S"),
                        ],
                    ),
                ],
            )
        );

        vec![
            self.example_frame(
                arena,
                "Modifier Key Chords",
                "Combine individual Kbd chips with + separators for multi-key bindings.",
                chords,
            ),
            self.example_frame(
                arena,
                "Shortcut Reference Legend",
                "Right-aligned keycaps inside a help sheet or command menu.",
                legend,
            ),
        ]
    }
}
