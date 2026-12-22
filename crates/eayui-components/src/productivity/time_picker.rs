//! Standalone [`TimePicker`] (hour / minute, optional 12-hour clock, minute step, and typing).

use std::borrow::Cow;
use std::hash::{DefaultHasher, Hash, Hasher};

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, Rgba, SpinBinding, UiArena, div,
    text_medium, text_mono,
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

/// Snaps `minute` (`0..60`) to the nearest multiple of `step` (`1..=60`), clamped to `< 60`.
#[must_use]
pub fn snap_minute(minute: u8, step: u8) -> u8 {
    let step = u16::from(step.clamp(1, 60));
    let m = u16::from(minute.min(59));
    let snapped = ((m + step / 2) / step) * step;
    if snapped >= 60 {
        (60 - step).min(59) as u8
    } else {
        snapped as u8
    }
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

/// Parses a typed time string (`"14:30"`, `"9:05"`, `"2:30 PM"`, `"1430"`) into `(hour, minute)`
/// in 24-hour storage (`0..24`, `0..60`).
#[must_use]
pub fn parse_time(text: &str, h12: bool) -> Option<(u8, u8)> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    let upper = trimmed.to_ascii_uppercase();
    let (core, am_pm) = if let Some(s) = upper.strip_suffix("AM") {
        (s.trim(), Some(false))
    } else if let Some(s) = upper.strip_suffix("PM") {
        (s.trim(), Some(true))
    } else {
        (upper.as_str(), None)
    };

    let (raw_h, raw_m): (u8, u8) = if let Some((h_s, m_s)) = core.split_once(':') {
        let h = h_s.trim().parse::<u8>().ok()?;
        let m = m_s.trim().parse::<u8>().ok()?;
        (h, m)
    } else if core.chars().all(|c| c.is_ascii_digit()) && (3..=4).contains(&core.len()) {
        let split = core.len() - 2;
        let h = core[..split].parse::<u8>().ok()?;
        let m = core[split..].parse::<u8>().ok()?;
        (h, m)
    } else {
        return None;
    };

    if raw_m >= 60 {
        return None;
    }

    let hour = if let Some(is_pm) = am_pm {
        if raw_h == 0 || raw_h > 12 {
            return None;
        }
        match (raw_h, is_pm) {
            (12, false) => 0,
            (12, true) => 12,
            (h, false) => h,
            (h, true) => h + 12,
        }
    } else if h12 && raw_h == 0 {
        0
    } else {
        if raw_h >= 24 {
            return None;
        }
        raw_h
    };
    Some((hour, raw_m))
}

fn accept_time_char(ch: char) -> bool {
    ch.is_ascii_digit() || matches!(ch, ':' | ' ' | 'a' | 'A' | 'p' | 'P' | 'm' | 'M')
}

/// Hour/minute stepper with optional 12-hour clock, minute step, and direct typing.
/// Works uncontrolled out of the box when no actions are supplied.
#[derive(Debug, Clone)]
pub struct TimePicker {
    field: crate::field_state::FieldState,
    hour: u8,
    minute: u8,
    minute_step: u8,
    h12: bool,
    label: Option<Cow<'static, str>>,
    field_id: Option<u64>,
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
            hour: hour % 24,
            minute: minute % 60,
            minute_step: 1,
            h12: false,
            label: None,
            field_id: None,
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

    /// Sets the minute step increment (clamped to `1..=60`, default `1`, e.g. `5` or `15`).
    #[must_use]
    pub fn minute_step(mut self, step: u8) -> Self {
        self.minute_step = step.clamp(1, 60);
        self
    }

