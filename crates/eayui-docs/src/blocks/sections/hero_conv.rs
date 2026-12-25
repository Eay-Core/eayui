//! Hero blocks `259..=261`: Waitlist, Testimonial, Pricing Teaser.

use super::*;
use eayui_components::{Badge, BadgeTone, ui};

pub(super) fn waitlist(arena: &mut UiArena, t: &EayTheme, index: usize) -> Vec<NodeId> {
    const BASE: u32 = 2_481;
    let c = &t.colors;
    let joined = arena.auto_bool(key(index, 1), false);
    let count = BASE + u32::from(joined);
    let fmt = |n: u32| format!("{},{:03}", n / 1000, n % 1000);
    let content = ui!(arena, t =>
        Column(
            w_full,
            items_center,
            gap: 14.0,
            px: 24.0,
            py: 52.0,
            children: [
                eyebrow(arena, t, "Private beta · spring"),
                Text("Bookkeeping that closes itself", color: c.text, size: 30.0, weight: Bold),
                Text(
                    "We reconcile, categorise and flag the odd ones out. You just approve.",
                    color: c.text_muted,
                    size: 14.0,
                ),
                if joined {
                    Row(
                        items_center,
                        gap: 10.0,
                        px: 14.0,
                        py: 10.0,
                        rounded: t.radius.full,
                        border: (1.0, c.success.with_alpha(0.5)),
                        bg: c.success.with_alpha(0.08),
                        children: [
                            Icon(IconKind::Check, size: 14.0, color: c.success),
                            Text(
                                format!("You're #{} — we'll email you", fmt(count)),
                                color: c.text,
                                size: 13.0,
                                weight: Medium,
                                no_wrap,
                            ),
                            Row(
                                cursor: CursorStyle::Pointer,
                                on_click: toggle(index, 1),
                                child: Text("Undo", color: c.accent, size: 12.0, weight: Medium),
                            ),
                        ],
                    )
                } else {
                    Row(
                        w_full,
                        max_w: 420.0,
                        items_center,
                        p: 4.0,
                        rounded: t.radius.full,
                        border: (1.0, c.border_strong),
                        bg: c.surface,
                        children: [
                            Row(
                                items_center,
                                gap: 8.0,
                                grow: 1.0,
                                px: 10.0,
                                children: [
                                    Icon(IconKind::Mail, size: 14.0, color: c.text_muted),
                                    Text(
                                        "you@company.com",
                                        color: c.text_muted,
                                        size: 13.0,
                                        no_wrap,
                                    ),
                                ],
                            ),
                            Button(
                                "Join waitlist",
                                size: ControlSize::Sm,
                                variant: ButtonVariant::Primary,
                                on_click: toggle(index, 1),
                            ),
                        ],
                    )
                }
                Row(
                    items_center,
                    gap: 10.0,
                    children: [
                        Row(
                            items_center,
                            gap: 2.0,
                            children: [
                                for (a, b) in [
                                    (c.accent, c.info),
                                    (c.warning, c.danger),
                                    (c.success, c.info),
                                ]
                                .iter() {
                                    Container(
                                        w: 22.0,
                                        h: 22.0,
                                        rounded: 99.0,
                                        border: (2.0, c.canvas),
                                        bg_linear: (135.0, *a, *b),
                                    )
                                }
                            ],
                        ),
                        Text(
                            format!("{} people already waiting", fmt(count)),
                            color: c.text_muted,
                            size: 12.0,
                        ),
                    ],
                ),
            ],
        )
    );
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
    let arrow = |arena: &mut UiArena, icon: IconKind, to: usize| {
        ui!(arena, t =>
            Row(
                items_center,
                justify_center,
                w: 28.0,
                h: 28.0,
                rounded: 99.0,
                border: (1.0, c.border),
                hover_bg: c.hover,
                cursor: CursorStyle::Pointer,
                on_click: set(index, 0, to),
                child: Icon(icon, size: 14.0, color: c.text_secondary),
            )
        )
    };
    let card = ui!(arena, t =>
        Column(
            grow: 1.0,
            basis_0,
            min_w: 0.0,
            w_full,
            gap: 14.0,
            p: 20.0,
            rounded: t.radius.lg,
            border: (1.0, c.border),
            bg: c.surface,
            shadow_md,
            children: [
                Row(
                    items_center,
                    gap: 2.0,
                    children: [
                        for _ in 0..5 {
                            Icon(IconKind::Star, size: 13.0, color: c.warning)
                        }
                    ],
                ),
                Text(format!("“{quote}”"), color: c.text, size: 16.0, weight: Medium),
                Row(
                    items_center,
                    gap: 10.0,
                    children: [
                        Container(
                            w: 32.0,
                            h: 32.0,
                            rounded: 99.0,
                            bg_linear: (135.0, c.accent, c.info),
                        ),
                        Column(
                            children: [
                                Text(name, color: c.text, size: 13.0, weight: SemiBold),
                                Text(role, color: c.text_muted, size: 11.5),
                            ],
                        ),
                    ],
                ),
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    gap: 12.0,
                    children: [
                        Row(
                            items_center,
                            gap: 5.0,
                            children: [
                                for i in 0..n {
                                    let on = i == cur;
                                    Container(
                                        w: if on { 16.0 } else { 6.0 },
                                        h: 6.0,
                                        rounded: 99.0,
                                        bg: if on { c.accent } else { c.border_strong },
                                        cursor: CursorStyle::Pointer,
                                        on_click: set(index, 0, i),
                                    )
                                }
                            ],
                        ),
                        Row(
                            items_center,
                            gap: 6.0,
                            children: [
                                arrow(arena, IconKind::ChevronLeft, (cur + n - 1) % n),
                                arrow(arena, IconKind::ChevronRight, (cur + 1) % n),
                            ],
                        ),
                    ],
                ),
            ],
        )
    );
    let kids = vec![
        eyebrow(arena, t, "Trusted by 1,200 teams"),
        ui!(arena, t =>
            Text("Release days without the war room", color: c.text, size: 28.0, weight: Bold)
        ),
        ui!(arena, t =>
            Text(
                "Checklists, approvals and rollbacks in one calm timeline.",
                color: c.text_muted,
                size: 14.0,
            )
        ),
        ui!(arena, t =>
            Row(
                items_center,
                gap: 8.0,
                children: [
                    Button("Start a trial", size: ControlSize::Sm, variant: ButtonVariant::Primary),
                    Button("Book a demo", size: ControlSize::Sm, variant: ButtonVariant::Ghost),
                ],
            )
        ),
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
    let billing = ui!(arena, t =>
        Row(
            items_center,
            gap: 8.0,
            children: [
                Text("Monthly", color: if yearly { c.text_muted } else { c.text }, size: 12.0),
                Container(
                    w: 36.0,
                    h: 20.0,
                    rounded: 99.0,
                    bg: if yearly { c.accent } else { c.border_strong },
                    cursor: CursorStyle::Pointer,
                    on_click: toggle(index, 1),
                    child: Container(
                        absolute,
                        inset: (Some(2.0), None, None, Some(2.0 + knob_x)),
                        w: 16.0,
                        h: 16.0,
                        rounded: 99.0,
                        bg: Rgba::rgba8(255, 255, 255, 255),
                        shadow_sm,
                    ),
                ),
                Text("Yearly", color: if yearly { c.text } else { c.text_muted }, size: 12.0),
                Badge("Save 20%", tone: BadgeTone::Success),
            ],
        )
    );
    let kids = vec![
        eyebrow(arena, t, "Simple pricing"),
        ui!(arena, t =>
            Text("One plan for the whole team", color: c.text, size: 28.0, weight: Bold)
        ),
        ui!(arena, t =>
            Text(
                "Every feature, every seat. Switch to yearly and two months are on us.",
                color: c.text_muted,
                size: 14.0,
            )
        ),
        billing,
    ];
    let left = copy_col(arena, kids, false);
    let right = ui!(arena, t =>
        Row(
            grow: 1.0,
            basis_0,
            justify_center,
            child: Column(
                grow: 1.0,
                basis_0,
                min_w: 0.0,
                w_full,
                max_w: 340.0,
                gap: 10.0,
                p: 20.0,
                rounded: t.radius.lg,
                border: (1.0, c.accent.with_alpha(0.6)),
                bg: c.surface,
                shadow_lg,
                children: [
                    Text("Team", color: c.text, size: 14.0, weight: SemiBold),
                    Row(
                        items_end,
                        gap: 6.0,
                        children: [
                            Text(format!("${price}"), color: c.text, size: 34.0, weight: Bold),
                            Text("/ seat / month", color: c.text_muted, size: 12.0),
                        ],
                    ),
                    Text(
                        if yearly {
                            "Billed $228 yearly per seat"
                        } else {
                            "Billed monthly, cancel anytime"
                        },
                        color: c.text_muted,
                        size: 11.5,
                    ),
                    for f in ["Unlimited projects", "SSO and audit log", "Priority support"] {
                        let ic = ui!(arena, t =>
                            Icon(IconKind::Check, size: 13.0, color: c.success)
                        );
                        let l = ui!(arena, t => Text(f, color: c.text_secondary, size: 12.5));
                        Row(items_center, gap: 8.0, children: [ic, l])
                    }
                    Button(
                        "Start 14-day trial",
                        size: ControlSize::Sm,
                        variant: ButtonVariant::Primary,
                    ),
                ],
            ),
        )
    );
    let top = nav(arena, t, "Northlight", IconKind::Compass);
    vec![top, split(arena, narrow, left, right)]
}
