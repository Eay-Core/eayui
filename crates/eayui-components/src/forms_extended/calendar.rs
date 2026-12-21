//! Month [`Calendar`] grid with weekday alignment, range selection, dropdown captions,
//! booked/disabled days, custom cell sizes, week numbers, Persian/Jalali system, and RTL support.

use crate::forms_extended::date_math::{
    days_in_month, format_full_date, month_name, month_short, persian_days_in_month,
    persian_month_name, week_of_year, weekday_of_day,
};
use crate::{BORDER_W, Icon, IconKind};
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, FocusNav, NodeId, Rgba, UiArena, div, text,
    text_medium, text_semibold,
};

/// Layout text direction for [`Calendar`] and [`crate::DatePicker`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CalendarDirection {
    /// Standard left-to-right calendar layout.
    #[default]
    Ltr,
    /// Right-to-left mirrored header, weekdays, and day cells.
    Rtl,
}

/// Calendar system rendered by [`Calendar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CalendarSystem {
    /// Standard Gregorian calendar (`January..December`, `Su..Sa`).
    #[default]
    Gregorian,
    /// Persian / Jalali solar calendar (`Farvardin..Esfand`, Saturday-first week).
    Persian,
}

/// Per-instance style overrides for [`Calendar`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CalendarStyle {
    /// Override card surface colour.
    pub bg: Option<Rgba>,
    /// Override border colour.
    pub border: Option<Rgba>,
    /// Override selected day pill fill colour.
    pub selected_bg: Option<Rgba>,
    /// Override selected day text colour.
    pub selected_fg: Option<Rgba>,
    /// Override corner radius.
    pub radius: Option<f32>,
}

/// Fully resolved visual properties for [`Calendar`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedCalendarStyle {
    /// Card surface colour.
    pub bg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Selected day fill colour.
    pub selected_bg: Rgba,
    /// Selected day text colour.
    pub selected_fg: Rgba,
    /// Corner radius in logical pixels.
    pub radius: f32,
}

/// Pure style-resolution function for [`Calendar`].
#[must_use]
pub fn resolve_calendar_style(theme: &EayTheme, overrides: CalendarStyle) -> ResolvedCalendarStyle {
    let c = &theme.colors;
    ResolvedCalendarStyle {
        bg: overrides.bg.unwrap_or(c.surface),
        border: overrides.border.unwrap_or(c.border),
        selected_bg: overrides.selected_bg.unwrap_or(c.accent),
        selected_fg: overrides.selected_fg.unwrap_or(c.on_accent),
        radius: overrides.radius.unwrap_or(theme.radius.lg),
    }
}

/// Interactive month calendar grid with previous/next navigation, range highlighting,
/// dropdown year/month captions, booked/disabled dates, week numbers, custom cell sizes,
/// Persian/Jalali mode, and RTL direction support.
#[derive(Debug, Clone)]
pub struct Calendar {
    year: i32,
    month: u32,
    system: CalendarSystem,
    selected_day: Option<u32>,
    selected_range: Option<(u32, u32)>,
    today: Option<u32>,
    booked_days: Vec<u32>,
    cell_subtitles: Vec<(u32, String)>,
    cell_size: f32,
    show_week_numbers: bool,
    time_zone: Option<String>,
    direction: CalendarDirection,
    on_prev_month: Option<ActionId>,
    on_next_month: Option<ActionId>,
    on_prev_year: Option<ActionId>,
    on_next_year: Option<ActionId>,
    on_select_day_base: Option<ActionId>,
    style: CalendarStyle,
}

impl Calendar {
    /// Creates a new [`Calendar`] for `(year, month)` (`1..=12`).
    #[must_use]
    pub fn new(year: i32, month: u32) -> Self {
        Self {
            year,
            month: month.clamp(1, 12),
            system: CalendarSystem::Gregorian,
            selected_day: None,
            selected_range: None,
            today: None,
            booked_days: Vec::new(),
            cell_subtitles: Vec::new(),
            cell_size: 32.0,
            show_week_numbers: false,
            time_zone: None,
            direction: CalendarDirection::Ltr,
            on_prev_month: None,
            on_next_month: None,
            on_prev_year: None,
            on_next_year: None,
            on_select_day_base: None,
            style: CalendarStyle::default(),
        }
    }

    /// Selects Gregorian or Persian / Jalali calendar system.
    #[must_use]
    pub fn calendar_system(mut self, system: CalendarSystem) -> Self {
        self.system = system;
        self
    }

    /// Highlights `day` (`1..=31`) as selected.
    #[must_use]
    pub fn selected_day(mut self, day: Option<u32>) -> Self {
        self.selected_day = day;
        self
    }

