//! Month [`Calendar`] grid and [`DatePicker`] popover.

use crate::{BORDER_W, Button, ButtonVariant, ControlSize, SELECT_Z_INDEX};
use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_semibold,
};
use std::borrow::Cow;

// ---------------------------------------------------------------------------
// Calendar & DatePicker
// ---------------------------------------------------------------------------

/// Returns the display name for `month` (`1..=12`).
#[must_use]
pub const fn month_name(month: u32) -> &'static str {
    match month {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        12 => "December",
        _ => "Month",
    }
}

/// Returns the number of days in `(year, month)`.
#[must_use]
pub const fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

/// Formats `(year, month, day)` as a human-readable date string (e.g. `"June 13, 2026"`).
#[must_use]
pub fn format_date(year: i32, month: u32, day: u32) -> String {
    format!("{} {}, {}", month_name(month), day, year)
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

/// Interactive month calendar grid with previous/next month buttons and clickable day cells.
#[derive(Debug, Clone, Copy)]
pub struct Calendar {
    year: i32,
    month: u32,
    selected_day: Option<u32>,
    on_prev_month: Option<ActionId>,
    on_next_month: Option<ActionId>,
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
            selected_day: None,
            on_prev_month: None,
            on_next_month: None,
            on_select_day_base: None,
            style: CalendarStyle::default(),
        }
    }

    /// Highlights `day` (`1..=31`) as selected.
    #[must_use]
    pub fn selected_day(mut self, day: Option<u32>) -> Self {
        self.selected_day = day;
        self
    }

    /// Attaches navigation actions for `<` and `>`.
    #[must_use]
    pub fn on_navigate(mut self, prev: ActionId, next: ActionId) -> Self {
        self.on_prev_month = Some(prev);
        self.on_next_month = Some(next);
        self
    }

    /// Attaches a base action ID for clicking day `d` (`base + (d - 1)`).
    #[must_use]
    pub fn on_select_day_base(mut self, base: ActionId) -> Self {
        self.on_select_day_base = Some(base);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: CalendarStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the calendar grid into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_calendar_style(theme, self.style);
        let c = &theme.colors;
        let total_days = days_in_month(self.year, self.month);

        let mut prev_btn = Button::new("<")
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm);
        if let Some(a) = self.on_prev_month {
            prev_btn = prev_btn.on_click(a);
        }
        let mut next_btn = Button::new(">")
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm);
        if let Some(a) = self.on_next_month {
            next_btn = next_btn.on_click(a);
        }
        let hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                prev_btn.build(arena, theme),
                text_semibold(
                    arena,
                    format!("{} {}", month_name(self.month), self.year),
                    c.text,
                    theme.type_scale.small,
                ),
                next_btn.build(arena, theme),
            ])
            .build(arena);

        let dow_cells: Vec<NodeId> = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]
            .into_iter()
            .map(|d| {
                div()
                    .row()
                    .w(32.0)
                    .justify_center()
                    .child(text(arena, d, c.text_muted, theme.type_scale.caption))
                    .build(arena)
            })
            .collect();
        let dow_row = div().row().gap(2.0).children(dow_cells).build(arena);

        let mut rows = vec![hdr, dow_row];
        let mut day = 1u32;
        while day <= total_days {
            let mut week = Vec::with_capacity(7);
            for _ in 0..7 {
                if day <= total_days {
                    let is_sel = self.selected_day == Some(day);
                    let fg = if is_sel { s.selected_fg } else { c.text };
                    let mut cell = div()
                        .row()
                        .w(32.0)
                        .h(28.0)
                        .items_center()
                        .justify_center()
                        .rounded(theme.radius.sm)
                        .hover_bg(if is_sel { s.selected_bg } else { c.hover })
                        .child(text_medium(
                            arena,
                            day.to_string(),
                            fg,
                            theme.type_scale.caption,
                        ));
                    if is_sel {
                        cell = cell.bg(s.selected_bg);
                    }
                    if let Some(base) = self.on_select_day_base {
                        cell = cell.on_click(base + u64::from(day - 1));
                    }
                    week.push(cell.build(arena));
                    day += 1;
                } else {
                    week.push(div().w(32.0).h(28.0).build(arena));
                }
            }
            rows.push(div().row().gap(2.0).children(week).build(arena));
        }

        div()
            .col()
            .gap(theme.space.xs)
            .p(theme.space.md)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .children(rows)
            .build(arena)
    }
}

