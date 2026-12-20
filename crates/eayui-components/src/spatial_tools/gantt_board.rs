use crate::BORDER_W;
use eayui_core::{
    Action, ActionId, CursorStyle, EayTheme, NodeId, Rgba, ScrollId, UiArena, div, text_medium,
    text_mono, text_semibold,
};
use std::borrow::Cow;

mod parts;
#[allow(unused_imports)]
pub use parts::*;

/// Semantic bar colour for a [`GanttTask`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GanttTaskTone {
    /// Theme accent fill.
    #[default]
    Accent,
    /// Completed / green fill.
    Success,
    /// In-review / amber fill.
    Warning,
    /// Blocked / red fill.
    Danger,
    /// Neutral slate fill.
    Neutral,
}

/// Time-scale granularity for [`GanttBoard`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GanttZoom {
    /// Compact 28px/day view.
    #[default]
    Days,
    /// Expanded 42px/day detailed view.
    Detailed,
    /// Wide 18px/day sprint overview.
    Sprint,
}

/// Single scheduled task or milestone row inside [`GanttBoard`].
#[derive(Debug, Clone)]
pub struct GanttTask<'a> {
    /// Unique short identifier (e.g. `"ENG-104"`).
    pub id: Cow<'a, str>,
    /// Human-readable task name.
    pub title: Cow<'a, str>,
    /// Assignee or squad label.
    pub owner: Cow<'a, str>,
    /// Zero-based start day offset from the timeline origin.
    pub start_day: f32,
    /// Task duration in days (ignored for milestones).
    pub duration_days: f32,
    /// Completion ratio (`0.0..=1.0`).
    pub progress: f32,
    /// Bar colour tone.
    pub tone: GanttTaskTone,
    /// When `true`, renders a milestone marker instead of a duration bar.
    pub milestone: bool,
    /// Optional upstream dependency ID label.
    pub depends_on: Option<Cow<'a, str>>,
}

/// Visual overrides for [`GanttBoard`].
#[derive(Debug, Clone, Copy, Default)]
pub struct GanttBoardStyle {
    /// Outer background override.
    pub bg: Option<Rgba>,
    /// Outer border override.
    pub border: Option<Rgba>,
    /// Outer corner radius override.
    pub radius: Option<f32>,
}

/// Resolved visual tokens for [`GanttBoard`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedGanttBoardStyle {
    /// Outer background.
    pub bg: Rgba,
    /// Outer border.
    pub border: Rgba,
    /// Corner radius.
    pub radius: f32,
}

/// Resolves theme tokens for [`GanttBoard`].
#[must_use]
pub fn resolve_gantt_board_style(
    theme: &EayTheme,
    style: GanttBoardStyle,
) -> ResolvedGanttBoardStyle {
    ResolvedGanttBoardStyle {
        bg: style.bg.unwrap_or(theme.colors.surface),
        border: style.border.unwrap_or(theme.colors.border),
        radius: style.radius.unwrap_or(theme.radius.lg),
    }
}

/// Interactive GPU project timeline and resource schedule board with horizontal scrolling.
pub struct GanttBoard<'a> {
    title: Cow<'a, str>,
    tasks: &'a [GanttTask<'a>],
    total_days: usize,
    today_day: f32,
    selected: Option<usize>,
    zoom: GanttZoom,
    scroll_x_id: ScrollId,
    on_select_base: Option<ActionId>,
    on_zoom_base: Option<ActionId>,
    on_advance_progress: Option<ActionId>,
    on_drag_base: Option<ActionId>,
    style: GanttBoardStyle,
}

impl<'a> GanttBoard<'a> {
    /// Creates a new [`GanttBoard`] over `tasks`.
    pub fn new(title: impl Into<Cow<'a, str>>, tasks: &'a [GanttTask<'a>]) -> Self {
        Self {
            title: title.into(),
            tasks,
            total_days: 20,
            today_day: 6.5,
            selected: Some(0),
            zoom: GanttZoom::Days,
            scroll_x_id: 0x6A47_0001,
            on_select_base: None,
            on_zoom_base: None,
            on_advance_progress: None,
            on_drag_base: None,
            style: GanttBoardStyle::default(),
        }
    }

    /// Sets total timeline days rendered.
    pub fn total_days(mut self, days: usize) -> Self {
        self.total_days = days.clamp(7, 60);
        self
    }

    /// Sets the vertical "Today" marker offset in days.
    pub fn today_day(mut self, day: f32) -> Self {
        self.today_day = day.max(0.0);
        self
    }

    /// Sets the selected task row index.
    pub fn selected(mut self, idx: Option<usize>) -> Self {
        self.selected = idx;
        self
    }

    /// Sets the timeline zoom level.
    pub fn zoom(mut self, zoom: GanttZoom) -> Self {
        self.zoom = zoom;
        self
    }

    /// Sets persistent horizontal scroll ID for the timeline grid.
    pub fn scroll_x_id(mut self, id: ScrollId) -> Self {
        self.scroll_x_id = id;
        self
    }

    /// Sets the message for selecting task `i`: `make(i)` for index `i` (`base + i`).
    pub fn on_select<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_select_base = Some(eayui_core::indexed(make));
        self
    }

