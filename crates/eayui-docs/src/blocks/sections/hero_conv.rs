//! Hero blocks `259..=261`: Waitlist, Testimonial, Pricing Teaser.

use super::*;
use eayui_components::{Badge, BadgeTone};

pub(super) fn waitlist(arena: &mut UiArena, t: &EayTheme, index: usize) -> Vec<NodeId> {
    const BASE: u32 = 2_481;
    let c = &t.colors;
    let joined = arena.auto_bool(key(index, 1), false);
    let count = BASE + u32::from(joined);
    let fmt = |n: u32| format!("{},{:03}", n / 1000, n % 1000);

    let action = if joined {
        let ok = Icon::new(IconKind::Check)
            .size(14.0)
            .color(c.success)
            .build(arena, t);
        let l = text_medium(
            arena,
            format!("You're #{} — we'll email you", fmt(count)),
            c.text,
            13.0,
        );
        let l = text_no_wrap(arena, l);
        let undo = text_medium(arena, "Undo", c.accent, 12.0);
        let undo = div()
            .row()
            .cursor(CursorStyle::Pointer)
            .on_click(toggle(index, 1))
            .child(undo)
            .build(arena);
        div()
            .row()
            .items_center()
            .gap(10.0)
            .px(14.0)
            .py(10.0)
            .rounded(t.radius.full)
            .border(1.0, c.success.with_alpha(0.5))
            .bg(c.success.with_alpha(0.08))
            .children([ok, l, undo])
            .build(arena)
    } else {
        let mail = Icon::new(IconKind::Mail)
            .size(14.0)
            .color(c.text_muted)
            .build(arena, t);
        let ph = text(arena, "you@company.com", c.text_muted, 13.0);
        let ph = text_no_wrap(arena, ph);
        let field = div()
            .row()
            .items_center()
            .gap(8.0)
            .grow(1.0)
            .px(10.0)
            .children([mail, ph])
            .build(arena);
        let join = action_btn(
            arena,
            t,
            "Join waitlist",
            ButtonVariant::Primary,
            toggle(index, 1),
        );
        div()
            .row()
            .w_full()
            .max_w(420.0)
            .items_center()
            .p(4.0)
            .rounded(t.radius.full)
            .border(1.0, c.border_strong)
            .bg(c.surface)
            .children([field, join])
            .build(arena)
    };
    let faces: Vec<NodeId> = [
        (c.accent, c.info),
        (c.warning, c.danger),
        (c.success, c.info),
    ]
    .iter()
    .map(|(a, b)| {
        div()
            .w(22.0)
            .h(22.0)
            .rounded(99.0)
            .border(2.0, c.canvas)
            .bg_linear(135.0, *a, *b)
            .build(arena)
    })
    .collect();
    let faces = group(arena, 2.0, faces);
    let social = text(
        arena,
        format!("{} people already waiting", fmt(count)),
        c.text_muted,
        12.0,
    );
    let social = group(arena, 10.0, vec![faces, social]);
    let content = div()
        .col()
        .w_full()
        .items_center()
        .gap(14.0)
        .px(24.0)
        .py(52.0)
        .children([
            eyebrow(arena, t, "Private beta · spring"),
            headline(arena, t, "Bookkeeping that closes itself", 30.0),
            lede(
                arena,
                t,
                "We reconcile, categorise and flag the odd ones out. You just approve.",
            ),
            action,
            social,
        ])
        .build(arena);
    let top = nav(arena, t, "Ledgerly", IconKind::Calendar);
    vec![top, content]
}

