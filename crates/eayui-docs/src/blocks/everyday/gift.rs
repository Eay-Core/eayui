//! A gift card that is written while you look at it.

use super::*;
use eayui_components::ui;

pub(super) const FAMILY: Family = &[(
    entry(
        (
            417,
            "checkout-gift",
            "Gift Card",
            "Gift Card with a Few Words",
        ),
        (BlockCategory::Checkout, "Gifts"),
        "Pick a picture and an amount, and write something nice.",
        "The card shows every letter as it is typed. It can be bought once there is a name and an address it can be sent to.",
        &["text-input", "button"],
    ),
    gift,
)];

const AMOUNTS: [u32; 4] = [25, 50, 100, 200];
/// Name of the picture and its seed.
const LOOKS: [(&str, usize); 4] = [("Evening", 2), ("Lagoon", 1), ("Meadow", 5), ("Ember", 7)];

fn gift(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let amount = AMOUNTS[pick(arena, cx.i, 0, AMOUNTS.len(), 1)];
    let look = pick(arena, cx.i, 1, LOOKS.len(), 0);
    let name = typed(arena, cx, 2, "");
    let mail = typed(arena, cx, 3, "");
    let words = typed(arena, cx, 4, "For the lamp you keep talking about.");
    let who = name.trim();
    if flag(arena, cx.i, 5, false) {
        return finished(
            arena,
            cx,
            (IconKind::Gift, c.success),
            (
                &format!("€{amount} for {who}"),
                &format!("The card is on its way to {}.", mail.trim()),
            ),
            ("Send another one", toggle(cx.i, 5)),
        );
    }

    let white = Rgba::hex(0xFFFFFF);
    let high = if cx.narrow() { 200.0 } else { 236.0 };
    let greeting = if who.is_empty() {
        "For somebody nice".to_string()
    } else {
        format!("For {who}")
    };
    let front = ui!(arena, t =>
        Container(
            w_full,
            h: high,
            rounded: t.radius.lg,
            clip,
            box_shadow: t.shadow.md,
            children: [
                scenery(arena, LOOKS[look].1, high, t.radius.lg),
                Column(
                    absolute,
                    inset: (Some(0.0), Some(0.0), Some(0.0), Some(0.0)),
                    justify_between,
                    p: 20.0,
                    children: [
                        Text(format!("€{amount}"), color: white, size: 34.0, weight: Bold),
                        Column(
                            gap: 2.0,
                            children: [
                                Text(greeting, color: white, size: 17.0, weight: SemiBold, max_lines: 1),
                                Text("Lamp House", color: white.with_alpha(0.85), size: 12.5),
                            ],
                        ),
                    ],
                ),
            ],
        )
    );
    let note = ui!(arena, t =>
        Text(
            if words.trim().is_empty() { "No words, just the card." } else { words.trim() },
            color: c.text_secondary,
            size: 14.0,
            italic,
        )
    );
    let mut looks = Vec::new();
    for (k, (label, seed)) in LOOKS.iter().enumerate() {
        let on = k == look;
        looks.push(ui!(arena, t =>
            Container(
                grow: 1.0,
                basis_0,
                min_w: 0.0,
                p: 3.0,
                rounded: t.radius.md + 3.0,
                border: (2.0, if on { c.accent } else { c.canvas }),
                cursor: CursorStyle::Pointer,
                on_click: set(cx.i, 1, k),
                accessible: Accessible::new(AccessRole::Button, *label).selected(on),
                child: scenery(arena, *seed, 44.0, t.radius.md),
            )
        ));
    }
    let looks = ui!(arena, t => Row(w_full, gap: 6.0, children: [..looks]));

    let mut amounts = Vec::new();
    for (k, a) in AMOUNTS.iter().enumerate() {
        amounts.push(chip(
            arena,
            t,
            &format!("€{a}"),
            *a == amount,
            set(cx.i, 0, k),
        ));
    }
    let (label, ready) = match (who.is_empty(), is_mail(&mail)) {
        (true, _) => ("Who is it for?".to_string(), false),
        (_, false) => ("Where should it go?".to_string(), false),
        _ => (format!("Buy for €{amount}"), true),
    };
    let form = vec![
        heading(
            arena,
            t,
            "A card for the lamp shop",
            "It never runs out.",
            20.0,
        ),
        ui!(arena, t => Row(w_full, wrap, gap: 8.0, children: [..amounts])),
        field(cx, 2, "Their name", &name)
            .placeholder("Nora")
            .build(arena, t),
        field(cx, 3, "Their mail", &mail)
            .placeholder("nora@example.com")
            .build(arena, t),
        field(cx, 4, "A few words", &words).build(arena, t),
        ui!(arena, t =>
            Button(
                label,
                full_width: true,
                disabled: !ready,
                leading_icon: IconKind::Gift,
                on_click: toggle(cx.i, 5),
            )
        ),
    ];
    let form = card(arena, cx, form);
    let body = split(
        arena,
        cx,
        (vec![front, note, looks], 1.0),
        (vec![form], 1.0),
    );
    page(arena, cx, vec![body])
}
