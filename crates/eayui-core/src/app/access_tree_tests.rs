use super::*;
use crate::element::{Action, div, text};
use crate::theme::Rgba;

fn sample_arena() -> UiArena {
    let mut arena = UiArena::default();
    let save = div()
        .on_click(Action::from_id(7))
        .accessible(Accessible::new(AccessRole::Button, "Save"))
        .build(&mut arena);
    let email = div()
        .on_click(Action::from_id(9))
        .accessible(
            Accessible::new(AccessRole::TextInput, "Email")
                .value("a@b.c")
                .invalid(true),
        )
        .build(&mut arena);
    let root = div().child(save).child(email).build(&mut arena);
    arena.root_node = Some(root);
    arena
}

#[test]
fn tree_publishes_each_control_with_its_action_id() {
    let update = build_tree(&sample_arena(), "Account");
    assert_eq!(update.nodes.len(), 3);
    assert_eq!(update.nodes[0].0, ROOT);
    let save = update
        .nodes
        .iter()
        .find(|(id, _)| *id == NodeId(7))
        .map(|(_, n)| n)
        .expect("button published");
    assert_eq!(save.role(), Role::Button);
    assert_eq!(save.label(), Some("Save"));
    assert!(save.supports_action(AkAction::Click));
    let email = update
        .nodes
        .iter()
        .find(|(id, _)| *id == NodeId(9))
        .map(|(_, n)| n)
        .expect("text input published");
    assert_eq!(email.role(), Role::TextInput);
    assert_eq!(email.value(), Some("a@b.c"));
    assert_eq!(email.invalid(), Some(Invalid::True));
    assert!(email.supports_action(AkAction::Click));
    assert!(email.supports_action(AkAction::SetValue));
}

#[test]
fn tree_publishes_checked_expanded_selected_and_numeric_range() {
    let mut arena = UiArena::default();
    let cb = div()
        .on_click(Action::from_id(1))
        .accessible(Accessible::new(AccessRole::CheckBox, "Agree").checked(true))
        .build(&mut arena);
    let combo = div()
        .on_click(Action::from_id(2))
        .accessible(
            Accessible::new(AccessRole::ComboBox, "Region")
                .value("US")
                .expanded(true),
        )
        .build(&mut arena);
    let slider = div()
        .on_drag(Action::from_id(3))
        .accessible(
            Accessible::new(AccessRole::Slider, "Volume")
                .value("50%")
                .numeric_range(50.0, 0.0, 100.0),
        )
        .build(&mut arena);
    let disabled_btn = div()
        .accessible(Accessible::new(AccessRole::Button, "Submit").disabled(true))
        .build(&mut arena);
    let root = div()
        .child(cb)
        .child(combo)
        .child(slider)
        .child(disabled_btn)
        .build(&mut arena);
    arena.root_node = Some(root);

    let update = build_tree(&arena, "Form");
    assert_eq!(update.nodes.len(), 5);
    let find = |id: u64| {
        update
            .nodes
            .iter()
            .find(|(nid, _)| *nid == NodeId(id))
            .map(|(_, n)| n)
            .unwrap()
    };
    assert_eq!(find(1).toggled(), Some(Toggled::True));
    assert_eq!(find(2).is_expanded(), Some(true));
    assert_eq!(find(3).numeric_value(), Some(50.0));
    assert_eq!(find(3).min_numeric_value(), Some(0.0));
    assert_eq!(find(3).max_numeric_value(), Some(100.0));
    let disabled = update
        .nodes
        .iter()
        .find(|(_, n)| n.label() == Some("Submit"))
        .map(|(_, n)| n)
        .expect("disabled button published");
    assert!(disabled.is_disabled());
    assert!(!disabled.supports_action(AkAction::Click));
}

#[test]
fn typed_messages_and_built_in_state_can_be_activated() {
    #[derive(Clone, PartialEq, Eq, Hash)]
    enum Msg {
        Save,
    }
    impl crate::Message for Msg {}

    for action in [
        crate::message_id(&Msg::Save),
        crate::auto_toggle_action(1),
        crate::auto_step_action(1, -1),
        crate::auto_field_action(1),
        7,
    ] {
        assert_eq!(action_of(node_id(action)), Some(action), "{action:x}");
    }
    assert_eq!(action_of(ROOT), None);
    let label = synthetic_id(&Accessible::new(AccessRole::Label, "Email"), 0);
    assert_eq!(action_of(label), None);
}

