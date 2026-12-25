//! The settings next to the playground stage.

use super::{Control, Knob};
use eayui_components::{Button, ButtonSize, ButtonVariant, ControlSize, Slider, Switch, TextInput};
use eayui_core::{
    Action, ActionId, EayTheme, NodeId, UiArena, auto_drag_action, auto_set_action,
    auto_toggle_action, div, text_medium, text_mono,
};

/// Width of a slider or text field in the panel.
const FIELD_W: f32 = 236.0;

/// `max_length` as people read it: "Max length".
pub(super) fn title(name: &str) -> String {
    let mut words = name.replace('_', " ");
    if let Some(first) = words.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    words
}

/// Small buttons in a row, one of them chosen.
pub(crate) fn choices<'a>(
    arena: &mut UiArena,
    theme: &EayTheme,
    labels: impl IntoIterator<Item = &'a str>,
    chosen: usize,
    action: impl Fn(usize) -> Action,
) -> NodeId {
    let buttons: Vec<NodeId> = labels
        .into_iter()
        .enumerate()
        .map(|(i, label)| {
            Button::new(label)
                .size(ButtonSize::Xs)
                .variant(if i == chosen {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Outline
                })
                .on_click(action(i))
                .build(arena, theme)
        })
        .collect();
    div()
        .row()
        .wrap()
        .w_full()
        .gap(5.0)
        .children(buttons)
        .build(arena)
}

/// A named setting: the name and its value above, the control below.
pub(crate) fn row(
    arena: &mut UiArena,
    theme: &EayTheme,
    name: &str,
    value: &str,
    control: NodeId,
) -> NodeId {
    let (c, size) = (&theme.colors, theme.type_scale.caption);
    let name = text_medium(arena, name, c.text_secondary, size);
    let value = text_mono(arena, value, c.text_muted, size);
    let head = div()
        .row()
        .w_full()
        .justify_between()
        .gap(8.0)
        .children([name, value])
        .build(arena);
    div()
        .col()
        .w_full()
        .gap(6.0)
        .children([head, control])
        .build(arena)
}

/// The control for one setting.
pub(crate) fn knob(arena: &mut UiArena, theme: &EayTheme, knob: &Knob) -> NodeId {
    let name = title(knob.name);
    let action = |id: ActionId| Action::from_id(id);
    let (value, control) = match &knob.control {
        Control::Flag(on) => {
            return Switch::new(name, *on)
                .size(ControlSize::Sm)
                .on_click(action(auto_toggle_action(knob.key)))
                .build(arena, theme);
        }
        Control::Pick(labels, chosen) => {
            let set = |i: usize| action(auto_set_action(knob.key, i as u16));
            let labels = labels.iter().map(String::as_str);
            let buttons = choices(arena, theme, labels, *chosen, set);
            (String::new(), buttons)
        }
        Control::Number(value, min, max, _) => {
            let slider = Slider::new(*value, *min, *max)
                .width(FIELD_W)
                .size(ControlSize::Sm)
                .show_value(false)
                .on_change(action(auto_drag_action(knob.key)))
                .build(arena, theme);
            (format!("{value}"), slider)
        }
        Control::Text(value) => {
            let field = TextInput::new(value.clone())
                .field_id(knob.key)
                .size(ControlSize::Sm)
                .width(FIELD_W)
                .build(arena, theme);
            (String::new(), field)
        }
    };
    row(arena, theme, &name, &value, control)
}
