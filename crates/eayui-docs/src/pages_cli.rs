//! Project CLI card on `/docs`. The command is not shipped yet.

use crate::{ANCHOR_DOCS_CLI, DocsApp};
use eayui_components::{Badge, BadgeTone, Button, ButtonVariant, Card, ControlSize, IconKind};
use eayui_core::{NodeId, UiArena, div, text, text_mono};

impl DocsApp {
    /// Renders the coming-soon project CLI card on `/docs`.
    pub(crate) fn render_docs_cli_card(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let badges = div()
            .row()
            .wrap()
            .items_center()
            .gap(t.space.xs)
            .children([
                Badge::new("Soon").tone(BadgeTone::Accent).build(arena, t),
                Badge::new("Issue #331")
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
            ])
            .build(arena);

        let desc = text(
            arena,
            "A Flutter-style project CLI is planned: cargo eayui new my-app. Until it ships, start with cargo add eayui, the starter generator above, or copy examples/minimal.",
            c.text_muted,
            t.type_scale.body,
        );

        let planned = div()
            .col()
            .w_full()
            .gap(t.space.xs)
            .px(t.space.md)
            .py(t.space.sm)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children([
                text_mono(
                    arena,
                    "cargo install cargo-eayui",
                    c.text,
                    t.type_scale.small,
                ),
                text_mono(arena, "cargo eayui new my-app", c.text, t.type_scale.small),
                text_mono(arena, "cd my-app && cargo run", c.text, t.type_scale.small),
            ])
            .build(arena);

        let issue_btn = Button::new("Track issue #331")
            .leading_icon(IconKind::GitHub)
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::from(crate::page_msg::MiscPageMsg::OpenCliIssue))
            .build(arena, t);

        div()
            .col()
            .w_full()
            .anchor(ANCHOR_DOCS_CLI)
            .child(
                Card::new("Project CLI")
                    .children([badges, desc, planned, issue_btn])
                    .build(arena, t),
            )
            .build(arena)
    }
}
