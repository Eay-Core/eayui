//! Playgrounds for motion and effects.

use super::{Knobs, play};
use crate::Msg;
use crate::catalog::ComponentId as Id;
use eayui_components::*;
use eayui_core::{Easing, FontWeight, LiquidGlass, NodeId, Rgba, div, text_semibold};

const PRESETS: [AnimatePreset; 7] = [
    AnimatePreset::SlideUp,
    AnimatePreset::Fade,
    AnimatePreset::SlideDown,
    AnimatePreset::SlideLeft,
    AnimatePreset::SlideRight,
    AnimatePreset::Pop,
    AnimatePreset::Scale,
];
const EASINGS: [Easing; 4] = [
    Easing::EaseOut,
    Easing::Linear,
    Easing::EaseIn,
    Easing::EaseInOut,
];
const WEIGHTS: [FontWeight; 4] = [
    FontWeight::SemiBold,
    FontWeight::Regular,
    FontWeight::Medium,
    FontWeight::Bold,
];

/// A key that changes with every setting and every click on `replay`, so an entrance plays again.
fn replay(k: &mut Knobs, name: &str) -> u64 {
    k.index("replay", 6);
    k.given(name, "replay");
    let values = k.list.iter().map(|knob| &knob.control);
    values.fold(k.base, |key, control| {
        key.wrapping_mul(31).wrapping_add(match control {
            super::Control::Pick(_, i) => *i as u64,
            _ => 0,
        })
    })
}

