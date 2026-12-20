//! Live demo panels for the `/motion` page.

use crate::DocsApp;
use eayui_components::{
    Animate, AnimateGroup, AnimateLoop, AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, Button,
    ButtonVariant, Card, ControlSize, Easing, Icon, IconKind, LoopPreset, Presence, Spring,
};
use eayui_core::{NodeId, UiArena, div, text, text_mono, text_semibold};

const KEY: u64 = 0x4D4F_5449_0000_0000;
const PLOT_W: f32 = 132.0;
const PLOT_H: f32 = 64.0;
const DOT: f32 = 10.0;
const TRACK_W: f32 = 240.0;
const PUCK: f32 = 24.0;

const SPRINGS: [(&str, Spring); 5] = [
    ("DEFAULT", Spring::DEFAULT),
    ("GENTLE", Spring::GENTLE),
    ("SNAPPY", Spring::SNAPPY),
    ("BOUNCY", Spring::BOUNCY),
    ("WOBBLY", Spring::WOBBLY),
];

const STEPS: [(&str, &str); 3] = [
    (
        "1 · Create account",
        "Pick a username and secure your workspace with a passkey.",
    ),
    (
        "2 · Configure workspace",
        "Choose a theme preset, accent, and radius scale for your team.",
    ),
    (
        "3 · Invite teammates",
        "Send invites; members join with the same GPU-rendered UI on any platform.",
    ),
];

impl DocsApp {
    fn motion_button(
        &self,
        arena: &mut UiArena,
        label: &str,
        primary: bool,
        action: impl Into<eayui_core::Action>,
    ) -> NodeId {
        Button::new(label)
            .variant(if primary {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Outline
            })
            .size(ControlSize::Sm)
            .on_click(action)
            .build(arena, &self.theme)
    }

    fn motion_toolbar(&self, arena: &mut UiArena, items: Vec<NodeId>) -> NodeId {
        div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .gap(self.theme.space.sm)
            .children(items)
            .build(arena)
    }

    pub(super) fn demo_easing(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let replay = self.motion.replay;
        let mut cards = Vec::with_capacity(Easing::ALL.len());
        for (i, easing) in Easing::ALL.into_iter().enumerate() {
            let selected = self.motion.easing_idx == i;
            let linear = arena.stagger_progress(KEY ^ 0x1000 ^ (replay << 8) ^ i as u64, 0.2, 1.2);
            let eased = easing.apply(linear);
            // Value axis spans -0.1..1.4 so overshooting curves stay inside the plot.
            let y_of = |v: f32| (PLOT_H * (1.4 - v) / 1.5).clamp(0.0, PLOT_H - 3.0);
            let mut plot_nodes = Vec::with_capacity(26);
            for s in 0..=24 {
                let x = s as f32 / 24.0;
                plot_nodes.push(
                    div()
                        .absolute()
                        .inset(
                            Some(y_of(easing.apply(x))),
                            None,
                            None,
                            Some(x * (PLOT_W - 3.0)),
                        )
                        .w(3.0)
                        .h(3.0)
                        .rounded(1.5)
                        .bg(c.border_strong)
                        .build(arena),
                );
            }
            plot_nodes.push(
                div()
                    .absolute()
                    .inset(
                        Some(y_of(eased) - 2.5),
                        None,
                        None,
                        Some(linear * (PLOT_W - 3.0) - 2.5),
                    )
                    .w(8.0)
                    .h(8.0)
                    .rounded(4.0)
                    .bg(c.accent)
                    .build(arena),
            );
            let plot = div().w(PLOT_W).h(PLOT_H).children(plot_nodes).build(arena);
            let dot = div()
                .absolute()
                .inset(Some(0.0), None, None, Some(eased * (PLOT_W - DOT)))
                .w(DOT)
                .h(DOT)
                .rounded(DOT * 0.5)
                .bg(c.accent)
                .build(arena);
            let rail = div()
                .absolute()
                .inset(Some(DOT * 0.5 - 1.0), None, None, Some(0.0))
                .w(PLOT_W)
                .h(2.0)
                .bg(c.border)
                .build(arena);
            let track = div().w(PLOT_W).h(DOT).children([rail, dot]).build(arena);
            let name = text_mono(arena, format!("{easing:?}"), c.text, t.type_scale.caption);
            cards.push(
                div()
                    .col()
                    .gap(t.space.sm)
                    .p(t.space.md)
                    .bg(if selected { c.elevated } else { c.canvas })
                    .hover_bg(c.hover)
                    .border(1.0, if selected { c.accent } else { c.border })
                    .rounded(t.radius.md)
                    .on_click(crate::Msg::from(
                        crate::page_msg::MotionPageMsg::MotionEasingBase((i as u64) as usize),
                    ))
                    .children([name, plot, track])
                    .build(arena),
            );
        }
        let replay_btn = self.motion_button(
            arena,
            "Replay",
            true,
            crate::Msg::Page(crate::PageMsg::Motion(
                crate::page_msg::MotionPageMsg::MotionReplay,
            )),
        );
        let toolbar = self.motion_toolbar(arena, vec![replay_btn]);
        let grid = div()
            .row()
            .wrap()
            .w_full()
            .gap(t.space.md)
            .children(cards)
            .build(arena);
        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children([toolbar, grid])
            .build(arena)
    }

