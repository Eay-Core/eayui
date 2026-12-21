//! Interactive keyboard [`ShortcutInput`] hotkey recorder with keycap badges and conflict hints.

use std::borrow::Cow;

use eayui_core::{
    Action, ActionId, CursorStyle, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium,
    text_semibold,
};
use eayui_icons::{Icon, IconKind};

/// Formats a slice of keycap tokens (e.g. `["⌘", "Shift", "K"]`) as `"⌘ + Shift + K"`.
#[must_use]
pub fn format_shortcut_keys(keys: &[&str]) -> String {
    keys.join(" + ")
}

/// Optional style overrides for [`ShortcutInput`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ShortcutInputStyle {
    /// Override field background colour.
    pub bg: Option<Rgba>,
    /// Override resting border colour.
    pub border: Option<Rgba>,
    /// Override active recording border colour.
    pub recording_border: Option<Rgba>,
    /// Override keycap surface colour.
    pub keycap_bg: Option<Rgba>,
    /// Override corner radius.
    pub radius: Option<f32>,
}

/// Resolved colours and geometry for [`ShortcutInput`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedShortcutInputStyle {
    /// Field background.
    pub bg: Rgba,
    /// Resting border.
    pub border: Rgba,
    /// Active recording highlight border.
    pub recording_border: Rgba,
    /// Active recording tint fill.
    pub recording_bg: Rgba,
    /// Keycap badge fill.
    pub keycap_bg: Rgba,
    /// Primary text colour.
    pub text: Rgba,
    /// Muted text colour.
    pub text_muted: Rgba,
    /// Warning/conflict colour.
    pub conflict: Rgba,
    /// Corner radius.
    pub radius: f32,
}

/// Pure style resolution for [`ShortcutInput`] using [`EayTheme`] tokens.
#[must_use]
pub fn resolve_shortcut_input_style(
    theme: &EayTheme,
    overrides: ShortcutInputStyle,
) -> ResolvedShortcutInputStyle {
    let rec = overrides.recording_border.unwrap_or(theme.colors.accent);
    ResolvedShortcutInputStyle {
        bg: overrides.bg.unwrap_or(theme.colors.surface),
        border: overrides.border.unwrap_or(theme.colors.border),
        recording_border: rec,
        recording_bg: rec.with_alpha(0.10),
        keycap_bg: overrides.keycap_bg.unwrap_or(theme.colors.elevated),
        text: theme.colors.text,
        text_muted: theme.colors.text_muted,
        conflict: theme.colors.warning,
        radius: overrides.radius.unwrap_or(theme.radius.md),
    }
}

/// Interactive hotkey recorder and display field rendering bound keys as crisp GPU keycaps.
pub struct ShortcutInput<'a> {
    keys: &'a [&'a str],
    label: Option<Cow<'a, str>>,
    placeholder: Cow<'a, str>,
    hint: Option<Cow<'a, str>>,
    conflict: Option<Cow<'a, str>>,
    recording: bool,
    disabled: bool,
    width: f32,
    on_toggle_record: Option<ActionId>,
    on_clear: Option<ActionId>,
    on_reset: Option<ActionId>,
    style: ShortcutInputStyle,
}

