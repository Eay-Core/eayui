//! Accessibility metadata for interactive and semantic nodes, published to assistive technology.

use super::{NodeId, UiArena};

/// Role a node presents to assistive technology.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AccessRole {
    /// Push button that activates its click action.
    Button,
    /// Single-line editable text field.
    TextInput,
    /// Multi-line editable text field.
    MultilineTextInput,
    /// Checkbox toggle.
    CheckBox,
    /// On/off switch toggle.
    Switch,
    /// Single option inside a radio group.
    RadioButton,
    /// Dropdown trigger or editable combobox.
    ComboBox,
    /// Selectable option inside a listbox or dropdown.
    ListBoxOption,
    /// Continuous range slider or rotary control.
    Slider,
    /// Numeric stepper with increment/decrement controls.
    SpinButton,
    /// Logical group of related controls.
    Group,
    /// Text label describing a control or field.
    Label,
    /// Landmark or interactive surface region (e.g. dropzone, signature pad).
    Region,
}

/// Semantic information published to assistive technology for one node.
///
/// Controls with a click or drag [`ActionId`](super::ActionId) derive their
/// accessibility identity from that action id so it stays stable across frames.
/// Non-clickable accessible nodes (such as disabled controls, labels, or groups)
/// receive a stable hash-based id.
#[derive(Debug, Clone, PartialEq)]
pub struct Accessible {
    /// Role presented to the platform.
    pub role: AccessRole,
    /// Accessible name, normally the visible label.
    pub label: String,
    /// Current textual value (for text inputs, selects, etc.). `None` hides the value.
    pub value: Option<String>,
    /// Whether the control is disabled.
    pub disabled: bool,
    /// Checked / toggled state for checkboxes, switches, and toggle buttons.
    pub checked: Option<bool>,
    /// Expanded state for comboboxes, dropdowns, and disclosure triggers.
    pub expanded: Option<bool>,
    /// Selected state for radio buttons, options, and segmented items.
    pub selected: Option<bool>,
    /// Whether the control's current value is invalid.
    pub invalid: bool,
    /// Current numeric value for range controls (sliders, steppers, ratings).
    pub numeric_value: Option<f64>,
    /// Minimum numeric value for range controls.
    pub min_numeric_value: Option<f64>,
    /// Maximum numeric value for range controls.
    pub max_numeric_value: Option<f64>,
}

impl Accessible {
    /// Creates accessibility metadata with the given `role` and `label`.
    #[must_use]
    pub fn new(role: AccessRole, label: impl Into<String>) -> Self {
        Self {
            role,
            label: label.into(),
            value: None,
            disabled: false,
            checked: None,
            expanded: None,
            selected: None,
            invalid: false,
            numeric_value: None,
            min_numeric_value: None,
            max_numeric_value: None,
        }
    }

    /// Sets the textual value announced by assistive technology.
    #[must_use]
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Sets the textual value when `Some`.
    #[must_use]
    pub fn maybe_value(mut self, value: Option<String>) -> Self {
        self.value = value;
        self
    }

    /// Marks whether the control is disabled.
    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the checked / toggled state.
    #[must_use]
    pub const fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Sets the expanded / collapsed state.
    #[must_use]
    pub const fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Sets the selected state.
    #[must_use]
    pub const fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    /// Marks whether the control's current value is invalid.
    #[must_use]
    pub const fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Sets the current numeric value and its `[min, max]` bounds.
    #[must_use]
    pub const fn numeric_range(mut self, value: f64, min: f64, max: f64) -> Self {
        self.numeric_value = Some(value);
        self.min_numeric_value = Some(min);
        self.max_numeric_value = Some(max);
        self
    }
}

impl UiArena {
    /// Attaches accessibility metadata to `node`, replacing any previous value.
    pub fn set_accessible(&mut self, node: NodeId, info: Accessible) {
        if let Some(n) = self.nodes.get_mut(node) {
            n.accessible = Some(info);
        }
    }

    /// Returns the accessibility metadata attached to `node`, if any.
    #[must_use]
    pub fn accessible(&self, node: NodeId) -> Option<&Accessible> {
        self.nodes.get(node).and_then(|n| n.accessible.as_ref())
    }
}
