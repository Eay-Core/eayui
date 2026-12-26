//! Semantic accessibility assertions for Form Controls (#107).

use eayui_components::button::Button;
use eayui_components::form_controls::{Checkbox, CheckboxState, RadioGroup, RadioItem};
use eayui_components::forms_extended::{
    Calendar, Combobox, ComboboxOption, DatePicker, Field, InputOtp, Label,
};
use eayui_components::navigation::{Select, SelectOption};
use eayui_components::numeric_inputs::{Slider, Stepper, TextArea};
use eayui_components::shadcn_complete::Toggle;
use eayui_components::switch::Switch;
use eayui_components::text_input::TextInput;
use eayui_components::workspace_primitives::{CodeEditor, Rating};
use eayui_components::{AlertBanner, CodeBlock, Countdown, RollingNumber, TextReveal, Toast};
use eayui_core::{AccessRole, Accessible, Action, EayTheme, NodeId, UiArena};

fn find_accessible(arena: &UiArena, root: NodeId, role: AccessRole) -> Option<&Accessible> {
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        let node = &arena.nodes[id];
        if let Some(info) = &node.accessible
            && info.role == role
        {
            return Some(info);
        }
        stack.extend(node.children.iter().rev().copied());
    }
    None
}

#[test]
fn button_supports_explicit_a11y_label_and_disabled_state() {
    let mut arena = UiArena::default();
    let theme = EayTheme::dark();

    let icon_btn = Button::new("")
        .a11y_label("Close dialog")
        .on_click(Action::from_id(1))
        .build(&mut arena, &theme);
    let info = arena.accessible(icon_btn).expect("button accessible");
    assert_eq!(info.role, AccessRole::Button);
    assert_eq!(info.label, "Close dialog");
    assert!(!info.disabled);

    let disabled_btn = Button::new("Submit")
        .disabled(true)
        .build(&mut arena, &theme);
    let info = arena
        .accessible(disabled_btn)
        .expect("disabled button accessible");
    assert_eq!(info.role, AccessRole::Button);
    assert_eq!(info.label, "Submit");
    assert!(info.disabled);
}

#[test]
fn text_input_and_text_area_expose_label_value_and_invalid_state() {
    let mut arena = UiArena::default();
    let theme = EayTheme::dark();

    let input = TextInput::new("alice@eay.dev")
        .label("Work email")
        .invalid(true)
        .build(&mut arena, &theme);
    let info = find_accessible(&arena, input, AccessRole::TextInput).expect("text input");
    assert_eq!(info.label, "Work email");
    assert_eq!(info.value.as_deref(), Some("alice@eay.dev"));
    assert!(info.invalid);

    let area = TextArea::new("Notes here")
        .label("Description")
        .build(&mut arena, &theme);
    let info = find_accessible(&arena, area, AccessRole::MultilineTextInput).expect("text area");
    assert_eq!(info.label, "Description");
    assert_eq!(info.value.as_deref(), Some("Notes here"));
}

#[test]
fn text_input_exposes_password_read_only_and_hint() {
    let mut arena = UiArena::default();
    let theme = EayTheme::dark();

    let password = TextInput::new("secret")
        .label("Password")
        .password(true)
        .build(&mut arena, &theme);
    let info = find_accessible(&arena, password, AccessRole::TextInput).expect("password");
    assert!(info.password);
    assert_eq!(info.value, None);

    let fixed = TextInput::new("org_1")
        .label("Organization ID")
        .hint("Read-only field")
        .read_only(true)
        .build(&mut arena, &theme);
    let info = find_accessible(&arena, fixed, AccessRole::TextInput).expect("read-only field");
    assert!(info.read_only && !info.disabled);
    assert_eq!(info.value.as_deref(), Some("org_1"));
    assert_eq!(info.description.as_deref(), Some("Read-only field"));
}

#[test]
fn a_read_only_code_editor_is_not_unavailable() {
    let mut arena = UiArena::default();
    let theme = EayTheme::dark();
    let editor = CodeEditor::new("fn main() {}")
        .read_only(true)
        .build(&mut arena, &theme);
    let info = find_accessible(&arena, editor, AccessRole::MultilineTextInput).expect("editor");
    assert!(info.read_only && !info.disabled);
}

#[test]
fn text_drawn_in_pieces_has_one_label() {
    let mut arena = UiArena::default();
    let theme = EayTheme::dark();
    let a = &mut arena;
    for (node, whole) in [
        (
            TextReveal::new(1, "Two words").build(a, &theme),
            "Two words",
        ),
        (
            RollingNumber::new(2, 1234.0).prefix("$").build(a, &theme),
            "$1,234",
        ),
        (
            Countdown::new(3, 3_725).build(a, &theme),
            "0 Days 1 Hours 2 Minutes 5 Seconds",
        ),
        (CodeBlock::new("let x = 1;").build(a, &theme), "let x = 1;"),
    ] {
        let label = find_accessible(a, node, AccessRole::Label).expect(whole);
        assert_eq!(label.label, whole);
    }
}

#[test]
fn messages_are_announced_with_their_text() {
    let mut arena = UiArena::default();
    let theme = EayTheme::dark();
    let mut label = |title: &'static str, text: &'static str| {
        let banner = AlertBanner::new(title, text).build(&mut arena, &theme);
        let toast = Toast::new(title, text).build(&mut arena, &theme);
        let banner = find_accessible(&arena, banner, AccessRole::Alert).expect("banner");
        let toast = find_accessible(&arena, toast, AccessRole::Status).expect("toast");
        assert_eq!(banner.label, toast.label);
        toast.label.clone()
    };
    assert_eq!(label("Saved", "All changes."), "Saved. All changes.");
    assert_eq!(label("Saved!", "All changes."), "Saved! All changes.");
    assert_eq!(label("", "All changes."), "All changes.");
    assert_eq!(label("Saved", ""), "Saved");
}