/// Date picker trigger button paired with a z-layered [`Calendar`] popover.
#[derive(Debug, Clone)]
pub struct DatePicker<'a> {
    year: i32,
    month: u32,
    selected_day: Option<u32>,
    placeholder: Cow<'a, str>,
    open: bool,
    on_toggle: Option<ActionId>,
    on_dismiss: Option<ActionId>,
    on_prev_month: Option<ActionId>,
    on_next_month: Option<ActionId>,
    on_select_day_base: Option<ActionId>,
}

impl<'a> DatePicker<'a> {
    /// Creates a new [`DatePicker`] anchored on `(year, month)`.
    #[must_use]
    pub fn new(year: i32, month: u32) -> Self {
        Self {
            year,
            month: month.clamp(1, 12),
            selected_day: None,
            placeholder: Cow::Borrowed("Pick a date"),
            open: false,
            on_toggle: None,
            on_dismiss: None,
            on_prev_month: None,
            on_next_month: None,
            on_select_day_base: None,
        }
    }

    /// Sets the selected day (`1..=31`).
    #[must_use]
    pub fn selected_day(mut self, day: Option<u32>) -> Self {
        self.selected_day = day;
        self
    }

    /// Sets placeholder text when no day is selected.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Controls whether the calendar popover is open.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Attaches trigger toggle action.
    #[must_use]
    pub fn on_toggle(mut self, action: ActionId) -> Self {
        self.on_toggle = Some(action);
        self
    }

    /// Attaches scrim dismissal action.
    #[must_use]
    pub fn on_dismiss(mut self, action: ActionId) -> Self {
        self.on_dismiss = Some(action);
        self
    }

    /// Attaches month navigation actions.
    #[must_use]
    pub fn on_navigate(mut self, prev: ActionId, next: ActionId) -> Self {
        self.on_prev_month = Some(prev);
        self.on_next_month = Some(next);
        self
    }

    /// Attaches base action ID for clicking day cells.
    #[must_use]
    pub fn on_select_day_base(mut self, base: ActionId) -> Self {
        self.on_select_day_base = Some(base);
        self
    }

    /// Emits the date picker trigger and optional calendar popover into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let label = self
            .selected_day
            .map(|d| format_date(self.year, self.month, d))
            .unwrap_or_else(|| self.placeholder.into_owned());

        let mut btn = Button::new(label)
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Md);
        if let Some(act) = self.on_toggle {
            btn = btn.on_click(act);
        }
        let trigger = btn.build(arena, theme);

        let mut children = vec![trigger];
        if self.open {
            if let Some(dismiss) = self.on_dismiss {
                children.push(
                    div()
                        .absolute()
                        .inset_all(0.0)
                        .z_index(SELECT_Z_INDEX)
                        .on_click(dismiss)
                        .build(arena),
                );
            }
            let mut cal = Calendar::new(self.year, self.month).selected_day(self.selected_day);
            if let (Some(p), Some(n)) = (self.on_prev_month, self.on_next_month) {
                cal = cal.on_navigate(p, n);
            }
            if let Some(base) = self.on_select_day_base {
                cal = cal.on_select_day_base(base);
            }
            let pop = div()
                .col()
                .z_index(SELECT_Z_INDEX + 1)
                .child(cal.build(arena, theme))
                .build(arena);
            children.push(pop);
        }

        div()
            .col()
            .gap(theme.space.xs)
            .children(children)
            .build(arena)
    }
}
