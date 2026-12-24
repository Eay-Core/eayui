//! Banners `292..=295` (usage limit, region suggestion, rotating messages, beta opt-in)
//! and the shared banner snippets.

use super::*;
use eayui_components::{AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, ui};

pub(super) fn render(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    narrow: bool,
    dismissed: bool,
) -> Vec<NodeId> {
    let mut store = None;
    let top = if dismissed {
        restore(arena, t, index)
    } else {
        match index {
            292 => usage(arena, t, index),
            293 => {
                let (node, s) = region(arena, t, index);
                store = Some(s);
                node
            }
            294 => rotating(arena, t, index, narrow),
            _ => beta(arena, t, index),
        }
    };
    if index == 293 && store.is_none() {
        // Header keeps showing the chosen store after the banner is dismissed.
        store = Some(if flag(arena, index, 1, false) {
            "EU · €"
        } else {
            "US · $"
        });
    }
    vec![
        top,
        header(arena, t, index, store),
        page_stub(arena, t, 120.0),
    ]
}

fn usage(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    const STEPS: usize = 5;
    let c = &t.colors;
    let n = pick(arena, index, 1, STEPS + 1, 1);
    let used = 7.0 + n as f32 * 0.6;
    let ratio = (used / 10.0).min(1.0);
    let tone = if ratio >= 1.0 {
        c.danger
    } else if ratio >= 0.8 {
        c.warning
    } else {
        c.accent
    };
    let msg_s = if ratio >= 1.0 {
        "Storage full · new uploads are paused"
    } else {
        "You're close to your storage limit"
    };
    let fill_w = arena.animate_spring(key(index, 2), ratio);
    ui!(arena, t =>
        Row(
            wrap,
            w_full,
            items_center,
            justify_between,
            gap: 10.0,
            px: 16.0,
            py: 9.0,
            bg: tone.with_alpha(0.1),
            children: [
                Row(
                    wrap,
                    items_center,
                    gap: 14.0,
                    children: [
                        message(arena, t, IconKind::Database, msg_s, c.text),
                        Row(
                            items_center,
                            gap: 8.0,
                            children: [
                                Row(
                                    w: 140.0,
                                    h: 6.0,
                                    rounded: 3.0,
                                    bg: c.border,
                                    child: Container(
                                        w: 140.0 * fill_w,
                                        h: 6.0,
                                        rounded: 3.0,
                                        bg: tone,
                                    ),
                                ),
                                Text(
                                    format!("{used:.1} / 10 GB"),
                                    color: c.text_secondary,
                                    size: 11.0,
                                    family: Mono,
                                ),
                            ],
                        ),
                    ],
                ),
                Row(
                    items_center,
                    gap: 6.0,
                    children: [
                        if n < STEPS {
                            Button(
                                "Upload 600 MB",
                                size: ControlSize::Sm,
                                variant: ButtonVariant::Ghost,
                                on_click: set(index, 1, n + 1),
                            )
                        } else {
                            Button(
                                "Reset demo",
                                size: ControlSize::Sm,
                                variant: ButtonVariant::Ghost,
                                on_click: set(index, 1, 0),
                            )
                        }
                        Button(
                            "Upgrade",
                            size: ControlSize::Sm,
                            variant: ButtonVariant::Primary,
                            on_click: set(index, 1, 0),
                        ),
                        close(arena, t, index, c.text_muted),
                    ],
                ),
            ],
        )
    )
}

fn region(arena: &mut UiArena, t: &EayTheme, index: usize) -> (NodeId, &'static str) {
    let c = &t.colors;
    let switched = flag(arena, index, 1, false);
    let (msg_s, act_s, store) = if switched {
        (
            "You're on the EU store · prices in €",
            "Switch back",
            "EU · €",
        )
    } else {
        (
            "Looks like you're in Germany. Shop the EU store with prices in €?",
            "Switch to EU store",
            "US · $",
        )
    };
    let icon = if switched {
        IconKind::CircleCheck
    } else {
        IconKind::MapPin
    };
    let variant = if switched {
        ButtonVariant::Ghost
    } else {
        ButtonVariant::Primary
    };
    (
        ui!(arena, t =>
            Row(
                wrap,
                w_full,
                items_center,
                justify_between,
                gap: 10.0,
                px: 16.0,
                py: 9.0,
                bg: c.elevated,
                children: [
                    message(arena, t, icon, msg_s, c.text),
                    Row(
                        items_center,
                        gap: 6.0,
                        children: [
                            Button(
                                act_s,
                                size: ControlSize::Sm,
                                variant: variant,
                                on_click: toggle(index, 1),
                            ),
                            close(arena, t, index, c.text_muted),
                        ],
                    ),
                ],
            )
        ),
        store,
    )
}

const MSGS: [(IconKind, &str); 4] = [
    (IconKind::Truck, "Free shipping on orders over €50"),
    (IconKind::Gift, "Gift cards now available in 12 currencies"),
    (IconKind::Clock, "Order by 3 pm for same-day dispatch"),
    (IconKind::Shield, "30-day returns, no questions asked"),
];

