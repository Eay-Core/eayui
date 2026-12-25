//! Pricing blocks 284..=287: Recommended Tier, Single Plan, Enterprise Tiers, Feature Matrix.

use super::*;
use eayui_components::ui;

pub(super) fn recommended(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> NodeId {
    let sel = pick(arena, index, 0, TIERS.len(), 1);
    let cards: Vec<NodeId> = TIERS
        .iter()
        .enumerate()
        .map(|(i, (name, monthly, blurb, feats))| {
            // Lift wrapper so the hover motion applies to the whole card.
            let lift = if i == 1 { 4.0 } else { 2.0 };
            ui!(arena, t =>
                Column(
                    grow: 1.0,
                    basis_0,
                    min_w: 0.0,
                    hover_lift: lift,
                    child: tier_card(
                        arena,
                        t,
                        Card {
                            name,
                            price: format!("${monthly:.0}"),
                            period: "/month",
                            blurb,
                            features: feats,
                            highlight: i == sel,
                            badge: (i == 1).then_some("Most popular"),
                            cta: if i == sel {
                                "Current selection"
                            } else {
                                "Select plan"
                            },
                            action: Some(set(index, 0, i)),
                        },
                    ),
                )
            )
        })
        .collect();
    let row = cards_row(arena, cards, narrow);
    section(
        arena,
        t,
        "Pick a plan, change it any time",
        "Hover a card, click to select. Most teams start on Team.",
        vec![row],
    )
}

pub(super) fn single(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> NodeId {
    const FEATURES: [&str; 8] = [
        "Unlimited projects",
        "Unlimited guests",
        "Custom domains",
        "Version history",
        "Scheduled publishing",
        "API and webhooks",
        "SAML single sign-on",
        "99.9% uptime SLA",
    ];
    let c = &t.colors;
    let addon = flag(arena, index, 1, false);
    let shown = arena.animate_spring(key(index, 20), if addon { 24.0 + 9.0 } else { 24.0 });

    let knob_x = arena.animate_spring(key(index, 21), if addon { 16.0 } else { 0.0 });

    let per_col = if narrow {
        FEATURES.len()
    } else {
        FEATURES.len() / 2
    };
    let card = ui!(arena, t =>
        Column(
            w_full,
            max_w: 560.0,
            gap: 14.0,
            p: 24.0,
            rounded: t.radius.xl(),
            bg: c.surface,
            border: (1.0, c.border),
            shadow_md,
            children: [
                Text("Everything plan", color: c.text, size: 16.0, weight: SemiBold),
                Text(
                    "One price, every feature. Per editor, billed monthly.",
                    color: c.text_muted,
                    size: 13.0,
                ),
                Row(
                    items_end,
                    gap: 4.0,
                    children: [
                        Text(format!("${shown:.0}"), color: c.text, size: 40.0, weight: SemiBold),
                        Text("/editor/month", color: c.text_muted, size: 13.0),
                    ],
                ),
                Row(
                    w_full,
                    gap: 16.0,
                    children: [
                        for chunk in FEATURES.chunks(per_col) {
                            Column(
                                grow: 1.0,
                                basis_0,
                                gap: 8.0,
                                children: [
                                    for f in chunk.iter() {
                                        let ck = ui!(arena, t =>
                                            Icon(
                                                IconKind::CircleCheck,
                                                size: 14.0,
                                                color: c.success,
                                            )
                                        );
                                        let l = ui!(arena, t =>
                                            Text(*f, color: c.text_secondary, size: 13.0)
                                        );
                                        Row(items_center, gap: 8.0, children: [ck, l])
                                    }
                                ],
                            )
                        }
                    ],
                ),
                Row(
                    w_full,
                    items_center,
                    gap: 12.0,
                    p: 12.0,
                    rounded: t.radius.md,
                    border: (1.0, if addon { c.accent } else { c.border }),
                    cursor: CursorStyle::Pointer,
                    on_click: toggle(index, 1),
                    children: [
                        Column(
                            grow: 1.0,
                            min_w: 0.0,
                            children: [
                                Text("Priority support", color: c.text, size: 13.0, weight: Medium),
                                Text(
                                    "+$9 · 1-hour response, named engineer",
                                    color: c.text_muted,
                                    size: 12.0,
                                ),
                            ],
                        ),
                        Row(
                            items_center,
                            w: 36.0,
                            h: 20.0,
                            p: 2.0,
                            rounded: 99.0,
                            bg: if addon { c.accent } else { c.border_strong },
                            child: Container(
                                w: 16.0,
                                h: 16.0,
                                rounded: 99.0,
                                bg: Rgba::rgba8(255, 255, 255, 255),
                                translate: (knob_x, 0.0),
                            ),
                        ),
                    ],
                ),
                Row(
                    w_full,
                    justify_center,
                    py: 10.0,
                    rounded: t.radius.md,
                    bg: c.accent,
                    cursor: CursorStyle::Pointer,
                    press_scale: 0.98,
                    on_click: set(index, 2, 1),
                    child: Text(
                        "Start 14-day trial",
                        color: c.on_accent,
                        size: 13.5,
                        weight: Medium,
                    ),
                ),
            ],
        )
    );
    section(
        arena,
        t,
        "No tiers to decode",
        "Every team gets the same complete product.",
        vec![card],
    )
}

pub(super) fn enterprise(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> NodeId {
    let c = &t.colors;
    let requested = flag(arena, index, 1, false);
    let mut cards: Vec<NodeId> = TIERS[..2]
        .iter()
        .enumerate()
        .map(|(i, (name, monthly, blurb, feats))| {
            tier_card(
                arena,
                t,
                Card {
                    name,
                    price: format!("${monthly:.0}"),
                    period: "/month",
                    blurb,
                    features: &feats[..3],
                    highlight: false,
                    badge: None,
                    cta: "Get started",
                    action: Some(set(index, 0, i + 1)),
                },
            )
        })
        .collect();

    let ink = Rgba::rgba8(244, 244, 248, 255);
    let dim = ink.with_alpha(0.65);
    cards.push(ui!(arena, t =>
        Column(
            grow: 1.0,
            basis_0,
            min_w: 0.0,
            gap: 8.0,
            p: 18.0,
            rounded: t.radius.lg,
            bg_linear: (150.0, Rgba::rgba8(24, 26, 34, 255), Rgba::rgba8(10, 11, 15, 255)),
            border: (1.0, Rgba::rgba8(255, 255, 255, 26)),
            children: [
                Row(
                    items_center,
                    gap: 8.0,
                    children: [
                        Icon(IconKind::Building, size: 18.0, color: ink),
                        Text("Enterprise", color: ink, size: 14.0, weight: SemiBold),
                    ],
                ),
                Text("Custom contracts for regulated and global teams.", color: dim, size: 12.5),
                Text("Custom", color: ink, size: 28.0, weight: SemiBold),
                for f in [
                    "SAML, SCIM and audit export",
                    "Data residency in EU or US",
                    "Uptime SLA and named CSM",
                ] {
                    let sh = ui!(arena, t => Icon(IconKind::Shield, size: 13.0, color: c.info));
                    let l = ui!(arena, t => Text(f, color: dim, size: 12.5));
                    Row(items_center, gap: 7.0, children: [sh, l])
                }
                Container(h: 4.0),
                if requested {
                    Row(
                        w_full,
                        items_center,
                        gap: 8.0,
                        children: [
                            Row(
                                items_center,
                                gap: 8.0,
                                grow: 1.0,
                                min_w: 0.0,
                                children: [
                                    Icon(IconKind::CircleCheck, size: 15.0, color: c.success),
                                    Text(
                                        "Request sent — we reply within 1 business day",
                                        color: ink,
                                        size: 12.5,
                                        weight: Medium,
                                    ),
                                ],
                            ),
                            Row(
                                cursor: CursorStyle::Pointer,
                                on_click: toggle(index, 1),
                                child: Text("Undo", color: dim, size: 12.0),
                            ),
                        ],
                    )
                } else {
                    Row(
                        w_full,
                        justify_center,
                        py: 8.0,
                        rounded: t.radius.md,
                        bg: ink,
                        cursor: CursorStyle::Pointer,
                        press_scale: 0.98,
                        on_click: toggle(index, 1),
                        child: Text(
                            "Talk to sales",
                            color: Rgba::rgba8(14, 15, 19, 255),
                            size: 13.0,
                            weight: Medium,
                        ),
                    )
                }
            ],
        )
    ));
    let row = cards_row(arena, cards, narrow);
    section(
        arena,
        t,
        "Start small, scale with confidence",
        "Self-serve today, enterprise controls when you need them.",
        vec![row],
    )
}

pub(super) fn matrix(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    // `(feature, per-plan value)`: `"✓"`, `"—"` or a short value.
    const ROWS: [(&str, [&str; 3]); 9] = [
        ("Projects", ["1", "Unlimited", "Unlimited"]),
        ("Storage", ["5 GB", "100 GB", "1 TB"]),
        ("Custom domains", ["✓", "✓", "✓"]),
        ("Version history", ["7 days", "90 days", "Unlimited"]),
        ("Shared dashboards", ["—", "✓", "✓"]),
        ("API access", ["✓", "✓", "✓"]),
        ("SSO / SAML", ["—", "—", "✓"]),
        ("Audit log", ["—", "—", "✓"]),
        ("Support", ["Community", "Email", "Priority"]),
    ];
    let c = &t.colors;
    let col = pick(arena, index, 0, 3, 1);
    let only_diff = flag(arena, index, 1, false);

    let cell_w = 96.0;
    let header_cells: Vec<NodeId> = TIERS
        .iter()
        .enumerate()
        .map(|(i, (name, monthly, ..))| {
            let on = i == col;
            ui!(arena, t =>
                Column(
                    items_center,
                    w: cell_w,
                    shrink_0,
                    py: 8.0,
                    rounded_t: t.radius.md,
                    cursor: CursorStyle::Pointer,
                    on_click: set(index, 0, i),
                    if on { bg: c.accent_subtle },
                    children: [
                        Text(
                            *name,
                            color: if on { c.accent } else { c.text },
                            size: 13.0,
                            weight: SemiBold,
                        ),
                        Text(
                            format!("${monthly:.0}/mo"),
                            color: c.text_muted,
                            size: 11.0,
                            family: Mono,
                        ),
                    ],
                )
            )
        })
        .collect();
    let corner = ui!(arena, t =>
        Row(
            grow: 1.0,
            min_w: 0.0,
            child: Text("Compare plans", color: c.text_muted, size: 12.0, weight: Medium),
        )
    );

    let visible = ROWS
        .iter()
        .filter(|(_, v)| !only_diff || !(v[0] == v[1] && v[1] == v[2]));
    let filter = ui!(arena, t =>
        Row(
            items_center,
            gap: 8.0,
            cursor: CursorStyle::Pointer,
            on_click: toggle(index, 1),
            children: [
                Row(
                    items_center,
                    w: 28.0,
                    h: 16.0,
                    p: 2.0,
                    rounded: 99.0,
                    bg: if only_diff { c.accent } else { c.elevated },
                    if only_diff { justify_end } else { justify_start },
                    child: Container(
                        w: 12.0,
                        h: 12.0,
                        rounded: 99.0,
                        bg: if only_diff { c.on_accent } else { c.text_muted },
                    ),
                ),
                Text("Only show differences", color: c.text_secondary, size: 12.5),
            ],
        )
    );
    let table = ui!(arena, t =>
        Column(
            w_full,
            p: 8.0,
            rounded: t.radius.lg,
            border: (1.0, c.border),
            bg: c.surface,
            scroll_x: key(index, 30),
            children: [
                Row(w_full, items_end, children: [..std::iter::once(corner).chain(header_cells)]),
                for (r, (feature, vals)) in visible.enumerate() {
                    Row(
                        w_full,
                        items_center,
                        px: 8.0,
                        if r % 2 == 1 { bg: c.elevated.with_alpha(0.5) },
                        children: [
                            Row(
                                grow: 1.0,
                                min_w: 0.0,
                                child: Text(*feature, color: c.text_secondary, size: 12.5),
                            ),
                            for (i, v) in vals.iter().enumerate() {
                                let on = i == col;
                                Row(
                                    justify_center,
                                    items_center,
                                    w: cell_w,
                                    shrink_0,
                                    py: 7.0,
                                    if on { bg: c.accent_subtle },
                                    child: match *v {
                                        "✓" => Icon(
                                            IconKind::Check,
                                            size: 14.0,
                                            color: c.success,
                                        ),
                                        "—" => Text("—", color: c.text_muted, size: 12.5),
                                        other => Text(
                                            other,
                                            color: if on { c.text } else { c.text_secondary },
                                            size: 11.5,
                                            family: Mono,
                                        ),
                                    },
                                )
                            }
                        ],
                    )
                }
            ],
        )
    );
    section(
        arena,
        t,
        "Compare every plan",
        "Click a plan to highlight its column.",
        vec![filter, table],
    )
}
