//! `ui!` must expand to exactly the tree the hand-written builders produce.

use eayui_components::{
    AlertBanner, Badge, BadgeTone, Button, ButtonStyle, ButtonVariant, Card, TextInput, ui,
};
use eayui_core::{EayTheme, FontWeight, NodeId, UiArena, div, text, text_weighted};

fn dump(arena: &UiArena, root: NodeId) -> String {
    #[cfg_attr(not(feature = "devtools"), allow(unused_mut))]
    let mut nodes = arena.nodes.clone();
    // Only `ui!` names its nodes for developer tools; everything else must match.
    #[cfg(feature = "devtools")]
    nodes.iter_mut().for_each(|n| n.debug = None);
    format!("{root} {nodes:?}")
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
                    TextInput("me@eay.dev", placeholder: "you@eay.dev", focused: true, on_click: Msg::Field),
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
                            on_click: Msg::Plan(idx),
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
                .on_click(Msg::Field)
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
                    .on_click(Msg::Plan(idx))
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

#[test]
fn positional_widgets_are_mounted_and_if_let_works() {
    use eayui_components::{FormField, InputOtp, Separator};

    let theme = EayTheme::default();
    let theme = &theme;
    let submitted: Option<&str> = Some("done");

    let mut a = UiArena::default();
    let arena = &mut a;
    let root = ui!(arena, theme =>
        Column(children: [
            FormField("Email", TextInput("a@b.c", placeholder: "you"), required: true),
            // `Some(..)` stays a plain value, not a widget.
            InputOtp("123456", 6, separator_after: Some(3)),
            Separator::horizontal(),
            if let Some(msg) = submitted { Text(msg) }
        ])
    );
    let got = dump(&a, root);

    let mut b = UiArena::default();
    let arena = &mut b;
    let input = TextInput::new("a@b.c")
        .placeholder("you")
        .build(arena, theme);
    let field = FormField::new("Email", input)
        .required(true)
        .build(arena, theme);
    let otp = InputOtp::new("123456", 6)
        .separator_after(Some(3))
        .build(arena, theme);
    let sep = Separator::horizontal().build(arena, theme);
    let msg = text(arena, "done", theme.colors.text, theme.type_scale.body);
    let root = div().col().children([field, otp, sep, msg]).build(arena);
    assert_eq!(got, dump(&b, root));
}

#[test]
fn match_root_and_child_control_flow_match_builders() {
    let theme = EayTheme::default();
    let theme = &theme;

    for mode in 0..3u8 {
        let mut a = UiArena::default();
        let arena = &mut a;
        let root = ui!(arena, theme =>
            match mode {
                0 => Text("zero", weight: SemiBold),
                m if m == 1 => Column(child: if mode == 1 { Badge("one") } else { Badge("never") }),
                _ => Row(children: [
                    match mode {
                        2 => {
                            Text("a"),
                            Text("b"),
                        }
                        _ => Text("never"),
                    }
                ]),
            }
        );
        let got = dump(&a, root);

        let mut b = UiArena::default();
        let arena = &mut b;
        let (bc, bt) = (theme.colors.text, theme.type_scale.body);
        let root = match mode {
            0 => text_weighted(arena, "zero", bc, bt, FontWeight::SemiBold),
            1 => {
                let badge = Badge::new("one").build(arena, theme);
                div().col().child(badge).build(arena)
            }
            _ => {
                let x = text(arena, "a", bc, bt);
                let y = text(arena, "b", bc, bt);
                div().row().children([x, y]).build(arena)
            }
        };
        assert_eq!(got, dump(&b, root), "mode {mode}");
    }
}

#[test]
fn widget_props_lists_let_and_no_wrap_match_builders() {
    use eayui_components::{LayoutGrid, Navbar};
    use eayui_core::text_no_wrap;

    let theme = EayTheme::default();
    let theme = &theme;

    let mut a = UiArena::default();
    let arena = &mut a;
    let raw = div().w(2.0).build(arena);
    let root = ui!(arena, theme =>
        Column(children: [
            LayoutGrid(2, [Badge("a"), Badge("b")]),
            Navbar(left: [Text("nav"), Badge("c")], right: [raw]),
            Card("T", footer: Button("x")),
            for i in 0..2u64 {
                let label = format!("row {i}");
                Text(label, no_wrap)
            }
        ])
    );
    let got = dump(&a, root);

    let mut b = UiArena::default();
    let arena = &mut b;
    let raw = div().w(2.0).build(arena);
    let (bc, bt) = (theme.colors.text, theme.type_scale.body);
    let ga = Badge::new("a").build(arena, theme);
    let gb = Badge::new("b").build(arena, theme);
    let grid = LayoutGrid::new(2, [ga, gb]).build(arena, theme);
    let nav_t = text(arena, "nav", bc, bt);
    let nav_b = Badge::new("c").build(arena, theme);
    let nav = Navbar::new()
        .left([nav_t, nav_b])
        .right([raw])
        .build(arena, theme);
    let btn = Button::new("x").build(arena, theme);
    let card = Card::new("T").footer(btn).build(arena, theme);
    let mut kids = vec![grid, nav, card];
    for i in 0..2u64 {
        let t = text(arena, format!("row {i}"), bc, bt);
        kids.push(text_no_wrap(arena, t));
    }
    let root = div().col().children(kids).build(arena);
    assert_eq!(got, dump(&b, root));
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Msg {
    Save,
    Row(usize),
    Cell { row: usize },
    Field,
    Plan(usize),
}
impl eayui_core::Message for Msg {}

#[test]
fn enum_variant_props_are_values_not_widgets() {
    let theme = &EayTheme::dark();
    let mut a = UiArena::default();
    a.clear();
    let arena = &mut a;
    let root = ui!(arena, theme =>
        Column(children: [
            Button("unit", on_click: Msg::Save),
            Button("tuple", on_click: Msg::Row(7)),
            Button("struct", on_click: Msg::Cell { row: 2 }),
            Container(on_click: Msg::Row(8), child: Text("div")),
            for i in 0..2usize {
                Button(format!("row {i}"), on_click: Msg::Row(i))
            },
        ])
    );
    let clicks: Vec<Msg> = a
        .nodes
        .iter()
        .filter_map(|n| n.on_click)
        .filter_map(|id| a.message_for::<Msg>(id))
        .collect();
    assert_eq!(
        clicks,
        [
            Msg::Save,
            Msg::Row(7),
            Msg::Cell { row: 2 },
            Msg::Row(8),
            Msg::Row(0),
            Msg::Row(1),
        ]
    );
    assert!(a.nodes.get(root).is_some());
}
