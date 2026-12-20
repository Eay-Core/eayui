//! Banners `292..=295` (usage limit, region suggestion, rotating messages, beta opt-in)
//! and the shared banner snippets.

use super::*;
use eayui_components::{AnimatePreset, AnimatedSwitcher, Badge, BadgeTone};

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
    let msg = message(arena, t, IconKind::Database, msg_s, c.text);
    let fill_w = arena.animate_spring(key(index, 2), ratio);
    let fill = div()
        .w(140.0 * fill_w)
        .h(6.0)
        .rounded(3.0)
        .bg(tone)
        .build(arena);
    let track = div()
        .row()
        .w(140.0)
        .h(6.0)
        .rounded(3.0)
        .bg(c.border)
        .child(fill)
        .build(arena);
    let amount = text_mono(arena, format!("{used:.1} / 10 GB"), c.text_secondary, 11.0);
    let meter = group(arena, 8.0, vec![track, amount]);
    let left = div()
        .row()
        .wrap()
        .items_center()
        .gap(14.0)
        .children([msg, meter])
        .build(arena);
    let upload = if n < STEPS {
        act_btn(
            arena,
            t,
            "Upload 600 MB",
            ButtonVariant::Ghost,
            set(index, 1, n + 1),
        )
    } else {
        act_btn(
            arena,
            t,
            "Reset demo",
            ButtonVariant::Ghost,
            set(index, 1, 0),
        )
    };
    let upgrade = act_btn(
        arena,
        t,
        "Upgrade",
        ButtonVariant::Primary,
        set(index, 1, 0),
    );
    let x = close(arena, t, index, c.text_muted);
    let right = group(arena, 6.0, vec![upload, upgrade, x]);
    strip(arena, tone.with_alpha(0.1), vec![left, right])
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
    let msg = message(arena, t, icon, msg_s, c.text);
    let variant = if switched {
        ButtonVariant::Ghost
    } else {
        ButtonVariant::Primary
    };
    let act = act_btn(arena, t, act_s, variant, toggle(index, 1));
    let x = close(arena, t, index, c.text_muted);
    let right = group(arena, 6.0, vec![act, x]);
    (strip(arena, c.elevated, vec![msg, right]), store)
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
    let content = AnimatedSwitcher::new(key(index, 3), shown as u64, content)
        .preset(AnimatePreset::SlideUp)
        .distance(6.0)
        .motion(t.motion)
        .build(arena);

    let arrow = |arena: &mut UiArena, ic: IconKind, a: eayui_core::Action| {
        let g = Icon::new(ic)
            .size(14.0)
            .color(c.text_secondary)
            .build(arena, t);
        div()
            .row()
            .items_center()
            .justify_center()
            .w(24.0)
            .h(24.0)
            .rounded(t.radius.sm)
            .hover_bg(c.hover)
            .cursor(CursorStyle::Pointer)
            .on_click(a)
            .child(g)
            .build(arena)
    };
    let prev = arrow(arena, IconKind::ChevronLeft, go((shown + N - 1) % N));
    let next = arrow(arena, IconKind::ChevronRight, go((shown + 1) % N));
    let pause_act = if playing {
        set(index, 1, shown + N)
    } else {
        set(index, 1, (shown + N - steps % N) % N)
    };
    let pause = arrow(
        arena,
        if playing {
            IconKind::Pause
        } else {
            IconKind::Play
        },
        pause_act,
    );
    let dots: Vec<NodeId> = (0..N)
        .map(|i| {
            let on = i == shown;
            div()
                .w(if on { 14.0 } else { 6.0 })
                .h(6.0)
                .rounded(3.0)
                .bg(if on { c.accent } else { c.border_strong })
                .cursor(CursorStyle::Pointer)
                .on_click(go(i))
                .build(arena)
        })
        .collect();
    let dots = group(arena, 4.0, dots);
    let mut controls = vec![prev];
    if !narrow {
        controls.push(dots);
    }
    controls.extend([next, pause, close(arena, t, index, c.text_muted)]);
    let right = group(arena, 4.0, controls);
    strip(arena, c.elevated, vec![content, right])
}