#[test]
fn identity_is_stable_across_rebuilt_arenas() {
    let first: Vec<NodeId> = build_tree(&sample_arena(), "A")
        .nodes
        .iter()
        .map(|(id, _)| *id)
        .collect();
    let second: Vec<NodeId> = build_tree(&sample_arena(), "A")
        .nodes
        .iter()
        .map(|(id, _)| *id)
        .collect();
    assert_eq!(first, second);
}

#[test]
fn keyboard_focus_maps_to_the_focused_control() {
    let mut arena = sample_arena();
    assert_eq!(build_tree(&arena, "A").focus, ROOT);
    arena.keyboard_focus_action = Some(9);
    assert_eq!(build_tree(&arena, "A").focus, NodeId(9));
    arena.keyboard_focus_action = Some(404);
    assert_eq!(build_tree(&arena, "A").focus, ROOT);
}

#[test]
fn unattached_nodes_are_not_published() {
    let mut arena = sample_arena();
    let orphan = div()
        .on_click(Action::from_id(11))
        .accessible(Accessible::new(AccessRole::Button, "Hidden"))
        .build(&mut arena);
    let _ = orphan;
    assert_eq!(build_tree(&arena, "A").nodes.len(), 3);
}

#[test]
fn menu_publishes_its_items_as_children() {
    let mut arena = UiArena::default();
    let item = div()
        .on_click(Action::from_id(21))
        .accessible(Accessible::new(AccessRole::MenuItem, "Copy"))
        .build(&mut arena);
    let menu = div()
        .accessible(Accessible::new(AccessRole::Menu, "Edit"))
        .child(item)
        .build(&mut arena);
    arena.root_node = Some(menu);

    let update = build_tree(&arena, "A");
    let (menu_id, menu_node) = update
        .nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Menu)
        .expect("menu published");
    assert_eq!(menu_node.children(), &[NodeId(21)]);
    assert_eq!(update.nodes[0].1.children(), &[*menu_id]);
    let (_, item_node) = update
        .nodes
        .iter()
        .find(|(id, _)| *id == NodeId(21))
        .expect("item published");
    assert_eq!(item_node.role(), Role::MenuItem);
    assert!(item_node.supports_action(AkAction::Click));
}

#[test]
fn modal_dialog_hides_content_behind_it() {
    let mut arena = sample_arena();
    let dialog = div()
        .on_click(Action::from_id(30))
        .accessible(Accessible::new(AccessRole::AlertDialog, "Delete?").modal(true))
        .build(&mut arena);
    let root = arena.root_node.expect("root");
    arena.nodes[root].children.push(dialog);

    let update = build_tree(&arena, "A");
    assert!(
        update
            .nodes
            .iter()
            .all(|(id, _)| *id != NodeId(7) && *id != NodeId(9))
    );
    let (_, window) = &update.nodes[0];
    assert_eq!(window.children(), &[NodeId(30)]);
    let (_, dialog_node) = update
        .nodes
        .iter()
        .find(|(id, _)| *id == NodeId(30))
        .expect("dialog published");
    assert_eq!(dialog_node.role(), Role::AlertDialog);
    assert!(dialog_node.is_modal());
}

#[test]
fn live_current_and_tab_states_are_published() {
    let mut arena = UiArena::default();
    let toast = div()
        .accessible(Accessible::new(AccessRole::Alert, "Saved").live(true))
        .build(&mut arena);
    let link = div()
        .on_click(Action::from_id(40))
        .accessible(Accessible::new(AccessRole::Link, "Home").current(true))
        .build(&mut arena);
    let tab = div()
        .on_click(Action::from_id(41))
        .accessible(Accessible::new(AccessRole::Tab, "Billing").selected(true))
        .build(&mut arena);
    let root = div().child(toast).child(link).child(tab).build(&mut arena);
    arena.root_node = Some(root);

    let update = build_tree(&arena, "A");
    let find = |id: u64| {
        update
            .nodes
            .iter()
            .find(|(nid, _)| *nid == NodeId(id))
            .map(|(_, n)| n)
            .unwrap()
    };
    let link_node = find(40);
    assert_eq!(link_node.role(), Role::Link);
    assert_eq!(link_node.aria_current(), Some(AriaCurrent::True));
    assert_eq!(find(41).role(), Role::Tab);
    assert_eq!(find(41).is_selected(), Some(true));
    assert!(find(41).supports_action(AkAction::Click));
    let alert = update
        .nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Alert)
        .map(|(_, n)| n)
        .expect("alert published");
    assert_eq!(alert.live(), Some(Live::Polite));
    assert!(!alert.supports_action(AkAction::Focus));
}