impl<'a> ShortcutInput<'a> {
    /// Creates a [`ShortcutInput`] displaying the bound `keys`.
    #[must_use]
    pub fn new(keys: &'a [&'a str]) -> Self {
        Self {
            keys,
            label: None,
            placeholder: Cow::Borrowed("Click to record shortcut"),
            hint: None,
            conflict: None,
            recording: false,
            disabled: false,
            width: 340.0,
            on_toggle_record: None,
            on_clear: None,
            on_reset: None,
            style: ShortcutInputStyle::default(),
        }
    }

    /// Sets an optional heading label above the recorder field.
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets placeholder copy shown when no keys are bound.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets helper text rendered below the field when no conflict is active.
    #[must_use]
    pub fn hint(mut self, hint: impl Into<Cow<'a, str>>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Sets an optional conflict warning message (e.g. `"Already bound to Save"`).
    #[must_use]
    pub fn conflict(mut self, conflict: Option<impl Into<Cow<'a, str>>>) -> Self {
        self.conflict = conflict.map(Into::into);
        self
    }

    /// Switches the field into active key-capture recording mode.
    #[must_use]
    pub fn recording(mut self, recording: bool) -> Self {
        self.recording = recording;
        self
    }

    /// Disables recording and clear/reset actions.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the field width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(220.0);
        self
    }

    /// Action dispatched when clicking the field to start/stop recording.
    #[must_use]
    pub fn on_toggle_record(mut self, action: impl Into<Action>) -> Self {
        self.on_toggle_record = Some(action.into().id());
        self
    }

    /// Action dispatched when clicking the Clear (`×`) button.
    #[must_use]
    pub fn on_clear(mut self, action: impl Into<Action>) -> Self {
        self.on_clear = Some(action.into().id());
        self
    }

    /// Action dispatched when clicking the Reset default shortcut button.
    #[must_use]
    pub fn on_reset(mut self, action: impl Into<Action>) -> Self {
        self.on_reset = Some(action.into().id());
        self
    }

    /// Applies style overrides.
    #[must_use]
    pub fn style(mut self, style: ShortcutInputStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the shortcut recorder into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_shortcut_input_style(theme, self.style);
        let mut stack = Vec::new();

        if let Some(lbl) = &self.label {
            stack.push(text_medium(
                arena,
                lbl.as_ref(),
                s.text,
                theme.type_scale.small,
            ));
        }

        let leading = Icon::new(IconKind::Keyboard)
            .size(15.0)
            .color(if self.recording {
                s.recording_border
            } else {
                s.text_muted
            })
            .build(arena, theme);

        let mut center_kids = Vec::new();
        if self.recording {
            let dot = div()
                .w(7.0)
                .h(7.0)
                .rounded(3.5)
                .bg(s.recording_border)
                .build(arena);
            center_kids.push(dot);
            center_kids.push(text_medium(
                arena,
                "Press key combination… (Esc to cancel)",
                s.recording_border,
                theme.type_scale.caption,
            ));
        } else if self.keys.is_empty() {
            center_kids.push(text(
                arena,
                self.placeholder.as_ref(),
                s.text_muted,
                theme.type_scale.caption,
            ));
        } else {
            for (idx, key) in self.keys.iter().enumerate() {
                if idx > 0 {
                    center_kids.push(text(arena, "+", s.text_muted, theme.type_scale.caption));
                }
                center_kids.push(
                    div()
                        .row()
                        .items_center()
                        .justify_center()
                        .px(theme.space.xs + 2.0)
                        .py(2.0)
                        .rounded(theme.radius.sm)
                        .bg(s.keycap_bg)
                        .border(1.0, s.border)
                        .child(text_semibold(arena, *key, s.text, theme.type_scale.caption))
                        .build(arena),
                );
            }
        }

        let mut trigger = div()
            .row()
            .grow(1.0)
            .items_center()
            .gap(theme.space.xs)
            .children([
                leading,
                div()
                    .row()
                    .items_center()
                    .gap(5.0)
                    .children(center_kids)
                    .build(arena),
            ]);
        if !self.disabled {
            trigger = trigger.cursor(CursorStyle::Pointer);
            if let Some(act) = self.on_toggle_record {
                trigger = trigger.on_click(Action::from_id(act));
            }
        }
        trigger = trigger.accessible(
            eayui_core::Accessible::new(
                eayui_core::AccessRole::TextInput,
                self.label.as_deref().unwrap_or("Shortcut input"),
            )
            .value(format_shortcut_keys(self.keys))
            .disabled(self.disabled),
        );

        let mut trailing_kids = Vec::new();
        if !self.disabled
            && let Some(act) = self.on_reset
        {
            let icon = Icon::new(IconKind::RefreshCw)
                .size(12.0)
                .color(s.text_muted)
                .build(arena, theme);
            trailing_kids.push(
                div()
                    .row()
                    .w(24.0)
                    .h(24.0)
                    .items_center()
                    .justify_center()
                    .rounded(theme.radius.sm)
                    .hover_bg(s.keycap_bg)
                    .cursor(CursorStyle::Pointer)
                    .on_click(Action::from_id(act))
                    .accessible(eayui_core::Accessible::new(
                        eayui_core::AccessRole::Button,
                        "Reset shortcut",
                    ))
                    .child(icon)
                    .build(arena),
            );
        }
        if !self.disabled
            && !self.keys.is_empty()
            && let Some(act) = self.on_clear
        {
            trailing_kids.push(
                div()
                    .row()
                    .w(24.0)
                    .h(24.0)
                    .items_center()
                    .justify_center()
                    .rounded(theme.radius.sm)
                    .hover_bg(s.keycap_bg)
                    .cursor(CursorStyle::Pointer)
                    .on_click(Action::from_id(act))
                    .accessible(eayui_core::Accessible::new(
                        eayui_core::AccessRole::Button,
                        "Clear shortcut",
                    ))
                    .child(text_medium(
                        arena,
                        "×",
                        s.text_muted,
                        theme.type_scale.small,
                    ))
                    .build(arena),
            );
        }

        let mut field_kids = vec![trigger.build(arena)];
        if !trailing_kids.is_empty() {
            field_kids.push(
                div()
                    .row()
                    .items_center()
                    .gap(2.0)
                    .children(trailing_kids)
                    .build(arena),
            );
        }

        let border_col = if self.recording {
            s.recording_border
        } else if self.conflict.is_some() {
            s.conflict
        } else {
            s.border
        };

        let mut field = div()
            .row()
            .w(self.width)
            .min_h(38.0)
            .items_center()
            .justify_between()
            .gap(theme.space.xs)
            .px(theme.space.sm)
            .py(theme.space.xs)
            .rounded(s.radius)
            .bg(if self.recording { s.recording_bg } else { s.bg })
            .border(if self.recording { 1.5 } else { 1.0 }, border_col)
            .children(field_kids);
        if self.disabled {
            field = field.opacity(0.5);
        }
        stack.push(field.build(arena));

        if let Some(conflict) = &self.conflict {
            let warn = Icon::new(IconKind::AlertTriangle)
                .size(12.0)
                .color(s.conflict)
                .build(arena, theme);
            stack.push(
                div()
                    .row()
                    .items_center()
                    .gap(4.0)
                    .children([
                        warn,
                        text_medium(
                            arena,
                            conflict.as_ref(),
                            s.conflict,
                            theme.type_scale.caption,
                        ),
                    ])
                    .build(arena),
            );
        } else if let Some(hint) = &self.hint {
            stack.push(text(
                arena,
                hint.as_ref(),
                s.text_muted,
                theme.type_scale.caption,
            ));
        }

        div()
            .col()
            .gap(theme.space.xs)
            .accessible(
                eayui_core::Accessible::new(
                    eayui_core::AccessRole::TextInput,
                    self.label.as_deref().unwrap_or("Shortcut input"),
                )
                .disabled(self.disabled),
            )
            .children(stack)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_shortcut_input_style_and_format() {
        let theme = EayTheme::dark();
        let s = resolve_shortcut_input_style(&theme, ShortcutInputStyle::default());
        assert_eq!(s.recording_border, theme.colors.accent);
        assert_eq!(format_shortcut_keys(&["⌘", "Shift", "K"]), "⌘ + Shift + K");
    }

    #[test]
    fn shortcut_input_builds_recording_and_bound_states() {
        let theme = EayTheme::dark();
        let mut arena = UiArena::default();
        let bound = ShortcutInput::new(&["⌘", "K"])
            .label("Command Palette")
            .hint("Global shortcut")
            .on_toggle_record(Action::from_id(10))
            .on_clear(Action::from_id(11))
            .on_reset(Action::from_id(12))
            .build(&mut arena, &theme);
        let rec = ShortcutInput::new(&[])
            .recording(true)
            .conflict(Some("Already bound"))
            .build(&mut arena, &theme);
        assert_eq!(arena.nodes[bound].children.len(), 3);
        assert_eq!(arena.nodes[rec].children.len(), 2);
    }
}
