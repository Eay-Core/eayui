//! Hero blocks `252..=255`: Video, Editorial, Gradient Mesh, Announcement.

use super::*;

pub(super) fn video(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> Vec<NodeId> {
    const LEN: f32 = 84.0;
    let c = &t.colors;
    let playing = arena.auto_bool(key(index, 1), false);
    // Progress advances only while playing, so pause/resume continues from the same spot.
    let pos_k = key(index, 2);
    let last_k = key(index, 3);
    let pos = arena.auto_f32(pos_k, 0.0);
    let now = arena.elapsed_secs;
    let last = arena.auto_f32(last_k, now);
    let pos = if playing {
        (pos + (now - last).clamp(0.0, 0.25)) % LEN
    } else {
        pos
    };
    arena.set_auto_f32(pos_k, pos);
    arena.set_auto_f32(last_k, now);
    if playing {
        arena.wants_continuous_frame = true;
    }

    let icon = Icon::new(if playing {
        IconKind::Pause
    } else {
        IconKind::Play
    })
    .size(22.0)
    .color(Rgba::rgba8(255, 255, 255, 255))
    .build(arena, t);
    let play = div()
        .row()
        .items_center()
        .justify_center()
        .w(62.0)
        .h(62.0)
        .rounded(99.0)
        .bg(Rgba::rgba8(255, 255, 255, 46))
        .border(1.0, Rgba::rgba8(255, 255, 255, 90))
        .cursor(CursorStyle::Pointer)
        .on_click(toggle(index, 1))
        .child(icon)
        .build(arena);
    let ratio = pos / LEN;
    let fill = div()
        .w_full()
        .h(3.0)
        .bg(Rgba::rgba8(255, 255, 255, 230))
        .build(arena);
    let fill = div()
        .row()
        .w(0.0)
        .grow(ratio.max(0.001))
        .child(fill)
        .build(arena);
    let rest = div()
        .h(3.0)
        .grow((1.0 - ratio).max(0.001))
        .bg(Rgba::rgba8(255, 255, 255, 60))
        .build(arena);
    let track = div().row().w_full().children([fill, rest]).build(arena);
    let fmt = |s: f32| format!("{}:{:02}", s as u32 / 60, s as u32 % 60);
    let time = text_mono(
        arena,
        format!("{} / {}", fmt(pos), fmt(LEN)),
        Rgba::rgba8(255, 255, 255, 220),
        10.5,
    );
    let controls = div()
        .col()
        .w_full()
        .gap(6.0)
        .children([time, track])
        .build(arena);
    let mid = div()
        .row()
        .w_full()
        .grow(1.0)
        .items_center()
        .justify_center()
        .child(play)
        .build(arena);
    let poster = div()
        .col()
        .w_full()
        .h(if narrow { 200.0 } else { 260.0 })
        .p(14.0)
        .rounded(t.radius.lg)
        .bg_linear_3(135.0, c.accent, c.info, Rgba::rgba8(20, 20, 30, 255))
        .shadow_lg()
        .children([mid, controls])
        .build(arena);
    let watch = action_btn(
        arena,
        t,
        if playing {
            "Pause tour"
        } else {
            "Watch the tour"
        },
        ButtonVariant::Primary,
        toggle(index, 1),
    );
    let kids = vec![
        eyebrow(arena, t, "84-second tour"),
        headline(arena, t, "See a launch go from draft to done", 28.0),
        lede(
            arena,
            t,
            "No sign-up, no sales call. Press play and watch a real team ship.",
        ),
        watch,
    ];
    let left = copy_col(arena, kids, false);
    let right = div()
        .col()
        .grow(1.4)
        .basis_0()
        .min_w(0.0)
        .child(poster)
        .build(arena);
    let top = nav(arena, t, "Launchpad", IconKind::Rocket);
    vec![top, split(arena, narrow, left, right)]
}

pub(super) fn editorial(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    narrow: bool,
) -> Vec<NodeId> {
    let c = &t.colors;
    let kicker = text_mono(
        arena,
        "ISSUE 14 — THE QUIET SOFTWARE ISSUE",
        c.text_muted,
        11.0,
    );
    let h1 = headline(
        arena,
        t,
        "Tools that get out",
        if narrow { 34.0 } else { 52.0 },
    );
    let h2 = text_bold(
        arena,
        "of the way.",
        c.accent,
        if narrow { 34.0 } else { 52.0 },
    );
    let sub = lede(
        arena,
        t,
        "Essays and interviews on building software people forget they are using.",
    );
    let read = btn(arena, t, "Read the issue", ButtonVariant::Primary);
    let sub_btn = btn(arena, t, "Subscribe", ButtonVariant::Ghost);
    let ctas = group(arena, 8.0, vec![read, sub_btn]);
    let copy = div()
        .col()
        .w_full()
        .gap(10.0)
        .px(if narrow { 20.0 } else { 40.0 })
        .pt(36.0)
        .pb(24.0)
        .children([kicker, h1, h2, sub, ctas])
        .build(arena);
    let label = text(arena, "Read by teams at", c.text_muted, 11.5);
    let label = div()
        .row()
        .w_full()
        .px(if narrow { 20.0 } else { 40.0 })
        .child(label)
        .build(arena);
    let strip = Marquee::new(key(index, 1), |arena, t| {
        let names = [
            "Northbeam",
            "Kettle & Co",
            "Orrery",
            "Halftone",
            "Fernway",
            "Pebble Labs",
            "Corvid",
        ];
        let kids: Vec<NodeId> = names
            .iter()
            .map(|n| {
                let l = text_semibold(arena, *n, t.colors.text_secondary, 16.0);
                text_no_wrap(arena, l)
            })
            .collect();
        div()
            .row()
            .items_center()
            .gap(36.0)
            .children(kids)
            .build(arena)
    })
    .speed(36.0)
    .build(arena, t);
    let strip = div().col().w_full().py(18.0).child(strip).build(arena);
    let top = nav(arena, t, "Margin", IconKind::Feather);
    vec![top, copy, label, strip]
}

pub(super) fn gradient_mesh(arena: &mut UiArena, t: &EayTheme, index: usize) -> Vec<NodeId> {
    const PALETTES: [(&str, [u8; 9]); 3] = [
        ("Dusk", [124, 92, 255, 255, 122, 162, 64, 196, 255]),
        ("Lagoon", [32, 201, 151, 56, 132, 255, 160, 236, 208]),
        ("Ember", [255, 138, 76, 240, 70, 110, 255, 201, 87]),
    ];
    let c = &t.colors;
    let p = pick(arena, index, 0, PALETTES.len(), 0);
    let v = PALETTES[p].1;
    let col = |i: usize, a: u8| Rgba::rgba8(v[i * 3], v[i * 3 + 1], v[i * 3 + 2], a);
    let blob = |arena: &mut UiArena, center: [f32; 2], col: Rgba| {
        div()
            .absolute()
            .inset_all(0.0)
            .bg_gradient(Gradient::radial_stops(
                center,
                0.62,
                &[col, col.with_alpha(0.0)],
            ))
            .build(arena)
    };
    let b1 = blob(arena, [0.2, 0.25], col(0, 150));
    let b2 = blob(arena, [0.82, 0.3], col(1, 130));
    let b3 = blob(arena, [0.5, 0.95], col(2, 140));

    let swatches: Vec<NodeId> = PALETTES
        .iter()
        .enumerate()
        .map(|(i, (name, _))| {
            let on = i == p;
            let l = text_medium(arena, *name, if on { c.text } else { c.text_muted }, 11.5);
            let l = text_no_wrap(arena, l);
            let mut b = div()
                .row()
                .px(10.0)
                .py(3.0)
                .rounded(t.radius.full)
                .cursor(CursorStyle::Pointer)
                .on_click(set(index, 0, i))
                .child(l);
            if on {
                b = b.bg(c.surface).border(1.0, c.border);
            }
            b.build(arena)
        })
        .collect();
    let switcher = div()
        .row()
        .p(3.0)
        .rounded(t.radius.full)
        .bg(c.surface.with_alpha(0.6))
        .children(swatches)
        .build(arena);
    let start = btn(arena, t, "Start building", ButtonVariant::Primary);
    let docs = btn(arena, t, "Read the docs", ButtonVariant::Outline);
    let ctas = group(arena, 8.0, vec![start, docs]);
    let content = div()
        .col()
        .w_full()
        .items_center()
        .gap(14.0)
        .px(24.0)
        .py(56.0)
        .children([
            eyebrow(arena, t, "Realtime by default"),
            headline(arena, t, "Data that moves as fast as you do", 32.0),
            lede(
                arena,
                t,
                "Sync state across every client in under 50 ms. No sockets to babysit.",
            ),
            ctas,
            switcher,
        ])
        .build(arena);
    let mesh = div()
        .col()
        .w_full()
        .clip()
        .children([b1, b2, b3, content])
        .build(arena);
    let top = nav(arena, t, "Currents", IconKind::Activity);
    vec![top, mesh]
}

pub(super) fn announcement(arena: &mut UiArena, t: &EayTheme, index: usize) -> Vec<NodeId> {
    const NEWS: [(&str, &str); 3] = [
        ("v3.2", "Branch previews for every pull request"),
        ("New", "Audit log export to your warehouse"),
        ("Beta", "Edge functions in 30 regions"),
    ];
    let c = &t.colors;
    let cur = pick(arena, index, 0, NEWS.len(), 0);
    let hidden = arena.auto_bool(key(index, 1), false);
    let mut kids = Vec::new();
    if hidden {
        let back = text_medium(arena, "Show what's new", c.accent, 12.0);
        kids.push(
            div()
                .row()
                .cursor(CursorStyle::Pointer)
                .on_click(toggle(index, 1))
                .child(back)
                .build(arena),
        );
    } else {
        let (tag, msg) = NEWS[cur];
        let tag_l = text_semibold(arena, tag, c.on_accent, 10.5);
        let tag_n = div()
            .row()
            .px(7.0)
            .py(1.0)
            .rounded(t.radius.full)
            .bg(c.accent)
            .child(tag_l)
            .build(arena);
        let msg_l = text(arena, msg, c.text_secondary, 12.0);
        let msg_l = text_no_wrap(arena, msg_l);
        let arrow = Icon::new(IconKind::ArrowRight)
            .size(12.0)
            .color(c.text_muted)
            .build(arena, t);
        let next = div()
            .row()
            .items_center()
            .gap(8.0)
            .cursor(CursorStyle::Pointer)
            .on_click(set(index, 0, (cur + 1) % NEWS.len()))
            .children([tag_n, msg_l, arrow])
            .build(arena);
        let close = Icon::new(IconKind::Close)
            .size(11.0)
            .color(c.text_muted)
            .build(arena, t);
        let close = div()
            .row()
            .p(3.0)
            .rounded(99.0)
            .hover_bg(c.hover)
            .cursor(CursorStyle::Pointer)
            .on_click(toggle(index, 1))
            .child(close)
            .build(arena);
        kids.push(
            div()
                .row()
                .items_center()
                .gap(10.0)
                .pl(4.0)
                .pr(6.0)
                .py(4.0)
                .rounded(t.radius.full)
                .border(1.0, c.border)
                .bg(c.surface)
                .children([next, close])
                .build(arena),
        );
    }
    let count = text_mono(
        arena,
        format!(
            "{} / {} · click the chip for the next update",
            cur + 1,
            NEWS.len()
        ),
        c.text_muted,
        10.5,
    );
    let start = btn(arena, t, "Deploy a project", ButtonVariant::Primary);
    let sales = btn(arena, t, "Talk to us", ButtonVariant::Outline);
    kids.extend([
        headline(arena, t, "Ship previews, not screenshots", 32.0),
        lede(
            arena,
            t,
            "Every branch gets its own URL, data and logs — reviewed before it merges.",
        ),
        group(arena, 8.0, vec![start, sales]),
        count,
    ]);
    let content = div()
        .col()
        .w_full()
        .items_center()
        .gap(14.0)
        .px(24.0)
        .py(52.0)
        .children(kids)
        .build(arena);
    let top = nav(arena, t, "Forkline", IconKind::Workflow);
    vec![top, content]
}
