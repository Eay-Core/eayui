use crate::DocsApp;
use crate::anchors::ANCHOR_Q_ACCESSIBILITY;
use eayui_components::Kbd;
use eayui_core::{NodeId, UiArena, div, text};

impl DocsApp {
    pub(super) fn questionnaire_accessibility_section(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let a11y_box = div()
            .col()
            .w_full()
            .gap(8.0)
            .p(14.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children([
                div()
                    .row()
                    .wrap()
                    .items_center()
                    .gap(8.0)
                    .children([
                        Kbd::new("1-4").build(arena, t),
                        Kbd::new("A-D").build(arena, t),
                        Kbd::new("Esc").build(arena, t),
                        text(
                            arena,
                            "Single-key choice selection, Escape overlay dismissal, clear focus rings, and validation jump-back.",
                            c.text_secondary,
                            t.type_scale.small,
                        ),
                    ])
                    .build(arena),
            ])
            .build(arena);
        div()
            .anchor(ANCHOR_Q_ACCESSIBILITY)
            .col()
            .w_full()
            .child(self.example_frame(
                arena,
                "Accessibility",
                "Radio/checkbox visual semantics, keyboard shortcut keycaps, high-contrast focus borders, and error messaging.",
                a11y_box,
            ))
            .build(arena)
    }
}
