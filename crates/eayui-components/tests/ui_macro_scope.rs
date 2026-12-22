//! `ui!` `for ... key` runs each row inside `UiArena::scope`, so uncontrolled state
//! follows its row through reorder (#187).

use eayui_components::ui;
use eayui_core::element::NodeKind;
use eayui_core::{EayTheme, NodeId, UiArena, auto_toggle_action};

/// One row per id: an uncontrolled bool (seeded `7`) and a label showing its state.
fn rows(arena: &mut UiArena, theme: &EayTheme, ids: &[u64]) -> NodeId {
    ui!(arena, theme =>
        Column(children: [
            for id in ids key *id {
                let k = arena.auto_state_key(7);
                let on = arena.auto_bool(k, false);
                let label = if on { "on" } else { "off" };
                Text(label)
            },
        ])
    )
}

/// Text contents in build order.
fn texts(arena: &UiArena) -> Vec<String> {
    arena
        .nodes
        .iter()
        .filter_map(|node| match &node.kind {
            NodeKind::Text { content, .. } => Some(content.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn keyed_for_loop_keeps_each_rows_state_through_reorder() {
    let theme = EayTheme::default();
    let mut arena = UiArena::default();
    rows(&mut arena, &theme, &[1, 2, 3]);
    assert_eq!(texts(&arena), ["off", "off", "off"]);

    // Switch row 2 on: its key is the first one built inside row 2's scope.
    arena.clear();
    let row_two = arena.scope(2_u64, |a| a.auto_state_key(7));
    arena.auto_state_action(auto_toggle_action(row_two));

    arena.clear();
    rows(&mut arena, &theme, &[3, 2, 1]);
    assert_eq!(
        texts(&arena),
        ["off", "on", "off"],
        "row 2 stays on after moving to the middle of a reversed list"
    );

    arena.clear();
    rows(&mut arena, &theme, &[2, 3]);
    assert_eq!(
        texts(&arena),
        ["on", "off"],
        "row 2 stays on after row 1 is removed"
    );
}