    /// Sets the message for zoom buttons: `make(i)` for index `i` (`base + 0..3`).
    pub fn on_zoom<M: eayui_core::Message>(mut self, make: impl Fn(usize) -> M + 'static) -> Self {
        self.on_zoom_base = Some(eayui_core::indexed(make));
        self
    }

    /// Sets action to increment the selected task's progress by +10%.
    pub fn on_advance_progress(mut self, action: impl Into<Action>) -> Self {
        self.on_advance_progress = Some(action.into().id());
        self
    }

    /// Makes bars draggable: drag a bar (`base + i`) to move it, or its right edge
    /// (`base + GANTT_RESIZE_OFFSET + i`) to resize. Decode drops with [`gantt_edit`].
    pub fn on_drag<M: eayui_core::Message>(mut self, make: impl Fn(usize) -> M + 'static) -> Self {
        self.on_drag_base = Some(eayui_core::indexed(make));
        self
    }

    /// Applies style overrides.
    pub fn style(mut self, style: GanttBoardStyle) -> Self {
        self.style = style;
        self
    }

    /// Builds the interactive Gantt schedule board into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let s = resolve_gantt_board_style(theme, self.style);
        let day_w = self.zoom.day_width();
        let live = self.on_drag_base.and_then(|b| {
            let d = arena.active_drag()?;
            gantt_edit(&d, b, self.zoom, self.tasks.len())
        });
        let label_col_w = 210.0;
        let row_h = 38.0;
        let timeline_w = (self.total_days as f32) * day_w;

        // Top header bar
        let zoom_labels = ["Sprint", "Days", "Detail"];
        let active_z = match self.zoom {
            GanttZoom::Sprint => 0,
            GanttZoom::Days => 1,
            GanttZoom::Detailed => 2,
        };
        let mut zoom_btns = Vec::new();
        for (idx, lbl) in zoom_labels.iter().enumerate() {
            let sel = idx == active_z;
            let mut b = div()
                .px(8.0)
                .py(4.0)
                .rounded(theme.radius.sm)
                .bg(if sel { c.accent } else { c.canvas })
                .hover_bg(if sel { c.accent } else { c.hover })
                .child(text_medium(
                    arena,
                    *lbl,
                    if sel { c.on_accent } else { c.text_muted },
                    10.5,
                ));
            if let Some(base) = self.on_zoom_base {
                b = b.on_click(Action::from_id(base + idx as ActionId));
            }
            zoom_btns.push(b.build(arena));
        }
        if let Some(adv) = self.on_advance_progress {
            zoom_btns.push(
                div()
                    .px(8.0)
                    .py(4.0)
                    .rounded(theme.radius.sm)
                    .bg(c.accent.with_alpha(0.14))
                    .hover_bg(c.accent.with_alpha(0.22))
                    .border(BORDER_W, c.accent.with_alpha(0.35))
                    .on_click(Action::from_id(adv))
                    .child(text_medium(arena, "+10% Progress", c.accent, 10.5))
                    .build(arena),
            );
        }

        let avg_pct = if self.tasks.is_empty() {
            0
        } else {
            let sum: f32 = self.tasks.iter().map(|t| t.progress).sum();
            ((sum / self.tasks.len() as f32) * 100.0).round() as i32
        };

        let top_bar = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(12.0)
            .py(9.0)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .child(
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .child(text_semibold(arena, self.title.as_ref(), c.text, 13.0))
                    .child(
                        div()
                            .px(6.0)
                            .py(2.0)
                            .rounded(theme.radius.sm)
                            .bg(c.hover)
                            .child(text_mono(
                                arena,
                                format!("{} tasks · {}% avg", self.tasks.len(), avg_pct),
                                c.text_muted,
                                10.5,
                            ))
                            .build(arena),
                    )
                    .build(arena),
            )
            .child(
                div()
                    .row()
                    .items_center()
                    .gap(5.0)
                    .children(zoom_btns)
                    .build(arena),
            )
            .build(arena);