    /// Highlights an inclusive `(start, end)` day range in the displayed month.
    #[must_use]
    pub fn selected_range(mut self, range: Option<(u32, u32)>) -> Self {
        self.selected_range = range.map(|(a, b)| if a <= b { (a, b) } else { (b, a) });
        self
    }

    /// Subtly outlines `day` as today's date.
    #[must_use]
    pub fn today(mut self, day: Option<u32>) -> Self {
        self.today = day;
        self
    }

    /// Marks the given day numbers as booked/disabled (strikethrough + non-clickable).
    #[must_use]
    pub fn booked_days(mut self, days: impl IntoIterator<Item = u32>) -> Self {
        self.booked_days = days.into_iter().collect();
        self
    }

    /// Attaches optional small subtitle strings beneath specific days (e.g. nightly rates `"$99"`).
    #[must_use]
    pub fn cell_subtitles(
        mut self,
        subtitles: impl IntoIterator<Item = (u32, impl Into<String>)>,
    ) -> Self {
        self.cell_subtitles = subtitles.into_iter().map(|(d, s)| (d, s.into())).collect();
        self
    }

    /// Sets custom cell square width in logical pixels (defaults to `32.0`).
    #[must_use]
    pub fn cell_size(mut self, size: f32) -> Self {
        self.cell_size = size.clamp(28.0, 56.0);
        self
    }

    /// Shows a week-number column (`Wk`) on the leading edge of every row.
    #[must_use]
    pub fn show_week_numbers(mut self, show: bool) -> Self {
        self.show_week_numbers = show;
        self
    }

    /// Displays a subtle timezone indicator beneath the calendar grid.
    #[must_use]
    pub fn time_zone(mut self, tz: impl Into<String>) -> Self {
        self.time_zone = Some(tz.into());
        self
    }

    /// Sets `Ltr` or `Rtl` layout direction.
    #[must_use]
    pub fn direction(mut self, direction: CalendarDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Attaches navigation actions for previous and next month buttons.
    #[must_use]
    pub fn on_navigate(mut self, prev: impl Into<Action>, next: impl Into<Action>) -> Self {
        self.on_prev_month = Some(prev.into().id());
        self.on_next_month = Some(next.into().id());
        self
    }

    /// Enables interactive Month & Year dropdown-style caption controls.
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

    /// Attaches a base action ID for clicking day `d` (`base + (d - 1)`).
    #[must_use]
    pub fn on_select_day<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_select_day_base = Some(eayui_core::indexed(make));
        self
    }

    /// Sets the day-cell base id made by [`eayui_core::indexed`]; used by [`crate::DatePicker`].
    #[must_use]
    pub(crate) fn on_select_day_indexed(mut self, base: ActionId) -> Self {
        self.on_select_day_base = Some(base);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: CalendarStyle) -> Self {
        self.style = style;
        self
    }

    fn build_nav_btn(
        arena: &mut UiArena,
        theme: &EayTheme,
        icon: IconKind,
        label: &str,
        action: Option<ActionId>,
    ) -> NodeId {
        let c = &theme.colors;
        let glyph = Icon::new(icon)
            .size(13.0)
            .color(c.text_secondary)
            .build(arena, theme);
        let mut btn = div()
            .row()
            .w(26.0)
            .h(26.0)
            .items_center()
            .justify_center()
            .rounded(theme.radius.sm)
            .border(BORDER_W, c.border)
            .bg(c.surface)
            .hover_bg(c.hover)
            .accessible(Accessible::new(AccessRole::Button, label).disabled(action.is_none()))
            .child(glyph);
        if let Some(act) = action {
            btn = btn.on_click(Action::from_id(act));
        }
        btn.build(arena)
    }

