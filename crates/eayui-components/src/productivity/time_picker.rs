//! Standalone [`TimePicker`] (hour / minute, optional 12-hour clock).

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div, text_medium,
    text_mono,
};

use crate::{BORDER_W, Icon, IconKind};

/// Style overrides for [`TimePicker`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TimePickerStyle {
    /// Override field background.
    pub bg: Option<Rgba>,
    /// Override digit colour.
    pub fg: Option<Rgba>,
}

/// Resolved colours for [`TimePicker`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedTimePickerStyle {
    /// Field background.
    pub bg: Rgba,
    /// Digit colour.
    pub fg: Rgba,
}

/// Resolves [`TimePicker`] colours.
#[must_use]
pub fn resolve_time_picker_style(
    theme: &EayTheme,
    overrides: TimePickerStyle,
) -> ResolvedTimePickerStyle {
    ResolvedTimePickerStyle {
        bg: overrides.bg.unwrap_or(theme.colors.elevated),
        fg: overrides.fg.unwrap_or(theme.colors.text),
    }
}

/// Steps `value` by `delta` inside `0..modulo` (wraps).
#[must_use]
pub fn step_clock(value: u8, delta: i8, modulo: u8) -> u8 {
    let m = i32::from(modulo.max(1));
    let v = i32::from(value) % m;
    let d = i32::from(delta).rem_euclid(m);
    ((v + d) % m) as u8
}

/// Formats `hour` (`0..24`) and `minute` (`0..60`). `h12` uses AM/PM.
#[must_use]
pub fn format_time(hour: u8, minute: u8, h12: bool) -> String {
    let minute = minute % 60;
    if h12 {
        let h = hour % 24;
        let suffix = if h < 12 { "AM" } else { "PM" };
        let h12v = match h % 12 {
            0 => 12,
            n => n,
        };
        format!("{h12v}:{minute:02} {suffix}")
    } else {
        format!("{:02}:{minute:02}", hour % 24)
    }
}

/// Hour/minute stepper. The app owns the clock and applies [`step_clock`] on the actions.
#[derive(Debug, Clone)]
pub struct TimePicker {
    field: crate::field_state::FieldState,
    hour: u8,
    minute: u8,
    h12: bool,
    on_hour_up: Option<ActionId>,
    on_hour_down: Option<ActionId>,
    on_minute_up: Option<ActionId>,
    on_minute_down: Option<ActionId>,
    on_toggle_period: Option<ActionId>,
    style: TimePickerStyle,
}

impl TimePicker {
    /// Creates a picker at `hour`:`minute` (24-hour storage even in 12-hour mode).
    #[must_use]
    pub fn new(hour: u8, minute: u8) -> Self {
        Self {
            field: crate::field_state::FieldState::default(),
            hour,
            minute,
            h12: false,
            on_hour_up: None,
            on_hour_down: None,
            on_minute_up: None,
            on_minute_down: None,
            on_toggle_period: None,
            style: TimePickerStyle::default(),
        }
    }

    /// Shows a 12-hour readout and an AM/PM toggle.
    #[must_use]
    pub fn hour_12(mut self, enabled: bool) -> Self {
        self.h12 = enabled;
        self
    }

    /// Actions for the hour steppers.
    #[must_use]
    pub fn on_hour(mut self, down: impl Into<Action>, up: impl Into<Action>) -> Self {
        self.on_hour_down = Some(down.into().id());
        self.on_hour_up = Some(up.into().id());
        self
    }

    /// Actions for the minute steppers.
    #[must_use]
    pub fn on_minute(mut self, down: impl Into<Action>, up: impl Into<Action>) -> Self {
        self.on_minute_down = Some(down.into().id());
        self.on_minute_up = Some(up.into().id());
        self
    }

    /// Action that flips AM/PM (add 12 hours in app state).
    #[must_use]
    pub fn on_toggle_period(mut self, action: impl Into<Action>) -> Self {
        self.on_toggle_period = Some(action.into().id());
        self
    }

