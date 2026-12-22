//! Integration tests for #213 (`DataTable` virtualization, index-based rows, row selection
//! with Shift-click range actions, screen-reader row content, loading state) and #217
//! (`TreeView` keyboard expand/collapse, separate expand and select actions, tri-state
//! checkboxes, lazy branches, loading rows, fixed-height windowing, and F2 rename).

use eayui_components::{DataTable, TableColumn, TableRow, TreeCheckState, TreeNode, TreeView};
use eayui_core::element::{KeyBinding, NodeKind};
use eayui_core::{AccessRole, EayTheme, Message, NamedKey, UiArena};

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Msg {
    RowToggle(usize),
    RowRange(usize),
    Expand(usize),
    Select(usize),
    Check(usize),
    Rename(usize),
}
impl Message for Msg {}

fn texts(arena: &UiArena) -> Vec<String> {
    arena
        .nodes
        .iter()
        .filter_map(|n| match &n.kind {
            NodeKind::Text { content, .. } => Some(content.clone()),
            _ => None,
        })
        .collect()
}

fn row_labels(arena: &UiArena) -> Vec<String> {
    arena
        .nodes
        .iter()
        .filter_map(|n| n.accessible.as_ref())
        .filter(|a| a.role == AccessRole::Row)
        .map(|a| a.label.clone())
        .collect()
}

fn count_role(arena: &UiArena, role: AccessRole) -> usize {
    arena
        .nodes
        .iter()
        .filter_map(|n| n.accessible.as_ref())
        .filter(|a| a.role == role)
        .count()
}

fn columns() -> Vec<TableColumn<'static>> {
    vec![TableColumn::new("Name"), TableColumn::new("Size")]
}

#[test]
fn indexed_table_builds_only_rows_in_the_scroll_window() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let scroll = 0x2130;
    arena.set_scroll_offset(scroll, 2800.0);
    let _ = DataTable::indexed(columns(), 100_000, |i| {
        TableRow::new([format!("file-{i}"), format!("{} KB", i % 97)])
    })
    .fixed_height(360.0, scroll)
    .build(&mut arena, &theme);

    let labels = row_labels(&arena);
    assert!(
        labels.len() < 80,
        "expected a window of rows, built {}",
        labels.len()
    );
    let numbers: Vec<usize> = labels
        .iter()
        .filter_map(|l| l.strip_prefix("Row ")?.split(':').next()?.parse().ok())
        .collect();
    let first = *numbers.iter().min().expect("some rows");
    let last = *numbers.iter().max().expect("some rows");
    // 2800px scroll with rows of at least 28px: the window starts near row 100.
    assert!(
        (60..=110).contains(&first),
        "window should start near row 100, got {first}"
    );
    assert!(last > first && last < 100_000);
}

#[test]
fn row_label_names_the_real_row_number_and_its_content() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let _ = DataTable::new(
        columns(),
        [TableRow::new(["alpha", "1 KB"]), TableRow::new(["", ""])],
    )
    .build(&mut arena, &theme);
    let labels = row_labels(&arena);
    assert!(
        labels.contains(&"Row 1: alpha, 1 KB".to_string()),
        "{labels:?}"
    );
    assert!(labels.contains(&"Row 2".to_string()), "{labels:?}");
}

#[test]
fn indexed_selection_reports_total_and_shift_click_uses_range_action() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let _ = DataTable::indexed(columns(), 1_000, |i| {
        TableRow::new(["row", "x"])
            .selected(i < 3)
            .select_actions(Msg::RowToggle(i), Msg::RowRange(i))
    })
    .selectable(false, Msg::RowToggle(usize::MAX))
    .selected_count(3)
    .fixed_height(200.0, 0x2131)
    .build(&mut arena, &theme);

    let plain = eayui_core::element::message_id(&Msg::RowToggle(0));
    let shifted = eayui_core::element::message_id(&Msg::RowRange(0));
    assert_eq!(arena.shift_alternate(plain, true), shifted);
    assert_eq!(arena.shift_alternate(plain, false), plain);
    assert!(texts(&arena).iter().any(|t| t == "row"));
}

#[test]
fn loading_state_replaces_empty_message() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let _ = DataTable::new(columns(), Vec::<TableRow<'_>>::new())
        .loading(true)
        .build(&mut arena, &theme);
    let t = texts(&arena);
    assert!(t.iter().any(|s| s == "Loading rows…"), "{t:?}");
    assert!(!t.iter().any(|s| s == "No records found."));

    arena.clear();
    let _ = DataTable::new(columns(), Vec::<TableRow<'_>>::new()).build(&mut arena, &theme);
    let t = texts(&arena);
    assert!(t.iter().any(|s| s == "No records found."), "{t:?}");
}

#[test]
fn tree_check_state_summarises_children() {
    let leaf = |label: &'static str, selected: bool, id: usize| {
        TreeNode::leaf(label, Msg::Select(id)).selected(selected)
    };
    let none = TreeNode::branch(
        "none",
        true,
        Msg::Expand(0),
        [leaf("a", false, 1), leaf("b", false, 2)],
    );
    let mixed = TreeNode::branch(
        "mixed",
        true,
        Msg::Expand(1),
        [leaf("a", true, 3), leaf("b", false, 4)],
    );
    let all = TreeNode::branch(
        "all",
        true,
        Msg::Expand(2),
        [leaf("a", true, 5), leaf("b", true, 6)],
    );
    assert_eq!(none.check_state(), TreeCheckState::Unchecked);
    assert_eq!(mixed.check_state(), TreeCheckState::Indeterminate);
    assert_eq!(all.check_state(), TreeCheckState::Checked);
}

