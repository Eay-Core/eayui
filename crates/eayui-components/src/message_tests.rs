//! Components accept typed messages wherever they used to take an action id.

use crate::{Button, Modal, Rating, Slider};
use eayui_core::Action;
use eayui_core::{EayTheme, Message, UiArena, message_id};

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Msg {
    Save,
    Close,
    Volume,
    Rate(usize),
}
impl Message for Msg {}

/// Messages carried by the built nodes, by kind of event.
fn carried(arena: &UiArena) -> (Vec<Msg>, Vec<Msg>) {
    let of = |ids: Vec<Option<u64>>| -> Vec<Msg> {
        ids.into_iter()
            .flatten()
            .filter_map(|id| arena.message_for::<Msg>(id))
            .collect()
    };
    (
        of(arena.nodes.iter().map(|n| n.on_click).collect()),
        of(arena.nodes.iter().map(|n| n.on_drag).collect()),
    )
}

#[test]
fn a_setter_takes_a_message_or_a_plain_id() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    arena.clear();
    let typed = Button::new("Save")
        .on_click(Msg::Save)
        .build(&mut arena, &theme);
    let plain = Button::new("Save")
        .on_click(Action::from_id(42))
        .build(&mut arena, &theme);
    assert_eq!(arena.nodes[typed].on_click, Some(message_id(&Msg::Save)));
    assert_eq!(arena.nodes[plain].on_click, Some(42));
    assert_eq!(carried(&arena).0, [Msg::Save]);
}

#[test]
fn a_constructor_argument_takes_a_message() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    arena.clear();
    let _ = Modal::new("Delete project", Msg::Close).build(&mut arena, &theme);
    let (clicks, _) = carried(&arena);
    assert!(!clicks.is_empty(), "the modal has something that closes it");
    assert!(clicks.iter().all(|m| *m == Msg::Close));
    assert_eq!(arena.modal_dismiss_action, Some(message_id(&Msg::Close)));
}

#[test]
fn a_drag_setter_takes_a_message() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    arena.clear();
    let _ = Slider::new(40.0, 0.0, 100.0)
        .on_change(Msg::Volume)
        .build(&mut arena, &theme);
    let (_, drags) = carried(&arena);
    assert!(drags.contains(&Msg::Volume));
}

#[test]
fn a_base_action_takes_an_indexed_family() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    arena.clear();
    let _ = Rating::new(2, 5)
        .on_select(Msg::Rate)
        .build(&mut arena, &theme);
    let (mut clicks, _) = carried(&arena);
    clicks.dedup();
    assert_eq!(clicks, (0..5).map(Msg::Rate).collect::<Vec<_>>());
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum ChildMsg {
    Reset,
    Rate(usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum PanelMsg {
    Left(ChildMsg),
    Right(ChildMsg),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum RootMsg {
    Panel(PanelMsg),
}
impl Message for RootMsg {}

/// Reusable child widget parameterized by a message-mapping closure.
fn rating_panel<M: Message>(
    arena: &mut UiArena,
    theme: &EayTheme,
    map: impl Fn(ChildMsg) -> M + Copy + 'static,
) -> eayui_core::NodeId {
    let reset = Button::new("Reset")
        .on_click(map(ChildMsg::Reset))
        .build(arena, theme);
    let stars = Rating::new(3, 5)
        .on_select(move |i| map(ChildMsg::Rate(i)))
        .build(arena, theme);
    eayui_core::div()
        .col()
        .children([reset, stars])
        .build(arena)
}

#[test]
fn nested_mapped_messages_do_not_collide() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    arena.clear();

    let left = rating_panel(&mut arena, &theme, |m| RootMsg::Panel(PanelMsg::Left(m)));
    let right = rating_panel(&mut arena, &theme, |m| RootMsg::Panel(PanelMsg::Right(m)));
    let _ = eayui_core::div()
        .row()
        .children([left, right])
        .build(&mut arena);

    let clicks: Vec<RootMsg> = arena
        .nodes
        .iter()
        .filter_map(|n| n.on_click)
        .filter_map(|id| arena.message_for::<RootMsg>(id))
        .collect();

    assert!(clicks.contains(&RootMsg::Panel(PanelMsg::Left(ChildMsg::Reset))));
    assert!(clicks.contains(&RootMsg::Panel(PanelMsg::Right(ChildMsg::Reset))));
    for i in 0..5 {
        assert!(clicks.contains(&RootMsg::Panel(PanelMsg::Left(ChildMsg::Rate(i)))));
        assert!(clicks.contains(&RootMsg::Panel(PanelMsg::Right(ChildMsg::Rate(i)))));
    }
    assert_ne!(
        message_id(&RootMsg::Panel(PanelMsg::Left(ChildMsg::Reset))),
        message_id(&RootMsg::Panel(PanelMsg::Right(ChildMsg::Reset)))
    );
}
