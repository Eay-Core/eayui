//! Pricing blocks 281..=282: Seat Slider and Usage Calculator.

use super::*;
use eayui_components::ui;

pub(super) fn seat_slider(arena: &mut UiArena, t: &EayTheme, index: usize) -> NodeId {
    let c = &t.colors;
    let rk = key(index, 1);
    let ratio = arena.auto_ratio(rk, 0.2);
    let seats = 1 + (ratio * 99.0).round() as u32;
    let discount = match seats {
        50.. => 0.20,
        25.. => 0.10,
        _ => 0.0,
    };
    let total = seats as f32 * 12.0 * (1.0 - discount);
    let shown = arena.animate_spring(key(index, 20), total);
    let card = ui!(arena, t =>
        Column(
            w_full,
            max_w: 520.0,
            gap: 12.0,
            p: 20.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    children: [
                        Text(format!("{seats} seats"), color: c.text, size: 16.0, weight: SemiBold),
                        if discount > 0.0 {
                            tag(
                                arena,
                                t,
                                &format!("{:.0}% volume discount", discount * 100.0),
                                c.success,
                                c.success.with_alpha(0.14),
                            )
                        } else {
                            tag(arena, t, "Discounts from 25 seats", c.text_muted, c.elevated)
                        }
                    ],
                ),
                Row(
                    w_full,
                    h: 24.0,
                    items_center,
                    cursor: CursorStyle::Pointer,
                    on_drag: eayui_core::Action::from_id(auto_drag_action(rk)),
                    children: [
                        Row(
                            items_center,
                            w: 0.0,
                            grow: ratio.max(0.001),
                            child: Container(h: 6.0, w_full, rounded: 3.0, bg: c.accent),
                        ),
                        Container(
                            w: 18.0,
                            h: 18.0,
                            shrink_0,
                            rounded: 99.0,
                            bg: c.surface,
                            border: (2.0, c.accent),
                            shadow_md,
                        ),
                        Row(
                            items_center,
                            w: 0.0,
                            grow: (1.0 - ratio).max(0.001),
                            child: Container(h: 6.0, w_full, rounded: 3.0, bg: c.elevated),
                        ),
                    ],
                ),
                Row(
                    w_full,
                    justify_between,
                    children: [
                        for m in ["1", "25", "50", "100"].iter() {
                            Text(*m, color: c.text_muted, size: 10.5, family: Mono)
                        }
                    ],
                ),
                Text(
                    format!("${}", grouped(shown.round() as u64, ',')),
                    color: c.text,
                    size: 32.0,
                    weight: SemiBold,
                ),
                Text("per month · $12 per seat before discount", color: c.text_muted, size: 12.5),
            ],
        )
    );
    section(
        arena,
        t,
        "Pay for the seats you use",
        "Drag the slider to size your team.",
        vec![card],
    )
}

pub(super) fn usage_calculator(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    narrow: bool,
) -> NodeId {
    // (label, unit text, unit price USD, min, max, initial)
    const LINES: [(&str, &str, f32, i64, i64, i64); 3] = [
        ("Requests", "× 100k", 4.0, 0, 50, 8),
        ("Storage", "× 10 GB", 2.0, 0, 40, 5),
        ("Seats", "users", 8.0, 1, 50, 4),
    ];
    const BASE: f32 = 19.0;
    let c = &t.colors;
    let mut total = BASE;
    let mut rows = Vec::with_capacity(LINES.len() + 2);
    for (i, (label, unit, price, min, max, init)) in LINES.iter().enumerate() {
        let k = key(index, 1 + i as u64);
        let n = arena.auto_int(k, *init, *min, *max);
        let cost = n as f32 * price;
        total += cost;
        let step_btn = |arena: &mut UiArena, icon: IconKind, delta: i16, enabled: bool| {
            ui!(arena, t =>
                Row(
                    items_center,
                    justify_center,
                    w: 26.0,
                    h: 26.0,
                    rounded: t.radius.sm,
                    border: (1.0, c.border),
                    if enabled {
                        hover_bg: c.hover,
                        cursor: CursorStyle::Pointer,
                        on_click: eayui_core::Action::from_id(auto_step_action(k, delta)),
                    },
                    child: Icon(
                        icon,
                        size: 12.0,
                        color: if enabled { c.text } else { c.text_muted },
                    ),
                )
            )
        };
        rows.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 12.0,
                py: 6.0,
                children: [
                    Column(
                        grow: 1.0,
                        min_w: 0.0,
                        children: [
                            Text(*label, color: c.text, size: 13.0, weight: Medium),
                            Text(
                                format!("{unit} · ${price:.0} each"),
                                color: c.text_muted,
                                size: 11.5,
                            ),
                        ],
                    ),
                    Row(
                        items_center,
                        gap: 4.0,
                        children: [
                            step_btn(arena, IconKind::Minus, -1, n > *min),
                            Row(
                                w: 34.0,
                                justify_center,
                                child: Text(n.to_string(), color: c.text, size: 13.0, family: Mono),
                            ),
                            step_btn(arena, IconKind::Plus, 1, n < *max),
                        ],
                    ),
                    Row(
                        w: if narrow { 48.0 } else { 70.0 },
                        justify_end,
                        child: Text(
                            format!("${cost:.0}"),
                            color: c.text_secondary,
                            size: 12.5,
                            family: Mono,
                        ),
                    ),
                ],
            )
        ));
    }
    rows.push(ui!(arena, t =>
        Row(
            w_full,
            justify_between,
            py: 4.0,
            children: [
                Text("Platform fee", color: c.text_muted, size: 12.5),
                Text(format!("${BASE:.0}"), color: c.text_secondary, size: 12.5, family: Mono),
            ],
        )
    ));
    let shown = arena.animate_spring(key(index, 20), total);
    let sep = ui!(arena, t => Container(w_full, h: 1.0, bg: c.border));
    rows.push(sep);
    rows.push(ui!(arena, t =>
        Row(
            w_full,
            items_center,
            justify_between,
            children: [
                Text("Estimated monthly", color: c.text, size: 14.0, weight: SemiBold),
                Text(
                    format!("${}", grouped(shown.round() as u64, ',')),
                    color: c.accent,
                    size: 22.0,
                    weight: SemiBold,
                ),
            ],
        )
    ));
    let card = ui!(arena, t =>
        Column(
            w_full,
            max_w: 560.0,
            gap: 4.0,
            p: 18.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [..rows],
        )
    );
    section(
        arena,
        t,
        "Only pay for what you run",
        "Adjust usage to estimate your bill. No minimum commitment.",
        vec![card],
    )
}
