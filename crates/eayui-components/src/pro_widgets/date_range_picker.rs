//! `DateRangePicker` (dual-end date range selector with quick presets, built on [`Calendar`]).

use crate::forms_extended::{
    Calendar, CalendarDate, FirstDayOfWeek, format_calendar_date_range, month_short, next_month,
};
use crate::icons::{Icon, IconKind};
use crate::{Button, ButtonSize, ButtonVariant, Separator};
use eayui_core::{Action, ActionId, EayTheme, NodeId, UiArena, div, text_medium, text_semibold};

/// Quick preset option displayed beside a [`DateRangePicker`].
#[derive(Debug, Clone, Copy)]
pub struct DateRangePreset<'a> {
    /// Human-readable preset label (e.g. `"Last 7 days"`).
    pub label: &'a str,
    /// Action dispatched when the preset is clicked.
    pub action: ActionId,
}

impl<'a> DateRangePreset<'a> {
    /// Creates a new [`DateRangePreset`].
    #[must_use]
    pub fn new(label: &'a str, action: impl Into<Action>) -> Self {
        let action = action.into().id();
        Self { label, action }
    }
}

/// Formats a start/end day pair inside a calendar month into a human-readable range string.
#[must_use]
pub fn format_date_range(year: i32, month: u32, start: Option<u32>, end: Option<u32>) -> String {
    let mon = month_short(month);
    match (start, end) {
        (Some(s), Some(e)) => {
            let (lo, hi) = if s <= e { (s, e) } else { (e, s) };
            let nights = hi - lo + 1;
            format!("{mon} {lo:02} – {mon} {hi:02}, {year} ({nights}d)")
        }
        (Some(s), None) => format!("{mon} {s:02}, {year} – Select end date"),
        _ => "Select date range".to_string(),
    }
}

/// Interactive dual-end calendar range picker built on [`Calendar`], with quick presets,
/// cross-month ranges, optional two-month view, hover preview, and calendar rules (#212).
#[derive(Debug, Clone)]
pub struct DateRangePicker<'a> {
    year: i32,
    month: u32,
    start_day: Option<u32>,
    end_day: Option<u32>,
    start_date: Option<CalendarDate>,
    end_date: Option<CalendarDate>,
    hover_date: Option<CalendarDate>,
    two_months: bool,
    presets: Vec<DateRangePreset<'a>>,
    on_day_base: ActionId,
    on_second_month_day_base: Option<ActionId>,
    on_prev_month: ActionId,
    on_next_month: ActionId,
    on_clear: Option<ActionId>,
    min_date: Option<CalendarDate>,
    max_date: Option<CalendarDate>,
    disabled: Option<fn(CalendarDate) -> bool>,
    first_dow: Option<FirstDayOfWeek>,
    iso_weeks: bool,
    today_date: Option<CalendarDate>,
    on_select_month_base: Option<ActionId>,
    on_select_year_base: Option<ActionId>,
    year_range: Option<(i32, i32)>,
}

impl<'a> DateRangePicker<'a> {
    /// Creates a new [`DateRangePicker`] for `year`/`month`.
    #[must_use]
    pub fn new<M: eayui_core::Message>(
        year: i32,
        month: u32,
        on_day: impl Fn(usize) -> M + 'static,
        on_prev_month: impl Into<Action>,
        on_next_month: impl Into<Action>,
    ) -> Self {
        Self {
            year,
            month: month.clamp(1, 12),
            start_day: None,
            end_day: None,
            start_date: None,
            end_date: None,
            hover_date: None,
            two_months: false,
            presets: Vec::new(),
            on_day_base: eayui_core::indexed(on_day),
            on_second_month_day_base: None,
            on_prev_month: on_prev_month.into().id(),
            on_next_month: on_next_month.into().id(),
            on_clear: None,
            min_date: None,
            max_date: None,
            disabled: None,
            first_dow: None,
            iso_weeks: false,
            today_date: None,
            on_select_month_base: None,
            on_select_year_base: None,
            year_range: None,
        }
    }

