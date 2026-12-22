//! Form state management, validation rules, and [`Form`] submit container.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NamedKey, NodeId, UiArena, div,
};

use crate::{Button, ButtonVariant, ControlSize, Spinner};

/// Custom synchronous field validator returning `Some(error_message)` on failure.
pub type CustomValidator = Arc<dyn Fn(&str) -> Option<String> + Send + Sync>;

/// Validation rule attached to a single field in [`FormState`].
#[derive(Clone)]
pub enum FormRule {
    /// Rejects empty or whitespace-only values.
    Required(String),
    /// Rejects values shorter than `min` characters.
    MinLen {
        /// Minimum character count.
        min: usize,
        /// Error message shown when shorter.
        message: String,
    },
    /// Rejects values longer than `max` characters.
    MaxLen {
        /// Maximum character count.
        max: usize,
        /// Error message shown when longer.
        message: String,
    },
    /// Parses the value as `f64` and checks `min..=max`.
    Range {
        /// Minimum allowed numeric value.
        min: f64,
        /// Maximum allowed numeric value.
        max: f64,
        /// Error message shown when non-numeric or out of range.
        message: String,
    },
    /// Checks the value against a predicate function (e.g. email or digits).
    Pattern {
        /// Predicate returning `true` when the value matches.
        predicate: fn(&str) -> bool,
        /// Error message shown when the predicate returns `false`.
        message: String,
    },
    /// Custom synchronous validator returning `Some(error_message)` on failure.
    Custom(CustomValidator),
}

impl std::fmt::Debug for FormRule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Required(m) => f.debug_tuple("Required").field(m).finish(),
            Self::MinLen { min, message } => f
                .debug_struct("MinLen")
                .field("min", min)
                .field("message", message)
                .finish(),
            Self::MaxLen { max, message } => f
                .debug_struct("MaxLen")
                .field("max", max)
                .field("message", message)
                .finish(),
            Self::Range { min, max, message } => f
                .debug_struct("Range")
                .field("min", min)
                .field("max", max)
                .field("message", message)
                .finish(),
            Self::Pattern { message, .. } => {
                f.debug_struct("Pattern").field("message", message).finish()
            }
            Self::Custom(_) => f.write_str("Custom(..)"),
        }
    }
}

impl FormRule {
    /// Required non-empty field rule.
    #[must_use]
    pub fn required(message: impl Into<String>) -> Self {
        Self::Required(message.into())
    }

    /// Minimum character length rule.
    #[must_use]
    pub fn min_len(min: usize, message: impl Into<String>) -> Self {
        Self::MinLen {
            min,
            message: message.into(),
        }
    }

    /// Maximum character length rule.
    #[must_use]
    pub fn max_len(max: usize, message: impl Into<String>) -> Self {
        Self::MaxLen {
            max,
            message: message.into(),
        }
    }

    /// Numeric range rule (`min..=max`).
    #[must_use]
    pub fn range(min: f64, max: f64, message: impl Into<String>) -> Self {
        Self::Range {
            min,
            max,
            message: message.into(),
        }
    }

    /// Predicate pattern rule.
    #[must_use]
    pub fn pattern(predicate: fn(&str) -> bool, message: impl Into<String>) -> Self {
        Self::Pattern {
            predicate,
            message: message.into(),
        }
    }

    /// Convenience email pattern rule (`local@domain.tld`).
    #[must_use]
    pub fn email(message: impl Into<String>) -> Self {
        Self::pattern(is_basic_email, message)
    }

    /// Custom validator closure.
    #[must_use]
    pub fn custom(f: impl Fn(&str) -> Option<String> + Send + Sync + 'static) -> Self {
        Self::Custom(Arc::new(f))
    }

    fn check(&self, value: &str) -> Option<String> {
        match self {
            Self::Required(msg) => value.trim().is_empty().then(|| msg.clone()),
            Self::MinLen { min, message } => {
                (value.chars().count() < *min).then(|| message.clone())
            }
            Self::MaxLen { max, message } => {
                (value.chars().count() > *max).then(|| message.clone())
            }
            Self::Range { min, max, message } => match value.trim().parse::<f64>() {
                Ok(v) if v >= *min && v <= *max => None,
                _ => Some(message.clone()),
            },
            Self::Pattern { predicate, message } => (!predicate(value)).then(|| message.clone()),
            Self::Custom(f) => f(value),
        }
    }
}

fn is_basic_email(s: &str) -> bool {
    let Some((local, domain)) = s.trim().split_once('@') else {
        return false;
    };
    !local.is_empty() && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.')
}

/// `(field_name, error_message)` pair returned by a [`CrossFieldRule`].
pub type FieldError = (String, String);

/// Cross-field validation closure returning `Some((field_name, error_message))` on failure.
pub type CrossFieldRule = Arc<dyn Fn(&FormState) -> Option<FieldError> + Send + Sync>;

