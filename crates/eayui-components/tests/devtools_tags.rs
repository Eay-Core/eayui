//! `ui!` names its nodes for developer tools (#248).
#![cfg(feature = "devtools")]

use eayui_components::{Button, Card, ui};
use eayui_core::devtools::InspectSnapshot;
use eayui_core::{EayTheme, UiArena, div};

#[test]
fn ui_tags_every_widget_with_its_name_and_own_line() {
    let theme = EayTheme::dark();
    let arena = &mut UiArena::default();
    let plain = div().build(arena);
    let first = line!() + 2;
    let root = ui!(arena, &theme =>
        Column(
            children: [
                Text("Hello"),
                Card("Title", children: [Button("Save")]),
                Center(child: plain),
            ],
        )
    );
    let snap = InspectSnapshot::capture(arena);
    let tags: Vec<(&str, u32)> = snap
        .nodes
        .iter()
        .filter_map(|n| n.tag)
        .inspect(|t| assert!(t.file.ends_with("devtools_tags.rs"), "{}", t.file))
        .map(|t| (t.name, t.line - first))
        .collect();
    // Children are built before their parents.
    assert_eq!(
        tags,
        [
            ("Text", 2),
            ("Button", 3),
            ("Card", 3),
            ("Center", 4),
            ("Column", 0)
        ]
    );
    assert_eq!(snap.nodes[root].tag.map(|t| t.name), Some("Column"));
    assert_eq!(
        snap.nodes[plain].tag, None,
        "nodes built outside ui! have no name"
    );
}
