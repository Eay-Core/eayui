//! Details that are edited in place, one line at a time.

use super::*;
use eayui_components::ui;

const DETAILS: [(IconKind, &str, &str); 5] = [
    (IconKind::Store, "Shop name", "Lantern & Daughters"),
    (IconKind::MapPin, "Address", "12 Orchard Lane, Bandung"),
    (IconKind::Phone, "Phone", "+00 555 0142"),
    (
        IconKind::Clock,
        "Opening hours",
        "Tuesday to Saturday, 9:00 to 17:00",
    ),
    (
        IconKind::Quote,
        "One line about you",
        "Lamps for long evenings.",
    ),
];

pub(super) fn in_place(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    // `0` means every line is closed.
    let open = pick(arena, cx.i, 0, DETAILS.len() + 1, 0);
    let mut kids = vec![heading(
        arena,
        t,
        "About the shop",
        "Visitors see this on your page. Pick a line to change it.",
        20.0,
    )];
    let mut changed = 0;
    for (k, (icon, label, start)) in DETAILS.into_iter().enumerate() {
        let slot = 4 + k as u64;
        let value = typed(arena, cx, slot, start);
        changed += usize::from(value != start);
        kids.push(rule(arena, t));
        if open == k + 1 {
            let close = set(cx.i, 0, 0);
            arena.set_auto_field_submit(key(cx.i, slot), true, Some(close.id()));
            kids.push(ui!(arena, t =>
                Row(
                    w_full,
                    items_end,
                    gap: 10.0,
                    children: [
                        field(cx, slot, label, &value),
                        Button(
                            "Done",
                            variant: ButtonVariant::Primary,
                            size: ButtonSize::Sm,
                            on_click: close,
                        ),
                    ],
                )
            ));
            continue;
        }
        let empty = value.trim().is_empty();
        let shown = if empty { "Not filled in" } else { &value };
        kids.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 12.0,
                p: 8.0,
                rounded: t.radius.md,
                hover_bg: c.hover,
                cursor: CursorStyle::Pointer,
                on_click: set(cx.i, 0, k + 1),
                accessible: Accessible::new(
                    AccessRole::Button,
                    format!("Change {}", label.to_lowercase()),
                ),
                children: [
                    tile(arena, t, icon, c.accent, 34.0),
                    Column(
                        grow: 1.0,
                        basis_0,
                        min_w: 0.0,
                        gap: 3.0,
                        children: [
                            Text(label, color: c.text_muted, size: 12.0),
                            Text(
                                shown,
                                color: if empty { c.text_muted } else { c.text },
                                size: 14.0,
                                weight: Medium,
                            ),
                        ],
                    ),
                    Icon(IconKind::Pencil, size: 15.0, color: c.text_muted),
                ],
            )
        ));
    }
    let note = match changed {
        0 => "Nothing changed yet.".to_string(),
        1 => "One line changed and saved.".to_string(),
        n => format!("{n} lines changed and saved."),
    };
    kids.push(rule(arena, t));
    kids.push(ui!(arena, t => Text(&note, color: c.text_muted, size: 12.0)));
    let card = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 10.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [..kids],
        )
    );
    over_page(arena, cx, 520.0, card)
}
