//! `MarkdownEditor` (split live GPU Markdown editor powered by `Typeset`) and
//! `DateRangePicker` (dual-end date range selector with presets).

use crate::forms_extended::{days_in_month, month_name, month_short, weekday_of_day};
use crate::icons::{Icon, IconKind};
use crate::typeset::{Typeset, TypesetConfig};
use crate::{Badge, BadgeTone, Button, ButtonSize, ButtonVariant, Separator};
use eayui_core::{
    ActionId, EayTheme, NodeId, UiArena, div, text, text_medium, text_mono, text_semibold,
};

/// Active view layout for [`MarkdownEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MarkdownEditorMode {
    /// Raw Markdown source editor only.
    Write,
    /// Side-by-side Markdown source + live `Typeset` GPU preview.
    #[default]
    Split,
    /// Full-width rendered `Typeset` preview only.
    Preview,
}

/// Interactive pure-Rust Markdown editor with formatting toolbar, mode switcher
/// (`Write | Split | Preview`), live word/char counter, and real-time [`Typeset`] rendering.
#[derive(Debug, Clone)]
pub struct MarkdownEditor<'a> {
    value: &'a str,
    mode: MarkdownEditorMode,
    focused: bool,
    on_focus: ActionId,
    on_mode_base: ActionId,
    on_insert_base: ActionId,
    min_height: f32,
}

impl<'a> MarkdownEditor<'a> {
    /// Creates a new [`MarkdownEditor`] bound to `value`.
    ///
    /// - `on_mode_base..+3` switches `Write`, `Split`, `Preview`.
    /// - `on_insert_base..+5` inserts `H2`, `Bold`, `Code`, `List`, `Quote` snippets.
    #[must_use]
    pub const fn new(
        value: &'a str,
        mode: MarkdownEditorMode,
        on_focus: ActionId,
        on_mode_base: ActionId,
        on_insert_base: ActionId,
    ) -> Self {
        Self {
            value,
            mode,
            focused: false,
            on_focus,
            on_mode_base,
            on_insert_base,
            min_height: 220.0,
        }
    }

    /// Marks the source editor pane as keyboard-focused.
    #[must_use]
    pub const fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Sets the minimum content height in logical pixels.
    #[must_use]
    pub const fn min_height(mut self, min_height: f32) -> Self {
        self.min_height = min_height;
        self
    }

    /// Builds the GPU Markdown editor tree.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;

