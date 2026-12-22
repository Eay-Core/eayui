//! [`DatePicker`] trigger button composed with a z-layered [`Calendar`] popover and optional presets.

use crate::forms_extended::calendar::{Calendar, CalendarDate, CalendarDirection, FirstDayOfWeek};
use crate::forms_extended::date_math::{format_date, format_date_short};
use crate::{BORDER_W, Icon, IconKind, SELECT_Z_INDEX};
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, UiArena, div, text, text_medium,
};
use std::borrow::Cow;

/// Quick-select preset item displayed inside a [`DatePicker`] popover.
#[derive(Debug, Clone)]
pub struct DatePreset<'a> {
    /// Display label (e.g. `"Today"`, `"Tomorrow"`, `"In 3 days"`).
    pub label: Cow<'a, str>,
    /// Action dispatched when clicked.
    pub action_id: ActionId,
    /// Highlights the preset as active.
    pub active: bool,
}

impl<'a> DatePreset<'a> {
    /// Creates a new [`DatePreset`].
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, action_id: impl Into<Action>) -> Self {
        Self {
            label: label.into(),
            action_id: action_id.into().id(),
            active: false,
        }
    }

    /// Marks this preset as currently active.
    #[must_use]
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}

/// Date picker trigger button paired with a z-layered [`Calendar`] popover,
/// supporting single dates, date ranges, presets, dropdown captions, and RTL layout.
#[derive(Debug, Clone)]
pub struct DatePicker<'a> {
    year: i32,
    month: u32,
    selected_day: Option<u32>,
    selected_range: Option<(u32, u32)>,
    today: Option<u32>,
    custom_label: Option<Cow<'a, str>>,
    placeholder: Cow<'a, str>,
    trigger_width: f32,
    direction: CalendarDirection,
    open: bool,
    presets: Vec<DatePreset<'a>>,
    on_toggle: Option<ActionId>,
    on_dismiss: Option<ActionId>,
    on_prev_month: Option<ActionId>,
    on_next_month: Option<ActionId>,
    on_prev_year: Option<ActionId>,
    on_next_year: Option<ActionId>,
    on_select_day_base: Option<ActionId>,
    min_date: Option<CalendarDate>,
    max_date: Option<CalendarDate>,
    disabled: Option<fn(CalendarDate) -> bool>,
    first_dow: Option<FirstDayOfWeek>,
    iso_weeks: bool,
    today_date: Option<CalendarDate>,
}

impl<'a> DatePicker<'a> {
    /// Creates a new [`DatePicker`] anchored on `(year, month)`.
    #[must_use]
    pub fn new(year: i32, month: u32) -> Self {
        Self {
            year,
            month: month.clamp(1, 12),
            selected_day: None,
            selected_range: None,
            today: None,
            custom_label: None,
            placeholder: Cow::Borrowed("Pick a date"),
            trigger_width: 248.0,
            direction: CalendarDirection::Ltr,
            open: false,
            presets: Vec::new(),
            on_toggle: None,
            on_dismiss: None,
            on_prev_month: None,
            on_next_month: None,
            on_prev_year: None,
            on_next_year: None,
            on_select_day_base: None,
            min_date: None,
            max_date: None,
            disabled: None,
            first_dow: None,
            iso_weeks: false,
            today_date: None,
        }
    }

    /// Sets the selected day (`1..=31`).
    #[must_use]
    pub fn selected_day(mut self, day: Option<u32>) -> Self {
        self.selected_day = day;
        self
    }

    /// Sets an inclusive `(start, end)` day range for range-picker mode.
    #[must_use]
    pub fn selected_range(mut self, range: Option<(u32, u32)>) -> Self {
        self.selected_range = range.map(|(a, b)| if a <= b { (a, b) } else { (b, a) });
        self
    }

    /// Outlines `day` as today's date inside the calendar.
    #[must_use]
    pub fn today(mut self, day: Option<u32>) -> Self {
        self.today = day;
        self
    }

    /// Highlights `date` as today while its month is shown; prefer over [`DatePicker::today`].
    #[must_use]
    pub fn today_date(mut self, date: Option<CalendarDate>) -> Self {
        self.today_date = date;
        self
    }

    /// Earliest selectable date; earlier days are disabled.
    #[must_use]
    pub fn min_date(mut self, date: Option<CalendarDate>) -> Self {
        self.min_date = date;
        self
    }

    /// Latest selectable date; later days are disabled.
    #[must_use]
    pub fn max_date(mut self, date: Option<CalendarDate>) -> Self {
        self.max_date = date;
        self
    }

