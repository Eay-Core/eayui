//! Project CLI card on `/docs`.

use crate::page_msg::MiscPageMsg;
use crate::{ANCHOR_DOCS_CLI, DocsApp, Msg};
use eayui_components::{Badge, BadgeTone, Button, ButtonSize, ButtonVariant, Card, IconKind};
use eayui_core::{NodeId, UiArena, div, text, text_mono};

impl DocsApp {
    /// Renders the project CLI card on `/docs`.
    pub(crate) fn render_docs_cli_card(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let badges = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(t.space.xs)
            .children([
                div()
                    .row()
                    .wrap()
                    .items_center()
                    .gap(t.space.xs)
                    .children([
                        Badge::new("cargo-eayui")
                            .tone(BadgeTone::Accent)
                            .build(arena, t),
                        Badge::new("Desktop + WASM")
                            .tone(BadgeTone::Neutral)
                            .build(arena, t),
                    ])
                    .build(arena),
                Button::new("Copy")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .leading_icon(IconKind::Copy)
                    .on_click(Msg::from(MiscPageMsg::CopyCliInstall))
                    .build(arena, t),
            ])
            .build(arena);

        let desc = text(
            arena,
            "Install the CLI, create a starter app, and run it. Pass --wasm to also write index.html and the wasm host files.",
            c.text_muted,
            t.type_scale.body,
        );

        let commands = div()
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

        div()
            .col()
            .w_full()
            .anchor(ANCHOR_DOCS_CLI)
            .child(
                Card::new("Project CLI")
                    .children([badges, desc, commands])
                    .build(arena, t),
            )
            .build(arena)
    }
}