        let mode_btns: Vec<NodeId> = [
            ("Write", MarkdownEditorMode::Write),
            ("Split", MarkdownEditorMode::Split),
            ("Preview", MarkdownEditorMode::Preview),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (lbl, m))| {
            Button::new(lbl)
                .variant(if self.mode == m {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Ghost
                })
                .size(ButtonSize::Xs)
                .on_click(self.on_mode_base + i as u64)
                .build(arena, theme)
        })
        .collect();

        let fmt_btns: Vec<NodeId> = ["H2", "Bold", "Code", "List", "Quote"]
            .into_iter()
            .enumerate()
            .map(|(i, lbl)| {
                Button::new(lbl)
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Xs)
                    .on_click(self.on_insert_base + i as u64)
                    .build(arena, theme)
            })
            .collect();

        let toolbar = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .px(10.0)
            .py(7.0)
            .bg(c.elevated)
            .children([
                div().row().wrap().gap(4.0).children(fmt_btns).build(arena),
                div().row().gap(3.0).children(mode_btns).build(arena),
            ])
            .build(arena);

        let build_source_pane = |arena: &mut UiArena| {
            let font: f32 = 12.0;
            let line_h = (font * 1.38).ceil();
            let raw_lines: Vec<&str> = self
                .value
                .split('\n')
                .map(|l| l.strip_suffix('\r').unwrap_or(l))
                .collect();
            let last_idx = raw_lines.len().saturating_sub(1);
            let caret_alpha = if self.focused {
                if arena.loop_phase(1.05) < 0.58 {
                    1.0
                } else {
                    0.15
                }
            } else {
                0.0
            };
            let lines: Vec<NodeId> = raw_lines
                .iter()
                .enumerate()
                .map(|(idx, line)| {
                    let is_active = idx == last_idx;
                    let spans = crate::highlight_single_line(line, Some("md"));
                    let caret = (is_active && self.focused).then_some(line.chars().count());
                    let tokens = crate::render_code_line_nodes(
                        arena,
                        theme,
                        &spans,
                        font,
                        caret,
                        caret_alpha,
                    );
                    let num_col = if is_active && self.focused {
                        c.text
                    } else {
                        c.text_muted
                    };
                    let num_raw = text_mono(arena, format!("{}", idx + 1), num_col, 11.0);
                    let num_lbl = eayui_core::text_no_wrap(arena, num_raw);
                    let num = div()
                        .row()
                        .w(28.0)
                        .shrink_0()
                        .pr(8.0)
                        .justify_end()
                        .items_center()
                        .child(num_lbl)
                        .build(arena);
                    let sep = div()
                        .w(1.0)
                        .h(line_h)
                        .shrink_0()
                        .bg(c.border.with_alpha(0.55))
                        .build(arena);
                    let code = div()
                        .row()
                        .grow(1.0)
                        .basis_0()
                        .min_w(0.0)
                        .pl(10.0)
                        .pr(8.0)
                        .items_center()
                        .clip()
                        .children(tokens)
                        .build(arena);
                    let mut row = div()
                        .row()
                        .w_full()
                        .items_center()
                        .py(1.5)
                        .children([num, sep, code]);
                    if is_active && self.focused {
                        row = row.bg(c.accent.with_alpha(0.09));
                    }
                    row.build(arena)
                })
                .collect();
            let mut pane = div()
                .col()
                .grow(1.0)
                .basis_0()
                .min_w(0.0)
                .min_h(self.min_height)
                .py(8.0)
                .bg(c.canvas)
                .clip()
                .on_click(self.on_focus)
                .children(lines);
            if self.focused {
                pane = pane.border(1.5, c.focus_ring);
            }
            pane.build(arena)
        };

        let build_preview_pane = |arena: &mut UiArena| {
            let rendered = Typeset::markdown(self.value)
                .config(TypesetConfig::compact())
                .build(arena, theme);
            div()
                .col()
                .grow(1.0)
                .basis_0()
                .min_w(0.0)
                .min_h(self.min_height)
                .p(14.0)
                .bg(c.surface)
                .clip()
                .child(rendered)
                .build(arena)
        };

        let body = match self.mode {
            MarkdownEditorMode::Write => build_source_pane(arena),
            MarkdownEditorMode::Preview => build_preview_pane(arena),
            MarkdownEditorMode::Split => {
                let src = build_source_pane(arena);
                let sep = div().w(1.0).shrink_0().bg(c.border).build(arena);
                let prev = build_preview_pane(arena);
                div().row().w_full().children([src, sep, prev]).build(arena)
            }
        };

        let words = self.value.split_whitespace().count();
        let chars = self.value.chars().count();
        let line_count = self.value.split('\n').count().max(1);
        let last_col = self
            .value
            .split('\n')
            .next_back()
            .map_or(0, |l| l.chars().count())
            + 1;
        let footer = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .px(12.0)
            .py(6.0)
            .bg(c.elevated)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children([
                        Badge::new(if self.focused {
                            "INSERT"
                        } else {
                            "CLICK TO EDIT"
                        })
                        .tone(if self.focused {
                            BadgeTone::Accent
                        } else {
                            BadgeTone::Neutral
                        })
                        .build(arena, theme),
                        text_mono(
                            arena,
                            format!("Ln {line_count}, Col {last_col}"),
                            c.text_muted,
                            11.0,
                        ),
                    ])
                    .build(arena),
                Badge::new(format!("{words} words · {chars} chars"))
                    .tone(BadgeTone::Neutral)
                    .build(arena, theme),
            ])
            .build(arena);

        div()
            .col()
            .w_full()
            .clip()
            .bg(c.surface)
            .border(1.0, c.border_strong)
            .rounded(theme.radius.lg)
            .children([
                toolbar,
                Separator::horizontal().build(arena, theme),
                body,
                Separator::horizontal().build(arena, theme),
                footer,
            ])
            .build(arena)
    }
}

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
    pub const fn new(label: &'a str, action: ActionId) -> Self {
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
    pub fn new(
        year: i32,
        month: u32,
        on_day_base: ActionId,
        on_prev_month: ActionId,
        on_next_month: ActionId,
    ) -> Self {
        Self {
            year,
            month: month.clamp(1, 12),
            start_day: None,
            end_day: None,
            presets: Vec::new(),
            on_day_base,
            on_prev_month,
            on_next_month,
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
    pub const fn on_clear(mut self, action: ActionId) -> Self {
        self.on_clear = Some(action);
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
                    .on_click(clear_act)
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
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .on_click(self.on_prev_month)
                    .build(arena, theme),
                text_semibold(
                    arena,
                    format!("{} {}", month_name(self.month), self.year),
                    c.text,
                    theme.type_scale.small,
                ),
                Button::new("›")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .on_click(self.on_next_month)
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
                    let cell = div()
                        .row()
                        .w(34.0)
                        .h(30.0)
                        .items_center()
                        .justify_center()
                        .bg(bg)
                        .hover_bg(if is_edge { c.accent } else { c.hover })
                        .rounded(if is_edge { theme.radius.sm } else { 2.0 })
                        .on_click(self.on_day_base + (d - 1) as u64)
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
                        .on_click(p.action)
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
            .children([summary_bar, body])
            .build(arena)
    }
}