#[test]
fn table_publishes_rows_headers_sort_state_and_chart_summary() {
    let mut arena = UiArena::default();
    let header = div()
        .on_click(Action::from_id(50))
        .accessible(Accessible::new(AccessRole::ColumnHeader, "Name").sort(AccessSort::Ascending))
        .build(&mut arena);
    let cell = div()
        .accessible(Accessible::new(AccessRole::Cell, "Alpha"))
        .build(&mut arena);
    let row = div()
        .accessible(Accessible::new(AccessRole::Row, "Row 1"))
        .child(cell)
        .build(&mut arena);
    let table = div()
        .accessible(Accessible::new(AccessRole::Table, "Projects"))
        .child(header)
        .child(row)
        .build(&mut arena);
    let chart = div()
        .accessible(
            Accessible::new(AccessRole::Image, "Revenue")
                .description("Revenue rose from 10 to 30 over 3 months."),
        )
        .build(&mut arena);
    let root = div().child(table).child(chart).build(&mut arena);
    arena.root_node = Some(root);

    let update = build_tree(&arena, "A");
    let find_role = |role: Role| {
        update
            .nodes
            .iter()
            .find(|(_, n)| n.role() == role)
            .map(|(id, n)| (*id, n))
            .unwrap_or_else(|| panic!("{role:?} published"))
    };
    let (table_id, table_node) = find_role(Role::Table);
    let (row_id, row_node) = find_role(Role::Row);
    let (cell_id, _) = find_role(Role::Cell);
    assert_eq!(table_node.children().len(), 2);
    assert!(table_node.children().contains(&row_id));
    assert_eq!(row_node.children(), &[cell_id]);
    let (_, header_node) = find_role(Role::ColumnHeader);
    assert_eq!(header_node.sort_direction(), Some(SortDirection::Ascending));
    assert!(header_node.supports_action(AkAction::Click));
    let (_, chart_node) = find_role(Role::Image);
    assert_eq!(
        chart_node.description(),
        Some("Revenue rose from 10 to 30 over 3 months.")
    );
    assert_ne!(table_id, row_id);
}

fn button(arena: &mut UiArena, id: u64, h: f32, z: i32) -> ArenaNode {
    div()
        .w(100.0)
        .h(h)
        .shrink_0()
        .z_index(z)
        .on_click(Action::from_id(id))
        .accessible(Accessible::new(AccessRole::Button, "b"))
        .build(arena)
}

/// Bounds each button id publishes after a layout at scale 2.
fn bounds(arena: &mut UiArena, root: ArenaNode) -> impl Fn(u64) -> Option<Rect> {
    arena.root_node = Some(root);
    arena.scale_factor = 2.0;
    (arena.viewport_width, arena.viewport_height) = (400.0, 300.0);
    let mut text = crate::text::TextEngine::new();
    crate::layout::compute_layout(arena, root, 400.0, 300.0, &mut text).expect("layout");
    let nodes = build_tree(arena, "").nodes;
    assert_eq!(nodes[0].1.transform(), Some(&Affine::scale(2.0)));
    assert_eq!(nodes[0].1.bounds(), Some(Rect::new(0.0, 0.0, 400.0, 300.0)));
    move |id| nodes.iter().find(|(n, _)| n.0 == id).unwrap().1.bounds()
}

#[test]
fn bounds_are_the_visible_part_of_a_scrolled_control() {
    let mut arena = UiArena::default();
    arena.set_scroll_offset(7, 25.0);
    let rows = [
        button(&mut arena, 1, 20.0, 0),
        button(&mut arena, 2, 20.0, 0),
        button(&mut arena, 3, 200.0, 0),
    ];
    let root = div()
        .col()
        .w(120.0)
        .h(80.0)
        .scroll_y(7)
        .children(rows)
        .build(&mut arena);
    let at = bounds(&mut arena, root);
    assert_eq!(at(1), None, "scrolled out");
    assert_eq!(at(2), Some(Rect::new(0.0, 0.0, 100.0, 15.0)));
    assert_eq!(at(3), Some(Rect::new(0.0, 15.0, 100.0, 80.0)));
}

#[test]
fn control_under_a_higher_layer_has_no_bounds() {
    let mut arena = UiArena::default();
    let item = button(&mut arena, 1, 60.0, 50);
    let menu = div().absolute().child(item).build(&mut arena);
    let covered = button(&mut arena, 2, 60.0, 0);
    let free = button(&mut arena, 3, 60.0, 0);
    let root = div()
        .col()
        .children([menu, covered, free])
        .build(&mut arena);
    let at = bounds(&mut arena, root);
    assert_eq!(at(1), Some(Rect::new(0.0, 0.0, 100.0, 60.0)));
    assert_eq!(at(2), None, "the menu item is on top");
    assert_eq!(at(3), Some(Rect::new(0.0, 60.0, 100.0, 120.0)));
}

