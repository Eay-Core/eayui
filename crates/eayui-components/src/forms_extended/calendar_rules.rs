//! Date rules for [`super::Calendar`] and [`super::DatePicker`] (#212): the shared
//! [`CalendarDate`], minimum and maximum dates, a disabled-day rule, the first day of
//! the week, ISO week numbers, and a month-aware "today".

use super::{ActionId, Calendar, CalendarSystem};
use crate::forms_extended::date_math::{
    add_days, days_in_month, jalali_to_gregorian, persian_week_of_year, week_of_year,
    weekday_of_day,
};

/// A Gregorian calendar date. Ranges and rules are built from these.
///
/// Derives `Ord`, so `start < end` compares correctly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalendarDate {
    /// Full year (e.g. `2026`).
    pub year: i32,
    /// Month, `1..=12`.
    pub month: u32,
    /// Day of the month, `1..=31`.
    pub day: u32,
}

impl CalendarDate {
    /// Creates a date; `month` and `day` are clamped to their valid ranges.
    #[must_use]
    pub fn new(year: i32, month: u32, day: u32) -> Self {
        let month = month.clamp(1, 12);
        let day = day.clamp(1, days_in_month(year, month));
        Self { year, month, day }
    }
}

/// First column of the week grid. The locale default (Sunday for Gregorian,
/// Saturday for Persian) applies when [`Calendar::first_day_of_week`] is `None`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FirstDayOfWeek {
    /// Sunday first.
    Sunday,
    /// Monday first (ISO and most of Europe).
    Monday,
    /// Saturday first.
    Saturday,
}

/// ISO 8601 week number (`1..=53`). Weeks start on Monday, and week 1 is the week that
/// contains the year's first Thursday.
#[must_use]
pub fn iso_week_of(year: i32, month: u32, day: u32) -> u32 {
    let month = month.clamp(1, 12);
    let day = day.clamp(1, days_in_month(year, month));
    let mon_based = (weekday_of_day(year, month, day) + 6) % 7;
    let (ty, tm, td) = add_days(year, month, day, 3 - mon_based as i32);
    (day_of_year(ty, tm, td) - 1) / 7 + 1
}

fn day_of_year(year: i32, month: u32, day: u32) -> u32 {
    (1..month).map(|m| days_in_month(year, m)).sum::<u32>() + day
}

/// Rule state stored on a [`Calendar`]; the fields are read by `calendar.rs`.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct CalendarRules {
    pub(super) min: Option<CalendarDate>,
    pub(super) max: Option<CalendarDate>,
    pub(super) disabled: Option<fn(CalendarDate) -> bool>,
    pub(super) first_dow: Option<FirstDayOfWeek>,
    pub(super) iso_weeks: bool,
    pub(super) today: Option<CalendarDate>,
}

impl Calendar {
    /// Earliest selectable date. Days before it are disabled (#212).
    #[must_use]
    pub fn min_date(mut self, date: Option<CalendarDate>) -> Self {
        self.rules.min = date;
        self
    }

    /// Latest selectable date. Days after it are disabled (#212).
    #[must_use]
    pub fn max_date(mut self, date: Option<CalendarDate>) -> Self {
        self.rules.max = date;
        self
    }

    /// Disables every day for which `rule` returns `true`, e.g. weekends. The rule receives
    /// Gregorian dates, also in Persian mode.
    #[must_use]
    pub fn disabled_when(mut self, rule: fn(CalendarDate) -> bool) -> Self {
        self.rules.disabled = Some(rule);
        self
    }

    /// Sets the first column of the week grid. `None` keeps the locale default.
    #[must_use]
    pub fn first_day_of_week(mut self, first: Option<FirstDayOfWeek>) -> Self {
        self.rules.first_dow = first;
        self
    }

    /// Numbers weeks by ISO 8601 instead of the US rule. Gregorian only.
    #[must_use]
    pub fn iso_week_numbers(mut self, iso: bool) -> Self {
        self.rules.iso_weeks = iso;
        self
    }

