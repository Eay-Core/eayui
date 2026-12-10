//! `ui!` must expand to exactly the tree the hand-written builders produce.

use eayui_components::{
    AlertBanner, Badge, BadgeTone, Button, ButtonStyle, ButtonVariant, Card, TextInput, ui,
};
use eayui_core::{EayTheme, FontWeight, NodeId, UiArena, div, text, text_weighted};

fn dump(arena: &UiArena, root: NodeId) -> String {
    format!("{root} {:?}", arena.nodes)
}

#[test]
fn layout_shorthands_and_flags_match_builders() {
    let theme = EayTheme::default();
    let theme = &theme;

    let mut a = UiArena::default();
    let arena = &mut a;
    let root = ui!(arena, theme =>
        Column(
            gap: 12.0,
            p: theme.space.xl,
            bg: theme.colors.canvas,
            items_center,
            justify_center: true,
            w_full: false,
            border: (1.0, theme.colors.text),
            children: [
                Row(gap: 8.0, children: [Text("a"), Text("b", size: 20.0, weight: FontWeight::Bold)]),
                Container(child: SizedBox(w: 16.0, h: 16.0)),
            ],
        )
    );
    let got = dump(&a, root);

    let mut b = UiArena::default();
    let arena = &mut b;
    let t1 = text(arena, "a", theme.colors.text, theme.type_scale.body);
    let t2 = text_weighted(arena, "b", theme.colors.text, 20.0, FontWeight::Bold);
    let row = div().row().gap(8.0).children([t1, t2]).build(arena);
    let sized = div().w(16.0).h(16.0).build(arena);
    let container = div().child(sized).build(arena);
    let root = div()
        .col()
        .gap(12.0)
        .p(theme.space.xl)
        .bg(theme.colors.canvas)
        .items_center()
        .justify_center()
        .border(1.0, theme.colors.text)
        .children([row, container])
        .build(arena);
    assert_eq!(got, dump(&b, root));
}

#[test]
fn components_control_flow_and_raw_nodes_match_builders() {
    let theme = EayTheme::default();
    let theme = &theme;
    let plans = ["Free", "Pro"];
    let active = 1;
    let style = ButtonStyle::default();

    for show_warning in [true, false] {
        let mut a = UiArena::default();
        let arena = &mut a;
        let raw = div().w(4.0).build(arena);
        let root = ui!(arena, theme =>
            Card(
                "Billing",
                subtitle: "Plan",
                children: [
                    TextInput("me@eay.dev", placeholder: "you@eay.dev", focused: true, on_click: 1),
                    if show_warning {
                        AlertBanner("Trial", "3 days", tone: BadgeTone::Warning)
                    } else {
                        Badge("OK")
                    }
                    for (idx, label) in plans.iter().enumerate() {
                        Button(
                            *label,
                            variant: if idx == active { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                            style: style,
                            on_click: 10 + idx as u64,
                        )
                    }
                    raw,
                    div().h(2.0),
                ],
            )
        );
        let got = dump(&a, root);

        let mut b = UiArena::default();
        let arena = &mut b;
        let raw = div().w(4.0).build(arena);
        let mut kids = vec![
            TextInput::new("me@eay.dev")
                .placeholder("you@eay.dev")
                .focused(true)
                .on_click(1)
                .build(arena, theme),
        ];
        kids.push(if show_warning {
            AlertBanner::new("Trial", "3 days")
                .tone(BadgeTone::Warning)
                .build(arena, theme)
        } else {
            Badge::new("OK").build(arena, theme)
        });
        for (idx, label) in plans.iter().enumerate() {
            let variant = if idx == active {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            };
            kids.push(
                Button::new(*label)
                    .variant(variant)
                    .style(style)
                    .on_click(10 + idx as u64)
                    .build(arena, theme),
            );
        }
        kids.push(raw);
        kids.push(div().h(2.0).build(arena));
        let root = Card::new("Billing")
            .subtitle("Plan")
            .children(kids)
            .build(arena, theme);
        assert_eq!(got, dump(&b, root));
    }
}
