//! [`DateTimePicker`] — single editable field opening a [`Calendar`] and scrollable time list
//! side-by-side, with 12/24h, seconds, minute step, min/max bounds, range mode, and explicit
//! UTC offset (#222).

use crate::forms_extended::calendar::{Calendar, CalendarDate};
use crate::forms_extended::date_time_value::{DateTimeValue, format_clock, time_slots};
use crate::{BORDER_W, Icon, IconKind, SELECT_Z_INDEX};
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, UiArena, auto_toggle_action, div,
    text, text_medium,
};
use std::borrow::Cow;

/// Combined date and time picker: one editable field that opens a [`Calendar`] alongside a
/// scrollable list of time slots, using [`CalendarDate`] and the shared overlay helper (#222).
#[derive(Debug, Clone)]
pub struct DateTimePicker<'a> {
    year: i32,
    month: u32,
    value: Option<DateTimeValue>,
    value_range: Option<(DateTimeValue, DateTimeValue)>,
    range_mode: bool,
    min_datetime: Option<DateTimeValue>,
    max_datetime: Option<DateTimeValue>,
    minute_step: u32,
    use_24h: bool,
    show_seconds: bool,
    placeholder: Cow<'a, str>,
    trigger_width: f32,
    open: Option<bool>,
    field_id: Option<u64>,
    on_toggle: Option<ActionId>,
    on_dismiss: Option<ActionId>,
    on_prev_month: Option<ActionId>,
    on_next_month: Option<ActionId>,
    on_select_day_base: Option<ActionId>,
    on_select_time_base: Option<ActionId>,
}

impl<'a> DateTimePicker<'a> {
    /// Creates a [`DateTimePicker`] anchored on `(year, month)`.
    #[must_use]
    pub fn new(year: i32, month: u32) -> Self {
        Self {
            year,
            month: month.clamp(1, 12),
            value: None,
            value_range: None,
            range_mode: false,
            min_datetime: None,
            max_datetime: None,
            minute_step: 30,
            use_24h: true,
            show_seconds: false,
            placeholder: Cow::Borrowed("YYYY-MM-DD HH:MM Z"),
            trigger_width: 280.0,
            open: None,
            field_id: None,
            on_toggle: None,
            on_dismiss: None,
            on_prev_month: None,
            on_next_month: None,
            on_select_day_base: None,
            on_select_time_base: None,
        }
    }

    /// Sets the current [`DateTimeValue`] (carries an explicit `utc_offset_minutes`).
    #[must_use]
    pub const fn value(mut self, value: Option<DateTimeValue>) -> Self {
        self.value = value;
        self
    }

    /// Enables range mode (`start` to `end` date-time values).
    #[must_use]
    pub const fn range_mode(mut self, enabled: bool) -> Self {
        self.range_mode = enabled;
        self
    }

    /// Sets the active `(start, end)` [`DateTimeValue`] range (implies range formatting).
    #[must_use]
    pub const fn value_range(mut self, range: Option<(DateTimeValue, DateTimeValue)>) -> Self {
        self.value_range = range;
        self
    }

    /// Earliest selectable date-time; earlier dates and time slots are disabled.
    #[must_use]
    pub const fn min_datetime(mut self, min: Option<DateTimeValue>) -> Self {
        self.min_datetime = min;
        self
    }

    /// Latest selectable date-time; later dates and time slots are disabled.
    #[must_use]
    pub const fn max_datetime(mut self, max: Option<DateTimeValue>) -> Self {
        self.max_datetime = max;
        self
    }

    /// Step in minutes between entries in the time list (default `30`, clamped to `1..=60`).
    #[must_use]
    pub const fn minute_step(mut self, step: u32) -> Self {
        self.minute_step = step;
        self
    }

    /// Uses 24-hour clock when `true` (default) or 12-hour `AM`/`PM` when `false`.
    #[must_use]
    pub const fn use_24h(mut self, use_24h: bool) -> Self {
        self.use_24h = use_24h;
        self
    }

    /// Includes seconds (`:SS`) in the formatted field and time list labels.
    #[must_use]
    pub const fn show_seconds(mut self, show: bool) -> Self {
        self.show_seconds = show;
        self
    }