    /// Sets the accessible label (defaults to `"Time picker"`).
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'static, str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Binds a controlled built-in text field (`UiArena::text_field`) so typed edits reach
    /// `EayApp::on_field_change(id, text)` and Enter reaches `EayApp::on_field_submit(id, text)`.
    #[must_use]
    pub const fn field_id(mut self, id: u64) -> Self {
        self.field_id = Some(id);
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
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let mut auto_keys: Option<(u64, u64)> = None;
        if !self.field.disabled
            && crate::auto::is_auto(self.on_hour_down)
            && crate::auto::is_auto(self.on_hour_up)
            && crate::auto::is_auto(self.on_minute_down)
            && crate::auto::is_auto(self.on_minute_up)
        {
            let seed = (
                "time-picker",
                self.label.as_deref(),
                self.h12,
                self.minute_step,
            );
            let mut h = i64::from(self.hour % 24);
            let mut m = i64::from(snap_minute(self.minute % 60, self.minute_step));
            let hk = crate::auto::int(arena, &mut h, 0, 23, (seed, "h"));
            let mk = crate::auto::int(arena, &mut m, 0, 59, (seed, "m"));
            self.hour = h.clamp(0, 23) as u8;
            self.minute = m.clamp(0, 59) as u8;
            self.on_hour_down = Some(crate::auto::step(hk, -1));
            self.on_hour_up = Some(crate::auto::step(hk, 1));
            self.on_minute_down = Some(crate::auto::step(mk, -i64::from(self.minute_step)));
            self.on_minute_up = Some(crate::auto::step(mk, i64::from(self.minute_step)));
            if self.h12 && crate::auto::is_auto(self.on_toggle_period) {
                let delta = if self.hour < 12 { 12 } else { -12 };
                self.on_toggle_period = Some(crate::auto::step(hk, delta));
            }
            auto_keys = Some((hk, mk));
        }

        let mut display_text = format_time(self.hour, self.minute, self.h12);
        let mut bound_field_key: Option<u64> = None;
        let mut field_action: Option<ActionId> = None;
        let mut is_focused = false;

        if !self.field.disabled {
            if let Some(id) = self.field_id {
                let key =
                    eayui_core::auto_field_of(eayui_core::auto_field_action(id)).unwrap_or(id);
                let (txt, focused) = arena.text_field(id, &display_text, Some(accept_time_char));
                display_text = txt;
                is_focused = focused;
                bound_field_key = Some(key);
                field_action = Some(eayui_core::auto_field_action(key));
            } else if let Some((hk, mk)) = auto_keys {
                let mut hasher = DefaultHasher::new();
                (
                    "time-picker-text",
                    self.label.as_deref(),
                    self.h12,
                    self.minute_step,
                )
                    .hash(&mut hasher);
                let field_key = arena.auto_field_key(hasher.finish());
                let focus_flag = crate::auto::key(arena, ("time-picker-focus", field_key));
                let last_packed = crate::auto::key(arena, ("time-picker-last", field_key));

                let was_focused = arena.peek_auto_f32(focus_flag).unwrap_or(0.0) > 0.5;
                let focused = arena.is_auto_field_focused(field_key);
                let submitted = arena.take_auto_field_submitted(field_key);
                let just_blurred = was_focused && !focused;
                let (raw_text, _) =
                    arena.auto_field(field_key, &display_text, Some(accept_time_char));
                let packed_now = f32::from(u16::from(self.hour) * 60 + u16::from(self.minute));
                let prev_packed = arena.peek_auto_f32(last_packed);

                if submitted || just_blurred {
                    if let Some((ph, pm)) = parse_time(&raw_text, self.h12) {
                        let snapped_m = snap_minute(pm, self.minute_step);
                        self.hour = ph;
                        self.minute = snapped_m;
                        arena.set_auto_int(hk, i64::from(ph));
                        arena.set_auto_int(mk, i64::from(snapped_m));
                    }
                    display_text = format_time(self.hour, self.minute, self.h12);
                    arena.set_auto_field_text(field_key, &display_text);
                } else if !focused || prev_packed.is_some_and(|p| (p - packed_now).abs() > 0.5) {
                    arena.set_auto_field_text(field_key, &display_text);
                } else {
                    display_text = raw_text;
                }

                let new_packed = f32::from(u16::from(self.hour) * 60 + u16::from(self.minute));
                arena.set_auto_f32(focus_flag, if focused { 1.0 } else { 0.0 });
                arena.set_auto_f32(last_packed, new_packed);
                is_focused = focused;
                bound_field_key = Some(field_key);
                field_action = Some(eayui_core::auto_field_action(field_key));
            }
        }

        if !self.field.disabled {
            for act in [
                self.on_hour_down,
                self.on_hour_up,
                self.on_minute_down,
                self.on_minute_up,
            ]
            .into_iter()
            .flatten()
            {
                arena.bind_repeat(act);
            }
            if let (Some(md), Some(mu)) = (self.on_minute_down, self.on_minute_up) {
                let binding = SpinBinding {
                    decrement: md,
                    increment: mu,
                    page_decrement: self.on_hour_down,
                    page_increment: self.on_hour_up,
                    page_steps: 1,
                };
                if let Some(act) = field_action {
                    arena.bind_spin_page(act, binding);
                }
                arena.bind_spin_page(mu, binding);
            }
        }

        let field = self.field.clone();
        let root = self.build_inner(
            arena,
            theme,
            display_text,
            bound_field_key,
            field_action,
            is_focused,
        );
        field.finish(arena, theme, root)
    }

    /// Emits the picker.
    fn build_inner(
        self,
        arena: &mut UiArena,
        theme: &EayTheme,
        display_text: String,
        bound_field_key: Option<u64>,
        field_action: Option<ActionId>,
        is_focused: bool,
    ) -> NodeId {
        let s = resolve_time_picker_style(theme, self.style);
        let value_a11y = display_text.clone();
        let txt_node = text_mono(arena, display_text, s.fg, theme.type_scale.body);
        if let Some(key) = bound_field_key {
            arena.bind_auto_field_text(
                key,
                txt_node,
                theme.colors.accent,
                theme.colors.accent.with_alpha(0.28),
            );
        }
        let a11y_label = self.label.as_deref().unwrap_or("Time picker").to_owned();
        let mut readout_b = div()
            .row()
            .items_center()
            .justify_center()
            .px(theme.space.md)
            .h(36.0)
            .bg(s.bg)
            .border(
                BORDER_W,
                self.field.border(theme, is_focused, theme.colors.border),
            )
            .rounded(theme.radius.sm)
            .accessible(
                Accessible::new(AccessRole::SpinButton, a11y_label)
                    .value(value_a11y)
                    .disabled(self.field.disabled)
                    .invalid(self.field.invalid),
            )
            .child(txt_node);
        if let Some(act) = field_action {
            readout_b = readout_b.on_click(Action::from_id(act));
        }
        let readout = readout_b.build(arena);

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
            .h(24.0)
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
        assert_eq!(parse_time("14:30", false), Some((14, 30)));
        assert_eq!(parse_time("2:30 PM", true), Some((14, 30)));
        assert_eq!(parse_time("12:00 AM", true), Some((0, 0)));
        assert_eq!(parse_time("0930", false), Some((9, 30)));
        assert_eq!(snap_minute(17, 15), 15);
        assert_eq!(snap_minute(23, 15), 30);
        let t = EayTheme::dark();
        let s = resolve_time_picker_style(&t, TimePickerStyle::default());
        assert_eq!(s.bg, t.colors.elevated);
    }
}
