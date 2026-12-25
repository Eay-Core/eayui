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

#[test]
fn spread_adds_every_node_in_place() {
    let theme = &EayTheme::default();
    let (mut a, mut b) = (UiArena::default(), UiArena::default());
    let arena = &mut a;
    let made: Vec<NodeId> = ["x", "y"].map(|s| ui!(arena, theme => Text(s))).to_vec();
    let root = ui!(arena, theme =>
        Row(children: [..made.clone(), if made.len() == 2 { ..made.iter().copied() }, Text("z")])
    );
    let got = dump(&a, root);

    let arena = &mut b;
    let (c, size) = (theme.colors.text, theme.type_scale.body);
    let [x, y] = ["x", "y"].map(|s| text(arena, s, c, size));
    let z = text(arena, "z", c, size);
    let root = div().row().children([x, y, x, y, z]).build(arena);
    assert_eq!(got, dump(&b, root));
}

#[test]
fn component_flags_follow_a_named_prop() {
    let theme = &EayTheme::default();
    let (mut a, mut b) = (UiArena::default(), UiArena::default());
    let root = ui!(&mut a, theme => LiquidLike("pill", w: 40.0, round));
    let same = div().w(40.0).rounded(99.0).build(&mut b);
    assert_eq!(dump(&a, root), dump(&b, same));
}

/// A component whose `round` takes no value.
struct LiquidLike(eayui_core::DivBuilder);
impl LiquidLike {
    fn new(_name: &str) -> Self {
        Self(div())
    }
    fn w(self, w: f32) -> Self {
        Self(self.0.w(w))
    }
    fn round(self) -> Self {
        Self(self.0.rounded(99.0))
    }
}
impl eayui_core::UiMount for LiquidLike {
    fn mount(self, arena: &mut UiArena, _: &EayTheme) -> NodeId {
        self.0.build(arena)
    }
}

#[test]
fn branches_of_one_widget_may_start_with_let() {
    let theme = &EayTheme::default();
    for on in [true, false] {
        let (mut a, mut b) = (UiArena::default(), UiArena::default());
        let arena = &mut a;
        let root = ui!(arena, theme =>
            if on {
                let word = "on";
                let color = theme.colors.success;
                Text(word, color: color)
            } else {
                Text("off")
            }
        );
        let (word, color) = if on {
            ("on", theme.colors.success)
        } else {
            ("off", theme.colors.text)
        };
        let same = text(&mut b, word, color, theme.type_scale.body);
        assert_eq!(dump(&a, root), dump(&b, same));
    }
}

#[test]
fn a_tree_without_themed_widgets_needs_no_theme() {
    let theme = &EayTheme::default();
    let color = theme.colors.accent;
    let (mut a, mut b) = (UiArena::default(), UiArena::default());
    let arena = &mut a;
    let made = div().build(arena);
    let root = ui!(arena =>
        Row(gap: 4.0, children: [
            made,
            Expanded(child: Text("x", color: color, size: 12.0, no_wrap)),
            for w in [1.0, 2.0] { Container(w: w) }
        ])
    );
    let arena = &mut b;
    let made = div().build(arena);
    let same = ui!(arena, theme =>
        Row(gap: 4.0, children: [
            made,
            Expanded(child: Text("x", color: color, size: 12.0, no_wrap)),
            for w in [1.0, 2.0] { Container(w: w) }
        ])
    );
    assert_eq!(dump(&a, root), dump(&b, same));
}

#[test]
fn props_may_depend_on_a_condition() {
    let theme = &EayTheme::default();
    let c = &theme.colors;
    for (on, act) in [(true, Some(Msg::Save)), (false, None)] {
        let (mut a, mut b) = (UiArena::default(), UiArena::default());
        let arena = &mut a;
        let root = ui!(arena, theme =>
            Row(
                px: 10.0,
                if on { bg: c.surface, border: (1.0, c.border), shadow_sm } else { col }
                if let Some(act) = act.clone() { on_click: act },
                gap: 4.0,
                children: [
                    Button("x", size: eayui_components::ButtonSize::Sm, if on { disabled: true }),
                    Expanded(if on { bg: c.accent }, child: Text("y")),
                ],
            )
        );
        let arena = &mut b;
        let mut button = Button::new("x").size(eayui_components::ButtonSize::Sm);
        if on {
            button = button.disabled(true);
        }
        let button = button.build(arena, theme);
        let y = ui!(arena, theme => if on {
            Expanded(bg: c.accent, child: Text("y"))
        } else {
            Expanded(child: Text("y"))
        });
        let mut row = div().row().px(10.0);
        row = if on {
            row.bg(c.surface).border(1.0, c.border).shadow_sm()
        } else {
            row.col()
        };
        if let Some(act) = act {
            row = row.on_click(act);
        }
        let same = row.gap(4.0).children([button, y]).build(arena);
        assert_eq!(dump(&a, root), dump(&b, same));
    }
}

#[test]
fn composed_parts_mount_like_their_builders() {
    use eayui_components::{ItemContent, ListView, Stack};
    let theme = &EayTheme::default();
    let (mut a, mut b) = (UiArena::default(), UiArena::default());
    let arena = &mut a;
    let word = |arena: &mut UiArena| ui!(arena, theme => Text("x"));
    let (one, two, three) = (word(arena), word(arena), word(arena));
    let root = ui!(arena, theme =>
        Column(children: [Stack(one), ItemContent([two]), ListView::separated([three])])
    );
    let arena = &mut b;
    let (one, two, three) = (word(arena), word(arena), word(arena));
    let one = Stack::new(one).build(arena, theme);
    let two = ItemContent::new([two]).build(arena);
    let three = ListView::separated([three]).build(arena, theme);
    let same = div().col().children([one, two, three]).build(arena);
    assert_eq!(dump(&a, root), dump(&b, same));
}