fn published(info: Accessible) -> Node {
    let mut arena = UiArena::default();
    let node = div()
        .on_click(Action::from_id(5))
        .accessible(info)
        .build(&mut arena);
    arena.root_node = Some(node);
    let update = build_tree(&arena, "Account");
    let mut nodes = update.nodes.into_iter();
    nodes.find(|(id, _)| *id == NodeId(5)).expect("published").1
}

#[test]
fn a_closed_control_can_be_expanded_and_an_open_one_collapsed() {
    let combo = |open| Accessible::new(AccessRole::ComboBox, "Region").expanded(open);
    let closed = published(combo(false));
    assert!(closed.supports_action(AkAction::Expand));
    assert!(!closed.supports_action(AkAction::Collapse));
    let open = published(combo(true));
    assert!(open.supports_action(AkAction::Collapse));
    assert!(!open.supports_action(AkAction::Expand));
    let disabled = published(combo(false).disabled(true));
    assert!(!disabled.supports_action(AkAction::Expand));
}

#[test]
fn expand_clicks_only_when_it_changes_something() {
    use crate::app::access_tree_edit::expand_clicks;
    let mut arena = UiArena::default();
    let node = div()
        .on_click(Action::from_id(5))
        .accessible(Accessible::new(AccessRole::ComboBox, "Region").expanded(false))
        .build(&mut arena);
    arena.root_node = Some(node);
    assert!(expand_clicks(&arena, 5, true));
    // A late or repeated request must not toggle the menu back.
    assert!(!expand_clicks(&arena, 5, false));
    assert!(!expand_clicks(&arena, 6, true));
}

#[test]
fn a_password_field_is_published_as_one() {
    let field = Accessible::new(AccessRole::TextInput, "Password").password(true);
    assert_eq!(published(field).role(), Role::PasswordInput);
}

#[test]
fn a_read_only_field_can_be_read_but_not_changed() {
    let field = published(
        Accessible::new(AccessRole::TextInput, "Organization ID")
            .value("org_1")
            .read_only(true),
    );
    assert!(field.is_read_only());
    assert!(!field.is_disabled());
    assert_eq!(field.value(), Some("org_1"));
    assert!(!field.supports_action(AkAction::SetValue));
}

fn texts(update: &TreeUpdate) -> Vec<(NodeId, &str)> {
    let labels = update.nodes.iter().filter(|(_, n)| n.role() == Role::Label);
    labels
        .map(|(id, n)| (*id, n.value().expect("a text")))
        .collect()
}

#[test]
fn text_is_published_unless_a_label_around_it_has_it() {
    let mut arena = UiArena::default();
    let line = |arena: &mut UiArena, s: &str| text(arena, s, Rgba::rgba8(0, 0, 0, 255), 14.0);
    let hint = line(&mut arena, "Read this first");
    let space = line(&mut arena, "  ");
    let caption = line(&mut arena, "Save now");
    let button = div()
        .on_click(Action::from_id(7))
        .accessible(Accessible::new(AccessRole::Button, "Save"))
        .child(caption)
        .build(&mut arena);
    let cells = ["Row 1", "Ada", "1"].map(|s| line(&mut arena, s));
    let row = div()
        .accessible(Accessible::new(AccessRole::Row, "Row 1"))
        .children(cells)
        .build(&mut arena);
    let root = div().children([hint, space, button, row]).build(&mut arena);
    arena.root_node = Some(root);
    let update = build_tree(&arena, "Demo");
    let said: Vec<_> = texts(&update).into_iter().map(|(_, s)| s).collect();
    assert_eq!(said, ["Read this first", "Ada", "1"]);
}

#[test]
fn a_new_text_changes_no_other_id() {
    let build = |lines: &[&str]| {
        let mut arena = UiArena::default();
        let mut kids: Vec<_> = lines
            .iter()
            .map(|s| text(&mut arena, *s, Rgba::rgba8(0, 0, 0, 255), 14.0))
            .collect();
        let saved = Accessible::new(AccessRole::Status, "Saved").live(true);
        kids.push(div().accessible(saved).build(&mut arena));
        arena.root_node = Some(div().children(kids).build(&mut arena));
        let update = build_tree(&arena, "Demo");
        let ids: Vec<_> = update.nodes.iter().map(|(id, _)| *id).collect();
        assert_eq!(ids.iter().collect::<HashSet<_>>().len(), lines.len() + 2);
        ids
    };
    let before = build(&["Same", "Same"]);
    let after = build(&["New", "Same", "Same"]);
    assert!(before.iter().all(|id| after.contains(id)));
}
