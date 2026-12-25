//! A shop page where you put a keyboard together and try its keys.

use super::*;
use crate::previews::studio_view::{KeyRow, ROWS};
use eayui_components::{HardwareStyle, Keycap, Switch, ui};
use eayui_core::BoxShadow;

pub(super) const FAMILY: Family = &[(
    entry(
        (
            406,
            "store-keyboard",
            "Keyboard Builder",
            "Keyboard Put Together by You",
        ),
        (BlockCategory::Store, "Configurators"),
        "Choose the case, the keys and the light, and type on it right away.",
        "The keyboard in the picture is made of real keys, so every choice shows at once and every key can be pressed. The price follows.",
        &["keycap", "switch", "button"],
    ),
    builder,
)];

type Paint = (&'static str, u32);

const CASES: [Paint; 4] = [
    ("Chalk", 0xDAD6CC),
    ("Graphite", 0x24262B),
    ("Clay", 0xB65F42),
    ("Pine", 0x2F5D4A),
];
const KEYS: [Paint; 4] = [
    ("Bone", 0xEDE8DC),
    ("Slate", 0x3C4048),
    ("Sky", 0x8FB4D9),
    ("Rose", 0xE3A5A5),
];
const ACCENTS: [Paint; 4] = [
    ("Ember", 0xE8622C),
    ("Moss", 0x6B8F3C),
    ("Ink", 0x2A3F73),
    ("Sun", 0xE5B93C),
];
const NUMBERS: KeyRow = &[
    ("1", 1.0, None),
    ("2", 1.0, None),
    ("3", 1.0, None),
    ("4", 1.0, None),
    ("5", 1.0, None),
    ("6", 1.0, None),
    ("7", 1.0, None),
    ("8", 1.0, None),
    ("9", 1.0, None),
    ("0", 1.0, None),
];

/// Heading, name of the choice, and a round sample for each paint.
fn paints(
    arena: &mut UiArena,
    cx: &Cx,
    (title, slot, all): (&str, u64, &[Paint]),
    now: usize,
) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let samples: Vec<_> = all
        .iter()
        .enumerate()
        .map(|(k, (name, hex))| {
            let label = format!("{title}: {name}");
            ui!(arena, t =>
                Row(
                    items_center,
                    justify_center,
                    w: 36.0,
                    h: 36.0,
                    shrink_0,
                    rounded: 18.0,
                    border: (2.0, if k == now { c.accent } else { c.border.with_alpha(0.0) }),
                    cursor: CursorStyle::Pointer,
                    on_click: set(cx.i, slot, k),
                    accessible: Accessible::new(AccessRole::Button, label).selected(k == now),
                    child: Container(
                        w: 26.0,
                        h: 26.0,
                        rounded: 13.0,
                        bg: Rgba::hex(*hex),
                        border: (1.0, c.border_strong),
                    ),
                )
            )
        })
        .collect();
    ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 12.0,
            children: [
                two_lines(arena, t, title, all[now].0),
                Row(shrink_0, gap: 2.0, children: [..samples]),
            ],
        )
    )
}

fn builder(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let [case, keys, accent] = [0, 1, 2].map(|slot| pick(arena, cx.i, slot, 4, 0));
    let numbers = flag(arena, cx.i, 3, false);
    let lit = flag(arena, cx.i, 4, false);
    let bought = flag(arena, cx.i, 5, false);
    let price = 129 + if numbers { 20 } else { 0 } + if lit { 15 } else { 0 };

    let room = cx.w - if cx.narrow() { 34.0 } else { 58.0 };
    // Ten keys and the gaps between them, inside a case with an edge.
    let unit = ((room - 40.0) / 10.6).clamp(20.0, 58.0);
    let mut rows = Vec::new();
    let all = numbers.then_some(NUMBERS).into_iter().chain(ROWS);
    for row in all {
        let row = row.iter().map(|&(sign, wide, icon)| {
            let body = match sign {
                "Return" => ACCENTS[accent].1,
                _ if wide > 1.0 && sign != "Space" => CASES[case].1,
                _ => KEYS[keys].1,
            };
            let style = HardwareStyle {
                body: Some(Rgba::hex(body)),
                glow: Some(Rgba::hex(ACCENTS[accent].1).lerp(Rgba::hex(0xFFFFFF), 0.25)),
                ..Default::default()
            };
            let mut key = Keycap::new(sign)
                .size(unit)
                .width(wide)
                .lit(lit)
                .style(style);
            if let Some(icon) = icon {
                key = key.icon(icon);
            }
            key.build(arena, t)
        });
        let row: Vec<_> = row.collect();
        rows.push(ui!(arena, t => Row(gap: 1.0, children: [..row])));
    }
    let paint = Rgba::hex(CASES[case].1);
    let light = |by: f32| paint.lerp(Rgba::hex(0xFFFFFF), by);
    let dark = |by: f32| paint.lerp(Rgba::hex(0x000000), by);
    let edge = unit * 0.22;
    let board = ui!(arena, t =>
        Column(
            items_center,
            shrink_0,
            gap: 1.0,
            p: edge,
            rounded: unit * 0.34,
            bg_gradient: Gradient::linear(165.0, light(0.14), dark(0.2)),
            border: (1.0, light(0.3)),
            box_shadow: BoxShadow::new(0.0, 14.0, 28.0, -10.0, Rgba::hex(0x000000).with_alpha(0.4)),
            children: [
                Column(
                    items_center,
                    gap: 1.0,
                    p: unit * 0.1,
                    rounded: unit * 0.2,
                    bg: dark(0.55),
                    children: [..rows],
                ),
            ],
        )
    );
    let stage = ui!(arena, t =>
        Column(
            w_full,
            items_center,
            gap: 18.0,
            py: 12.0,
            children: [
                board,
                Text("Go on, press a key.", color: c.text_muted, size: 12.0),
            ],
        )
    );

    let choices = vec![
        paints(arena, cx, ("Case", 0, &CASES), case),
        paints(arena, cx, ("Keys", 1, &KEYS), keys),
        paints(arena, cx, ("Return key", 2, &ACCENTS), accent),
    ];
    let extra = |arena: &mut UiArena, (title, sub): (&str, &str), slot: u64, on: bool| {
        ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 12.0,
                children: [
                    two_lines(arena, t, title, sub),
                    Switch("", on, on_click: toggle(cx.i, slot)),
                ],
            )
        )
    };
    let made_of = format!(
        "{} case, {} keys, {} for Return",
        CASES[case].0,
        KEYS[keys].0.to_lowercase(),
        ACCENTS[accent].0.to_lowercase()
    );
    let order = vec![
        extra(arena, ("Row of numbers", "Ten keys more, €20"), 3, numbers),
        extra(
            arena,
            ("Light from below", "In the colour of Return, €15"),
            4,
            lit,
        ),
        rule(arena, t),
        ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 12.0,
                children: [
                    two_lines(arena, t, "Your keyboard", &made_of),
                    Text(format!("€{price}"), color: c.text, size: 22.0, weight: SemiBold, no_wrap),
                ],
            )
        ),
        ui!(arena, t =>
            Button(
                if bought { "In your basket" } else { "Add to basket" },
                full_width: true,
                variant: if bought { ButtonVariant::Outline } else { ButtonVariant::Primary },
                leading_icon: if bought { IconKind::Check } else { IconKind::ShoppingBag },
                on_click: toggle(cx.i, 5),
            )
        ),
    ];
    let choices = card(arena, cx, choices);
    let order = card(arena, cx, order);
    let body = split(arena, cx, (vec![choices], 1.0), (vec![order], 1.0));
    page(arena, cx, vec![stage, body])
}
