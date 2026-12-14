//! GitHub-style contribution calendar: one cell per day, one column per week.

use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div};

use super::{Align, Hit, Reveal, VizBase, label, line, rect};

const MONTH_LEN: [usize; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
const MONTH_NAME: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const SUN_ROW: [&str; 7] = ["S", "M", "T", "W", "T", "F", "S"];
const MON_ROW: [&str; 7] = ["M", "T", "W", "T", "F", "S", "S"];

/// Day the calendar grid starts on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weekday {
    /// Sunday.
    Sun = 0,
    /// Monday.
    Mon = 1,
    /// Tuesday.
    Tue = 2,
    /// Wednesday.
    Wed = 3,
    /// Thursday.
    Thu = 4,
    /// Friday.
    Fri = 5,
    /// Saturday.
    Sat = 6,
}

/// Daily counts laid out as a year of weeks.
#[derive(Debug, Clone)]
pub struct CalendarHeatmap {
    base: VizBase,
    counts: Vec<f32>,
    /// Weekday of `counts[0]` (0 = Sunday).
    first: u8,
    /// Month of `counts[0]` (0 = January).
    month0: u8,
    week_start: Weekday,
    fade_weekends: bool,
    hatch: bool,
    quarters: bool,
    link_legend: bool,
    cell: Option<f32>,
    loading: bool,
}

viz_common!(CalendarHeatmap);

impl CalendarHeatmap {
    /// Creates a calendar from one value per day, starting on Sunday in January.
    #[must_use]
    pub fn new(counts: impl IntoIterator<Item = f32>) -> Self {
        Self {
            base: VizBase::new(640.0, 150.0),
            counts: counts.into_iter().collect(),
            first: 0,
            month0: 0,
            week_start: Weekday::Sun,
            fade_weekends: false,
            hatch: false,
            quarters: false,
            link_legend: false,
            cell: None,
            loading: false,
        }
    }

    /// Sets the weekday and month (`0` = January) of the first count.
    #[must_use]
    pub fn starts(mut self, weekday: Weekday, month: u8) -> Self {
        self.first = weekday as u8;
        self.month0 = month % 12;
        self
    }

    /// Row 0 of the grid. Data stays Sunday-first; only the rows rotate.
    #[must_use]
    pub fn week_start(mut self, day: Weekday) -> Self {
        self.week_start = day;
        self
    }

    /// Draws Saturday and Sunday, and their labels, faded.
    #[must_use]
    pub fn fade_weekends(mut self, fade: bool) -> Self {
        self.fade_weekends = fade;
        self
    }

    /// Hatches the busiest level (4 or more) with diagonal stripes.
    #[must_use]
    pub fn hatch(mut self, hatch: bool) -> Self {
        self.hatch = hatch;
        self
    }

    /// Opens each calendar quarter with a gap, a line, and a label.
    #[must_use]
    pub fn quarters(mut self, quarters: bool) -> Self {
        self.quarters = quarters;
        self
    }

    /// Hovering a legend swatch dims every day outside that level.
    #[must_use]
    pub fn link_legend(mut self, link: bool) -> Self {
        self.link_legend = link;
        self
    }

    /// Fixed cell size in px. When the year is wider than the chart, the grid pans
    /// and the weekday labels stay put.
    ///
    /// shortcut: there is no horizontal scroll yet, so a wide year pans on its own.
    #[must_use]
    pub fn cell(mut self, px: f32) -> Self {
        self.cell = Some(px.max(2.0));
        self
    }

