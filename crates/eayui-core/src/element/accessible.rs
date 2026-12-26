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
    /// Dialog or drawer that asks for the user's attention (see [`Accessible::modal`]).
    Dialog,
    /// Dialog that requires an explicit response before continuing.
    AlertDialog,
    /// Message announced as soon as it appears (banners, toasts).
    Alert,
    /// Polite status message, such as a progress or loading indicator.
    Status,
    /// Tooltip or hover card describing a control.
    Tooltip,
    /// Popup menu holding [`AccessRole::MenuItem`] children.
    Menu,
    /// Horizontal menu bar holding menu triggers.
    MenuBar,
    /// Command inside a [`AccessRole::Menu`] or [`AccessRole::MenuBar`].
    MenuItem,
    /// Tab that selects one [`AccessRole::TabPanel`].
    Tab,
    /// Row of [`AccessRole::Tab`] controls.
    TabList,
    /// Content shown for the selected [`AccessRole::Tab`].
    TabPanel,
    /// Hierarchical tree of [`AccessRole::TreeItem`] nodes.
    Tree,
    /// Expandable or selectable node inside an [`AccessRole::Tree`].
    TreeItem,
    /// Navigation link that opens another page or section.
    Link,
    /// Landmark that wraps site or in-page navigation.
    Navigation,
    /// Landmark that groups actions such as a toolbar or status bar.
    Toolbar,
    /// Graphic or chart; pair it with [`Accessible::description`] for a text summary.
    Image,
    /// Data table, grid of [`AccessRole::Row`] children.
    Table,
    /// Row inside an [`AccessRole::Table`].
    Row,
    /// Header cell of a table column (see [`Accessible::sort`]).
    ColumnHeader,
    /// Data cell inside an [`AccessRole::Row`].
    Cell,
    /// Vertical list of [`AccessRole::ListItem`] children.
    List,
    /// Item inside an [`AccessRole::List`].
    ListItem,
    /// Determinate or indeterminate progress indicator.
    Progress,
    /// Self-contained article, such as a card or chat message.
    Article,
    /// Figure with an optional caption, such as a preview or media item.
    Figure,
}

/// Sort order of a table column, announced on its [`AccessRole::ColumnHeader`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AccessSort {
    /// Rows are sorted from smallest to largest.
    Ascending,
    /// Rows are sorted from largest to smallest.
    Descending,
}

/// Semantic information published to assistive technology for one node.
///
/// Controls with a click or drag [`ActionId`](super::ActionId) derive their
/// accessibility identity from that action id so it stays stable across frames.
/// Non-clickable accessible nodes (such as disabled controls, labels, or groups)
/// receive a stable hash-based id.
///
/// Create it with [`Accessible::new`].
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Accessible {
    /// Role presented to the platform.
    pub role: AccessRole,
    /// Accessible name, normally the visible label.
    pub label: String,
    /// Current textual value (for text inputs, selects, etc.). `None` hides the value.
    pub value: Option<String>,
    /// Whether the control is disabled.
    pub disabled: bool,
    /// Whether the value of a text field can be read but not changed.
    pub read_only: bool,
    /// Whether a text field hides what is typed into it. Leave `value` empty then.
    pub password: bool,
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
    /// Modal dialogs hide everything outside them from assistive technology.
    pub modal: bool,
    /// Live region: assistive technology announces the node when it appears or changes.
    pub live: bool,
    /// Current item within a set of links, steps, or breadcrumbs.
    pub current: bool,
    /// Longer text description, such as a chart summary or a card's secondary text.
    pub description: Option<String>,
    /// Sort order for a table column header.
    pub sort: Option<AccessSort>,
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
            read_only: false,
            password: false,
            checked: None,
            expanded: None,
            selected: None,
            invalid: false,
            numeric_value: None,
            min_numeric_value: None,
            max_numeric_value: None,
            modal: false,
            live: false,
            current: false,
            description: None,
            sort: None,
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

    /// Marks a dialog as modal: content outside it is hidden from assistive technology.
    #[must_use]
    pub const fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    /// Marks a text field whose value can be read but not changed.
    #[must_use]
    pub const fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Marks a text field that hides what is typed into it.
    #[must_use]
    pub const fn password(mut self, password: bool) -> Self {
        self.password = password;
        self
    }

    /// Marks the node as a polite live region announced when it appears.
    #[must_use]
    pub const fn live(mut self, live: bool) -> Self {
        self.live = live;
        self
    }

    /// Marks the node as the current item (active link, current step, location).
    #[must_use]
    pub const fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    /// Sets a longer text description announced with the node (chart summaries, captions).
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the sort order announced on a table column header.
    #[must_use]
    pub const fn sort(mut self, sort: AccessSort) -> Self {
        self.sort = Some(sort);
        self
    }
}

impl UiArena {
    /// Attaches accessibility metadata to `node`, replacing any previous value.
    pub fn set_accessible(&mut self, node: NodeId, info: Accessible) {
        if let Some(n) = self.nodes.get_mut(node) {
            n.accessible = Some(Box::new(info));
        }
    }

    /// Returns the accessibility metadata attached to `node`, if any.
    #[must_use]
    pub fn accessible(&self, node: NodeId) -> Option<&Accessible> {
        self.nodes.get(node).and_then(|n| n.accessible.as_deref())
    }
}