    pub(super) fn demo_tween(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let easing = self.motion.easing();
        let target = if self.motion.tween_on { 1.0 } else { 0.0 };
        let v = arena.animate_tween(KEY ^ 0x2000, target, 0.6, easing);
        let toggle = self.motion_button(
            arena,
            "Toggle",
            true,
            crate::Msg::Page(crate::PageMsg::Motion(
                crate::page_msg::MotionPageMsg::MotionTweenToggle,
            )),
        );
        let info = Badge::new(format!("{easing:?} · 600 ms"))
            .tone(BadgeTone::Neutral)
            .build(arena, t);
        let toolbar = self.motion_toolbar(arena, vec![toggle, info]);
        let puck = div()
            .w(56.0 + 64.0 * v)
            .h(56.0)
            .shrink_0()
            .rounded((6.0 + 22.0 * v).max(0.0))
            .bg(c.elevated.lerp(c.accent, v))
            .border(1.0, c.border_strong)
            .translate(200.0 * v, 0.0)
            .build(arena);
        let stage = div()
            .row()
            .w_full()
            .h(88.0)
            .items_center()
            .px(t.space.md)
            .bg(c.canvas)
            .rounded(t.radius.md)
            .clip()
            .child(puck)
            .build(arena);
        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children([toolbar, stage])
            .build(arena)
    }

    pub(super) fn demo_springs(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let target = if self.motion.spring_on { 1.0 } else { 0.0 };
        let toggle = self.motion_button(
            arena,
            "Toggle",
            true,
            crate::Msg::Page(crate::PageMsg::Motion(
                crate::page_msg::MotionPageMsg::MotionSpringToggle,
            )),
        );
        let mut rows = vec![self.motion_toolbar(arena, vec![toggle])];
        for (i, (name, spring)) in SPRINGS.into_iter().enumerate() {
            let p = arena.animate_spring_with(KEY ^ 0x3000 ^ i as u64, target, spring);
            let label = text_mono(
                arena,
                format!("Spring::{name}"),
                c.text_muted,
                t.type_scale.caption,
            );
            let label = div().w(120.0).shrink_0().child(label).build(arena);
            let puck = div()
                .absolute()
                .inset(Some(0.0), None, None, Some(p * (TRACK_W - PUCK)))
                .w(PUCK)
                .h(PUCK)
                .rounded(PUCK * 0.5)
                .bg(c.accent)
                .build(arena);
            let rail = div()
                .absolute()
                .inset(Some(PUCK * 0.5 - 1.0), None, None, Some(0.0))
                .w(TRACK_W)
                .h(2.0)
                .bg(c.border)
                .build(arena);
            let track = div()
                .w(TRACK_W)
                .h(PUCK)
                .shrink_0()
                .children([rail, puck])
                .build(arena);
            rows.push(
                div()
                    .row()
                    .wrap()
                    .items_center()
                    .gap(t.space.md)
                    .children([label, track])
                    .build(arena),
            );
        }
        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children(rows)
            .build(arena)
    }

