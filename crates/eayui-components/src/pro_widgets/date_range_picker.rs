//! `DateRangePicker` (dual-end date range selector with quick presets).

use crate::forms_extended::{days_in_month, month_name, month_short, weekday_of_day};
use crate::icons::{Icon, IconKind};
use crate::{Button, ButtonSize, ButtonVariant, Separator};
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, UiArena, div, text, text_medium,
    text_semibold,
};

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

/// Interactive dual-end calendar range picker with quick presets, range highlight
/// band, day count summary, and clear action.
#[derive(Debug, Clone)]
pub struct DateRangePicker<'a> {
    year: i32,
    month: u32,
    start_day: Option<u32>,
    end_day: Option<u32>,
    presets: Vec<DateRangePreset<'a>>,
    on_day_base: ActionId,
    on_prev_month: ActionId,
    on_next_month: ActionId,
    on_clear: Option<ActionId>,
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
            presets: Vec::new(),
            on_day_base: eayui_core::indexed(on_day),
            on_prev_month: on_prev_month.into().id(),
            on_next_month: on_next_month.into().id(),
            on_clear: None,
        }
    }

    /// Sets the active `(start_day, end_day)` selection within the month.
    #[must_use]
    pub const fn range(mut self, start_day: Option<u32>, end_day: Option<u32>) -> Self {
        self.start_day = start_day;
        self.end_day = end_day;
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

    /// Builds the interactive GPU date range picker tree.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let summary_text = format_date_range(self.year, self.month, self.start_day, self.end_day);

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

        let nav_bar = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                Button::new("‹")
                    .a11y_label("Previous month")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .on_click(Action::from_id(self.on_prev_month))
                    .build(arena, theme),
                text_semibold(
                    arena,
                    format!("{} {}", month_name(self.month), self.year),
                    c.text,
                    theme.type_scale.small,
                ),
                Button::new("›")
                    .a11y_label("Next month")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .on_click(Action::from_id(self.on_next_month))
                    .build(arena, theme),
            ])
            .build(arena);

        let weekday_row = div()
            .row()
            .w_full()
            .gap(2.0)
            .children(
                ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]
                    .into_iter()
                    .map(|d| {
                        div()
                            .row()
                            .w(34.0)
                            .h(22.0)
                            .items_center()
                            .justify_center()
                            .child(text(arena, d, c.text_muted, 11.0))
                            .build(arena)
                    }),
            )
            .build(arena);

        let first_wd = weekday_of_day(self.year, self.month, 1);
        let total_days = days_in_month(self.year, self.month);
        let (lo, hi) = match (self.start_day, self.end_day) {
            (Some(s), Some(e)) => (Some(s.min(e)), Some(s.max(e))),
            (Some(s), None) => (Some(s), None),
            _ => (None, None),
        };

        let mut weeks = Vec::new();
        let mut day = 1u32;
        for w in 0..6 {
            if day > total_days {
                break;
            }
            let mut cells = Vec::with_capacity(7);
            for col in 0..7 {
                if (w == 0 && col < first_wd) || day > total_days {
                    cells.push(div().w(34.0).h(30.0).build(arena));
                } else {
                    let d = day;
                    day += 1;
                    let is_edge = lo == Some(d) || hi == Some(d);
                    let in_span = matches!((lo, hi), (Some(a), Some(b)) if d > a && d < b);
                    let bg = if is_edge {
                        c.accent
                    } else if in_span {
                        c.accent.with_alpha(0.20)
                    } else {
                        c.surface
                    };
                    let fg = if is_edge { c.on_accent } else { c.text };
                    let day_lbl = crate::forms_extended::date_math::format_full_date(
                        self.year, self.month, d,
                    );
                    let cell = div()
                        .row()
                        .w(34.0)
                        .h(30.0)
                        .items_center()
                        .justify_center()
                        .bg(bg)
                        .hover_bg(if is_edge { c.accent } else { c.hover })
                        .rounded(if is_edge { theme.radius.sm } else { 2.0 })
                        .on_click(Action::from_id(self.on_day_base + (d - 1) as u64))
                        .accessible(
                            Accessible::new(AccessRole::Button, day_lbl)
                                .selected(is_edge || in_span),
                        )
                        .child(text_medium(arena, format!("{d}"), fg, 12.0))
                        .build(arena);
                    cells.push(cell);
                }
            }
            weeks.push(div().row().gap(2.0).children(cells).build(arena));
        }

        let cal_col = div()
            .col()
            .gap(4.0)
            .children([nav_bar, weekday_row])
            .children(weeks)
            .build(arena);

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
