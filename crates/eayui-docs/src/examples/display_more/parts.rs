//! Continuation of `display_more.rs` (split to stay under 600 lines).

use super::*;

impl DocsApp {
    pub(crate) fn examples_kbd(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let chords = div()
            .row()
            .items_center()
            .gap(t.space.lg)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(4.0)
                    .children([
                        Kbd::new("Cmd").build(arena, t),
                        text(arena, "+", c.text_muted, t.type_scale.caption),
                        Kbd::new("K").build(arena, t),
                    ])
                    .build(arena),
                div()
                    .row()
                    .items_center()
                    .gap(4.0)
                    .children([
                        Kbd::new("Shift").build(arena, t),
                        text(arena, "+", c.text_muted, t.type_scale.caption),
                        Kbd::new("Cmd").build(arena, t),
                        text(arena, "+", c.text_muted, t.type_scale.caption),
                        Kbd::new("P").build(arena, t),
                    ])
                    .build(arena),
                Kbd::new("Esc").build(arena, t),
            ])
            .build(arena);

        let legend = div()
            .col()
            .w(320.0)
            .gap(t.space.xs)
            .children([
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .children([
                        text(arena, "Open Command Palette", c.text, t.type_scale.small),
                        Kbd::new("Cmd+K").build(arena, t),
                    ])
                    .build(arena),
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .children([
                        text(arena, "Toggle Sidebar", c.text, t.type_scale.small),
                        Kbd::new("Cmd+B").build(arena, t),
                    ])
                    .build(arena),
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .children([
                        text(arena, "Save Workspace", c.text, t.type_scale.small),
                        Kbd::new("Cmd+S").build(arena, t),
                    ])
                    .build(arena),
            ])
            .build(arena);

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