pub(super) fn testimonial(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    narrow: bool,
) -> Vec<NodeId> {
    const QUOTES: [(&str, &str, &str); 3] = [
        (
            "We cut our release checklist from two days to forty minutes.",
            "Imani Okafor",
            "Head of Platform, Brightwell",
        ),
        (
            "The first tool our designers and engineers both open on purpose.",
            "Tomás Reyes",
            "CTO, Pinecrest Studio",
        ),
        (
            "Onboarding a new hire now takes a single afternoon.",
            "Hana Sato",
            "Engineering Manager, Loom & Ladder",
        ),
    ];
    let c = &t.colors;
    let n = QUOTES.len();
    let cur = pick(arena, index, 0, n, 0);
    let (quote, name, role) = QUOTES[cur];
    let stars: Vec<NodeId> = (0..5)
        .map(|_| {
            Icon::new(IconKind::Star)
                .size(13.0)
                .color(c.warning)
                .build(arena, t)
        })
        .collect();
    let stars = group(arena, 2.0, stars);
    let q = text_medium(arena, format!("“{quote}”"), c.text, 16.0);
    let avatar = div()
        .w(32.0)
        .h(32.0)
        .rounded(99.0)
        .bg_linear(135.0, c.accent, c.info)
        .build(arena);
    let who_n = text_semibold(arena, name, c.text, 13.0);
    let who_r = text(arena, role, c.text_muted, 11.5);
    let who = div().col().children([who_n, who_r]).build(arena);
    let person = group(arena, 10.0, vec![avatar, who]);
    let arrow = |arena: &mut UiArena, icon: IconKind, to: usize| {
        let ic = Icon::new(icon)
            .size(14.0)
            .color(c.text_secondary)
            .build(arena, t);
        div()
            .row()
            .items_center()
            .justify_center()
            .w(28.0)
            .h(28.0)
            .rounded(99.0)
            .border(1.0, c.border)
            .hover_bg(c.hover)
            .cursor(CursorStyle::Pointer)
            .on_click(set(index, 0, to))
            .child(ic)
            .build(arena)
    };
    let prev = arrow(arena, IconKind::ChevronLeft, (cur + n - 1) % n);
    let next = arrow(arena, IconKind::ChevronRight, (cur + 1) % n);
    let dots: Vec<NodeId> = (0..n)
        .map(|i| {
            let on = i == cur;
            div()
                .w(if on { 16.0 } else { 6.0 })
                .h(6.0)
                .rounded(99.0)
                .bg(if on { c.accent } else { c.border_strong })
                .cursor(CursorStyle::Pointer)
                .on_click(set(index, 0, i))
                .build(arena)
        })
        .collect();
    let dots = group(arena, 5.0, dots);
    let arrows = group(arena, 6.0, vec![prev, next]);
    let nav_row = spread(arena, vec![dots, arrows]);
    let card = div()
        .col()
        .grow(1.0)
        .basis_0()
        .min_w(0.0)
        .w_full()
        .gap(14.0)
        .p(20.0)
        .rounded(t.radius.lg)
        .border(1.0, c.border)
        .bg(c.surface)
        .shadow_md()
        .children([stars, q, person, nav_row])
        .build(arena);
    let start = btn(arena, t, "Start a trial", ButtonVariant::Primary);
    let demo = btn(arena, t, "Book a demo", ButtonVariant::Ghost);
    let kids = vec![
        eyebrow(arena, t, "Trusted by 1,200 teams"),
        headline(arena, t, "Release days without the war room", 28.0),
        lede(
            arena,
            t,
            "Checklists, approvals and rollbacks in one calm timeline.",
        ),
        group(arena, 8.0, vec![start, demo]),
    ];
    let left = copy_col(arena, kids, false);
    let top = nav(arena, t, "Shipyard", IconKind::Rocket);
    vec![top, split(arena, narrow, left, card)]
}

pub(super) fn pricing_teaser(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    narrow: bool,
) -> Vec<NodeId> {
    let c = &t.colors;
    let yearly = arena.auto_bool(key(index, 1), true);
    let price = if yearly { 19 } else { 24 };

    let knob_x = arena.animate_spring(key(index, 2), if yearly { 16.0 } else { 0.0 });
    let knob = div()
        .absolute()
        .inset(Some(2.0), None, None, Some(2.0 + knob_x))
        .w(16.0)
        .h(16.0)
        .rounded(99.0)
        .bg(Rgba::rgba8(255, 255, 255, 255))
        .shadow_sm()
        .build(arena);
    let switch = div()
        .w(36.0)
        .h(20.0)
        .rounded(99.0)
        .bg(if yearly { c.accent } else { c.border_strong })
        .cursor(CursorStyle::Pointer)
        .on_click(toggle(index, 1))
        .child(knob)
        .build(arena);
    let m = text(
        arena,
        "Monthly",
        if yearly { c.text_muted } else { c.text },
        12.0,
    );
    let y = text(
        arena,
        "Yearly",
        if yearly { c.text } else { c.text_muted },
        12.0,
    );
    let save = Badge::new("Save 20%")
        .tone(BadgeTone::Success)
        .build(arena, t);
    let billing = group(arena, 8.0, vec![m, switch, y, save]);

    let amount = text_bold(arena, format!("${price}"), c.text, 34.0);
    let per = text(arena, "/ seat / month", c.text_muted, 12.0);
    let price_row = div()
        .row()
        .items_end()
        .gap(6.0)
        .children([amount, per])
        .build(arena);
    let note = text(
        arena,
        if yearly {
            "Billed $228 yearly per seat"
        } else {
            "Billed monthly, cancel anytime"
        },
        c.text_muted,
        11.5,
    );
    let mut card_kids = vec![text_semibold(arena, "Team", c.text, 14.0), price_row, note];
    for f in [
        "Unlimited projects",
        "SSO and audit log",
        "Priority support",
    ] {
        let ic = Icon::new(IconKind::Check)
            .size(13.0)
            .color(c.success)
            .build(arena, t);
        let l = text(arena, f, c.text_secondary, 12.5);
        card_kids.push(group(arena, 8.0, vec![ic, l]));
    }
    card_kids.push(btn(arena, t, "Start 14-day trial", ButtonVariant::Primary));
    let card = div()
        .col()
        .grow(1.0)
        .basis_0()
        .min_w(0.0)
        .w_full()
        .max_w(340.0)
        .gap(10.0)
        .p(20.0)
        .rounded(t.radius.lg)
        .border(1.0, c.accent.with_alpha(0.6))
        .bg(c.surface)
        .shadow_lg()
        .children(card_kids)
        .build(arena);
    let kids = vec![
        eyebrow(arena, t, "Simple pricing"),
        headline(arena, t, "One plan for the whole team", 28.0),
        lede(
            arena,
            t,
            "Every feature, every seat. Switch to yearly and two months are on us.",
        ),
        billing,
    ];
    let left = copy_col(arena, kids, false);
    let right = div()
        .row()
        .grow(1.0)
        .basis_0()
        .justify_center()
        .child(card)
        .build(arena);
    let top = nav(arena, t, "Northlight", IconKind::Compass);
    vec![top, split(arena, narrow, left, right)]
}
