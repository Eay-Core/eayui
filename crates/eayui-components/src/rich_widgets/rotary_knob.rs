//! Pure-GPU SDF [`RotaryKnob`] dial control with `270°` arc sweep, tick marks, and drag scrubbing.

use std::borrow::Cow;
use std::f32::consts::{FRAC_PI_4, PI};

use eayui_core::{
    Action, ActionId, CursorStyle, EayTheme, GpuShape, NodeId, Rgba, UiArena, div, text_medium,
    text_semibold,
};

/// Diameter preset for [`RotaryKnob`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RotaryKnobSize {
    /// Compact 56 px control.
    Sm,
    /// Standard 76 px control.
    #[default]
    Md,
    /// Prominent 98 px control.
    Lg,
}

impl RotaryKnobSize {
    /// Outer diameter in logical pixels.
    #[must_use]
    pub const fn diameter(self) -> f32 {
        match self {
            Self::Sm => 56.0,
            Self::Md => 76.0,
            Self::Lg => 98.0,
        }
    }
}

/// Semantic arc fill tone for [`RotaryKnob`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RotaryKnobTone {
    /// Theme primary accent colour.
    #[default]
    Accent,
    /// Theme success colour.
    Success,
    /// Theme warning colour.
    Warning,
    /// Theme danger colour.
    Danger,
}

/// Optional style overrides for [`RotaryKnob`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RotaryKnobStyle {
    /// Override background track arc colour.
    pub track: Option<Rgba>,
    /// Override active arc & indicator colour.
    pub fill: Option<Rgba>,
    /// Override inner dial cap surface colour.
    pub cap_bg: Option<Rgba>,
    /// Override inner dial border colour.
    pub border: Option<Rgba>,
}

/// Resolved colours for [`RotaryKnob`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedRotaryKnobStyle {
    /// Inactive 270° track arc colour.
    pub track: Rgba,
    /// Active value arc & pointer dot colour.
    pub fill: Rgba,
    /// Center knob cap surface colour.
    pub cap_bg: Rgba,
    /// Center knob cap border colour.
    pub border: Rgba,
    /// Primary numeric readout colour.
    pub text: Rgba,
    /// Label & tick colour.
    pub text_muted: Rgba,
}

/// Pure style resolution for [`RotaryKnob`] using [`EayTheme`] tokens.
#[must_use]
pub fn resolve_rotary_knob_style(
    theme: &EayTheme,
    tone: RotaryKnobTone,
    overrides: RotaryKnobStyle,
) -> ResolvedRotaryKnobStyle {
    let default_fill = match tone {
        RotaryKnobTone::Accent => theme.colors.accent,
        RotaryKnobTone::Success => theme.colors.success,
        RotaryKnobTone::Warning => theme.colors.warning,
        RotaryKnobTone::Danger => theme.colors.danger,
    };
    ResolvedRotaryKnobStyle {
        track: overrides.track.unwrap_or(theme.colors.border),
        fill: overrides.fill.unwrap_or(default_fill),
        cap_bg: overrides.cap_bg.unwrap_or(theme.colors.elevated),
        border: overrides.border.unwrap_or(theme.colors.border),
        text: theme.colors.text,
        text_muted: theme.colors.text_muted,
    }
}

/// Maps a normalized pointer drag `(ratio_x, ratio_y)` to a value in `min..=max` with optional step.
///
/// Pulling upward (`ratio_y -> 0.0`) or rightward (`ratio_x -> 1.0`) increases the value.
#[must_use]
pub fn rotary_value_from_drag(
    ratio_x: f32,
    ratio_y: f32,
    min: f32,
    max: f32,
    step: Option<f32>,
) -> f32 {
    let span = (max - min).max(f32::EPSILON);
    let t =
        (0.65 * (1.0 - ratio_y.clamp(0.0, 1.0)) + 0.35 * ratio_x.clamp(0.0, 1.0)).clamp(0.0, 1.0);
    let raw = min + t * span;
    if let Some(st) = step
        && st > 0.0
    {
        (((raw - min) / st).round() * st + min).clamp(min, max)
    } else {
        raw.clamp(min, max)
    }
}

/// Interactive circular GPU SDF rotary dial for audio, synth, opacity, or numeric parameters.
pub struct RotaryKnob<'a> {
    value: f32,
    min: f32,
    max: f32,
    label: Option<Cow<'a, str>>,
    unit: Cow<'a, str>,
    precision: usize,
    size: RotaryKnobSize,
    tone: RotaryKnobTone,
    show_ticks: bool,
    disabled: bool,
    on_drag: Option<ActionId>,
    on_click: Option<ActionId>,
    style: RotaryKnobStyle,
}