pub(super) fn draw(k: &mut Knobs, id: Id) -> Option<NodeId> {
    Some(match id {
        Id::Animate => {
            let id = replay(k, "id");
            let child = tile(k, "Hello");
            k.note("id changes when the animation should play again; child: any node");
            play!(k => Animate::new(id, child);
                preset: pick(&PRESETS),
                easing: pick(&EASINGS),
                duration_ms: int(600, 100, 3000),
                delay_ms: int(0, 0, 1000),
                distance: num(24.0, 0.0, 120.0))
        }
        Id::AnimateGroup => {
            let id = replay(k, "id");
            let children = ["One", "Two", "Three", "Four"].map(|label| tile(k, label));
            k.note("id changes when the animation should play again; children: any nodes");
            play!(k => AnimateGroup::new(id, children).row();
                preset: pick(&PRESETS),
                easing: pick(&EASINGS),
                stagger_ms: int(90, 0, 400),
                duration_ms: int(500, 100, 3000),
                distance: num(24.0, 0.0, 120.0),
                gap: num(12.0, 0.0, 40.0))
        }
        Id::TextReveal => {
            let key = replay(k, "key");
            let text = k.text("text", "Good tools stay out of the way.");
            play!(k, TextReveal::new(key, text);
                by: pick(&[RevealUnit::Word, RevealUnit::Char]),
                preset: pick(&PRESETS),
                stagger_ms: int(60, 0, 300),
                duration_ms: int(500, 100, 2000),
                size: num(26.0, 12.0, 56.0),
                color: color(),
                weight: pick(&WEIGHTS),
                centered: flag(false))
        }
        Id::RollingNumber => {
            let value = k.wide("value", 1284.0, 0.0, 9999.0);
            play!(k, RollingNumber::new(1, value);
                prefix: text("$"),
                suffix: text(""),
                decimals: int(0, 0, 3),
                grouping: flag(true),
                size: num(42.0, 14.0, 80.0),
                color: color(),
                weight: pick(&WEIGHTS))
        }
        Id::WordRotate => {
            let words = k.named(
                "words",
                &[
                    (
                        "Adjectives",
                        "[\"faster\", \"calmer\", \"smaller\"]",
                        ["faster", "calmer", "smaller"],
                    ),
                    (
                        "Places",
                        "[\"desktop\", \"web\", \"phone\"]",
                        ["desktop", "web", "phone"],
                    ),
                ],
            );
            play!(k, WordRotate::new(1, words);
                interval_secs: num(2.0, 0.6, 5.0),
                size: num(34.0, 14.0, 72.0),
                color: color())
        }
        Id::Countdown => {
            let seconds = k.int("seconds", 5400, 0, 30_000);
            play!(k, Countdown::new(1, seconds);
                show_days: flag(false),
                labels: flag(true),
                size: num(36.0, 16.0, 72.0))
        }
        Id::LoadingDots => play!(k, LoadingDots::new();
            motion: pick(&[DotsMotion::Bounce, DotsMotion::Pulse, DotsMotion::Fade]),
            count: int(3, 1, 8),
            size: num(10.0, 4.0, 28.0),
            gap: num(8.0, 0.0, 28.0),
            period_secs: num(1.2, 0.3, 4.0),
            color: color(),
            paused: flag(false)),
        Id::AnimatedIcon => {
            let icon = k.icon("icon");
            play!(k, AnimatedIcon::new(icon);
                motion: pick(&[
                    IconMotion::Wiggle,
                    IconMotion::Spin,
                    IconMotion::Pulse,
                    IconMotion::Bounce,
                    IconMotion::Beat,
                    IconMotion::Fade,
                ]),
                size: num(56.0, 16.0, 120.0),
                period: num(1.2, 0.3, 4.0))
        }
        Id::Swap => {
            let active = k.flag("active", false);
            let toggle = k.toggle("active");
            let mut face = |icon| {
                Button::new("")
                    .a11y_label("Swap")
                    .size(ButtonSize::IconLg)
                    .leading_icon(icon)
                    .on_click(toggle)
                    .build(k.arena, k.theme)
            };
            let (on, off) = (face(IconKind::Sun), face(IconKind::Moon));
            k.note("on, off: any nodes");
            play!(k => Swap::new(1, active, on, off);
                motion: pick(&[
                    SwapMotion::Slide,
                    SwapMotion::Rotate,
                    SwapMotion::Fade,
                    SwapMotion::Scale,
                ]),
                distance: num(16.0, 0.0, 60.0))
        }
        Id::Magnetic => {
            let child = tile(k, "Move the pointer near me");
            k.note("child: any node");
            play!(k => Magnetic::new(1, child);
                strength: num(0.4, 0.05, 1.0),
                max_offset: num(24.0, 4.0, 80.0))
        }
        Id::Confetti => {
            let burst = k.index("burst", 9);
            let child = Button::new("Celebrate")
                .on_click(k.step("burst", 1))
                .build(k.arena, k.theme);
            k.note("burst goes up by one for every shower; child: any node");
            play!(k, Confetti::new(1, burst as u64, child);
                count: int(80, 10, 200),
                power: num(420.0, 100.0, 900.0),
                gravity: num(700.0, 100.0, 1600.0),
                particle_size: num(8.0, 3.0, 20.0),
                duration_ms: int(1600, 400, 4000))
        }
        Id::KineticText => {
            let text = k.text("text", "Keep it moving");
            play!(k, KineticText::new(text);
                motion: pick(&[
                    KineticMotion::Wave,
                    KineticMotion::Bounce,
                    KineticMotion::Swing,
                    KineticMotion::Pulse,
                    KineticMotion::Shake,
                ]),
                amplitude: num(1.0, 0.2, 3.0),
                period_secs: num(1.6, 0.4, 5.0),
                lag: num(0.08, 0.0, 0.3),
                size: num(40.0, 14.0, 72.0),
                highlight: color(),
                paused: flag(false))
        }
        Id::ScrambleText => {
            let key = replay(k, "key");
            let text = k.text("text", "ACCESS GRANTED");
            k.note("key changes when the effect should play again");
            play!(k, ScrambleText::new(key, text);
                order: pick(&[
                    ScrambleOrder::Forward,
                    ScrambleOrder::Backward,
                    ScrambleOrder::Center,
                    ScrambleOrder::Random,
                ]),
                glyphs: text("01#%&*+=?"),
                duration_ms: int(1400, 300, 4000),
                size: num(28.0, 12.0, 48.0),
                noise: color(),
                mono: flag(true),
                on_hover: flag(true))
        }
        Id::SpinText => {
            let text = k.text("text", "BUILT WITH RUST • ");
            let child = Icon::new(IconKind::ArrowUpRight)
                .size(28.0)
                .color(k.theme.colors.text)
                .build(k.arena, k.theme);
            k.note("child: any node");
            play!(k, SpinText::new(text).child(child);
                repeat: int(3, 1, 6),
                diameter: num(190.0, 100.0, 300.0),
                period_secs: num(14.0, 2.0, 40.0),
                arc: num(360.0, 90.0, 360.0),
                color: color(),
                reverse: flag(false),
                paused: flag(false))
        }
        Id::SwipeDeck => {
            let width = k.num("width", 240.0, 160.0, 340.0);
            let height = k.num("height", 220.0, 120.0, 300.0);
            let cards = ["One", "Two", "Three", "Four"].map(|name| {
                let label = text_semibold(k.arena, name, k.theme.colors.text, 28.0);
                div()
                    .w_full()
                    .h_full()
                    .items_center()
                    .justify_center()
                    .child(label)
                    .build(k.arena)
            });
            k.note("cards: any nodes, top card first");
            play!(k, SwipeDeck::new(1).children(cards).size(width, height);
                threshold: num(0.35, 0.1, 0.8),
                tilt: num(14.0, 0.0, 30.0),
                depth: int(2, 0, 3),
                controls: flag(true))
        }
        Id::GlowCard => {
            let child = k.words("Move the pointer over this card.");
            k.note("child: any node");
            play!(k, GlowCard::new(1, child);
                color: color(),
                size: num(220.0, 60.0, 400.0),
                padding: num(32.0, 8.0, 72.0))
        }
        Id::BorderBeam => {
            let child = k.words("A light runs around the edge.");
            let head = k.color("head");
            k.note("child: any node");
            play!(k, BorderBeam::new(child).colors(Rgba::rgba8(0, 0, 0, 0), head);
                width: num(2.0, 1.0, 8.0),
                period_secs: num(4.0, 1.0, 10.0),
                padding: num(32.0, 8.0, 72.0))
        }
        Id::PulseRings => {
            let child = Avatar::new("Ada").build(k.arena, k.theme);
            k.note("child: any node");
            play!(k, PulseRings::new(child);
                size: num(180.0, 80.0, 300.0),
                rings: int(3, 1, 6),
                period_secs: num(2.4, 0.6, 6.0),
                color: color())
        }
        Id::OrbitingCircles => {
            let inner = k.num("inner", 60.0, 40.0, 90.0);
            let outer = k.num("outer", 115.0, 95.0, 150.0);
            let secs = k.num("secs", 12.0, 3.0, 30.0);
            let mut dot = |icon: IconKind| {
                Icon::new(icon)
                    .size(20.0)
                    .color(k.theme.colors.accent)
                    .build(k.arena, k.theme)
            };
            let center = dot(IconKind::Globe);
            let near = [dot(IconKind::Mail), dot(IconKind::Camera)];
            let far = [
                dot(IconKind::Music),
                dot(IconKind::Map),
                dot(IconKind::Cloud),
            ];
            k.note("center: any node; near, far: the nodes of each circle");
            play!(k, OrbitingCircles::new(center).orbit(inner, secs, near).orbit(outer, secs, far);
                item_size: num(40.0, 24.0, 60.0),
                show_paths: flag(true))
        }
        Id::IconDock => {
            let base = k.num("base", 44.0, 28.0, 64.0);
            let max = k.num("max", 72.0, 64.0, 110.0);
            let glass = k.named(
                "glass",
                &[
                    ("Regular", "LiquidGlass::REGULAR", LiquidGlass::REGULAR),
                    ("Clear", "LiquidGlass::CLEAR", LiquidGlass::CLEAR),
                ],
            );
            play!(
                k,
                IconDock::new(
                    1,
                    [
                        DockItem::new(IconKind::Mail, "Mail", Msg::Press).badge(3),
                        DockItem::new(IconKind::Music, "Music", Msg::Press).active(true),
                        DockItem::new(IconKind::Camera, "Camera", Msg::Press),
                        DockItem::new(IconKind::Settings, "Settings", Msg::Press),
                    ]
                )
                .sizes(base, max)
                .glass(glass)
            )
        }
        Id::GlassPanel => {
            let child = text_semibold(k.arena, "Glass", k.theme.colors.text, 18.0);
            k.note("child: any node");
            let panel = play!(k, GlassPanel::new(child);
                material: named(&[
                    ("Regular", "LiquidGlass::REGULAR", LiquidGlass::REGULAR),
                    ("Clear", "LiquidGlass::CLEAR", LiquidGlass::CLEAR),
                ]),
                radius: num(28.0, 0.0, 60.0),
                padding: num(36.0, 8.0, 72.0));
            on_pattern(k, panel)
        }
        Id::PatternBackground => {
            let width = k.num("width", 440.0, 160.0, 560.0);
            let height = k.num("height", 240.0, 100.0, 360.0);
            play!(k, PatternBackground::new(width, height).interactive(1);
                kind: pick(&[PatternKind::Dots, PatternKind::Grid, PatternKind::Plus]),
                gap: num(20.0, 8.0, 60.0),
                size: num(2.0, 1.0, 8.0),
                accent: color(),
                fade: num(0.5, 0.0, 1.0),
                lens_radius: num(110.0, 20.0, 240.0))
        }
        _ => return None,
    })
}

fn tile(k: &mut Knobs, label: &str) -> NodeId {
    let c = k.theme.colors;
    let label = text_semibold(k.arena, label, c.on_accent, 14.0);
    div()
        .px(20.0)
        .py(14.0)
        .bg(c.accent)
        .rounded(k.theme.radius.md)
        .child(label)
        .build(k.arena)
}

/// Puts a see-through panel on stripes, so there is something to see through it.
fn on_pattern(k: &mut Knobs, panel: NodeId) -> NodeId {
    let bands = k.theme.colors.chart.map(|color| {
        div()
            .w(44.0)
            .h_full()
            .bg(color)
            .rounded(k.theme.radius.md)
            .build(k.arena)
    });
    let behind = div()
        .row()
        .absolute()
        .inset(Some(0.0), None, None, Some(0.0))
        .w(260.0)
        .h(200.0)
        .gap(10.0)
        .children(bands)
        .build(k.arena);
    div()
        .w(260.0)
        .h(200.0)
        .items_center()
        .justify_center()
        .children([behind, panel])
        .build(k.arena)
}