    /// Sets the placeholder text shown when empty.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets the width of the trigger field in logical pixels.
    #[must_use]
    pub const fn trigger_width(mut self, width: f32) -> Self {
        self.trigger_width = width;
        self
    }

    /// Controls whether the calendar + time-list popover is open. When omitted, clicking the
    /// toggle button manages open state in the arena automatically.
    #[must_use]
    pub const fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Sets a stable field id for the editable text input (so callers can read typed text
    /// via `eayui_core::auto_field_of`).
    #[must_use]
    pub const fn field_id(mut self, id: u64) -> Self {
        self.field_id = Some(id);
        self
    }

    /// Action dispatched when the calendar toggle button is clicked.
    #[must_use]
    pub fn on_toggle(mut self, action: impl Into<Action>) -> Self {
        self.on_toggle = Some(action.into().id());
        self
    }

    /// Action dispatched when clicking outside the open popover.
    #[must_use]
    pub fn on_dismiss(mut self, action: impl Into<Action>) -> Self {
        self.on_dismiss = Some(action.into().id());
        self
    }

    /// Month navigation callbacks for the embedded [`Calendar`].
    #[must_use]
    pub fn on_navigate(mut self, prev: impl Into<Action>, next: impl Into<Action>) -> Self {
        self.on_prev_month = Some(prev.into().id());
        self.on_next_month = Some(next.into().id());
        self
    }

    /// Day-click callback (`0..days_in_month`).
    #[must_use]
    pub fn on_select_day<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_select_day_base = Some(eayui_core::indexed(make));
        self
    }