    /// Applies colour overrides.
    #[must_use]
    pub fn style(mut self, style: TimePickerStyle) -> Self {
        self.style = style;
        self
    }

    /// Disables the field: dimmed, with no clicks, drags, hover, or Tab focus.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.field.disabled = disabled;
        self
    }

    /// Marks the field invalid: `danger` border, and the hint turns `danger`.
    #[must_use]
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.field.invalid = invalid;
        self
    }

    /// Helper or error text shown under the field.
    #[must_use]
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.field.hint = Some(hint.into());
        self
    }

    /// Builds the field into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let field = self.field.clone();
        let root = self.build_inner(arena, theme);
        field.finish(arena, theme, root)
    }

    /// Emits the picker.
    fn build_inner(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_time_picker_style(theme, self.style);
        let label = format_time(self.hour, self.minute, self.h12);
        let readout = div()
            .row()
            .items_center()
            .justify_center()
            .px(theme.space.md)
            .h(36.0)
            .bg(s.bg)
            .border(
                BORDER_W,
                self.field.border(theme, false, theme.colors.border),
            )
            .rounded(theme.radius.sm)
            .child(text_mono(arena, label, s.fg, theme.type_scale.body))
            .build(arena);

        let mut kids = vec![
            pair(
                arena,
                theme,
                self.on_hour_down,
                self.on_hour_up,
                "Decrease hour",
                "Increase hour",
            ),
            readout,
            pair(
                arena,
                theme,
                self.on_minute_down,
                self.on_minute_up,
                "Decrease minute",
                "Increase minute",
            ),
        ];
        if self.h12 {
            let period_str = if self.hour % 24 < 12 { "AM" } else { "PM" };
            let mut period = div()
                .row()
                .items_center()
                .justify_center()
                .h(36.0)
                .px(theme.space.sm)
                .bg(theme.colors.surface)
                .border(BORDER_W, theme.colors.border)
                .rounded(theme.radius.sm)
                .accessible(Accessible::new(
                    AccessRole::Button,
                    format!("Toggle AM/PM ({period_str})"),
                ))
                .child(text_medium(
                    arena,
                    period_str,
                    theme.colors.text,
                    theme.type_scale.small,
                ));
            if let Some(act) = self.on_toggle_period {
                period = period.on_click(Action::from_id(act));
            }
            kids.push(period.build(arena));
        }

        div()
            .row()
            .items_center()
            .gap(theme.space.sm)
            .children(kids)
            .build(arena)
    }
}

fn pair(
    arena: &mut UiArena,
    theme: &EayTheme,
    down: Option<ActionId>,
    up: Option<ActionId>,
    down_label: &str,
    up_label: &str,
) -> NodeId {
    let c = &theme.colors;
    let mut btn = |icon: IconKind, label: &str, act: Option<ActionId>| {
        let mut n = div()
            .row()
            .w(24.0)
            .h(16.0)
            .items_center()
            .justify_center()
            .accessible(Accessible::new(AccessRole::Button, label).disabled(act.is_none()))
            .child(
                Icon::new(icon)
                    .size(10.0)
                    .color(c.text_muted)
                    .build(arena, theme),
            );
        if let Some(a) = act {
            n = n.on_click(Action::from_id(a));
        }
        n.build(arena)
    };
    div()
        .col()
        .children([
            btn(IconKind::ChevronUp, up_label, up),
            btn(IconKind::ChevronDown, down_label, down),
        ])
        .build(arena)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_should_wrap_and_format_12h() {
        assert_eq!(step_clock(23, 1, 24), 0);
        assert_eq!(step_clock(0, -1, 60), 59);
        assert_eq!(format_time(0, 5, true), "12:05 AM");
        assert_eq!(format_time(15, 5, true), "3:05 PM");
        let t = EayTheme::dark();
        let s = resolve_time_picker_style(&t, TimePickerStyle::default());
        assert_eq!(s.bg, t.colors.elevated);
    }
}