    /// Draws a shimmering skeleton instead of the counts.
    #[must_use]
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Emits the chart into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let fx = self.base.begin(arena, Reveal::Custom);
        let primary = self.base.primary(theme);
        let n = self.counts.len();
        let weeks = week_count(n, self.first).max(1);
        let gap_before = quarter_gaps(n, self.first, self.month0, self.quarters);
        let gap_n = gap_before.iter().filter(|g| **g).count();
        let (pad_l, pad_t, pad_b) = if self.base.labels {
            (28.0, 16.0, 22.0)
        } else {
            (2.0, 2.0, 2.0)
        };
        let view_w = (self.base.w - pad_l - 4.0).max(20.0);
        let avail_h = (self.base.h - pad_t - pad_b).max(4.0);
        let gap_w = if self.quarters { 16.0 } else { 0.0 };
        // Same 2px gap on both axes. Rows used to stretch across the chart height.
        let by_w = (view_w - gap_n as f32 * gap_w) / weeks as f32 - 2.0;
        let by_h = avail_h / 7.0 - 2.0;
        let cell = self
            .cell
            .unwrap_or(by_w.min(by_h).max(2.0))
            .clamp(2.0, by_h.max(2.0));
        let row_step = cell + 2.0;
        // Fit the canvas to the 7-row grid so taller `.size(w, h)` bounds never leave empty space.
        let content_h = (pad_t + 7.0 * row_step + pad_b).ceil();
        self.base.h = self.base.h.min(content_h).max(24.0);
        let step = row_step;
        let mut cursor = 0.0_f32;
        let mut week_x = vec![0.0; weeks];
        for w in 0..weeks {
            if gap_before[w] {
                cursor += gap_w;
            }
            week_x[w] = cursor;
            cursor += step;
        }
        let overflow = (cursor - 2.0 - view_w).max(0.0);
        // Smooth eased ping-pong pan when fixed cells exceed the available width.
        let pan = if self.cell.is_some() && overflow > 1.0 {
            smooth_pan(arena.loop_phase(20.0)) * overflow
        } else {
            0.0
        };
        let max = self.counts.iter().copied().fold(0.0_f32, f32::max).max(1.0);
        let pointer = arena.pointer_in(fx.key).map(|(x, y, _)| (x, y));
        let legend_level = self.legend_level(pointer, cell);
        let mut out = Vec::new();
        let mut grid_out = Vec::new();
        let mut hits = Vec::new();
        self.draw_days(
            arena,
            theme,
            fx.p,
            primary,
            &week_x,
            cell,
            pad_l,
            pad_t,
            row_step,
            pan,
            view_w,
            max,
            legend_level,
            pointer,
            &mut grid_out,
            &mut hits,
        );
        if self.base.labels {
            self.draw_chrome(
                arena,
                theme,
                &week_x,
                cell,
                pad_l,
                pan,
                view_w,
                row_step,
                &gap_before,
                &mut out,
                &mut grid_out,
                &mut hits,
            );
        }
        let viewport_h = (pad_t + 7.0 * row_step + 2.0).min(self.base.h);
        out.push(
            div()
                .absolute()
                .inset(Some(0.0), None, None, Some(pad_l))
                .w(view_w)
                .h(viewport_h)
                .clip()
                .children(grid_out)
                .build(arena),
        );
        if self.loading {
            out.push(label(
                arena,
                pad_l + view_w * 0.5,
                pad_t + row_step * 3.5,
                "Loading contributions",
                c.text_muted,
                Align::Center,
            ));
        }
        self.base.finish(arena, theme, fx, out, &hits)
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_days(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        reveal: f32,
        primary: Rgba,
        week_x: &[f32],
        cell: f32,
        pad_l: f32,
        pad_t: f32,
        row_step: f32,
        pan: f32,
        view_w: f32,
        max: f32,
        legend_level: Option<usize>,
        pointer: Option<(f32, f32)>,
        out: &mut Vec<NodeId>,
        hits: &mut Vec<Hit>,
    ) {
        let weeks = week_x.len().max(1) as f32;
        let monday = self.week_start == Weekday::Mon;
        for (i, v) in self.counts.iter().enumerate() {
            let abs = i + self.first as usize;
            let week = abs / 7;
            let sun_row = abs % 7;
            let row = if monday { (sun_row + 6) % 7 } else { sun_row };
            let local_x = week_x[week] - pan;
            if local_x + cell <= 0.0 || local_x >= view_w {
                continue;
            }
            let y = pad_t + row as f32 * row_step;
            let level = if self.loading { 0 } else { level(*v, max) };
            let mut col = level_color(theme, primary, level);
            if self.loading {
                let wave = (arena_wave(arena, weeks) - week as f32).abs();
                col = theme
                    .colors
                    .border
                    .with_alpha(if wave < 2.5 { 0.55 } else { 0.16 });
            } else if self.fade_weekends && (sun_row == 0 || sun_row == 6) {
                col = col.with_alpha(0.28);
            }
            if legend_level.is_some_and(|active| active != level) {
                col = col.with_alpha(0.16);
            }
            let phase = week as f32 / weeks;
            let show = ((reveal * 1.4 - phase) / 0.35).clamp(0.0, 1.0);
            col = col.with_alpha(col.a * show);
            let vx0 = (pad_l + local_x).max(pad_l);
            let vx1 = (pad_l + local_x + cell).min(pad_l + view_w);
            let vw = vx1 - vx0;
            let lift = pointer.is_some_and(|(px, py)| {
                vw > 0.0 && px >= vx0 && px <= vx1 && py >= y && py <= y + cell
            });
            let grow = if lift && self.link_legend { 1.6 } else { 0.0 };
            out.push(rect(
                arena,
                local_x - grow,
                y - grow,
                cell + grow * 2.0,
                cell + grow * 2.0,
                col,
                2.0,
            ));
            if self.hatch && level == 4 && !self.loading {
                let ink = theme.colors.canvas.with_alpha(0.55 * show);
                out.push(line(
                    arena,
                    (local_x + 1.0, y + cell * 0.7),
                    (local_x + cell * 0.7, y + 1.0),
                    1.0,
                    ink,
                ));
                out.push(line(
                    arena,
                    (local_x + cell * 0.35, y + cell - 1.0),
                    (local_x + cell - 1.0, y + cell * 0.35),
                    1.0,
                    ink,
                ));
            }
            if !self.loading && vw > 1.0 {
                let (month, day) = month_day(self.month0, i);
                hits.push(
                    Hit::rect(
                        vx0,
                        y,
                        vw,
                        cell,
                        format!("{} {}", MONTH_NAME[month], day + 1),
                    )
                    .num("Count", *v, col)
                    .num("Level", level as f32, col),
                );
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_chrome(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        week_x: &[f32],
        cell: f32,
        pad_l: f32,
        pan: f32,
        view_w: f32,
        row_step: f32,
        gap_before: &[bool],
        out: &mut Vec<NodeId>,
        grid_out: &mut Vec<NodeId>,
        hits: &mut Vec<Hit>,
    ) {
        let c = &theme.colors;
        let letters = if self.week_start == Weekday::Mon {
            MON_ROW
        } else {
            SUN_ROW
        };
        let show_all = self.fade_weekends || self.week_start == Weekday::Mon;
        for (row, letter) in letters.iter().enumerate() {
            if !show_all && row != 1 && row != 3 && row != 5 {
                continue;
            }
            let sun_row = if self.week_start == Weekday::Mon {
                (row + 1) % 7
            } else {
                row
            };
            let mut col = c.text_muted;
            if self.fade_weekends && (sun_row == 0 || sun_row == 6) {
                col = col.with_alpha(0.35);
            }
            let text = if show_all {
                letter
            } else if row == 1 {
                "Mon"
            } else if row == 3 {
                "Wed"
            } else {
                "Fri"
            };
            let y = 16.0 + row as f32 * row_step + cell * 0.5;
            out.push(label(arena, pad_l - 4.0, y, text, col, Align::End));
        }
        if !self.loading {
            self.month_labels(
                arena, theme, week_x, row_step, pan, view_w, gap_before, grid_out,
            );
            let total: f32 = self.counts.iter().sum();
            out.push(label(
                arena,
                pad_l,
                self.foot_y(cell),
                format!("{:.0} contributions", total),
                c.text_muted,
                Align::Start,
            ));
            self.legend(arena, theme, cell, out, hits);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn month_labels(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        week_x: &[f32],
        row_step: f32,
        pan: f32,
        view_w: f32,
        gap_before: &[bool],
        out: &mut Vec<NodeId>,
    ) {
        let c = &theme.colors;
        let mut last_month = usize::MAX;
        let mut last_wx = -100.0;
        for i in 0..self.counts.len() {
            let (month, day) = month_day(self.month0, i);
            if day != 0 || month == last_month {
                continue;
            }
            last_month = month;
            let week = (i + self.first as usize) / 7;
            let wx = week_x[week];
            if wx < last_wx + 26.0 {
                continue;
            }
            last_wx = wx;
            let x = wx - pan;
            if x + 36.0 <= 0.0 || x - 20.0 >= view_w {
                continue;
            }
            out.push(label(
                arena,
                x,
                6.0,
                MONTH_NAME[month],
                c.text_muted,
                Align::Start,
            ));
            if gap_before[week] {
                let gx = x - 8.0;
                out.push(line(
                    arena,
                    (gx, 16.0),
                    (gx, 16.0 + 7.0 * row_step),
                    1.0,
                    c.border,
                ));
                out.push(label(
                    arena,
                    gx - 10.0,
                    6.0,
                    format!("Q{}", month / 3 + 1),
                    c.text_muted,
                    Align::Start,
                ));
            }
        }
    }

    fn legend(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        cell: f32,
        out: &mut Vec<NodeId>,
        hits: &mut Vec<Hit>,
    ) {
        let c = &theme.colors;
        let primary = self.base.primary(theme);
        let sw = cell.clamp(8.0, 11.0);
        let legend_w = 36.0 + 5.0 * (sw + 3.0) + 28.0;
        let mut x = self.base.w - 4.0 - legend_w;
        let y = self.foot_y(cell);
        out.push(label(arena, x, y, "Less", c.text_muted, Align::Start));
        x += 32.0;
        for level in 0..5 {
            let col = level_color(theme, primary, level);
            out.push(rect(arena, x, y - sw * 0.5, sw, sw, col, 2.0));
            if self.link_legend {
                let name = ["None", "1", "2", "3", "4 or more"][level];
                hits.push(Hit::rect(x, y - sw * 0.5, sw, sw, name).num("Level", level as f32, col));
            }
            x += sw + 3.0;
        }
        out.push(label(arena, x + 4.0, y, "More", c.text_muted, Align::Start));
    }

    fn legend_level(&self, pointer: Option<(f32, f32)>, cell: f32) -> Option<usize> {
        let (px, py) = pointer.filter(|_| self.link_legend && self.base.labels)?;
        let sw = cell.clamp(8.0, 11.0);
        let legend_w = 36.0 + 5.0 * (sw + 3.0) + 28.0;
        let mut x = self.base.w - 4.0 - legend_w + 32.0;
        let y = self.foot_y(cell);
        for level in 0..5 {
            if px >= x && px <= x + sw && py >= y - sw * 0.5 && py <= y + sw * 0.5 {
                return Some(level);
            }
            x += sw + 3.0;
        }
        None
    }

    /// Contribution line and legend, sitting just under the packed rows.
    fn foot_y(&self, cell: f32) -> f32 {
        (16.0 + 7.0 * (cell + 2.0) + 6.0).min(self.base.h - 8.0)
    }
}

fn smooth_pan(p: f32) -> f32 {
    let dwell = 0.08;
    let span = 0.5 - dwell;
    let u = if p < dwell {
        0.0
    } else if p < 0.5 {
        (p - dwell) / span
    } else if p < 0.5 + dwell {
        1.0
    } else {
        1.0 - (p - 0.5 - dwell) / span
    };
    0.5 - 0.5 * (std::f32::consts::PI * u.clamp(0.0, 1.0)).cos()
}

fn arena_wave(arena: &mut UiArena, weeks: f32) -> f32 {
    arena.loop_phase(2.2) * (weeks + 4.0) - 2.0
}

/// Number of week columns covering `n` days that begin on weekday `first` (0 = Sunday).
pub(crate) fn week_count(n: usize, first: u8) -> usize {
    n.saturating_add(first as usize).div_ceil(7)
}

/// Discrete level `0..=4`. Zero is empty; the max count is level 4.
pub(crate) fn level(value: f32, max: f32) -> usize {
    if value <= 0.05 {
        0
    } else {
        ((value / max.max(1e-6)) * 4.0).ceil() as usize
    }
    .clamp(0, 4)
}

fn level_color(theme: &EayTheme, primary: Rgba, level: usize) -> Rgba {
    if level == 0 {
        theme.colors.border.with_alpha(0.45)
    } else {
        let t = [0.0, 0.35, 0.55, 0.78, 1.0][level];
        theme.colors.surface.lerp(primary, t)
    }
}

fn month_day(start_month: u8, index: usize) -> (usize, usize) {
    let mut month = start_month as usize % 12;
    let mut left = index;
    for _ in 0..24 {
        let len = MONTH_LEN[month];
        if left < len {
            return (month, left);
        }
        left -= len;
        month = (month + 1) % 12;
    }
    (month, 0)
}

fn quarter_gaps(n: usize, first: u8, start_month: u8, enabled: bool) -> Vec<bool> {
    let weeks = week_count(n, first).max(1);
    let mut gaps = vec![false; weeks];
    if !enabled {
        return gaps;
    }
    for i in 1..n {
        let (month, day) = month_day(start_month, i);
        if day == 0 && month % 3 == 0 {
            gaps[(i + first as usize) / 7] = true;
        }
    }
    gaps
}
