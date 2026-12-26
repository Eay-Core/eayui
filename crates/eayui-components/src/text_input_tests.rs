use super::*;

#[test]
fn focused_text_input_should_use_focus_ring_and_2px_border() {
    let t = EayTheme::default();
    let style = resolve_text_input_style(
        &t,
        ControlSize::Md,
        ControlState {
            focused: true,
            disabled: false,
        },
        false,
        false,
        TextInputStyle::default(),
    );
    assert_eq!(style.border, t.colors.focus_ring);
    assert_eq!(style.border_width, FOCUS_RING_W);
}

#[test]
fn invalid_text_input_should_use_danger_border() {
    let t = EayTheme::default();
    let style = resolve_text_input_style(
        &t,
        ControlSize::Md,
        ControlState::default(),
        true,
        false,
        TextInputStyle::default(),
    );
    assert_eq!(style.border, t.colors.danger);
}

#[test]
fn disabled_text_input_should_not_register_click_action() {
    let mut arena = UiArena::default();
    let t = EayTheme::default();
    let id = TextInput::new("locked")
        .disabled(true)
        .on_click(Action::from_id(42))
        .build(&mut arena, &t);
    assert_eq!(arena.nodes[id].on_click, None);
}

#[test]
fn focused_text_input_should_render_caret_node() {
    let mut arena = UiArena::default();
    let t = EayTheme::default();
    let id = TextInput::new("hello")
        .focused(true)
        .on_click(Action::from_id(1))
        .build(&mut arena, &t);
    assert_eq!(arena.nodes[id].children.len(), 2);
    let caret = arena.nodes[id].children[1];
    assert_eq!(arena.nodes[caret].style.width, Some(CARET_W));
}

#[test]
fn password_text_input_should_mask_glyphs() {
    use eayui_core::element::NodeKind;
    let mut arena = UiArena::default();
    let t = EayTheme::default();
    let id = TextInput::new("secret")
        .password(true)
        .build(&mut arena, &t);
    let text_id = arena.nodes[id].children[0];
    match &arena.nodes[text_id].kind {
        NodeKind::Text { content, .. } => assert_eq!(content, "••••••"),
        NodeKind::Container => panic!("expected masked text node"),
    }
}

#[test]
fn read_only_text_input_should_not_register_click_action() {
    let mut arena = UiArena::default();
    let t = EayTheme::default();
    let id = TextInput::new("locked")
        .read_only(true)
        .on_click(Action::from_id(99))
        .build(&mut arena, &t);
    assert_eq!(arena.nodes[id].on_click, None);
}

#[test]
fn text_input_without_action_types_into_arena_buffer() {
    use eayui_core::element::NodeKind;
    let t = EayTheme::dark();
    let mut arena = UiArena::default();
    let id = TextInput::new("hi").build(&mut arena, &t);
    let action = arena.nodes[id].on_click.expect("auto action");
    assert!(arena.auto_field_click(Some(action)));
    assert!(arena.auto_field_insert("!"));
    arena.clear();
    let id = TextInput::new("hi").build(&mut arena, &t);
    assert!(arena.text_capture, "focused auto field captures keys");
    let typed = arena.nodes[id].children.iter().any(
        |&c| matches!(&arena.nodes[c].kind, NodeKind::Text { content, .. } if content == "hi!"),
    );
    assert!(typed);
}

#[test]
fn focused_auto_input_paints_caret_and_selection_on_its_text() {
    let t = EayTheme::dark();
    let mut arena = UiArena::default();
    let id = TextInput::new("hello").build(&mut arena, &t);
    let action = arena.nodes[id].on_click.expect("auto action");
    let key = eayui_core::auto_field_of(action).expect("auto field");
    arena.auto_field_press(key, 1, false);
    arena.auto_field_drag(key, 4);
    arena.clear();
    let id = TextInput::new("hello").build(&mut arena, &t);
    let kids = &arena.nodes[id].children;
    assert_eq!(kids.len(), 1, "no separate caret div");
    let edit = arena.nodes[kids[0]]
        .style
        .text_edit
        .as_deref()
        .expect("caret on text");
    assert_eq!((edit.anchor, edit.caret), (1, 4));
}