/// Per-field state tracked inside [`FormState`].
#[derive(Debug, Clone)]
pub struct FieldState {
    initial: String,
    value: String,
    error: Option<String>,
    async_error: Option<String>,
    touched: bool,
    dirty: bool,
    focus_action: Option<ActionId>,
    rules: Vec<FormRule>,
}

impl FieldState {
    fn new(initial: String, rules: Vec<FormRule>) -> Self {
        Self {
            value: initial.clone(),
            initial,
            error: None,
            async_error: None,
            touched: false,
            dirty: false,
            focus_action: None,
            rules,
        }
    }

    fn effective_error(&self) -> Option<&str> {
        self.error.as_deref().or(self.async_error.as_deref())
    }
}

/// Tracks field values, validation errors, touched/dirty flags, async errors, and submit state.
#[derive(Clone, Default)]
pub struct FormState {
    order: Vec<String>,
    fields: HashMap<String, FieldState>,
    cross_rules: Vec<CrossFieldRule>,
    submitted: bool,
    submitting: bool,
}

impl std::fmt::Debug for FormState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FormState")
            .field("order", &self.order)
            .field("fields", &self.fields)
            .field("submitted", &self.submitted)
            .field("submitting", &self.submitting)
            .finish()
    }
}

impl FormState {
    /// Creates an empty [`FormState`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a field with an initial value and validation rules.
    #[must_use]
    pub fn field(
        mut self,
        name: impl Into<String>,
        initial: impl Into<String>,
        rules: Vec<FormRule>,
    ) -> Self {
        let name = name.into();
        if !self.fields.contains_key(&name) {
            self.order.push(name.clone());
        }
        self.fields
            .insert(name, FieldState::new(initial.into(), rules));
        self
    }

    /// Registers a cross-field validation rule (e.g. password confirmation).
    #[must_use]
    pub fn cross_rule(
        mut self,
        rule: impl Fn(&FormState) -> Option<(String, String)> + Send + Sync + 'static,
    ) -> Self {
        self.cross_rules.push(Arc::new(rule));
        self
    }

    /// Binds a focus [`Action`] to `name` so submitting an invalid form focuses the first
    /// errored field.
    pub fn bind_focus(&mut self, name: &str, action: impl Into<Action>) {
        if let Some(f) = self.fields.get_mut(name) {
            f.focus_action = Some(action.into().id());
        }
    }

    /// Current value of `name` (empty string if unknown).
    #[must_use]
    pub fn value(&self, name: &str) -> &str {
        self.fields.get(name).map_or("", |f| f.value.as_str())
    }

    /// Visible error for `name` (only shown once touched or submitted, or when an async error is set).
    #[must_use]
    pub fn error(&self, name: &str) -> Option<&str> {
        let f = self.fields.get(name)?;
        if f.touched || self.submitted || f.async_error.is_some() {
            f.effective_error()
        } else {
            None
        }
    }

    /// Returns `true` when `name` has been blurred or the form has been submitted.
    #[must_use]
    pub fn touched(&self, name: &str) -> bool {
        self.fields.get(name).is_some_and(|f| f.touched)
    }

    /// Returns `true` when `name` differs from its initial value.
    #[must_use]
    pub fn field_dirty(&self, name: &str) -> bool {
        self.fields.get(name).is_some_and(|f| f.dirty)
    }

    /// Returns `true` when any field differs from its initial value.
    #[must_use]
    pub fn has_unsaved_changes(&self) -> bool {
        self.fields.values().any(|f| f.dirty)
    }

    /// Returns `true` while an async submit is in flight.
    #[must_use]
    pub const fn is_submitting(&self) -> bool {
        self.submitting
    }

    /// Updates `name`'s value, marks it dirty, clears stale async errors, and re-validates
    /// live if the field has already been touched or the form has been submitted.
    pub fn set_value(&mut self, name: &str, value: impl Into<String>) {
        let value = value.into();
        if let Some(f) = self.fields.get_mut(name) {
            f.dirty = value != f.initial;
            f.value = value;
            f.async_error = None;
            if f.touched || self.submitted {
                f.error = f.rules.iter().find_map(|r| r.check(&f.value));
            }
        }
        if self.submitted {
            self.apply_cross_rules();
        }
    }

    /// Marks `name` as touched and runs its validation rules (errors appear on blur).
    pub fn blur(&mut self, name: &str) {
        if let Some(f) = self.fields.get_mut(name) {
            f.touched = true;
            f.error = f.rules.iter().find_map(|r| r.check(&f.value));
        }
        self.apply_cross_rules();
    }

    /// Attaches or clears an asynchronous validation error for `name` (e.g. username taken).
    pub fn set_async_error(&mut self, name: &str, error: Option<String>) {
        if let Some(f) = self.fields.get_mut(name) {
            f.async_error = error;
        }
    }

