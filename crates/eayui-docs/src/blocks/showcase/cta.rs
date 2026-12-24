//! Showcase call-to-action blocks: split and newsletter.

use super::{act_tab, act_toggle, is_on, sc_pill, tab};
use crate::DocsApp;
use crate::blocks::navbar::{pick, set};
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon,
    IconKind,
};
use eayui_core::{NodeId, UiArena, div, text, text_medium, text_mono, text_semibold};

impl DocsApp {
    /// #34 `cta-split` — Split Launch CTA with target preset pills & copy feedback.
    pub(super) fn render_sc_cta_split(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 34, max_w);
        let target = tab(arena, 34) % 3;
        // Which command was copied, from 1.
        let copied = pick(arena, 34, 1, 4, 0) == target + 1;
        let copy = set(34, 1, target + 1);
        let cmds = [
            "cargo add eayui-components",
            "cargo build --target wasm32-unknown-unknown --release",
            "cargo run -p eayui-glass-window",
        ];
        arena.copy_on_action(copy.id(), cmds[target]);

        let pills: Vec<NodeId> = ["Desktop", "WASM", "Liquid Glass"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| sc_pill(arena, t, lbl, target == i, act_tab(34, i)))
            .collect();

        let body = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(16.0)
            .p(24.0)
            .bg(c.surface)
            .border(1.0, c.border_strong)
            .rounded(t.radius.lg)
            .children([
                div()
                    .col()
                    .grow(1.0)
                    .min_w(220.0)
                    .gap(8.0)
                    .children([
                        text_semibold(arena, "Ready to render at 120 FPS?", c.text, 19.0),
                        text(
                            arena,
                            "Drop eayui into any Cargo workspace and build cross-platform UI today.",
                            c.text_muted,
                            12.5,
                        ),
                        div().row().wrap().gap(4.0).children(pills).build(arena),
                    ])
                    .build(arena),
                div()
                    .col()
                    .gap(8.0)
                    .min_w(240.0)
                    .children([
                        {
                            let cmd_box = div()
                                .row()
                                .items_center()
                                .justify_between()
                                .gap(10.0)
                                .px(12.0)
                                .py(9.0)
                                .rounded(t.radius.md)
                                .bg(c.canvas)
                                .border(1.0, c.border)
                                .children([
                                    text_mono(arena, cmds[target], c.text, 11.0),
                                    Icon::new(IconKind::Terminal).size(13.0).color(c.text_muted).build(arena, t),
                                ])
                                .build(arena);
                            AnimatedSwitcher::new(0xA34_0001, target as u64, cmd_box)
                                .preset(AnimatePreset::Fade)
                                .motion(t.motion)
                                .build(arena)
                        },
                        Button::new(if copied { "Command Copied!" } else { "Copy Command" })
                            .variant(ButtonVariant::Primary)
                            .size(ControlSize::Sm)
                            .on_click(copy)
                            .build(arena, t),
                    ])
                    .build(arena),
            ])
            .build(arena);

        self.sc_wrap(
            arena,
            34,
            "cta-split",
            "Split Launch CTA",
            order,
            preview_w,
            max_w,
            body,
        )
    }

    /// #35 `cta-newsletter` — Developer changelog subscribe CTA with cadence selector.
    pub(super) fn render_sc_cta_newsletter(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 35, max_w);
        let cadence = tab(arena, 35) % 2;
        let subscribed = is_on(arena, 35, 1);

        let body = div()
            .col()
            .w_full()
            .items_center()
            .gap(14.0)
            .p(26.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                Icon::new(IconKind::Mail)
                    .size(22.0)
                    .color(c.accent)
                    .build(arena, t),
                text_semibold(
                    arena,
                    "Follow every crate release & shader note",
                    c.text,
                    18.0,
                ),
                text(
                    arena,
                    "Zero fluff. Only benchmark breakthroughs, new blocks, and breaking API notes.",
                    c.text_muted,
                    12.5,
                ),
                div()
                    .row()
                    .gap(6.0)
                    .children([
                        sc_pill(arena, t, "Major Releases", cadence == 0, act_tab(35, 0)),
                        sc_pill(arena, t, "Weekly Digest", cadence == 1, act_tab(35, 1)),
                    ])
                    .build(arena),
                div()
                    .row()
                    .wrap()
                    .items_center()
                    .gap(8.0)
                    .children([
                        div()
                            .row()
                            .px(14.0)
                            .py(8.0)
                            .min_w(210.0)
                            .rounded(t.radius.md)
                            .bg(c.surface)
                            .border(1.0, c.border)
                            .child(text_medium(arena, "dev@eay.core", c.text_secondary, 12.5))
                            .build(arena),
                        Button::new(if subscribed {
                            "Subscribed"
                        } else {
                            "Subscribe"
                        })
                        .variant(ButtonVariant::Primary)
                        .size(ControlSize::Sm)
                        .on_click(act_toggle(35, 1))
                        .build(arena, t),
                    ])
                    .build(arena),
                {
                    let sub_opt = arena.collapsible_box(0xA35_0001, subscribed, |arena| {
                        Badge::new("Confirmed — you are on the release list.")
                            .tone(BadgeTone::Success)
                            .build(arena, t)
                    });
                    let mut col = div().col().items_center().gap(6.0);
                    if let Some(n) = sub_opt {
                        col = col.child(n);
                    }
                    col.child(text(
                        arena,
                        "Join 4,200+ Rust UI engineers. Unsubscribe anytime.",
                        c.text_muted,
                        11.0,
                    ))
                    .build(arena)
                },
            ])
            .build(arena);

        self.sc_wrap(
            arena,
            35,
            "cta-newsletter",
            "Developer Changelog CTA",
            order,
            preview_w,
            max_w,
            body,
        )
    }
}
