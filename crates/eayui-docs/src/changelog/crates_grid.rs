//! Published workspace crates registry grid (`crates.io` & `docs.rs` cards).

use super::parser::{PUBLISHED_CRATES, WORKSPACE_VERSION};
use crate::{ANCHOR_CL_CRATES, DocsApp};
use eayui_components::{
    Badge, BadgeTone, BadgeVariant, Button, ButtonSize, ButtonVariant, Icon, IconKind,
};
use eayui_core::{ActionId, NodeId, UiArena, div, text, text_bold, text_mono};

impl DocsApp {
    pub(super) fn render_published_crates_section(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let hdr = div()
            .row()
            .wrap()
            .w_full()
            .anchor(ANCHOR_CL_CRATES)
            .items_center()
            .justify_between()
            .gap(t.space.sm)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children([
                        Icon::new(IconKind::Package)
                            .size(16.0)
                            .color(c.accent)
                            .build(arena, t),
                        text_bold(arena, "Published Workspace Crates", c.text, 19.0),
                    ])
                    .build(arena),
                Badge::new(format!(
                    "{} crates synced at v{WORKSPACE_VERSION}",
                    PUBLISHED_CRATES.len()
                ))
                .tone(BadgeTone::Neutral)
                .variant(BadgeVariant::Soft)
                .build(arena, t),
            ])
            .build(arena);

        let desc = text(
            arena,
            "Install the umbrella eayui crate for everything, or depend on individual modular crates directly from crates.io.",
            c.text_muted,
            t.type_scale.small,
        );

        let mut cards = Vec::with_capacity(PUBLISHED_CRATES.len());
        for (idx, krate) in PUBLISHED_CRATES.iter().enumerate() {
            let copied = self.changelog.copied_key == Some(10 + idx as u8);
            let name_row = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(6.0)
                .children([
                    div()
                        .row()
                        .items_center()
                        .gap(6.0)
                        .children([
                            text_mono(arena, krate.name, c.text, 13.5),
                            Badge::new(krate.role)
                                .tone(if idx == 0 {
                                    BadgeTone::Accent
                                } else {
                                    BadgeTone::Neutral
                                })
                                .variant(BadgeVariant::Soft)
                                .build(arena, t),
                        ])
                        .build(arena),
                    text_mono(
                        arena,
                        format!("v{WORKSPACE_VERSION}"),
                        c.text_muted,
                        t.type_scale.caption,
                    ),
                ])
                .build(arena);

            let summary = text(arena, krate.summary, c.text_muted, t.type_scale.caption);

            let btns = div()
                .row()
                .wrap()
                .items_center()
                .gap(6.0)
                .children([
                    Button::new(if copied { "Copied!" } else { krate.cargo_add })
                        .leading_icon(if copied {
                            IconKind::Check
                        } else {
                            IconKind::Copy
                        })
                        .variant(if copied {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Secondary
                        })
                        .size(ButtonSize::Xs)
                        .on_click(crate::Msg::from(
                            crate::page_msg::MiscPageMsg::ClCrateCopyBase(
                                (idx as ActionId) as usize,
                            ),
                        ))
                        .build(arena, t),
                    Button::new("crates.io")
                        .leading_icon(IconKind::ArrowUpRight)
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Xs)
                        .on_click(crate::Msg::from(
                            crate::page_msg::MiscPageMsg::ClCrateCratesIoBase(
                                (idx as ActionId) as usize,
                            ),
                        ))
                        .build(arena, t),
                    Button::new("docs.rs")
                        .leading_icon(IconKind::BookOpen)
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Xs)
                        .on_click(crate::Msg::from(
                            crate::page_msg::MiscPageMsg::ClCrateDocsRsBase(
                                (idx as ActionId) as usize,
                            ),
                        ))
                        .build(arena, t),
                ])
                .build(arena);

            let card = div()
                .col()
                .grow(1.0)
                .min_w(260.0)
                .gap(10.0)
                .p(14.0)
                .bg(c.surface)
                .border(
                    1.0,
                    if idx == 0 {
                        c.accent.with_alpha(0.38)
                    } else {
                        c.border
                    },
                )
                .rounded(t.radius.lg)
                .children([name_row, summary, btns])
                .build(arena);
            cards.push(card);
        }

        let grid = div()
            .row()
            .wrap()
            .w_full()
            .gap(t.space.sm)
            .children(cards)
            .build(arena);

        div()
            .col()
            .w_full()
            .gap(t.space.sm)
            .children([hdr, desc, grid])
            .build(arena)
    }
}