    /// Sets the active `(start_day, end_day)` selection within the displayed month.
    ///
    /// Prefer [`DateRangePicker::date_range`] for ranges that can span months.
    #[must_use]
    pub const fn range(mut self, start_day: Option<u32>, end_day: Option<u32>) -> Self {
        self.start_day = start_day;
        self.end_day = end_day;
        self
    }

    /// Sets the active `(start, end)` [`CalendarDate`] selection (may span months or years).
    #[must_use]
    pub const fn date_range(
        mut self,
        start: Option<CalendarDate>,
        end: Option<CalendarDate>,
    ) -> Self {
        self.start_date = start;
        self.end_date = end;
        self
    }

    /// Explicitly sets the hovered [`CalendarDate`] for range preview.
    #[must_use]
    pub const fn hover_date(mut self, date: Option<CalendarDate>) -> Self {
        self.hover_date = date;
        self
    }

    /// Shows two consecutive months side-by-side (#212).
    #[must_use]
    pub const fn two_months(mut self, two: bool) -> Self {
        self.two_months = two;
        self
    }

    /// Day-click callback for the second month in `two_months(true)` mode (`0..days`).
    #[must_use]
    pub fn on_second_month_day<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_second_month_day_base = Some(eayui_core::indexed(make));
        self
    }

    /// Earliest selectable date; earlier days are disabled.
    #[must_use]
    pub const fn min_date(mut self, date: Option<CalendarDate>) -> Self {
        self.min_date = date;
        self
    }

    /// Latest selectable date; later days are disabled.
    #[must_use]
    pub const fn max_date(mut self, date: Option<CalendarDate>) -> Self {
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
    pub const fn first_day_of_week(mut self, first: Option<FirstDayOfWeek>) -> Self {
        self.first_dow = first;
        self
    }

    /// Numbers weeks by ISO 8601 instead of the US rule.
    #[must_use]
    pub const fn iso_week_numbers(mut self, iso: bool) -> Self {
        self.iso_weeks = iso;
        self
    }

    /// Highlights `date` as today while its month is shown.
    #[must_use]
    pub const fn today_date(mut self, date: Option<CalendarDate>) -> Self {
        self.today_date = date;
        self
    }

    /// Wires a real 12-month dropdown list on the calendar caption.
    #[must_use]
    pub fn on_select_month<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_select_month_base = Some(eayui_core::indexed(make));
        self
    }

    /// Wires a real year dropdown list on the calendar caption.
    #[must_use]
    pub fn on_select_year<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_select_year_base = Some(eayui_core::indexed(make));
        self
    }

    /// Sets the inclusive `(start_year, end_year)` shown in the year dropdown list.
    #[must_use]
    pub const fn year_range(mut self, start_year: i32, end_year: i32) -> Self {
        self.year_range = Some((start_year, end_year));
        self
    }

    /// Attaches quick preset buttons (e.g. `"Last 7d"`, `"Sprint 14d"`).
    #[must_use]
    pub fn presets(mut self, presets: impl IntoIterator<Item = DateRangePreset<'a>>) -> Self {
        self.presets = presets.into_iter().collect();
        self
    }

    /// Attaches a Clear button action in the range header.
    #[must_use]
    pub fn on_clear(mut self, action: impl Into<Action>) -> Self {
        self.on_clear = Some(action.into().id());
        self
    }

    /// Builds the interactive GPU date range picker tree on top of [`Calendar`].
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let uses_dates = self.start_date.is_some() || self.end_date.is_some();
        let summary_text = if uses_dates {
            format_calendar_date_range(self.start_date, self.end_date)
        } else {
            format_date_range(self.year, self.month, self.start_day, self.end_day)
        };

        let mut summary_kids = vec![
            Icon::new(IconKind::Calendar)
                .size(14.0)
                .color(c.accent)
                .build(arena, theme),
            div()
                .grow(1.0)
                .child(text_medium(
                    arena,
                    summary_text,
                    c.text,
                    theme.type_scale.small,
                ))
                .build(arena),
        ];
        if let Some(clear_act) = self.on_clear {
            summary_kids.push(
                Button::new("Clear")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .on_click(Action::from_id(clear_act))
                    .build(arena, theme),
            );
        }
        let summary_bar = div()
            .row()
            .w_full()
            .items_center()
            .gap(8.0)
            .px(12.0)
            .py(8.0)
            .bg(c.elevated)
            .border(1.0, c.border)
            .rounded(theme.radius.md)
            .children(summary_kids)
            .build(arena);

        let (ny, nm) = next_month(self.year, self.month);
        let hovered = self.hover_date.or_else(|| {
            let act = arena.hovered_action?;
            if let Some(off) = act.checked_sub(self.on_day_base)
                && off < 31
            {
                return Some(CalendarDate::new(self.year, self.month, off as u32 + 1));
            }
            if self.two_months
                && let Some(base2) = self.on_second_month_day_base
                && let Some(off) = act.checked_sub(base2)
                && off < 31
            {
                return Some(CalendarDate::new(ny, nm, off as u32 + 1));
            }
            None
        });

        let (date_range, range_start) = match (self.start_date, self.end_date) {
            (Some(a), Some(b)) => (Some((a, b)), None),
            (Some(a), None) => (None, Some(a)),
            _ => match (self.start_day, self.end_day) {
                (Some(a), Some(b)) => (
                    Some((
                        CalendarDate::new(self.year, self.month, a),
                        CalendarDate::new(self.year, self.month, b),
                    )),
                    None,
                ),
                (Some(a), None) => (None, Some(CalendarDate::new(self.year, self.month, a))),
                _ => (None, None),
            },
        };

        let configure = |mut cal: Calendar| {
            cal = cal
                .selected_date_range(date_range)
                .range_start(range_start)
                .hover_date(hovered)
                .min_date(self.min_date)
                .max_date(self.max_date)
                .first_day_of_week(self.first_dow)
                .iso_week_numbers(self.iso_weeks)
                .today_date(self.today_date);
            if let Some(rule) = self.disabled {
                cal = cal.disabled_when(rule);
            }
            if let Some((sy, ey)) = self.year_range {
                cal = cal.year_range(sy, ey);
            }
            cal
        };

        let mut cal1 = configure(Calendar::new(self.year, self.month))
            .on_navigate(
                Action::from_id(self.on_prev_month),
                Action::from_id(self.on_next_month),
            )
            .on_select_day_indexed(self.on_day_base);
        if let Some(mb) = self.on_select_month_base {
            cal1 = cal1.on_select_month_indexed(mb);
        }
        if let Some(yb) = self.on_select_year_base {
            cal1 = cal1.on_select_year_indexed(yb);
        }

        let cal_col = if self.two_months {
            let first = cal1.build(arena, theme);
            let mut cal2 = configure(Calendar::new(ny, nm));
            if let Some(base2) = self.on_second_month_day_base {
                cal2 = cal2.on_select_day_indexed(base2);
            }
            let second = cal2.build(arena, theme);
            div().row().gap(10.0).children([first, second]).build(arena)
        } else {
            cal1.build(arena, theme)
        };

        let body = if self.presets.is_empty() {
            cal_col
        } else {
            let preset_btns: Vec<NodeId> = self
                .presets
                .into_iter()
                .map(|p| {
                    Button::new(p.label)
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Xs)
                        .on_click(Action::from_id(p.action))
                        .build(arena, theme)
                })
                .collect();
            let preset_col = div()
                .col()
                .w(124.0)
                .shrink_0()
                .gap(4.0)
                .children([
                    text_semibold(arena, "Presets", c.text_muted, 11.0),
                    Separator::horizontal().build(arena, theme),
                ])
                .children(preset_btns)
                .build(arena);
            let vsep = div().w(1.0).shrink_0().bg(c.border).build(arena);
            div()
                .row()
                .wrap()
                .gap(12.0)
                .children([preset_col, vsep, cal_col])
                .build(arena)
        };

        div()
            .col()
            .gap(10.0)
            .p(12.0)
            .bg(c.surface)
            .border(1.0, c.border_strong)
            .rounded(theme.radius.lg)
            .accessible(eayui_core::Accessible::new(
                eayui_core::AccessRole::ComboBox,
                "Date range picker",
            ))
            .children([summary_bar, body])
            .build(arena)
    }
}