        // Left fixed task-list column
        let mut left_rows = vec![
            div()
                .row()
                .w(label_col_w)
                .h(30.0)
                .px(10.0)
                .items_center()
                .justify_between()
                .bg(c.canvas)
                .border(BORDER_W, s.border)
                .child(text_medium(arena, "Task / Owner", c.text_muted, 10.5))
                .child(text_mono(arena, "Done", c.text_muted, 10.0))
                .build(arena),
        ];
        for (idx, task) in self.tasks.iter().enumerate() {
            let is_sel = self.selected == Some(idx);
            let pct = (task.progress * 100.0).round() as i32;
            let mut row = div()
                .row()
                .w(label_col_w)
                .h(row_h)
                .px(10.0)
                .items_center()
                .justify_between()
                .bg(if is_sel {
                    c.accent.with_alpha(0.10)
                } else {
                    s.bg
                })
                .hover_bg(c.hover)
                .border(BORDER_W, s.border.with_alpha(0.5))
                .child(
                    div()
                        .col()
                        .gap(1.0)
                        .child(text_medium(arena, task.title.as_ref(), c.text, 11.5))
                        .child(text_mono(
                            arena,
                            format!("{} · {}", task.id, task.owner),
                            c.text_muted,
                            9.5,
                        ))
                        .build(arena),
                )
                .child(text_mono(
                    arena,
                    format!("{pct}%"),
                    if pct == 100 { c.success } else { c.text_muted },
                    10.0,
                ));
            if let Some(base) = self.on_select_base {
                row = row.on_click(Action::from_id(base + idx as ActionId));
            }
            left_rows.push(row.build(arena));
        }
        let left_col = div()
            .col()
            .w(label_col_w)
            .shrink_0()
            .children(left_rows)
            .build(arena);

        // Right horizontally scrollable timeline grid
        let mut day_headers = Vec::new();
        for d in 0..self.total_days {
            day_headers.push(
                div()
                    .w(day_w)
                    .h(30.0)
                    .shrink_0()
                    .row()
                    .items_center()
                    .justify_center()
                    .bg(c.canvas)
                    .border(BORDER_W, s.border.with_alpha(0.45))
                    .child(text_mono(arena, format!("D{}", d + 1), c.text_muted, 10.0))
                    .build(arena),
            );
        }
        let header_strip = div()
            .row()
            .w(timeline_w)
            .h(30.0)
            .children(day_headers)
            .build(arena);

