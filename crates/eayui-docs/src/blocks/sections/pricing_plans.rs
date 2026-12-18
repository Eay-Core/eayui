//! Pricing blocks 284..=287: Recommended Tier, Single Plan, Enterprise Tiers, Feature Matrix.

use super::*;

pub(super) fn recommended(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> NodeId {
    let sel = pick(arena, index, 0, TIERS.len(), 1);
    let cards: Vec<NodeId> = TIERS
        .iter()
        .enumerate()
        .map(|(i, (name, monthly, blurb, feats))| {
            let card = tier_card(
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
            );
            // Lift wrapper so the hover motion applies to the whole card.
            let lift = if i == 1 { 4.0 } else { 2.0 };
            div()
                .col()
                .grow(1.0)
                .basis_0()
                .min_w(0.0)
                .hover_lift(lift)
                .child(card)
                .build(arena)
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

    let name = text_semibold(arena, "Everything plan", c.text, 16.0);
    let blurb = text(
        arena,
        "One price, every feature. Per editor, billed monthly.",
        c.text_muted,
        13.0,
    );
    let amount = text_semibold(arena, format!("${shown:.0}"), c.text, 40.0);
    let per = text(arena, "/editor/month", c.text_muted, 13.0);
    let price = div()
        .row()
        .items_end()
        .gap(4.0)
        .children([amount, per])
        .build(arena);

    let knob_x = arena.animate_spring(key(index, 21), if addon { 16.0 } else { 0.0 });
    let knob = div()
        .w(16.0)
        .h(16.0)
        .rounded(99.0)
        .bg(Rgba::rgba8(255, 255, 255, 255))
        .translate(knob_x, 0.0)
        .build(arena);
    let track = div()
        .row()
        .items_center()
        .w(36.0)
        .h(20.0)
        .p(2.0)
        .rounded(99.0)
        .bg(if addon { c.accent } else { c.border_strong })
        .child(knob)
        .build(arena);
    let al = text_medium(arena, "Priority support", c.text, 13.0);
    let ap = text(
        arena,
        "+$9 · 1-hour response, named engineer",
        c.text_muted,
        12.0,
    );
    let acopy = div()
        .col()
        .grow(1.0)
        .min_w(0.0)
        .children([al, ap])
        .build(arena);
    let addon_row = div()
        .row()
        .w_full()
        .items_center()
        .gap(12.0)
        .p(12.0)
        .rounded(t.radius.md)
        .border(1.0, if addon { c.accent } else { c.border })
        .cursor(CursorStyle::Pointer)
        .on_click(toggle(index, 1))
        .children([acopy, track])
        .build(arena);

    let per_col = if narrow {
        FEATURES.len()
    } else {
        FEATURES.len() / 2
    };
    let cols: Vec<NodeId> = FEATURES
        .chunks(per_col)
        .map(|chunk| {
            let items: Vec<NodeId> = chunk
                .iter()
                .map(|f| {
                    let ck = Icon::new(IconKind::CircleCheck)
                        .size(14.0)
                        .color(c.success)
                        .build(arena, t);
                    let l = text(arena, *f, c.text_secondary, 13.0);
                    group(arena, 8.0, vec![ck, l])
                })
                .collect();
            div()
                .col()
                .grow(1.0)
                .basis_0()
                .gap(8.0)
                .children(items)
                .build(arena)
        })
        .collect();
    let feats = div().row().w_full().gap(16.0).children(cols).build(arena);
    let cta_l = text_medium(arena, "Start 14-day trial", c.on_accent, 13.5);
    let cta = div()
        .row()
        .w_full()
        .justify_center()
        .py(10.0)
        .rounded(t.radius.md)
        .bg(c.accent)
        .cursor(CursorStyle::Pointer)
        .press_scale(0.98)
        .on_click(set(index, 2, 1))
        .child(cta_l)
        .build(arena);
    let card = div()
        .col()
        .w_full()
        .max_w(560.0)
        .gap(14.0)
        .p(24.0)
        .rounded(t.radius.xl())
        .bg(c.surface)
        .border(1.0, c.border)
        .shadow_md()
        .children([name, blurb, price, feats, addon_row, cta])
        .build(arena);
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
    let ic = Icon::new(IconKind::Building)
        .size(18.0)
        .color(ink)
        .build(arena, t);
    let name = text_semibold(arena, "Enterprise", ink, 14.0);
    let head = group(arena, 8.0, vec![ic, name]);
    let blurb = text(
        arena,
        "Custom contracts for regulated and global teams.",
        dim,
        12.5,
    );
    let price = text_semibold(arena, "Custom", ink, 28.0);
    let mut kids = vec![head, blurb, price];
    for f in [
        "SAML, SCIM and audit export",
        "Data residency in EU or US",
        "Uptime SLA and named CSM",
    ] {
        let sh = Icon::new(IconKind::Shield)
            .size(13.0)
            .color(c.info)
            .build(arena, t);
        let l = text(arena, f, dim, 12.5);
        kids.push(group(arena, 7.0, vec![sh, l]));
    }
    kids.push(div().h(4.0).build(arena));
    kids.push(if requested {
        let ok = Icon::new(IconKind::CircleCheck)
            .size(15.0)
            .color(c.success)
            .build(arena, t);
        let l = text_medium(
            arena,
            "Request sent — we reply within 1 business day",
            ink,
            12.5,
        );
        let undo = text(arena, "Undo", dim, 12.0);
        let undo = div()
            .row()
            .cursor(CursorStyle::Pointer)
            .on_click(toggle(index, 1))
            .child(undo)
            .build(arena);
        let msg = div()
            .row()
            .items_center()
            .gap(8.0)
            .grow(1.0)
            .min_w(0.0)
            .children([ok, l])
            .build(arena);
        div()
            .row()
            .w_full()
            .items_center()
            .gap(8.0)
            .children([msg, undo])
            .build(arena)
    } else {
        let l = text_medium(arena, "Talk to sales", Rgba::rgba8(14, 15, 19, 255), 13.0);
        div()
            .row()
            .w_full()
            .justify_center()
            .py(8.0)
            .rounded(t.radius.md)
            .bg(ink)
            .cursor(CursorStyle::Pointer)
            .press_scale(0.98)
            .on_click(toggle(index, 1))
            .child(l)
            .build(arena)
    });
    cards.push(
        div()
            .col()
            .grow(1.0)
            .basis_0()
            .min_w(0.0)
            .gap(8.0)
            .p(18.0)
            .rounded(t.radius.lg)
            .bg_linear(
                150.0,
                Rgba::rgba8(24, 26, 34, 255),
                Rgba::rgba8(10, 11, 15, 255),
            )
            .border(1.0, Rgba::rgba8(255, 255, 255, 26))
            .children(kids)
            .build(arena),
    );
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
            let n = text_semibold(arena, *name, if on { c.accent } else { c.text }, 13.0);
            let p = text_mono(arena, format!("${monthly:.0}/mo"), c.text_muted, 11.0);
            let mut b = div()
                .col()
                .items_center()
                .w(cell_w)
                .shrink_0()
                .py(8.0)
                .rounded_t(t.radius.md)
                .cursor(CursorStyle::Pointer)
                .on_click(set(index, 0, i))
                .children([n, p]);
            if on {
                b = b.bg(c.accent_subtle);
            }
            b.build(arena)
        })
        .collect();
    let corner = text_medium(arena, "Compare plans", c.text_muted, 12.0);
    let corner = div().row().grow(1.0).min_w(0.0).child(corner).build(arena);
    let mut rows = vec![
        div()
            .row()
            .w_full()
            .items_end()
            .children(std::iter::once(corner).chain(header_cells))
            .build(arena),
    ];

    let visible = ROWS
        .iter()
        .filter(|(_, v)| !only_diff || !(v[0] == v[1] && v[1] == v[2]));
    for (r, (feature, vals)) in visible.enumerate() {
        let f = text(arena, *feature, c.text_secondary, 12.5);
        let f = div().row().grow(1.0).min_w(0.0).child(f).build(arena);
        let mut cells = vec![f];
        for (i, v) in vals.iter().enumerate() {
            let on = i == col;
            let node = match *v {
                "✓" => Icon::new(IconKind::Check)
                    .size(14.0)
                    .color(c.success)
                    .build(arena, t),
                "—" => text(arena, "—", c.text_muted, 12.5),
                other => text_mono(
                    arena,
                    other,
                    if on { c.text } else { c.text_secondary },
                    11.5,
                ),
            };
            let mut cell = div()
                .row()
                .justify_center()
                .items_center()
                .w(cell_w)
                .shrink_0()
                .py(7.0)
                .child(node);
            if on {
                cell = cell.bg(c.accent_subtle);
            }
            cells.push(cell.build(arena));
        }
        let mut row = div().row().w_full().items_center().px(8.0).children(cells);
        if r % 2 == 1 {
            row = row.bg(c.elevated.with_alpha(0.5));
        }
        rows.push(row.build(arena));
    }

    let knob = div()
        .w(12.0)
        .h(12.0)
        .rounded(99.0)
        .bg(if only_diff { c.on_accent } else { c.text_muted })
        .build(arena);
    let sw = div()
        .row()
        .items_center()
        .w(28.0)
        .h(16.0)
        .p(2.0)
        .rounded(99.0)
        .bg(if only_diff { c.accent } else { c.elevated })
        .justify_start()
        .child(knob);
    let sw = if only_diff { sw.justify_end() } else { sw }.build(arena);
    let sw_l = text(arena, "Only show differences", c.text_secondary, 12.5);
    let filter = div()
        .row()
        .items_center()
        .gap(8.0)
        .cursor(CursorStyle::Pointer)
        .on_click(toggle(index, 1))
        .children([sw, sw_l])
        .build(arena);
    let table = div()
        .col()
        .w_full()
        .p(8.0)
        .rounded(t.radius.lg)
        .border(1.0, c.border)
        .bg(c.surface)
        .scroll_x(key(index, 30))
        .children(rows)
        .build(arena);
    section(
        arena,
        t,
        "Compare every plan",
        "Click a plan to highlight its column.",
        vec![filter, table],
    )
}