    /// Highlights `date` as today, and only while its month is shown. Prefer this over
    /// [`Calendar::today`], which highlights the same day number in every month.
    #[must_use]
    pub fn today_date(mut self, date: Option<CalendarDate>) -> Self {
        self.rules.today = date;
        self
    }

    /// Gregorian date shown for `day` of the displayed month.
    fn gregorian_of(&self, day: u32) -> CalendarDate {
        match self.system {
            CalendarSystem::Gregorian => CalendarDate {
                year: self.year,
                month: self.month,
                day,
            },
            CalendarSystem::Persian => {
                let (year, month, day) = jalali_to_gregorian(self.year, self.month, day);
                CalendarDate { year, month, day }
            }
        }
    }

    /// Whether `day` is booked, outside `min..=max`, or matched by the disabled rule.
    pub(super) fn is_blocked(&self, day: u32) -> bool {
        if self.booked_days.contains(&day) {
            return true;
        }
        let date = self.gregorian_of(day);
        if self.rules.min.is_some_and(|m| date < m) || self.rules.max.is_some_and(|m| date > m) {
            return true;
        }
        self.rules.disabled.is_some_and(|rule| rule(date))
    }

    /// Whether `day` is today. `today_date` wins over the day-number [`Calendar::today`].
    pub(super) fn is_today(&self, day: u32) -> bool {
        match self.rules.today {
            Some(t) => self.gregorian_of(day) == t,
            None => self.today == Some(day),
        }
    }

    /// Leading empty slots and weekday labels rotated to the first column. `raw_start` is the
    /// weekday index of day 1 and `base` runs from the system's own week start.
    pub(super) fn week_layout(
        &self,
        raw_start: usize,
        base: [&'static str; 7],
    ) -> (usize, [&'static str; 7]) {
        let first = self.first_column();
        let lead = (raw_start + 7 - first) % 7;
        let labels = std::array::from_fn(|i| base[(first + i) % 7]);
        (lead, labels)
    }

    fn first_column(&self) -> usize {
        match (self.rules.first_dow, self.system) {
            (None | Some(FirstDayOfWeek::Sunday), CalendarSystem::Gregorian) => 0,
            (Some(FirstDayOfWeek::Monday), CalendarSystem::Gregorian) => 1,
            (Some(FirstDayOfWeek::Saturday), CalendarSystem::Gregorian) => 6,
            (None | Some(FirstDayOfWeek::Saturday), CalendarSystem::Persian) => 0,
            (Some(FirstDayOfWeek::Sunday), CalendarSystem::Persian) => 1,
            (Some(FirstDayOfWeek::Monday), CalendarSystem::Persian) => 2,
        }
    }

    /// Week number shown in the `Wk` column for the week that contains `sample_day`.
    pub(super) fn week_number_for(&self, sample_day: u32) -> u32 {
        match self.system {
            CalendarSystem::Persian => persian_week_of_year(self.year, self.month, sample_day),
            CalendarSystem::Gregorian if self.rules.iso_weeks => {
                iso_week_of(self.year, self.month, sample_day)
            }
            CalendarSystem::Gregorian => week_of_year(self.year, self.month, sample_day),
        }
    }

    /// Day to hold the single roving Tab stop: the focused day, else `selected_day`,
    /// else today, else the first selectable day.
    pub(super) fn tab_stop_day(&self, focused: Option<ActionId>, total_days: u32) -> u32 {
        let valid = |d: u32| (1..=total_days).contains(&d) && !self.is_blocked(d);
        self.on_select_day_base
            .zip(focused)
            .and_then(|(base, act)| act.checked_sub(base))
            .map(|off| off as u32 + 1)
            .filter(|&d| valid(d))
            .or_else(|| self.selected_day.filter(|&d| valid(d)))
            .or_else(|| (1..=total_days).find(|&d| self.is_today(d) && valid(d)))
            .or_else(|| (1..=total_days).find(|&d| valid(d)))
            .unwrap_or(1)
    }
}
