//! Pricing blocks 281..=282: Seat Slider and Usage Calculator.

use super::*;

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

    let fill = div().h(6.0).w_full().rounded(3.0).bg(c.accent).build(arena);
    let fill = div()
        .row()
        .items_center()
        .w(0.0)
        .grow(ratio.max(0.001))
        .child(fill)
        .build(arena);
    let thumb = div()
        .w(18.0)
        .h(18.0)
        .shrink_0()
        .rounded(99.0)
        .bg(c.surface)
        .border(2.0, c.accent)
        .shadow_md()
        .build(arena);
    let rest = div()
        .h(6.0)
        .w_full()
        .rounded(3.0)
        .bg(c.elevated)
        .build(arena);
    let rest = div()
        .row()
        .items_center()
        .w(0.0)
        .grow((1.0 - ratio).max(0.001))
        .child(rest)
        .build(arena);
    let track = div()
        .row()
        .w_full()
        .h(24.0)
        .items_center()
        .cursor(CursorStyle::Pointer)
        .on_drag(eayui_core::Action::from_id(auto_drag_action(rk)))
        .children([fill, thumb, rest])
        .build(arena);
    let marks: Vec<NodeId> = ["1", "25", "50", "100"]
        .iter()
        .map(|m| text_mono(arena, *m, c.text_muted, 10.5))
        .collect();
    let marks = div()
        .row()
        .w_full()
        .justify_between()
        .children(marks)
        .build(arena);

    let seats_l = text_semibold(arena, format!("{seats} seats"), c.text, 16.0);
    let disc = if discount > 0.0 {
        tag(
            arena,
            t,
            &format!("{:.0}% volume discount", discount * 100.0),
            c.success,
            c.success.with_alpha(0.14),
        )
    } else {
        tag(
            arena,
            t,
            "Discounts from 25 seats",
            c.text_muted,
            c.elevated,
        )
    };
    let head = div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .children([seats_l, disc])
        .build(arena);
    let amount = text_semibold(
        arena,
        format!("${}", grouped(shown.round() as u64, ',')),
        c.text,
        32.0,
    );
    let per = text(
        arena,
        "per month · $12 per seat before discount",
        c.text_muted,
        12.5,
    );
    let card = div()
        .col()
        .w_full()
        .max_w(520.0)
        .gap(12.0)
        .p(20.0)
        .rounded(t.radius.lg)
        .bg(c.surface)
        .border(1.0, c.border)
        .children([head, track, marks, amount, per])
        .build(arena);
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
            let ic = Icon::new(icon)
                .size(12.0)
                .color(if enabled { c.text } else { c.text_muted })
                .build(arena, t);
            let mut b = div()
                .row()
                .items_center()
                .justify_center()
                .w(26.0)
                .h(26.0)
                .rounded(t.radius.sm)
                .border(1.0, c.border)
                .child(ic);
            if enabled {
                b = b
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(eayui_core::Action::from_id(auto_step_action(k, delta)));
            }
            b.build(arena)
        };
        let minus = step_btn(arena, IconKind::Minus, -1, n > *min);
        let val = text_mono(arena, n.to_string(), c.text, 13.0);
        let val = div().row().w(34.0).justify_center().child(val).build(arena);
        let plus = step_btn(arena, IconKind::Plus, 1, n < *max);
        let stepper = group(arena, 4.0, vec![minus, val, plus]);
        let l = text_medium(arena, *label, c.text, 13.0);
        let u = text(
            arena,
            format!("{unit} · ${price:.0} each"),
            c.text_muted,
            11.5,
        );
        let name = div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .children([l, u])
            .build(arena);
        let cost_l = text_mono(arena, format!("${cost:.0}"), c.text_secondary, 12.5);
        let cost_l = div()
            .row()
            .w(if narrow { 48.0 } else { 70.0 })
            .justify_end()
            .child(cost_l)
            .build(arena);
        rows.push(
            div()
                .row()
                .w_full()
                .items_center()
                .gap(12.0)
                .py(6.0)
                .children([name, stepper, cost_l])
                .build(arena),
        );
    }
    let base_l = text(arena, "Platform fee", c.text_muted, 12.5);
    let base_v = text_mono(arena, format!("${BASE:.0}"), c.text_secondary, 12.5);
    rows.push(
        div()
            .row()
            .w_full()
            .justify_between()
            .py(4.0)
            .children([base_l, base_v])
            .build(arena),
    );
    let shown = arena.animate_spring(key(index, 20), total);
    let tl = text_semibold(arena, "Estimated monthly", c.text, 14.0);
    let tv = text_semibold(
        arena,
        format!("${}", grouped(shown.round() as u64, ',')),
        c.accent,
        22.0,
    );
    let sep = div().w_full().h(1.0).bg(c.border).build(arena);
    rows.push(sep);
    rows.push(
        div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([tl, tv])
            .build(arena),
    );
    let card = div()
        .col()
        .w_full()
        .max_w(560.0)
        .gap(4.0)
        .p(18.0)
        .rounded(t.radius.lg)
        .bg(c.surface)
        .border(1.0, c.border)
        .children(rows)
        .build(arena);
    section(
        arena,
        t,
        "Only pay for what you run",
        "Adjust usage to estimate your bill. No minimum commitment.",
        vec![card],
    )
}