/// Rotation state packs mode and position in one int so every control is a single
/// click: `s < N` = playing with base `s` (shown = `(s + steps) % N`), `s >= N` = paused
/// at `s - N`.
fn rotating(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> NodeId {
    const N: usize = MSGS.len();
    let c = &t.colors;
    let s = pick(
        arena,
        index,
        1,
        2 * N,
        if arena.reduced_motion { N } else { 0 },
    );
    let playing = s < N;
    let steps = if playing {
        arena.loop_phase(4.0);
        (arena.elapsed_secs / 4.0) as usize
    } else {
        0
    };
    let shown = if playing { (s + steps) % N } else { s - N };
    // Action that shows message `i`, keeping the current play mode.
    let go = |i: usize| {
        let v = if playing {
            (i + N - steps % N) % N
        } else {
            i + N
        };
        set(index, 1, v)
    };

    let (icon, text_s) = MSGS[shown];
    let content = message(arena, t, icon, text_s, c.text);

    let arrow = |arena: &mut UiArena, ic: IconKind, a: eayui_core::Action| {
        ui!(arena, t =>
            Row(
                items_center,
                justify_center,
                w: 24.0,
                h: 24.0,
                rounded: t.radius.sm,
                hover_bg: c.hover,
                cursor: CursorStyle::Pointer,
                on_click: a,
                child: Icon(ic, size: 14.0, color: c.text_secondary),
            )
        )
    };
    let pause_act = if playing {
        set(index, 1, shown + N)
    } else {
        set(index, 1, (shown + N - steps % N) % N)
    };
    ui!(arena, t =>
        Row(
            wrap,
            w_full,
            items_center,
            justify_between,
            gap: 10.0,
            px: 16.0,
            py: 9.0,
            bg: c.elevated,
            children: [
                AnimatedSwitcher(
                    key(index, 3),
                    shown as u64,
                    content,
                    preset: AnimatePreset::SlideUp,
                    distance: 6.0,
                    motion: t.motion,
                ),
                Row(
                    items_center,
                    gap: 4.0,
                    children: [
                        arrow(arena, IconKind::ChevronLeft, go((shown + N - 1) % N)),
                        if !narrow {
                            Row(
                                items_center,
                                gap: 4.0,
                                children: [
                                    for i in 0..N {
                                        let on = i == shown;
                                        Container(
                                            w: if on { 14.0 } else { 6.0 },
                                            h: 6.0,
                                            rounded: 3.0,
                                            bg: if on { c.accent } else { c.border_strong },
                                            cursor: CursorStyle::Pointer,
                                            on_click: go(i),
                                        )
                                    }
                                ],
                            )
                        }
                        arrow(arena, IconKind::ChevronRight, go((shown + 1) % N)),
                        arrow(
                            arena,
                            if playing {
                                IconKind::Pause
                            } else {
                                IconKind::Play
                            },
                            pause_act,
                        ),
                        close(arena, t, index, c.text_muted),
                    ],
                ),
            ],
        )
    )
}

fn beta(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    let c = &t.colors;
    let on = flag(arena, index, 1, false);
    let msg_s = if on {
        "The new block editor is on for your workspace."
    } else {
        "Try the new block editor: faster, keyboard-first."
    };
    let knob_x = arena.animate_spring(key(index, 2), if on { 14.0 } else { 0.0 });
    let bg = if on { c.accent_subtle } else { c.elevated };
    ui!(arena, t =>
        Row(
            wrap,
            w_full,
            items_center,
            justify_between,
            gap: 10.0,
            px: 16.0,
            py: 9.0,
            bg: bg,
            children: [
                Row(
                    wrap,
                    items_center,
                    gap: 8.0,
                    shrink: 1.0,
                    min_w: 0.0,
                    children: [
                        Badge("Beta", tone: BadgeTone::Accent),
                        Text(msg_s, color: c.text, size: 12.5, weight: Medium),
                        if on {
                            Text(
                                "Send feedback",
                                color: c.accent,
                                size: 12.5,
                                weight: Medium,
                                no_wrap,
                            )
                        }
                    ],
                ),
                Row(
                    items_center,
                    gap: 8.0,
                    children: [
                        Row(
                            items_center,
                            gap: 8.0,
                            cursor: CursorStyle::Pointer,
                            on_click: toggle(index, 1),
                            children: [
                                Text(
                                    if on { "Enabled" } else { "Enable" },
                                    color: c.text_secondary,
                                    size: 12.0,
                                ),
                                Row(
                                    items_center,
                                    w: 32.0,
                                    h: 18.0,
                                    p: 2.0,
                                    rounded: 99.0,
                                    bg: if on { c.accent } else { c.border_strong },
                                    child: Container(
                                        w: 14.0,
                                        h: 14.0,
                                        rounded: 99.0,
                                        bg: c.on_accent,
                                        translate: (knob_x, 0.0),
                                    ),
                                ),
                            ],
                        ),
                        close(arena, t, index, c.text_muted),
                    ],
                ),
            ],
        )
    )
}
