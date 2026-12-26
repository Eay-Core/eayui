use super::*;
use eayui_core::Action;
use eayui_core::{DragSession, Rect};

fn drop_at(y: f32) -> DragSession {
    DragSession {
        source: 1,
        source_bounds: Rect::default(),
        start: (0.0, 0.0),
        pos: (5.0, y),
        target: Some(2),
        target_bounds: Some(Rect {
            x: 0.0,
            y: 0.0,
            width: 100.0,
            height: 40.0,
        }),
    }
}

#[test]
fn drop_position_should_split_target_in_half() {
    assert_eq!(
        drop_position(&drop_at(5.0), DragAxis::Vertical),
        Some(DropPosition::Before)
    );
    assert_eq!(
        drop_position(&drop_at(30.0), DragAxis::Vertical),
        Some(DropPosition::After)
    );
}

#[test]
fn move_item_should_reorder_both_directions() {
    let mut v = vec!['a', 'b', 'c', 'd'];
    assert_eq!(move_item(&mut v, 0, 2, DropPosition::After), 2);
    assert_eq!(v, ['b', 'c', 'a', 'd']);
    assert_eq!(move_item(&mut v, 3, 0, DropPosition::Before), 0);
    assert_eq!(v, ['d', 'b', 'c', 'a']);
    assert_eq!(move_item(&mut v, 1, 9, DropPosition::Before), 1);
}

#[test]
fn drag_target_state_should_follow_session() {
    let mut arena = UiArena::default();
    assert_eq!(
        DragTarget::state(&arena, Action::from_id(2), |_| true),
        DropState::Idle
    );
    arena.drag = Some(drop_at(30.0));
    assert_eq!(
        DragTarget::state(&arena, Action::from_id(2), |_| true),
        DropState::Hover
    );
    assert_eq!(
        DragTarget::state(&arena, Action::from_id(2), |_| false),
        DropState::Reject
    );
    assert_eq!(
        DragTarget::state(&arena, Action::from_id(3), |_| true),
        DropState::Armed
    );
}

#[test]
fn a_lifted_card_keeps_the_width_of_its_slot() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    arena.drag = Some(DragSession {
        source: 1,
        ..drop_at(30.0)
    });
    let card = Draggable::new(Action::from_id(1), |arena: &mut UiArena, _: &EayTheme| {
        eayui_core::div().w_full().h(20.0).build(arena)
    })
    .build(&mut arena, &theme);
    let column = eayui_core::div().col().w(300.0).child(card);
    let column = column.build(&mut arena);
    let mut text = eayui_core::text::TextEngine::new();
    eayui_core::layout::compute_layout(&mut arena, column, 400.0, 400.0, &mut text).unwrap();
    let lifted = *arena.nodes[card].children.last().unwrap();
    assert_eq!(arena.nodes[lifted].computed_bounds.width, 300.0);
}