#[test]
fn checkbox_switch_toggle_and_radio_group_expose_states() {
    let mut arena = UiArena::default();
    let theme = EayTheme::dark();

    let cb = Checkbox::new(CheckboxState::Checked)
        .label("Accept terms")
        .invalid(true)
        .build(&mut arena, &theme);
    let info = arena.accessible(cb).expect("checkbox");
    assert_eq!(info.role, AccessRole::CheckBox);
    assert_eq!(info.label, "Accept terms");
    assert_eq!(info.checked, Some(true));
    assert!(info.invalid);

    let sw = Switch::new("Dark mode", true).build(&mut arena, &theme);
    let info = arena.accessible(sw).expect("switch");
    assert_eq!(info.role, AccessRole::Switch);
    assert_eq!(info.label, "Dark mode");
    assert_eq!(info.checked, Some(true));

    let tg = Toggle::new("Bold", true).build(&mut arena, &theme);
    let info = arena.accessible(tg).expect("toggle");
    assert_eq!(info.role, AccessRole::Button);
    assert_eq!(info.checked, Some(true));

    let rg = RadioGroup::new(
        [
            RadioItem::new("Light", Action::from_id(10)),
            RadioItem::new("Dark", Action::from_id(11)),
        ],
        Some(1),
    )
    .build(&mut arena, &theme);
    assert_eq!(
        arena.accessible(rg).map(|a| a.role),
        Some(AccessRole::Group)
    );
    let radio = find_accessible(&arena, rg, AccessRole::RadioButton).expect("radio");
    assert_eq!(radio.label, "Light");
    assert_eq!(radio.selected, Some(false));
}

#[test]
fn slider_stepper_rating_and_select_announce_values() {
    let mut arena = UiArena::default();
    let theme = EayTheme::dark();

    let slider = Slider::new(42.0, 0.0, 100.0)
        .label("Volume")
        .build(&mut arena, &theme);
    let info = find_accessible(&arena, slider, AccessRole::Slider).expect("slider");
    assert_eq!(info.label, "Volume");
    assert_eq!(info.numeric_value, Some(42.0));
    assert_eq!(info.min_numeric_value, Some(0.0));
    assert_eq!(info.max_numeric_value, Some(100.0));

    let stepper = Stepper::new(3, 1, 10)
        .label("Seats")
        .build(&mut arena, &theme);
    let info = find_accessible(&arena, stepper, AccessRole::SpinButton).expect("stepper");
    assert_eq!(info.label, "Seats");
    assert_eq!(info.value.as_deref(), Some("3"));
    assert_eq!(info.numeric_value, Some(3.0));

    let rating = Rating::new(4, 5).build(&mut arena, &theme);
    let info = arena.accessible(rating).expect("rating");
    assert_eq!(info.role, AccessRole::Slider);
    assert_eq!(info.value.as_deref(), Some("4/5"));
    assert_eq!(info.numeric_value, Some(4.0));

    let select = Select::new(
        [
            SelectOption::new("us-east", Action::from_id(20)),
            SelectOption::new("eu-west", Action::from_id(21)),
        ],
        Some(1),
    )
    .label("Region")
    .open(true)
    .build(&mut arena, &theme);
    let info = find_accessible(&arena, select, AccessRole::ComboBox).expect("select");
    assert_eq!(info.label, "Region");
    assert_eq!(info.value.as_deref(), Some("eu-west"));
    assert_eq!(info.expanded, Some(true));
}

#[test]
fn extended_form_controls_expose_roles() {
    let mut arena = UiArena::default();
    let theme = EayTheme::dark();

    let cal = Calendar::new(2026, 12).build(&mut arena, &theme);
    assert_eq!(
        arena.accessible(cal).map(|a| a.role),
        Some(AccessRole::Group)
    );

    let combo = Combobox::new(
        [ComboboxOption::new("Rust", Action::from_id(30))],
        Some(0),
        "Ru",
    )
    .open(true)
    .build(&mut arena, &theme);
    let info = arena.accessible(combo).expect("combobox");
    assert_eq!(info.role, AccessRole::ComboBox);
    assert_eq!(info.expanded, Some(true));

    let dp = DatePicker::new(2026, 12)
        .open(false)
        .build(&mut arena, &theme);
    let info = arena.accessible(dp).expect("date picker");
    assert_eq!(info.role, AccessRole::ComboBox);
    assert_eq!(info.expanded, Some(false));

    let fld = Field::new([]).invalid(true).build(&mut arena, &theme);
    let info = arena.accessible(fld).expect("field");
    assert_eq!(info.role, AccessRole::Group);
    assert!(info.invalid);

    let otp = InputOtp::new("1234", 6).build(&mut arena, &theme);
    let info = arena.accessible(otp).expect("otp");
    assert_eq!(info.role, AccessRole::TextInput);
    assert_eq!(info.value.as_deref(), Some("1234"));

    let lbl = Label::new("Email").required(true).build(&mut arena, &theme);
    let info = arena.accessible(lbl).expect("label");
    assert_eq!(info.role, AccessRole::Label);
    assert_eq!(info.label, "Email");
}