    pub(super) fn demo_entrance(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let replay = self.motion.replay;
        let mut tiles = Vec::with_capacity(AnimatePreset::ALL.len());
        for (i, preset) in AnimatePreset::ALL.into_iter().enumerate() {
            let label = text_mono(arena, format!("{preset:?}"), c.text, t.type_scale.caption);
            let tile = div()
                .col()
                .w(112.0)
                .h(64.0)
                .items_center()
                .justify_center()
                .bg(c.elevated)
                .border(1.0, c.border)
                .rounded(t.radius.md)
                .child(label)
                .build(arena);
            tiles.push(
                Animate::new(KEY ^ 0x4000 ^ (replay << 8) ^ i as u64, tile)
                    .preset(preset)
                    .delay_ms(i as u32 * 70)
                    .duration_ms(480)
                    .distance(20.0)
                    .build(arena),
            );
        }
        let tile_row = div()
            .row()
            .wrap()
            .w_full()
            .gap(t.space.md)
            .children(tiles)
            .build(arena);
        let rows: Vec<NodeId> = [
            "Compile shaders",
            "Upload glyph atlas",
            "Layout tree",
            "Present frame",
        ]
        .into_iter()
        .map(|label| {
            let check = Icon::new(IconKind::Check)
                .size(14.0)
                .color(c.success)
                .build(arena, t);
            let txt = text(arena, label, c.text, t.type_scale.small);
            div()
                .row()
                .w_full()
                .items_center()
                .gap(t.space.sm)
                .px(t.space.md)
                .py(t.space.sm)
                .bg(c.canvas)
                .border(1.0, c.border)
                .rounded(t.radius.sm)
                .children([check, txt])
                .build(arena)
        })
        .collect();
        let group = AnimateGroup::new(KEY ^ 0x4800 ^ replay, rows)
            .preset(AnimatePreset::SlideUp)
            .easing(Easing::STANDARD)
            .base_delay_ms(250)
            .stagger_ms(90)
            .gap(t.space.sm)
            .build(arena);
        let replay_btn = self.motion_button(
            arena,
            "Replay",
            true,
            crate::Msg::Page(crate::PageMsg::Motion(
                crate::page_msg::MotionPageMsg::MotionReplay,
            )),
        );
        let toolbar = self.motion_toolbar(arena, vec![replay_btn]);
        div()
            .col()
            .w_full()
            .gap(t.space.lg)
            .children([toolbar, tile_row, group])
            .build(arena)
    }