        let body_h = (self.tasks.len() as f32) * row_h;
        let mut grid_layers = Vec::new();
        // Vertical day dividers
        for d in 0..self.total_days {
            grid_layers.push(
                div()
                    .absolute()
                    .inset(Some(0.0), None, Some(0.0), Some(d as f32 * day_w))
                    .w(1.0)
                    .bg(s.border.with_alpha(0.32))
                    .build(arena),
            );
        }
        // Row stripes & bars
        for (idx, task) in self.tasks.iter().enumerate() {
            let y = idx as f32 * row_h;
            let is_sel = self.selected == Some(idx);
            let tone_col = match task.tone {
                GanttTaskTone::Accent => c.accent,
                GanttTaskTone::Success => c.success,
                GanttTaskTone::Warning => c.warning,
                GanttTaskTone::Danger => c.danger,
                GanttTaskTone::Neutral => c.text_muted,
            };
            let mut row_bg = div()
                .absolute()
                .inset(Some(y), Some(0.0), None, Some(0.0))
                .h(row_h)
                .bg(if is_sel {
                    c.accent.with_alpha(0.07)
                } else if idx % 2 == 1 {
                    c.canvas.with_alpha(0.45)
                } else {
                    Rgba::rgba8(0, 0, 0, 0)
                })
                .border(BORDER_W, s.border.with_alpha(0.25));
            if let Some(base) = self.on_select_base {
                row_bg = row_bg.on_click(Action::from_id(base + idx as ActionId));
            }
            grid_layers.push(row_bg.build(arena));

            let live_row = live.filter(|e| e.index == idx);
            let dragging = live_row.is_some();
            let (start, dur) = match live_row {
                Some(e) => {
                    grid_layers.extend(drag_ghost(arena, theme, task, &e, (y, day_w), tone_col));
                    e.preview(task)
                }
                None => (task.start_day, task.duration_days),
            };
            let bx = start * day_w + 2.0;
            if task.milestone {
                let mut m = div()
                    .absolute()
                    .inset(Some(y + 9.0), None, None, Some(bx))
                    .px(8.0)
                    .h(20.0)
                    .row()
                    .items_center()
                    .rounded(theme.radius.full)
                    .bg(tone_col)
                    .child(text_mono(arena, format!("• {}", task.id), c.on_accent, 9.5));
                if let Some(base) = self.on_drag_base {
                    m = m
                        .on_drag(Action::from_id(base + idx as ActionId))
                        .cursor(CursorStyle::Grab);
                } else if let Some(base) = self.on_select_base {
                    m = m.on_click(Action::from_id(base + idx as ActionId));
                }
                if dragging {
                    m = m.box_shadow(theme.shadow.md).z_index(4);
                }
                grid_layers.push(m.build(arena));
            } else {
                let bw = (dur * day_w - 4.0).max(24.0);
                let fill_w = (bw * task.progress).clamp(0.0, bw);
                let mut bar = div()
                    .absolute()
                    .inset(Some(y + 7.0), None, None, Some(bx))
                    .w(bw)
                    .h(24.0)
                    .clip()
                    .rounded(theme.radius.sm)
                    .bg(tone_col.with_alpha(0.22))
                    .border(if is_sel { 1.5 } else { BORDER_W }, tone_col)
                    .child(
                        div()
                            .absolute()
                            .inset(Some(0.0), None, Some(0.0), Some(0.0))
                            .w(fill_w)
                            .bg(tone_col.with_alpha(0.85))
                            .build(arena),
                    )
                    .child(
                        div()
                            .row()
                            .w_full()
                            .h_full()
                            .px(6.0)
                            .items_center()
                            .child(text_medium(arena, task.id.as_ref(), c.on_accent, 9.5))
                            .build(arena),
                    );
                if let Some(base) = self.on_drag_base {
                    let grip =
                        resize_grip(arena, theme, base + GANTT_RESIZE_OFFSET + idx as ActionId);
                    bar = bar
                        .on_drag(Action::from_id(base + idx as ActionId))
                        .cursor(CursorStyle::Grab)
                        .child(grip);
                } else if let Some(base) = self.on_select_base {
                    bar = bar.on_click(Action::from_id(base + idx as ActionId));
                }
                if dragging {
                    bar = bar.box_shadow(theme.shadow.md).z_index(4);
                }
                grid_layers.push(bar.build(arena));
            }
        }

        // Today vertical line
        let today_x = (self.today_day * day_w).clamp(2.0, timeline_w - 2.0);
        grid_layers.push(
            div()
                .absolute()
                .inset(Some(0.0), None, Some(0.0), Some(today_x))
                .w(2.0)
                .bg(c.danger)
                .build(arena),
        );

        let timeline_body = div()
            .w(timeline_w)
            .h(body_h.max(row_h))
            .bg(c.canvas)
            .children(grid_layers)
            .build(arena);

        let right_scroll = div()
            .col()
            .grow(1.0)
            .scroll_x(self.scroll_x_id)
            .child(
                div()
                    .col()
                    .w(timeline_w)
                    .shrink_0()
                    .child(header_strip)
                    .child(timeline_body)
                    .build(arena),
            )
            .build(arena);

        // Selected task footer inspector
        let footer_text = if let Some(idx) = self.selected
            && let Some(t) = self.tasks.get(idx)
        {
            let dep = t
                .depends_on
                .as_deref()
                .map(|d| format!(" · depends on {d}"))
                .unwrap_or_default();
            format!(
                "{} — {} · Day {:.0}..{:.0} ({:.0}d) · {}% done{}",
                t.id,
                t.title,
                t.start_day + 1.0,
                t.start_day + t.duration_days + 1.0,
                t.duration_days,
                (t.progress * 100.0).round() as i32,
                dep
            )
        } else {
            "Shift+Wheel or trackpad scroll horizontally across days".to_string()
        };

        let footer = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(12.0)
            .py(6.0)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .child(text_mono(arena, footer_text, c.text_muted, 10.5))
            .child(text_mono(
                arena,
                format!("Today: D{:.0}", self.today_day + 1.0),
                c.danger,
                10.0,
            ))
            .build(arena);

        div()
            .col()
            .w_full()
            .clip()
            .rounded(s.radius)
            .border(BORDER_W, s.border)
            .bg(s.bg)
            .child(top_bar)
            .child(
                div()
                    .row()
                    .w_full()
                    .child(left_col)
                    .child(right_scroll)
                    .build(arena),
            )
            .child(footer)
            .build(arena)
    }
}