    fn build_caption(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let m_label = match self.system {
            CalendarSystem::Gregorian => month_name(self.month),
            CalendarSystem::Persian => persian_month_name(self.month),
        };
        if let (Some(py), Some(ny)) = (self.on_prev_year, self.on_next_year) {
            let short_m = match self.system {
                CalendarSystem::Gregorian => month_short(self.month),
                CalendarSystem::Persian => &m_label[..m_label.len().min(4)],
            };
            let mut month_pill = div()
                .row()
                .items_center()
                .gap(4.0)
                .px(8.0)
                .h(26.0)
                .bg(c.elevated)
                .hover_bg(c.hover)
                .border(BORDER_W, c.border)
                .rounded(theme.radius.sm)
                .children([
                    text_medium(arena, short_m, c.text, theme.type_scale.caption),
                    Icon::new(IconKind::ChevronDown)
                        .size(10.0)
                        .color(c.text_muted)
                        .build(arena, theme),
                ]);
            if let Some(next_m) = self.on_next_month {
                month_pill =
                    month_pill
                        .on_click(Action::from_id(next_m))
                        .accessible(Accessible::new(
                            AccessRole::Button,
                            format!("Month: {m_label}"),
                        ));
            }
            let year_btn = |arena: &mut UiArena, icon: IconKind, lbl: &str, act: ActionId| {
                div()
                    .row()
                    .w(20.0)
                    .h(26.0)
                    .items_center()
                    .justify_center()
                    .hover_bg(c.hover)
                    .rounded(theme.radius.sm)
                    .on_click(Action::from_id(act))
                    .accessible(Accessible::new(AccessRole::Button, lbl))
                    .child(
                        Icon::new(icon)
                            .size(10.0)
                            .color(c.text_muted)
                            .build(arena, theme),
                    )
                    .build(arena)
            };
            let year_prev = year_btn(arena, IconKind::ChevronLeft, "Previous year", py);
            let year_next = year_btn(arena, IconKind::ChevronRight, "Next year", ny);
            let year_pill = div()
                .row()
                .items_center()
                .gap(2.0)
                .px(2.0)
                .h(26.0)
                .bg(c.elevated)
                .border(BORDER_W, c.border)
                .rounded(theme.radius.sm)
                .children([
                    year_prev,
                    text_medium(
                        arena,
                        self.year.to_string(),
                        c.text,
                        theme.type_scale.caption,
                    ),
                    year_next,
                ])
                .build(arena);
            return div()
                .row()
                .items_center()
                .gap(6.0)
                .children([month_pill.build(arena), year_pill])
                .build(arena);
        }

        text_semibold(
            arena,
            format!("{m_label} {}", self.year),
            c.text,
            theme.type_scale.small,
        )
    }

    fn build_day_cell(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        s: &ResolvedCalendarStyle,
        day: u32,
        cell_w: f32,
        cell_h: f32,
    ) -> NodeId {
        let c = &theme.colors;
        let is_booked = self.booked_days.contains(&day);
        let is_range_edge = self
            .selected_range
            .is_some_and(|(a, b)| day == a || day == b);
        let is_in_range = self.selected_range.is_some_and(|(a, b)| day > a && day < b);
        let is_sel = !is_booked && (self.selected_day == Some(day) || is_range_edge);
        let is_today = self.today == Some(day);
        let subtitle = self
            .cell_subtitles
            .iter()
            .find(|(d, _)| *d == day)
            .map(|(_, sub)| sub.as_str());

        let fg = if is_booked {
            c.text_muted.with_alpha(0.5)
        } else if is_sel {
            s.selected_fg
        } else {
            c.text
        };

        let day_lbl = text_medium(arena, day.to_string(), fg, theme.type_scale.caption);
        let mut cell_kids = vec![day_lbl];
        if is_booked {
            cell_kids.push(
                div()
                    .absolute()
                    .inset(Some(cell_h * 0.5), None, None, Some(cell_w * 0.22))
                    .w(cell_w * 0.56)
                    .h(1.2)
                    .bg(c.text_muted.with_alpha(0.65))
                    .build(arena),
            );
        } else if let Some(sub) = subtitle {
            let sub_fg = if is_sel {
                s.selected_fg.with_alpha(0.85)
            } else {
                c.text_muted
            };
            cell_kids.push(text(arena, sub, sub_fg, 9.5));
        }

        let mut cell = div()
            .col()
            .w(cell_w)
            .h(cell_h)
            .items_center()
            .justify_center()
            .rounded(theme.radius.sm)
            .children(cell_kids);

        if !is_booked {
            cell = cell.hover_bg(if is_sel { s.selected_bg } else { c.hover });
        }
        if is_sel {
            cell = cell.bg(s.selected_bg);
        } else if is_in_range && !is_booked {
            cell = cell.bg(s.selected_bg.with_alpha(0.16));
        } else if is_today {
            cell = cell.border(BORDER_W, c.border_strong);
        }
        if !is_booked && let Some(base) = self.on_select_day_base {
            let day_label = match self.system {
                CalendarSystem::Gregorian => format_full_date(self.year, self.month, day),
                CalendarSystem::Persian => {
                    format!("{} {day}, {}", persian_month_name(self.month), self.year)
                }
            };
            cell = cell
                .on_click(Action::from_id(base + u64::from(day - 1)))
                .accessible(
                    Accessible::new(AccessRole::Button, day_label)
                        .selected(is_sel)
                        .current(is_today),
                );
        }
        cell.build(arena)
    }