    pub(super) fn demo_presence(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let visible = self.motion.presence_visible;
        let mut chips = vec![self.motion_button(
            arena,
            if visible { "Hide" } else { "Show" },
            true,
            crate::Msg::Page(crate::PageMsg::Motion(
                crate::page_msg::MotionPageMsg::MotionPresenceToggle,
            )),
        )];
        for (i, preset) in AnimatePreset::ALL.into_iter().enumerate() {
            chips.push(
                Button::new(format!("{preset:?}"))
                    .variant(if self.motion.preset_idx == i {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::from(
                        crate::page_msg::MotionPageMsg::MotionPresetBase((i as u64) as usize),
                    ))
                    .build(arena, t),
            );
        }
        let toolbar = self.motion_toolbar(arena, chips);
        let content = Presence::new(KEY ^ 0x5000, visible)
            .preset(self.motion.preset())
            .spring(Spring::BOUNCY)
            .build(arena, |arena| {
                let ok = Badge::new("Live").tone(BadgeTone::Success).build(arena, t);
                Card::new("Deploy complete")
                    .subtitle("eayui-docs v0.61 is now serving WebGPU + WebGL2 bundles.")
                    .action(ok)
                    .width(320.0)
                    .build(arena, t)
            });
        let stage = div()
            .col()
            .w_full()
            .h(160.0)
            .items_center()
            .justify_center()
            .bg(c.canvas)
            .rounded(t.radius.md)
            .children(content)
            .build(arena);
        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children([toolbar, stage])
            .build(arena)
    }

    pub(super) fn demo_switcher(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let step = self.motion.switcher_step;
        let (title, body) = STEPS[step as usize % STEPS.len()];
        let prev = self.motion_button(
            arena,
            "Back",
            false,
            crate::Msg::Page(crate::PageMsg::Motion(
                crate::page_msg::MotionPageMsg::MotionSwitcherPrev,
            )),
        );
        let next = self.motion_button(
            arena,
            "Next",
            true,
            crate::Msg::Page(crate::PageMsg::Motion(
                crate::page_msg::MotionPageMsg::MotionSwitcherNext,
            )),
        );
        let counter = text(
            arena,
            format!("Step {} of {}", step + 1, STEPS.len()),
            c.text_muted,
            t.type_scale.small,
        );
        let toolbar = self.motion_toolbar(arena, vec![prev, next, counter]);
        let heading = text_semibold(arena, title, c.text, t.type_scale.heading);
        let copy = text(arena, body, c.text_muted, t.type_scale.body);
        let pane = div()
            .col()
            .w_full()
            .gap(t.space.xs)
            .children([heading, copy])
            .build(arena);
        let switched = AnimatedSwitcher::new(KEY ^ 0x6000, step, pane)
            .preset(if self.motion.switcher_forward {
                AnimatePreset::SlideLeft
            } else {
                AnimatePreset::SlideRight
            })
            .build(arena);
        let stage = div()
            .col()
            .w_full()
            .min_h(110.0)
            .justify_center()
            .p(t.space.lg)
            .bg(c.canvas)
            .rounded(t.radius.md)
            .clip()
            .child(switched)
            .build(arena);
        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children([toolbar, stage])
            .build(arena)
    }

    pub(super) fn demo_loops(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let paused = self.motion.loops_paused;
        let toggle = self.motion_button(
            arena,
            if paused { "Resume" } else { "Pause" },
            true,
            crate::Msg::Page(crate::PageMsg::Motion(
                crate::page_msg::MotionPageMsg::MotionLoopsToggle,
            )),
        );
        let toolbar = self.motion_toolbar(arena, vec![toggle]);
        let icons = [
            IconKind::Star,
            IconKind::Settings,
            IconKind::Sparkles,
            IconKind::AlertTriangle,
            IconKind::Moon,
        ];
        let mut tiles = Vec::with_capacity(icons.len());
        for (preset, kind) in LoopPreset::ALL.into_iter().zip(icons) {
            let icon = Icon::new(kind).size(26.0).color(c.accent).build(arena, t);
            let looped = AnimateLoop::new(icon)
                .preset(preset)
                .paused(paused)
                .build(arena);
            let label = text_mono(
                arena,
                format!("{preset:?}"),
                c.text_muted,
                t.type_scale.caption,
            );
            tiles.push(
                div()
                    .col()
                    .w(112.0)
                    .h(96.0)
                    .items_center()
                    .justify_center()
                    .gap(t.space.sm)
                    .bg(c.canvas)
                    .border(1.0, c.border)
                    .rounded(t.radius.md)
                    .children([looped, label])
                    .build(arena),
            );
        }
        let row = div()
            .row()
            .wrap()
            .w_full()
            .gap(t.space.md)
            .children(tiles)
            .build(arena);
        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children([toolbar, row])
            .build(arena)
    }
}