impl<'a> RotaryKnob<'a> {
    /// Creates a rotary knob with initial `value` (default range `0.0..=100.0`).
    #[must_use]
    pub fn new(value: f32) -> Self {
        Self {
            value,
            min: 0.0,
            max: 100.0,
            label: None,
            unit: Cow::Borrowed(""),
            precision: 0,
            size: RotaryKnobSize::Md,
            tone: RotaryKnobTone::Accent,
            show_ticks: true,
            disabled: false,
            on_drag: None,
            on_click: None,
            style: RotaryKnobStyle::default(),
        }
    }

    /// Sets the inclusive numeric `[min, max]` range.
    #[must_use]
    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = if max > min { max } else { min + 1.0 };
        self
    }

    /// Sets an optional label displayed below the dial.
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets an optional unit suffix (e.g. `"%"`, `" dB"`, `" Hz"`).
    #[must_use]
    pub fn unit(mut self, unit: impl Into<Cow<'a, str>>) -> Self {
        self.unit = unit.into();
        self
    }

    /// Sets the number of decimal digits shown in the readout.
    #[must_use]
    pub fn precision(mut self, decimals: usize) -> Self {
        self.precision = decimals.min(3);
        self
    }

    /// Sets the knob diameter preset.
    #[must_use]
    pub fn size(mut self, size: RotaryKnobSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the semantic arc colour tone.
    #[must_use]
    pub fn tone(mut self, tone: RotaryKnobTone) -> Self {
        self.tone = tone;
        self
    }

    /// Enables or hides radial tick markers around the dial.
    #[must_use]
    pub fn show_ticks(mut self, show: bool) -> Self {
        self.show_ticks = show;
        self
    }

    /// Disables pointer scrubbing and click stepping.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Attaches a continuous drag scrubbing action (`EayApp::on_drag`).
    #[must_use]
    pub fn on_drag(mut self, action: impl Into<Action>) -> Self {
        self.on_drag = Some(action.into().id());
        self
    }

    /// Attaches a click step/reset action, delivered to `EayApp::update`.
    #[must_use]
    pub fn on_click(mut self, action: impl Into<Action>) -> Self {
        self.on_click = Some(action.into().id());
        self
    }

    /// Applies style overrides.
    #[must_use]
    pub fn style(mut self, style: RotaryKnobStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the rotary knob into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        if !self.disabled
            && crate::auto::is_auto(self.on_drag)
            && crate::auto::is_auto(self.on_click)
        {
            // Uncontrolled: the value lives in the arena (#191).
            let span = (self.max - self.min).max(f32::EPSILON);
            let mut r = ((self.value - self.min) / span).clamp(0.0, 1.0);
            let seed = ("rotary-knob", self.min.to_bits(), self.max.to_bits());
            self.on_drag = Some(crate::auto::ratio(arena, &mut r, seed));
            self.on_click = None;
            self.value = self.min + r * span;
        }
        let s = resolve_rotary_knob_style(theme, self.tone, self.style);
        let clamped = if self.value.is_finite() {
            self.value.clamp(self.min, self.max)
        } else {
            self.min
        };
        let norm = ((clamped - self.min) / (self.max - self.min).max(f32::EPSILON)).clamp(0.0, 1.0);
        let d = self.size.diameter();
        // 270-degree sweep starting at 135 deg (bottom-left) clockwise to 405 deg (bottom-right).
        let start_rad = 3.0 * FRAC_PI_4;
        let max_sweep = 1.5 * PI;
        let active_sweep = max_sweep * norm;

        let mut layers = Vec::with_capacity(14);
        layers.push(arc_layer(arena, d, 0.78, start_rad, max_sweep, s.track));
        if active_sweep > 0.01 {
            layers.push(arc_layer(arena, d, 0.78, start_rad, active_sweep, s.fill));
        }

        if self.show_ticks {
            let tick_r = d * 0.48;
            let center = d * 0.5;
            for i in 0..9 {
                let frac = i as f32 / 8.0;
                let ang = start_rad + frac * max_sweep;
                let tx = center + tick_r * ang.cos() - 1.5;
                let ty = center + tick_r * ang.sin() - 1.5;
                let active_tick = frac <= norm + 0.01;
                layers.push(
                    div()
                        .absolute()
                        .inset(Some(ty), None, None, Some(tx))
                        .w(3.0)
                        .h(3.0)
                        .rounded(1.5)
                        .bg(if active_tick {
                            s.fill.with_alpha(0.7)
                        } else {
                            s.text_muted.with_alpha(0.35)
                        })
                        .build(arena),
                );
            }
        }

        let cap_d = d * 0.64;
        let cap_off = (d - cap_d) * 0.5;
        let readout = format!("{:.*}", self.precision, clamped);
        let readout_full = format!("{readout}{}", self.unit);
        let font_sz = match self.size {
            RotaryKnobSize::Sm => theme.type_scale.caption - 1.0,
            RotaryKnobSize::Md => theme.type_scale.caption,
            RotaryKnobSize::Lg => theme.type_scale.small,
        };

        let cap = div()
            .absolute()
            .inset(Some(cap_off), None, None, Some(cap_off))
            .w(cap_d)
            .h(cap_d)
            .rounded(cap_d * 0.5)
            .bg(s.cap_bg)
            .border(1.0, s.border)
            .items_center()
            .justify_center()
            .child(text_semibold(arena, readout_full, s.text, font_sz))
            .build(arena);
        layers.push(cap);

        // Indicator dot orbiting near the rim of the inner cap.
        let dot_d = (d * 0.085).clamp(5.0, 8.0);
        let ind_r = cap_d * 0.37;
        let ang = start_rad + active_sweep;
        let dx = d * 0.5 + ind_r * ang.cos() - dot_d * 0.5;
        let dy = d * 0.5 + ind_r * ang.sin() - dot_d * 0.5;
        layers.push(
            div()
                .absolute()
                .inset(Some(dy), None, None, Some(dx))
                .w(dot_d)
                .h(dot_d)
                .rounded(dot_d * 0.5)
                .bg(s.fill)
                .build(arena),
        );

        let a11y_label = self.label.as_deref().unwrap_or("Rotary knob");
        if let Some(act) = self.on_drag.filter(|_| !self.disabled) {
            arena.bind_adjust(
                act,
                eayui_core::AdjustSpec {
                    ratio: norm,
                    step: 0.01,
                    page: 0.1,
                    rtl: false,
                },
            );
        }
        let mut dial = div().row().w(d).h(d).children(layers).accessible(
            eayui_core::Accessible::new(eayui_core::AccessRole::Slider, a11y_label)
                .value(format!("{:.1}", self.value))
                .numeric_range(
                    f64::from(self.value),
                    f64::from(self.min),
                    f64::from(self.max),
                )
                .disabled(self.disabled),
        );
        if self.disabled {
            dial = dial.opacity(0.45);
        } else {
            dial = dial.cursor(CursorStyle::Grab);
            if let Some(act) = self.on_drag {
                dial = dial.on_drag(Action::from_id(act));
            }
            if let Some(act) = self.on_click {
                dial = dial.on_click(Action::from_id(act));
            }
        }

        let mut col_kids = vec![dial.build(arena)];
        if let Some(lbl) = self.label {
            col_kids.push(text_medium(
                arena,
                lbl.as_ref(),
                s.text_muted,
                theme.type_scale.caption,
            ));
        }

        div()
            .col()
            .items_center()
            .gap(theme.space.xs)
            .children(col_kids)
            .build(arena)
    }
}

