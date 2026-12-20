use super::checkbox::CHECKBOX_SIZE_SM;
use super::radio_group::RADIO_SIZE_LG;
use super::*;
use crate::{ControlSize, ControlState, FOCUS_RING_W};
use eayui_core::Action;
use eayui_core::{EayTheme, UiArena};

#[test]
fn checkbox_checked_and_indeterminate_should_use_accent_fill() {
    let t = EayTheme::dark();
    let checked = resolve_checkbox_style(
        &t,
        CheckboxState::Checked,
        ControlSize::Md,
        ControlState::default(),
        CheckboxStyle::default(),
    );
    let indet = resolve_checkbox_style(
        &t,
        CheckboxState::Indeterminate,
        ControlSize::Md,
        ControlState::default(),
        CheckboxStyle::default(),
    );
    assert_eq!(checked.box_bg, t.colors.accent);
    assert_eq!(checked.indicator_fg, t.colors.on_accent);
    assert_eq!(indet.box_bg, t.colors.accent);
}

#[test]
fn checkbox_focused_should_apply_focus_ring_and_disabled_should_drop_click() {
    let t = EayTheme::dark();
    let focused = resolve_checkbox_style(
        &t,
        CheckboxState::Unchecked,
        ControlSize::Sm,
        ControlState {
            focused: true,
            disabled: false,
        },
        CheckboxStyle::default(),
    );
    assert_eq!(focused.border, t.colors.focus_ring);
    assert_eq!(focused.border_width, FOCUS_RING_W);
    assert_eq!(focused.box_size, CHECKBOX_SIZE_SM);

    let mut arena = UiArena::default();
    let id = Checkbox::from_bool(true)
        .label("Accept terms")
        .disabled(true)
        .on_click(Action::from_id(77))
        .build(&mut arena, &t);
    assert_eq!(arena.nodes[id].on_click, None);
}

#[test]
fn checkbox_invalid_rtl_description_and_select_all_helper_should_work() {
    let t = EayTheme::dark();
    let inv = resolve_checkbox_style_ex(
        &t,
        CheckboxState::Unchecked,
        ControlSize::Md,
        ControlState::default(),
        true,
        CheckboxStyle::default(),
    );
    assert_eq!(inv.border, t.colors.danger);
    assert_eq!(inv.fg, t.colors.danger);

    assert_eq!(
        CheckboxState::from_selection_slice(&[false, false]),
        CheckboxState::Unchecked
    );
    assert_eq!(
        CheckboxState::from_selection_slice(&[true, false]),
        CheckboxState::Indeterminate
    );
    assert_eq!(
        CheckboxState::from_selection_slice(&[true, true]),
        CheckboxState::Checked
    );

    let mut arena = UiArena::default();
    let id = Checkbox::from_bool(true)
        .label("Enable notifications")
        .description("You can enable or disable notifications at any time.")
        .card(true)
        .direction(CheckboxDirection::Rtl)
        .on_click(Action::from_id(88))
        .build(&mut arena, &t);
    assert_eq!(arena.nodes[id].on_click, Some(88));
    assert_eq!(arena.nodes[id].children.len(), 2);
}

#[test]
fn radio_group_should_resolve_focus_and_render_selected_dot() {
    let t = EayTheme::light();
    let s = resolve_radio_group_style(
        &t,
        ControlSize::Lg,
        ControlState {
            focused: true,
            disabled: false,
        },
        RadioGroupStyle::default(),
    );
    assert_eq!(s.active_border, t.colors.focus_ring);
    assert_eq!(s.border_width, FOCUS_RING_W);
    assert_eq!(s.ring_size, RADIO_SIZE_LG);

    let mut arena = UiArena::default();
    let group = RadioGroup::new(
        [
            RadioItem::new("Alpha", Action::from_id(10)),
            RadioItem::new("Beta", Action::from_id(11)),
        ],
        Some(1),
    )
    .orientation(RadioOrientation::Horizontal)
    .build(&mut arena, &t);
    assert_eq!(arena.nodes[group].children.len(), 2);
    let first_row = arena.nodes[group].children[0];
    let second_row = arena.nodes[group].children[1];
    assert_eq!(arena.nodes[first_row].on_click, Some(10));
    assert_eq!(arena.nodes[second_row].on_click, Some(11));
    // Second item's ring has the active dot child; first item's ring does not.
    let first_ring = arena.nodes[first_row].children[0];
    let second_ring = arena.nodes[second_row].children[0];
    assert!(arena.nodes[first_ring].children.is_empty());
    assert_eq!(arena.nodes[second_ring].children.len(), 1);
}

#[test]
fn radio_dot_should_shrink_away_instead_of_vanishing_when_deselected() {
    let t = EayTheme::dark();
    let mut arena = UiArena::default();
    // Children of the first item's ring, i.e. its dot when one is drawn.
    let dot = |arena: &mut UiArena, selected: usize| {
        arena.clear();
        let items = [
            RadioItem::new("Alpha", Action::from_id(10)),
            RadioItem::new("Beta", Action::from_id(11)),
        ];
        let group = RadioGroup::new(items, Some(selected)).build(arena, &t);
        let ring = arena.nodes[arena.nodes[group].children[0]].children[0];
        arena.nodes[ring].children.first().copied()
    };
    assert!(dot(&mut arena, 0).is_some());
    dot(&mut arena, 1);
    arena.step_animations(1.0 / 60.0);
    let leaving = dot(&mut arena, 1).expect("dot is still on its way out");
    let scale = arena.nodes[leaving].style.scale;
    assert!(scale > 0.05 && scale < 1.0, "mid-exit scale {scale}");
    for _ in 0..120 {
        arena.step_animations(1.0 / 60.0);
    }
    assert!(dot(&mut arena, 1).is_none());
}

#[test]
fn separator_should_use_theme_border_and_respect_thickness_and_margin() {
    let t = EayTheme::dark();
    let s = resolve_separator_style(
        &t,
        SeparatorStyle {
            thickness: Some(2.0),
            margin: Some(8.0),
            ..Default::default()
        },
    );
    assert_eq!(s.color, t.colors.border);
    assert_eq!(s.thickness, 2.0);
    assert_eq!(s.margin, 8.0);

    let mut arena = UiArena::default();
    let id = Separator::horizontal().margin(6.0).build(&mut arena, &t);
    assert_eq!(arena.nodes[id].style.padding_y, 6.0);
    assert_eq!(arena.nodes[id].children.len(), 1);
}
