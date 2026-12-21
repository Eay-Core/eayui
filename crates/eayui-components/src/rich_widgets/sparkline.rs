//! Ultra-compact inline GPU [`Sparkline`] trend visualization (`Line`, `Area`, and `Bars`).

use eayui_core::Action;
use std::borrow::Cow;

use eayui_core::{
    ActionId, CursorStyle, EayTheme, GpuShape, NodeId, Rgba, UiArena, div, text, text_medium,
    text_semibold,
};

/// Visual rendering mode for [`Sparkline`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SparklineVariant {
    /// Crisp connected anti-aliased GPU line segments.
    Line,
    /// Smooth GPU line topped over a translucent vertical-gradient area fill.
    #[default]
    Area,
    /// Compact vertical micro-bars.
    Bars,
}

/// Semantic colour tone for [`Sparkline`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SparklineTone {
    /// Primary theme accent.
    #[default]
    Accent,
    /// Positive trend green.
    Success,
    /// Caution amber.
    Warning,
    /// Negative trend crimson.
    Danger,
    /// Monochrome text tone.
    Neutral,
}

/// Optional style overrides for [`Sparkline`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SparklineStyle {
    /// Override stroke / bar fill colour.
    pub stroke: Option<Rgba>,
    /// Override area gradient top colour.
    pub fill: Option<Rgba>,
    /// Override reference baseline colour.
    pub baseline: Option<Rgba>,
}

/// Resolved colours for [`Sparkline`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedSparklineStyle {
    /// Primary series stroke or bar colour.
    pub stroke: Rgba,
    /// Translucent area fill top stop.
    pub fill_top: Rgba,
    /// Translucent area fill bottom stop.
    pub fill_bottom: Rgba,
    /// Optional dashed reference baseline colour.
    pub baseline: Rgba,
    /// Peak marker colour.
    pub peak: Rgba,
    /// Trough marker colour.
    pub trough: Rgba,
    /// Primary text colour.
    pub text: Rgba,
    /// Muted label text colour.
    pub text_muted: Rgba,
}

/// Pure style resolution for [`Sparkline`] using [`EayTheme`] tokens.
#[must_use]
pub fn resolve_sparkline_style(
    theme: &EayTheme,
    tone: SparklineTone,
    overrides: SparklineStyle,
) -> ResolvedSparklineStyle {
    let base = match tone {
        SparklineTone::Accent => theme.colors.accent,
        SparklineTone::Success => theme.colors.success,
        SparklineTone::Warning => theme.colors.warning,
        SparklineTone::Danger => theme.colors.danger,
        SparklineTone::Neutral => theme.colors.text,
    };
    let stroke = overrides.stroke.unwrap_or(base);
    ResolvedSparklineStyle {
        stroke,
        fill_top: overrides.fill.unwrap_or(stroke.with_alpha(0.28)),
        fill_bottom: stroke.with_alpha(0.01),
        baseline: overrides
            .baseline
            .unwrap_or(theme.colors.border.with_alpha(0.8)),
        peak: theme.colors.success,
        trough: theme.colors.danger,
        text: theme.colors.text,
        text_muted: theme.colors.text_muted,
    }
}

/// Computes the percentage delta between the first and last finite points in `values`.
#[must_use]
pub fn sparkline_delta(values: &[f32]) -> Option<f32> {
    let first = *values.first()?;
    let last = *values.last()?;
    if !first.is_finite() || !last.is_finite() || first.abs() < f32::EPSILON {
        return None;
    }
    Some(((last - first) / first.abs()) * 100.0)
}

/// Compact inline pure-GPU trend sparkline suitable for KPI cards, table cells, and headers.
pub struct Sparkline<'a> {
    values: &'a [f32],
    variant: SparklineVariant,
    tone: SparklineTone,
    width: f32,
    height: f32,
    stroke_width: f32,
    label: Option<Cow<'a, str>>,
    value_text: Option<Cow<'a, str>>,
    delta_text: Option<Cow<'a, str>>,
    show_baseline: bool,
    show_minmax: bool,
    show_endpoint: bool,
    selected: Option<usize>,
    on_select_base: Option<ActionId>,
    style: SparklineStyle,
}