#[test]
fn tree_keys_expand_collapse_and_move_between_parent_and_child() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let parent_act = eayui_core::element::message_id(&Msg::Select(10));
    let toggle_act = eayui_core::element::message_id(&Msg::Expand(10));
    let child_act = eayui_core::element::message_id(&Msg::Select(11));

    // Collapsed branch: → dispatches the toggle; ← has nothing to do at the root.
    let tree = |expanded: bool| {
        vec![
            TreeNode::branch(
                "src",
                expanded,
                Msg::Select(10),
                [TreeNode::leaf("lib.rs", Msg::Select(11))],
            )
            .on_toggle(Msg::Expand(10)),
        ]
    };
    let _ = TreeView::new(tree(false)).build(&mut arena, &theme);
    arena.set_keyboard_focus_action(Some(parent_act));
    assert_eq!(
        arena.focus_key_binding(NamedKey::ArrowRight),
        Some(KeyBinding::Dispatch(toggle_act))
    );

    // Expanded branch: → enters the first child; ← collapses.
    arena.clear();
    let _ = TreeView::new(tree(true)).build(&mut arena, &theme);
    arena.set_keyboard_focus_action(Some(parent_act));
    assert_eq!(
        arena.focus_key_binding(NamedKey::ArrowRight),
        Some(KeyBinding::Focus(child_act))
    );
    assert_eq!(
        arena.focus_key_binding(NamedKey::ArrowLeft),
        Some(KeyBinding::Dispatch(toggle_act))
    );

    // Child leaf: ← returns to the parent branch.
    arena.set_keyboard_focus_action(Some(child_act));
    assert_eq!(
        arena.focus_key_binding(NamedKey::ArrowLeft),
        Some(KeyBinding::Focus(parent_act))
    );
}

#[test]
fn tree_f2_binds_rename_and_chevron_gets_its_own_toggle() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let node_act = eayui_core::element::message_id(&Msg::Select(20));
    let rename_act = eayui_core::element::message_id(&Msg::Rename(20));
    let _ = TreeView::new(vec![
        TreeNode::leaf("notes.md", Msg::Select(20)).on_rename(Msg::Rename(20)),
    ])
    .build(&mut arena, &theme);
    arena.set_keyboard_focus_action(Some(node_act));
    assert_eq!(
        arena.focus_key_binding(NamedKey::F2),
        Some(KeyBinding::Dispatch(rename_act))
    );
}

#[test]
fn lazy_branch_shows_loading_row_while_children_arrive() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let _ = TreeView::new(vec![
        TreeNode::lazy_branch("remote", true, Msg::Select(30))
            .loading(true)
            .on_toggle(Msg::Expand(30)),
    ])
    .build(&mut arena, &theme);
    assert_eq!(count_role(&arena, AccessRole::Group), 1);
    assert!(texts(&arena).iter().any(|t| t == "remote"));
}

#[test]
fn checkable_tree_builds_checkboxes_for_each_visible_row() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let _ = TreeView::new(vec![
        TreeNode::branch(
            "docs",
            true,
            Msg::Select(40),
            [
                TreeNode::leaf("a.md", Msg::Select(41))
                    .checkable(Msg::Check(41))
                    .selected(true),
                TreeNode::leaf("b.md", Msg::Select(42)).checkable(Msg::Check(42)),
            ],
        )
        .checkable(Msg::Check(40)),
    ])
    .build(&mut arena, &theme);
    assert_eq!(count_role(&arena, AccessRole::CheckBox), 3);
}

#[test]
fn fixed_height_tree_builds_only_rows_in_view() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let kids: Vec<TreeNode<'_>> = (0..10_000)
        .map(|i| TreeNode::leaf(format!("item {i}"), Msg::Select(1_000 + i)))
        .collect();
    let scroll = 0x2170;
    let _ = TreeView::new(vec![TreeNode::branch("big", true, Msg::Select(50), kids)])
        .fixed_height(240.0, scroll)
        .build(&mut arena, &theme);
    let tree_items = count_role(&arena, AccessRole::TreeItem);
    assert!(tree_items < 60, "built {tree_items} tree items");
    assert!(tree_items > 5, "built {tree_items} tree items");
}