    /// Validates all fields and cross-field rules.
    ///
    /// - Returns `false` if already submitting (blocks double-submit).
    /// - If invalid, focuses the first field with an error in `arena` and returns `false`.
    /// - If valid, sets [`Self::is_submitting`] to `true` and returns `true`.
    pub fn submit(&mut self, arena: &mut UiArena) -> bool {
        if self.submitting {
            return false;
        }
        self.submitted = true;
        for f in self.fields.values_mut() {
            f.touched = true;
            f.error = f.rules.iter().find_map(|r| r.check(&f.value));
        }
        self.apply_cross_rules();

        for name in &self.order {
            if let Some(f) = self.fields.get(name)
                && f.effective_error().is_some()
            {
                if let Some(act) = f.focus_action {
                    arena.set_keyboard_focus_action(Some(act));
                    arena.set_keyboard_focus_visible(true);
                }
                return false;
            }
        }
        self.submitting = true;
        true
    }

    /// Marks the in-flight submit as finished so the form can be submitted again.
    pub fn finish_submit(&mut self) {
        self.submitting = false;
    }

    /// Restores every field to its initial value and clears errors, touched, dirty, and submit flags.
    pub fn reset(&mut self) {
        self.submitted = false;
        self.submitting = false;
        for f in self.fields.values_mut() {
            f.value = f.initial.clone();
            f.error = None;
            f.async_error = None;
            f.touched = false;
            f.dirty = false;
        }
    }

    fn apply_cross_rules(&mut self) {
        let failures: Vec<(String, String)> = self
            .cross_rules
            .iter()
            .filter_map(|rule| rule(self))
            .collect();
        for (name, msg) in failures {
            if let Some(f) = self.fields.get_mut(&name)
                && f.error.is_none()
            {
                f.error = Some(msg);
            }
        }
    }
}

/// Declarative form container that submits on Enter and renders a progress-aware submit button.
#[derive(Debug, Clone)]
pub struct Form<'a> {
    on_submit: ActionId,
    submitting: bool,
    submit_label: Option<Cow<'a, str>>,
    submitting_label: Option<Cow<'a, str>>,
    gap: Option<f32>,
    children: Vec<NodeId>,
}

impl<'a> Form<'a> {
    /// Creates a new [`Form`] container dispatching `on_submit` on button click or Enter.
    #[must_use]
    pub fn new(on_submit: impl Into<Action>) -> Self {
        Self {
            on_submit: on_submit.into().id(),
            submitting: false,
            submit_label: None,
            submitting_label: None,
            gap: None,
            children: Vec::new(),
        }
    }

    /// Shows progress on the submit button and disables it to block a second submit.
    #[must_use]
    pub fn submitting(mut self, submitting: bool) -> Self {
        self.submitting = submitting;
        self
    }

    /// Overrides the submit button label (defaults to `arena.locale.strings.submit`).
    #[must_use]
    pub fn submit_label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.submit_label = Some(label.into());
        self
    }

    /// Overrides the label shown while submitting (defaults to `arena.locale.strings.submitting`).
    #[must_use]
    pub fn submitting_label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.submitting_label = Some(label.into());
        self
    }

    /// Sets the vertical spacing between form children.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap);
        self
    }

    /// Appends one child node to the form.
    #[must_use]
    pub fn child(mut self, node: NodeId) -> Self {
        self.children.push(node);
        self
    }

    /// Appends multiple child nodes to the form.
    #[must_use]
    pub fn children(mut self, nodes: impl IntoIterator<Item = NodeId>) -> Self {
        self.children.extend(nodes);
        self
    }

    /// Builds the form container into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let gap = self.gap.unwrap_or(theme.space.md);
        let label = if self.submitting {
            self.submitting_label
                .unwrap_or_else(|| arena.locale.strings.submitting.clone())
        } else {
            self.submit_label
                .unwrap_or_else(|| arena.locale.strings.submit.clone())
        };

        let mut submit_btn = Button::new(label)
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Md)
            .disabled(self.submitting);
        if !self.submitting {
            submit_btn = submit_btn.on_click(Action::from_id(self.on_submit));
        }
        let submit_node = submit_btn.build(arena, theme);

        let footer = if self.submitting {
            div()
                .row()
                .items_center()
                .gap(theme.space.sm)
                .children([Spinner::new().size(16.0).build(arena, theme), submit_node])
                .build(arena)
        } else {
            submit_node
        };

        let mut all = self.children;
        all.push(footer);

        let root = div()
            .col()
            .w_full()
            .gap(gap)
            .accessible(Accessible::new(AccessRole::Group, "Form"))
            .children(all)
            .build(arena);

        if !self.submitting {
            arena.bind_focus_key(self.on_submit, NamedKey::Enter, self.on_submit);
        }
        root
    }
}