    /// Disables every day for which `rule` returns `true` (e.g. weekends).
    #[must_use]
    pub fn disabled_when(mut self, rule: fn(CalendarDate) -> bool) -> Self {
        self.disabled = Some(rule);
        self
    }

    /// Sets the first column of the week grid; `None` keeps the locale default.
    #[must_use]
    pub fn first_day_of_week(mut self, first: Option<FirstDayOfWeek>) -> Self {
        self.first_dow = first;
        self
    }

    /// Numbers weeks by ISO 8601 instead of the US rule.
    #[must_use]
    pub fn iso_week_numbers(mut self, iso: bool) -> Self {
        self.iso_weeks = iso;
        self
    }

    /// Overrides the formatted trigger label (useful for cross-month ranges or custom formats).
    #[must_use]
    pub fn custom_label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.custom_label = Some(label.into());
        self
    }

    /// Sets placeholder text when no date is selected.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets the trigger button width in logical pixels (defaults to `248.0`).
    #[must_use]
    pub fn trigger_width(mut self, width: f32) -> Self {
        self.trigger_width = width.max(140.0);
        self
    }

    /// Sets `Ltr` or `Rtl` layout direction for both the trigger and calendar popover.
    #[must_use]
    pub fn direction(mut self, direction: CalendarDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Controls whether the calendar popover is open.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Adds quick-select preset buttons alongside the calendar popover.
    #[must_use]
    pub fn presets(mut self, presets: impl IntoIterator<Item = DatePreset<'a>>) -> Self {
        self.presets = presets.into_iter().collect();
        self
    }

    /// Attaches trigger toggle action.
    #[must_use]
    pub fn on_toggle(mut self, action: impl Into<Action>) -> Self {
        self.on_toggle = Some(action.into().id());
        self
    }

    /// Attaches scrim dismissal action.
    #[must_use]
    pub fn on_dismiss(mut self, action: impl Into<Action>) -> Self {
        self.on_dismiss = Some(action.into().id());
        self
    }

    /// Attaches month navigation actions.
    #[must_use]
    pub fn on_navigate(mut self, prev: impl Into<Action>, next: impl Into<Action>) -> Self {
        self.on_prev_month = Some(prev.into().id());
        self.on_next_month = Some(next.into().id());
        self
    }

    /// Enables interactive Month & Year dropdown caption controls (e.g. for Date of Birth).
    #[must_use]
    pub fn caption_dropdowns(
        mut self,
        prev_year: impl Into<Action>,
        next_year: impl Into<Action>,
    ) -> Self {
        self.on_prev_year = Some(prev_year.into().id());
        self.on_next_year = Some(next_year.into().id());
        self
    }

    /// Attaches base action ID for clicking day cells.
    #[must_use]
    pub fn on_select_day<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_select_day_base = Some(eayui_core::indexed(make));
        self
    }

    /// Emits the date picker trigger and optional calendar popover into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let is_rtl = self.direction == CalendarDirection::Rtl;

        let (label, is_empty) = if let Some(custom) = self.custom_label {
            (custom.into_owned(), false)
        } else if let Some((a, b)) = self.selected_range {
            (
                format!(
                    "{} - {}",
                    format_date_short(self.year, self.month, a),
                    format_date_short(self.year, self.month, b)
                ),
                false,
            )
        } else if let Some(d) = self.selected_day {
            (format_date(self.year, self.month, d), false)
        } else {
            (self.placeholder.into_owned(), true)
        };

        let cal_icon = Icon::new(IconKind::Calendar)
            .size(14.0)
            .color(if is_empty {
                c.text_muted
            } else {
                c.text_secondary
            })
            .build(arena, theme);
        let label_node = text_medium(
            arena,
            label.as_str(),
            if is_empty { c.text_muted } else { c.text },
            theme.type_scale.small,
        );
        let caret = Icon::new(if self.open {
            IconKind::ChevronUp
        } else {
            IconKind::ChevronDown
        })
        .size(12.0)
        .color(c.text_muted)
        .build(arena, theme);

        let left_group = if is_rtl {
            div()
                .row()
                .items_center()
                .gap(theme.space.sm)
                .children([label_node, cal_icon])
                .build(arena)
        } else {
            div()
                .row()
                .items_center()
                .gap(theme.space.sm)
                .children([cal_icon, label_node])
                .build(arena)
        };

        let trigger_children = if is_rtl {
            [caret, left_group]
        } else {
            [left_group, caret]
        };

        let mut trigger_b = div()
            .row()
            .w(self.trigger_width)
            .h(36.0)
            .px(12.0)
            .items_center()
            .justify_between()
            .bg(c.surface)
            .hover_bg(c.hover)
            .border(BORDER_W, if self.open { c.border_strong } else { c.border })
            .rounded(theme.radius.md)
            .children(trigger_children);
        if let Some(act) = self.on_toggle {
            trigger_b = trigger_b.on_click(Action::from_id(act)).accessible(
                Accessible::new(AccessRole::ComboBox, label.as_str()).expanded(self.open),
            );
        }
        let trigger = trigger_b.build(arena);

        let has_presets = !self.presets.is_empty();
        let anchor_key = crate::overlays::overlay_anchor_key(
            0x4441_5445_0000_0000,
            self.on_toggle.or(self.on_dismiss).unwrap_or(0),
        );
        let pop_opt = if self.open {
            let mut cal = Calendar::new(self.year, self.month)
                .selected_day(self.selected_day)
                .selected_range(self.selected_range)
                .today(self.today)
                .direction(self.direction)
                .min_date(self.min_date)
                .max_date(self.max_date)
                .first_day_of_week(self.first_dow)
                .iso_week_numbers(self.iso_weeks)
                .today_date(self.today_date);
            if let Some(rule) = self.disabled {
                cal = cal.disabled_when(rule);
            }
            if let (Some(p), Some(n)) = (self.on_prev_month, self.on_next_month) {
                cal = cal.on_navigate(Action::from_id(p), Action::from_id(n));
            }
            if let (Some(py), Some(ny)) = (self.on_prev_year, self.on_next_year) {
                cal = cal.caption_dropdowns(Action::from_id(py), Action::from_id(ny));
            }
            if let Some(base) = self.on_select_day_base {
                cal = cal.on_select_day_indexed(base);
            }
            let cal_node = cal.build(arena, theme);

            let pop_inner = if self.presets.is_empty() {
                cal_node
            } else {
                let mut preset_nodes = Vec::with_capacity(self.presets.len() + 1);
                preset_nodes.push(text(
                    arena,
                    "Presets",
                    c.text_muted,
                    theme.type_scale.caption,
                ));
                for p in self.presets {
                    let row = div()
                        .row()
                        .w(116.0)
                        .h(28.0)
                        .px(8.0)
                        .items_center()
                        .rounded(theme.radius.sm)
                        .bg(if p.active { c.accent } else { c.elevated })
                        .hover_bg(if p.active { c.accent } else { c.hover })
                        .on_click(Action::from_id(p.action_id))
                        .accessible(
                            Accessible::new(AccessRole::Button, p.label.as_ref())
                                .selected(p.active),
                        )
                        .child(text_medium(
                            arena,
                            p.label,
                            if p.active {
                                c.on_accent
                            } else {
                                c.text_secondary
                            },
                            theme.type_scale.caption,
                        ))
                        .build(arena);
                    preset_nodes.push(row);
                }
                let presets_col = div()
                    .col()
                    .gap(4.0)
                    .p(theme.space.sm)
                    .bg(c.surface)
                    .border(BORDER_W, c.border)
                    .rounded(theme.radius.lg)
                    .children(preset_nodes)
                    .build(arena);
                let row_kids = if is_rtl {
                    [cal_node, presets_col]
                } else {
                    [presets_col, cal_node]
                };
                div()
                    .row()
                    .items_start()
                    .gap(theme.space.sm)
                    .children(row_kids)
                    .build(arena)
            };

            let pop = div()
                .col()
                .box_shadow(theme.shadow.md)
                .blocks_pointer()
                .child(pop_inner)
                .build(arena);
            arena.set_focus_trap(pop);
            if let Some(dismiss) = self.on_dismiss.or(self.on_toggle) {
                arena.set_modal_dismiss(Action::from_id(dismiss));
            }
            Some(pop)
        } else {
            None
        };

        let est_w = if has_presets { 400.0 } else { 268.0 };
        let anchored = crate::overlays::wrap_anchored_overlay(
            arena,
            trigger,
            pop_opt,
            crate::overlays::AnchoredOverlay {
                anchor_key,
                placement: crate::overlays::AnchorPlacement::BottomStart,
                est_panel_size: (est_w, 290.0),
                gap: theme.space.xs,
                fallback_trigger_h: 36.0,
                z_index: SELECT_Z_INDEX,
                on_dismiss: if self.open {
                    self.on_dismiss.or(self.on_toggle)
                } else {
                    None
                },
            },
        );
        let mut root = div().col().child(anchored).accessible(
            eayui_core::Accessible::new(eayui_core::AccessRole::ComboBox, label)
                .expanded(self.open),
        );
        if is_rtl {
            root = root.items_end();
        }
        root.build(arena)
    }
}