impl<'a> Sparkline<'a> {
    /// Creates a new [`Sparkline`] plotting `values`.
    #[must_use]
    pub fn new(values: &'a [f32]) -> Self {
        Self {
            values,
            variant: SparklineVariant::Area,
            tone: SparklineTone::Accent,
            width: 180.0,
            height: 44.0,
            stroke_width: 2.0,
            label: None,
            value_text: None,
            delta_text: None,
            show_baseline: false,
            show_minmax: false,
            show_endpoint: true,
            selected: None,
            on_select_base: None,
            style: SparklineStyle::default(),
        }
    }

    /// Selects `Line`, `Area`, or `Bars` rendering mode.
    #[must_use]
    pub fn variant(mut self, variant: SparklineVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Selects the semantic colour tone.
    #[must_use]
    pub fn tone(mut self, tone: SparklineTone) -> Self {
        self.tone = tone;
        self
    }

    /// Sets the plot canvas dimensions in logical pixels.
    #[must_use]
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width.max(48.0);
        self.height = height.max(20.0);
        self
    }

    /// Sets the line thickness in logical pixels (`Line` / `Area` modes).
    #[must_use]
    pub fn stroke_width(mut self, px: f32) -> Self {
        self.stroke_width = px.clamp(1.0, 5.0);
        self
    }

    /// Sets an optional inline caption above the sparkline.
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets an optional primary formatted metric next to the label.
    #[must_use]
    pub fn value_text(mut self, value: impl Into<Cow<'a, str>>) -> Self {
        self.value_text = Some(value.into());
        self
    }

    /// Sets an optional delta badge (e.g. `"+14.2%"`).
    #[must_use]
    pub fn delta_text(mut self, delta: impl Into<Cow<'a, str>>) -> Self {
        self.delta_text = Some(delta.into());
        self
    }

    /// Draws a subtle dashed horizontal average reference line.
    #[must_use]
    pub fn show_baseline(mut self, show: bool) -> Self {
        self.show_baseline = show;
        self
    }

    /// Highlights the peak and trough points with coloured dots.
    #[must_use]
    pub fn show_minmax(mut self, show: bool) -> Self {
        self.show_minmax = show;
        self
    }

    /// Highlights the final data point with an accent dot.
    #[must_use]
    pub fn show_endpoint(mut self, show: bool) -> Self {
        self.show_endpoint = show;
        self
    }

    /// Highlights data point `idx` when inspecting a series.
    #[must_use]
    pub fn selected(mut self, idx: Option<usize>) -> Self {
        self.selected = idx;
        self
    }