    /// Time-slot click callback (`0..time_slots(minute_step).len()`).
    #[must_use]
    pub fn on_select_time<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_select_time_base = Some(eayui_core::indexed(make));
        self
    }

    /// Builds the editable field and z-layered calendar + time-list popover.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let open_key = crate::auto::key(arena, ("dtp_open", self.field_id, self.on_toggle));
        let is_open = match self.open {
            Some(v) => v,
            None => arena.auto_bool(open_key, false),
        };
        let toggle_act = self
            .on_toggle
            .unwrap_or_else(|| auto_toggle_action(open_key));
        let dismiss_act = self.on_dismiss.unwrap_or(toggle_act);

        let initial_text = if let Some((a, b)) = self.value_range {
            format!(
                "{} – {}",
                a.format(self.use_24h, self.show_seconds),
                b.format(self.use_24h, self.show_seconds),
            )
        } else if let Some(v) = self.value {
            v.format(self.use_24h, self.show_seconds)
        } else {
            String::new()
        };

        let field_seed = self
            .field_id
            .unwrap_or_else(|| crate::auto::key(arena, ("dtp_field", self.year, self.month)));
        let (typed_text, _focused) =
            arena.text_field(field_seed, &initial_text, Some(accept_dt_char));
        let field_focus_act = eayui_core::auto_field_action(field_seed);

        let is_empty = typed_text.is_empty();
        let display = if is_empty {
            self.placeholder.as_ref()
        } else {
            typed_text.as_str()
        };

        let input_box = div()
            .row()
            .grow(1.0)
            .h(34.0)
            .px(10.0)
            .items_center()
            .on_click(Action::from_id(field_focus_act))
            .accessible(
                Accessible::new(AccessRole::TextInput, "Date and time").value(typed_text.as_str()),
            )
            .child(text_medium(
                arena,
                display,
                if is_empty { c.text_muted } else { c.text },
                theme.type_scale.small,
            ))
            .build(arena);

        let toggle_btn = div()
            .row()
            .w(32.0)
            .h(34.0)
            .items_center()
            .justify_center()
            .hover_bg(c.hover)
            .rounded(theme.radius.sm)
            .on_click(Action::from_id(toggle_act))
            .accessible(
                Accessible::new(AccessRole::Button, "Open date and time picker").expanded(is_open),
            )
            .child(
                Icon::new(IconKind::Calendar)
                    .size(14.0)
                    .color(if is_open { c.accent } else { c.text_secondary })
                    .build(arena, theme),
            )
            .build(arena);

        let trigger = div()
            .row()
            .w(self.trigger_width)
            .h(36.0)
            .items_center()
            .bg(c.surface)
            .border(BORDER_W, if is_open { c.accent } else { c.border_strong })
            .rounded(theme.radius.md)
            .children([input_box, toggle_btn])
            .build(arena);

        let anchor_key = crate::overlays::overlay_anchor_key(0x4454_504B_0000_0000, toggle_act);
        let pop_opt = if is_open {
            let mut cal = Calendar::new(self.year, self.month)
                .min_date(self.min_datetime.map(|d| d.date))
                .max_date(self.max_datetime.map(|d| d.date));
            if let Some((a, b)) = self.value_range {
                cal = cal.selected_date_range(Some((a.date, b.date)));
            } else if let Some(v) = self.value {
                if self.range_mode {
                    cal = cal.range_start(Some(v.date));
                } else {
                    cal = cal.selected_date(Some(v.date));
                }
            }
            if let (Some(p), Some(n)) = (self.on_prev_month, self.on_next_month) {
                cal = cal.on_navigate(Action::from_id(p), Action::from_id(n));
            }
            if let Some(base) = self.on_select_day_base {
                cal = cal.on_select_day_indexed(base);
            }
            let cal_node = cal.build(arena, theme);

            let active_date = self
                .value
                .map(|v| v.date)
                .unwrap_or_else(|| CalendarDate::new(self.year, self.month, 1));
            let slots = time_slots(self.minute_step);
            let slot_nodes: Vec<NodeId> = slots
                .iter()
                .enumerate()
                .map(|(idx, &(h, m))| {
                    let candidate = DateTimeValue::new(active_date, h, m);
                    let disabled = self.min_datetime.is_some_and(|lo| candidate < lo)
                        || self.max_datetime.is_some_and(|hi| candidate > hi);
                    let selected = self.value.is_some_and(|v| v.hour == h && v.minute == m);
                    let lbl = format_clock(h, m, 0, self.use_24h, self.show_seconds);
                    let mut item = div()
                        .row()
                        .w_full()
                        .h(26.0)
                        .px(8.0)
                        .items_center()
                        .rounded(theme.radius.sm)
                        .bg(if selected {
                            c.accent.with_alpha(0.16)
                        } else {
                            c.surface
                        })
                        .accessible(
                            Accessible::new(AccessRole::MenuItem, lbl.as_str())
                                .selected(selected)
                                .disabled(disabled),
                        )
                        .child(text_medium(
                            arena,
                            lbl,
                            if disabled {
                                c.text_muted.with_alpha(0.5)
                            } else if selected {
                                c.accent
                            } else {
                                c.text
                            },
                            theme.type_scale.caption,
                        ));
                    if !disabled {
                        item = item.hover_bg(c.hover);
                        if let Some(base) = self.on_select_time_base {
                            item = item.on_click(Action::from_id(base + idx as u64));
                        }
                    }
                    item.build(arena)
                })
                .collect();

            let time_col = div()
                .col()
                .w(116.0)
                .max_h(260.0)
                .scroll_y(open_key)
                .gap(2.0)
                .p(4.0)
                .bg(c.surface)
                .border(BORDER_W, c.border)
                .rounded(theme.radius.md)
                .accessible(Accessible::new(AccessRole::List, "Time slots"))
                .child(text(arena, "Time", c.text_muted, theme.type_scale.caption))
                .children(slot_nodes)
                .build(arena);

            Some(
                div()
                    .row()
                    .gap(theme.space.sm)
                    .p(theme.space.sm)
                    .bg(c.surface)
                    .border(BORDER_W, c.border_strong)
                    .rounded(theme.radius.lg)
                    .box_shadow(theme.shadow.md)
                    .blocks_pointer()
                    .children([cal_node, time_col])
                    .build(arena),
            )
        } else {
            None
        };

        crate::overlays::wrap_anchored_overlay(
            arena,
            trigger,
            pop_opt,
            crate::overlays::AnchoredOverlay {
                anchor_key,
                placement: crate::overlays::AnchorPlacement::BottomStart,
                est_panel_size: (400.0, 290.0),
                gap: theme.space.xs,
                fallback_trigger_h: 36.0,
                z_index: SELECT_Z_INDEX,
                on_dismiss: is_open.then_some(dismiss_act),
            },
        )
    }
}

fn accept_dt_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || matches!(ch, '-' | ':' | ' ' | '+' | '/' | '–')
}