fn beta(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    let c = &t.colors;
    let on = flag(arena, index, 1, false);
    let badge = Badge::new("Beta").tone(BadgeTone::Accent).build(arena, t);
    let msg_s = if on {
        "The new block editor is on for your workspace."
    } else {
        "Try the new block editor: faster, keyboard-first."
    };
    let m = text_medium(arena, msg_s, c.text, 12.5);
    let mut left_kids = vec![badge, m];
    if on {
        let fb = text_medium(arena, "Send feedback", c.accent, 12.5);
        left_kids.push(text_no_wrap(arena, fb));
    }
    let left = div()
        .row()
        .wrap()
        .items_center()
        .gap(8.0)
        .shrink(1.0)
        .min_w(0.0)
        .children(left_kids)
        .build(arena);
    let knob_x = arena.animate_spring(key(index, 2), if on { 14.0 } else { 0.0 });
    let knob = div()
        .w(14.0)
        .h(14.0)
        .rounded(99.0)
        .bg(c.on_accent)
        .translate(knob_x, 0.0)
        .build(arena);
    let track = div()
        .row()
        .items_center()
        .w(32.0)
        .h(18.0)
        .p(2.0)
        .rounded(99.0)
        .bg(if on { c.accent } else { c.border_strong })
        .child(knob)
        .build(arena);
    let lbl = text(
        arena,
        if on { "Enabled" } else { "Enable" },
        c.text_secondary,
        12.0,
    );
    let switch = div()
        .row()
        .items_center()
        .gap(8.0)
        .cursor(CursorStyle::Pointer)
        .on_click(toggle(index, 1))
        .children([lbl, track])
        .build(arena);
    let x = close(arena, t, index, c.text_muted);
    let right = group(arena, 8.0, vec![switch, x]);
    let bg = if on { c.accent_subtle } else { c.elevated };
    strip(arena, bg, vec![left, right])
}

pub(super) const BANNER_UI: &str = r#"use eayui_components::{Icon, IconKind, ui};
use eayui_core::{auto_toggle_action, CursorStyle};

let dismissed = arena.auto_bool(BANNER_KEY, false);

let banner = ui!(arena, theme =>
    if dismissed {
        Container(py: 8.0, on_click: auto_toggle_action(BANNER_KEY),
            child: Text("Show it again", color: theme.colors.accent))
    } else {
        Row(w_full, wrap, items_center, justify_between, px: 16.0, py: 9.0,
            bg: theme.colors.elevated,
            children: [
                Text("Free shipping on orders over €50", weight: Medium),
                Container(
                    cursor: CursorStyle::Pointer,
                    on_click: auto_toggle_action(BANNER_KEY),
                    child: Icon(IconKind::Close),
                ),
            ],
        )
    }
);"#;

pub(super) const BANNER_BUILDER: &str = r#"use eayui_components::{Icon, IconKind};
use eayui_core::{auto_toggle_action, div, text, text_medium, CursorStyle};

let c = &theme.colors;
let dismissed = arena.auto_bool(BANNER_KEY, false);
let banner = if dismissed {
    let again = text_medium(arena, "Show it again", c.accent, 12.0);
    div().row().py(8.0)
        .cursor(CursorStyle::Pointer)
        .on_click(auto_toggle_action(BANNER_KEY))
        .child(again)
        .build(arena)
} else {
    let msg = text(arena, "Free shipping on orders over €50", c.text, 12.5);
    let x = Icon::new(IconKind::Close).size(14.0).color(c.text_muted).build(arena, theme);
    let close = div().row()
        .cursor(CursorStyle::Pointer)
        .on_click(auto_toggle_action(BANNER_KEY))
        .child(x)
        .build(arena);
    div().row().wrap().w_full().items_center().justify_between()
        .px(16.0).py(9.0).bg(c.elevated)
        .children([msg, close])
        .build(arena)
};"#;