    /// Dispatches `base + idx` when a point/bar column is clicked.
    #[must_use]
    pub fn on_select<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_select_base = Some(eayui_core::indexed(make));
        self
    }

    /// Applies style overrides.
    #[must_use]
    pub fn style(mut self, style: SparklineStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the sparkline into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_sparkline_style(theme, self.tone, self.style);
        let plot = self.build_plot(arena, &s);

        let has_header =
            self.label.is_some() || self.value_text.is_some() || self.delta_text.is_some();
        if !has_header {
            return plot;
        }

        let mut left = Vec::new();
        if let Some(lbl) = &self.label {
            left.push(text(
                arena,
                lbl.as_ref(),
                s.text_muted,
                theme.type_scale.caption,
            ));
        }
        if let Some(val) = &self.value_text {
            left.push(text_semibold(
                arena,
                val.as_ref(),
                s.text,
                theme.type_scale.small,
            ));
        }

        let mut hdr_kids = vec![
            div()
                .row()
                .items_center()
                .gap(theme.space.xs)
                .children(left)
                .build(arena),
        ];
        if let Some(delta) = &self.delta_text {
            hdr_kids.push(
                div()
                    .row()
                    .px(theme.space.xs)
                    .py(1.0)
                    .rounded(theme.radius.full)
                    .bg(s.stroke.with_alpha(0.14))
                    .child(text_medium(
                        arena,
                        delta.as_ref(),
                        s.stroke,
                        theme.type_scale.caption - 1.0,
                    ))
                    .build(arena),
            );
        }

        let header = div()
            .row()
            .w(self.width)
            .items_center()
            .justify_between()
            .children(hdr_kids)
            .build(arena);

        div()
            .col()
            .gap(theme.space.xs)
            .children([header, plot])
            .build(arena)
    }

    fn build_plot(&self, arena: &mut UiArena, s: &ResolvedSparklineStyle) -> NodeId {
        let n = self.values.len();
        if n == 0 {
            return div().w(self.width).h(self.height).build(arena);
        }

        let mut min_v = f32::INFINITY;
        let mut max_v = f32::NEG_INFINITY;
        let mut min_idx = 0usize;
        let mut max_idx = 0usize;
        let mut sum = 0.0f32;
        for (i, &raw) in self.values.iter().enumerate() {
            let v = if raw.is_finite() { raw } else { 0.0 };
            sum += v;
            if v < min_v {
                min_v = v;
                min_idx = i;
            }
            if v > max_v {
                max_v = v;
                max_idx = i;
            }
        }
        let span = (max_v - min_v).max(f32::EPSILON);
        let pad_y = 0.14;
        let y_norm = |v: f32| -> f32 {
            let clean = if v.is_finite() { v } else { min_v };
            let t = ((clean - min_v) / span).clamp(0.0, 1.0);
            (1.0 - pad_y) - t * (1.0 - 2.0 * pad_y)
        };

        let mut layers = Vec::new();
        if self.show_baseline {
            let avg_y = y_norm(sum / n as f32);
            layers.push(
                div()
                    .absolute()
                    .inset_all(0.0)
                    .w(self.width)
                    .h(self.height)
                    .bg(s.baseline)
                    .gpu_shape(GpuShape::Line {
                        p0: [0.0, avg_y],
                        p1: [1.0, avg_y],
                        thickness: 1.0,
                        dash: 4.0,
                    })
                    .build(arena),
            );
        }

        match self.variant {
            SparklineVariant::Bars => {
                let gap = 2.0;
                let bar_w = ((self.width - gap * (n.saturating_sub(1)) as f32) / n as f32).max(2.0);
                for (i, &v) in self.values.iter().enumerate() {
                    let clean = if v.is_finite() { v } else { min_v };
                    let frac = ((clean - min_v) / span).clamp(0.08, 1.0);
                    let bh = (self.height * frac).max(3.0);
                    let x = i as f32 * (bar_w + gap);
                    let is_sel = self.selected == Some(i);
                    let col = if is_sel {
                        s.stroke
                    } else if self.selected.is_some() {
                        s.stroke.with_alpha(0.45)
                    } else {
                        s.stroke.with_alpha(0.85)
                    };
                    let mut bar = div()
                        .absolute()
                        .inset(Some(self.height - bh), None, None, Some(x))
                        .w(bar_w)
                        .h(bh)
                        .rounded(bar_w.min(4.0) * 0.45)
                        .bg(col);
                    if let Some(base) = self.on_select_base {
                        bar = bar
                            .on_click(Action::from_id(base + i as ActionId))
                            .accessible(
                                eayui_core::Accessible::new(
                                    eayui_core::AccessRole::Button,
                                    format!("Point {}: {:.2}", i + 1, self.values[i]),
                                )
                                .selected(self.selected == Some(i)),
                            )
                            .cursor(CursorStyle::Pointer);
                    }
                    layers.push(bar.build(arena));
                }
            }
            SparklineVariant::Line | SparklineVariant::Area => {
                let denom = (n.saturating_sub(1)).max(1) as f32;
                let seg_w = self.width / denom;
                for i in 0..n.saturating_sub(1) {
                    let x0 = i as f32 / denom;
                    let x1 = (i + 1) as f32 / denom;
                    let y0 = y_norm(self.values[i]);
                    let y1 = y_norm(self.values[i + 1]);
                    if self.variant == SparklineVariant::Area {
                        layers.push(
                            div()
                                .absolute()
                                .inset(Some(0.0), None, None, Some(i as f32 * seg_w))
                                .w(seg_w + 0.5)
                                .h(self.height)
                                .bg(s.fill_top)
                                .gpu_shape(GpuShape::AreaTrap {
                                    y0,
                                    y1,
                                    bottom_color: s.fill_bottom,
                                })
                                .build(arena),
                        );
                    }
                    layers.push(
                        div()
                            .absolute()
                            .inset_all(0.0)
                            .w(self.width)
                            .h(self.height)
                            .bg(s.stroke)
                            .gpu_shape(GpuShape::Line {
                                p0: [x0, y0],
                                p1: [x1, y1],
                                thickness: self.stroke_width,
                                dash: 0.0,
                            })
                            .build(arena),
                    );
                }

                let dot = |arena: &mut UiArena, idx: usize, color: Rgba, size: f32| -> NodeId {
                    let px = (idx as f32 / denom) * self.width - size * 0.5;
                    let py = y_norm(self.values[idx]) * self.height - size * 0.5;
                    div()
                        .absolute()
                        .inset(Some(py), None, None, Some(px.clamp(0.0, self.width - size)))
                        .w(size)
                        .h(size)
                        .rounded(size * 0.5)
                        .bg(color)
                        .build(arena)
                };

                if self.show_minmax && n > 2 {
                    layers.push(dot(arena, max_idx, s.peak, 6.0));
                    layers.push(dot(arena, min_idx, s.trough, 6.0));
                }
                if self.show_endpoint {
                    layers.push(dot(arena, n - 1, s.stroke, 6.0));
                }
                if let Some(sel) = self.selected
                    && sel < n
                {
                    layers.push(dot(arena, sel, s.text, 7.0));
                }
                if let Some(base) = self.on_select_base {
                    let hit_w = self.width / n as f32;
                    for i in 0..n {
                        layers.push(
                            div()
                                .absolute()
                                .inset(Some(0.0), None, None, Some(i as f32 * hit_w))
                                .w(hit_w)
                                .h(self.height)
                                .cursor(CursorStyle::Pointer)
                                .on_click(Action::from_id(base + i as ActionId))
                                .accessible(
                                    eayui_core::Accessible::new(
                                        eayui_core::AccessRole::Button,
                                        format!("Point {}: {:.2}", i + 1, self.values[i]),
                                    )
                                    .selected(self.selected == Some(i)),
                                )
                                .build(arena),
                        );
                    }
                }
            }
        }

        div()
            .row()
            .w(self.width)
            .h(self.height)
            .children(layers)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_sparkline_style_and_delta() {
        let theme = EayTheme::dark();
        let s = resolve_sparkline_style(&theme, SparklineTone::Success, SparklineStyle::default());
        assert_eq!(s.stroke, theme.colors.success);
        let d = sparkline_delta(&[100.0, 125.0]).unwrap();
        assert!((d - 25.0).abs() < 0.01);
    }

    #[test]
    fn sparkline_builds_all_variants() {
        let theme = EayTheme::dark();
        let mut arena = UiArena::default();
        let data = [12.0, 18.0, 14.0, 24.0, 21.0, 32.0];
        let a = Sparkline::new(&data)
            .variant(SparklineVariant::Area)
            .label("Latency")
            .value_text("32 ms")
            .delta_text("+14%")
            .show_baseline(true)
            .show_minmax(true)
            .build(&mut arena, &theme);
        let b = Sparkline::new(&data)
            .variant(SparklineVariant::Bars)
            .build(&mut arena, &theme);
        assert_eq!(arena.nodes[a].children.len(), 2);
        assert_eq!(arena.nodes[b].children.len(), 6);
    }
}
