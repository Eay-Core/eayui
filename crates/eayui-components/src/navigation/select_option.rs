use eayui_core::{Action, ActionId};
use std::borrow::Cow;

#[cfg(doc)]
use super::select::Select;

/// A single selectable option inside a [`Select`] dropdown menu.
#[derive(Debug, Clone)]
pub struct SelectOption<'a> {
    /// Visible option text.
    pub label: Cow<'a, str>,
    /// Optional secondary hint shown beside the option.
    pub detail: Option<Cow<'a, str>>,
    /// Optional group heading; consecutive options sharing a group appear together under one label.
    pub group: Option<Cow<'a, str>>,
    /// Action dispatched when this option is clicked.
    pub on_select: ActionId,
    /// Whether this option is disabled.
    pub disabled: bool,
}

impl<'a> SelectOption<'a> {
    /// Creates an enabled [`SelectOption`].
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, on_select: impl Into<Action>) -> Self {
        Self {
            label: label.into(),
            detail: None,
            group: None,
            on_select: on_select.into().id(),
            disabled: false,
        }
    }

    /// Attaches a muted detail hint to the option row.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<Cow<'a, str>>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Assigns this option to a named [`Select`] option group (renders a group heading & separator).
    #[must_use]
    pub fn group(mut self, group: impl Into<Cow<'a, str>>) -> Self {
        self.group = Some(group.into());
        self
    }

    /// Marks this option as disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Resolves the trigger label for a [`Select`] given `options`, `selected`, and `placeholder`.
#[must_use]
pub fn resolve_select_label<'a>(
    options: &'a [SelectOption<'a>],
    selected: Option<usize>,
    placeholder: &'a str,
) -> (&'a str, bool) {
    if let Some(idx) = selected
        && let Some(opt) = options.get(idx)
    {
        return (opt.label.as_ref(), false);
    }
    (placeholder, true)
}