fn arc_layer(
    arena: &mut UiArena,
    size: f32,
    inner_ratio: f32,
    start_rad: f32,
    sweep_rad: f32,
    color: Rgba,
) -> NodeId {
    div()
        .absolute()
        .inset_all(0.0)
        .w(size)
        .h(size)
        .bg(color)
        .gpu_shape(GpuShape::Arc {
            inner_ratio,
            start_rad,
            sweep_rad,
            gap_px: 0.0,
            rounded_caps: true,
        })
        .build(arena)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_rotary_knob_style_respects_tones() {
        let theme = EayTheme::dark();
        let s =
            resolve_rotary_knob_style(&theme, RotaryKnobTone::Success, RotaryKnobStyle::default());
        assert_eq!(s.fill, theme.colors.success);
        assert_eq!(s.track, theme.colors.border);
    }

    #[test]
    fn rotary_knob_builds_and_maps_drag_ratios() {
        let theme = EayTheme::dark();
        let mut arena = UiArena::default();
        let id = RotaryKnob::new(64.0)
            .label("Gain")
            .unit("%")
            .on_drag(Action::from_id(500))
            .build(&mut arena, &theme);
        assert_eq!(arena.nodes[id].children.len(), 2);
        let v = rotary_value_from_drag(1.0, 0.0, 0.0, 100.0, Some(5.0));
        assert!((v - 100.0).abs() < 0.001);
    }
}