    /// Emits the calendar grid into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_calendar_style(theme, self.style);
        let c = &theme.colors;
        let is_rtl = self.direction == CalendarDirection::Rtl;
        let cell_w = self.cell_size;
        let cell_h = if !self.cell_subtitles.is_empty() {
            self.cell_size.max(40.0)
        } else {
            (self.cell_size - 4.0).max(28.0)
        };

        let (total_days, start_wd, mut dows) = match self.system {
            CalendarSystem::Gregorian => (
                days_in_month(self.year, self.month),
                weekday_of_day(self.year, self.month, 1),
                ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"],
            ),
            CalendarSystem::Persian => (
                persian_days_in_month(self.year, self.month),
                ((self.year + self.month as i32 * 2) as usize) % 7,
                ["Sh", "Ye", "Do", "Se", "Ch", "Pa", "Jo"],
            ),
        };
        if is_rtl {
            dows.reverse();
        }

        let (l_lbl, l_act) = if is_rtl {
            ("Next month", self.on_next_month)
        } else {
            ("Previous month", self.on_prev_month)
        };
        let (r_lbl, r_act) = if is_rtl {
            ("Previous month", self.on_prev_month)
        } else {
            ("Next month", self.on_next_month)
        };
        let left_btn = Self::build_nav_btn(arena, theme, IconKind::ChevronLeft, l_lbl, l_act);
        let right_btn = Self::build_nav_btn(arena, theme, IconKind::ChevronRight, r_lbl, r_act);
        let caption = self.build_caption(arena, theme);
        let hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(theme.space.xs)
            .children([left_btn, caption, right_btn])
            .build(arena);

        let mut dow_cells: Vec<NodeId> = dows
            .into_iter()
            .map(|d| {
                div()
                    .row()
                    .w(cell_w)
                    .h(22.0)
                    .items_center()
                    .justify_center()
                    .child(text(arena, d, c.text_muted, theme.type_scale.caption))
                    .build(arena)
            })
            .collect();
        if self.show_week_numbers {
            let wk_hdr = div()
                .row()
                .w(26.0)
                .h(22.0)
                .items_center()
                .justify_center()
                .child(text(arena, "Wk", c.text_muted, 10.5))
                .build(arena);
            if is_rtl {
                dow_cells.push(wk_hdr);
            } else {
                dow_cells.insert(0, wk_hdr);
            }
        }
        let dow_row = div().row().gap(2.0).children(dow_cells).build(arena);

        let total_slots = start_wd + total_days as usize;
        let num_weeks = total_slots.div_ceil(7);
        let mut rows = Vec::with_capacity(num_weeks + 3);
        rows.push(hdr);
        rows.push(dow_row);

        for week_idx in 0..num_weeks {
            let mut week = Vec::with_capacity(8);
            let sample_day = (week_idx * 7).saturating_sub(start_wd).max(1) as u32;
            let wk_num = week_of_year(self.year, self.month, sample_day.min(total_days));
            let wk_cell = div()
                .row()
                .w(26.0)
                .h(cell_h)
                .items_center()
                .justify_center()
                .child(text(arena, format!("{wk_num:02}"), c.text_muted, 10.5))
                .build(arena);
            if self.show_week_numbers && !is_rtl {
                week.push(wk_cell);
            }
            for col in 0..7 {
                let logical_col = if is_rtl { 6 - col } else { col };
                let slot = week_idx * 7 + logical_col;
                if slot >= start_wd && slot < start_wd + total_days as usize {
                    let day = (slot - start_wd + 1) as u32;
                    week.push(self.build_day_cell(arena, theme, &s, day, cell_w, cell_h));
                } else {
                    week.push(div().w(cell_w).h(cell_h).build(arena));
                }
            }
            if self.show_week_numbers && is_rtl {
                week.push(wk_cell);
            }
            rows.push(div().row().gap(2.0).children(week).build(arena));
        }

        if let Some(tz) = &self.time_zone {
            rows.push(
                div()
                    .row()
                    .w_full()
                    .justify_center()
                    .py(2.0)
                    .child(text(arena, format!("Timezone: {tz}"), c.text_muted, 10.5))
                    .build(arena),
            );
        }

        div()
            .col()
            .gap(theme.space.xs)
            .p(theme.space.md)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .focus_nav(FocusNav::Both)
            .accessible(Accessible::new(AccessRole::Group, "Calendar"))
            .children(rows)
            .build(arena)
    }
}
