//! Continuous and stepped range [`Slider`].

use crate::thumb::{Flex, Thumb, ThumbPose, tuned};
use crate::{BORDER_W, ControlSize, ControlState, FOCUS_RING_W};
use eayui_core::{
    Action, ActionId, EayTheme, NodeId, Rgba, Spring, UiArena, div, rubber_band, text_medium,
    text_mono,
};
use std::borrow::Cow;

const SLIDER_DEFAULT_WIDTH: f32 = 240.0;

// ---------------------------------------------------------------------------
// Slider
// ---------------------------------------------------------------------------

/// Normalizes `value` into `[0.0, 1.0]` within `[min, max]`.
///
/// Returns `0.0` when `max <= min` or inputs are non-finite.
#[must_use]
pub fn normalize_slider_ratio(value: f32, min: f32, max: f32) -> f32 {
    if !value.is_finite() || !min.is_finite() || !max.is_finite() || max <= min {
        return 0.0;
    }
    ((value - min) / (max - min)).clamp(0.0, 1.0)
}

/// Snaps `value` to `step` increments (when `step > 0.0`) and clamps to `[min, max]`.
#[must_use]
pub fn step_slider_value(value: f32, min: f32, max: f32, step: Option<f32>) -> f32 {
    if !min.is_finite() || !max.is_finite() || max <= min {
        return min;
    }
    let clamped = if value.is_finite() {
        value.clamp(min, max)
    } else {
        min
    };
    if let Some(s) = step
        && s.is_finite()
        && s > 0.0
    {
        let steps = ((clamped - min) / s).round();
        return (min + steps * s).clamp(min, max);
    }
    clamped
}

/// Converts a normalized `[0.0, 1.0]` pointer ratio into a stepped value within `[min, max]`.
#[must_use]
pub fn slider_value_from_ratio(ratio: f32, min: f32, max: f32, step: Option<f32>) -> f32 {
    if !min.is_finite() || !max.is_finite() || max <= min {
        return min;
    }
    let clamped_ratio = if ratio.is_finite() {
        ratio.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let raw = min + clamped_ratio * (max - min);
    step_slider_value(raw, min, max, step)
}

/// Per-instance style overrides for [`Slider`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SliderStyle {
    /// Override unfilled track colour.
    pub track_bg: Option<Rgba>,
    /// Override active fill colour.
    pub fill_bg: Option<Rgba>,
    /// Override thumb fill colour.
    pub thumb_bg: Option<Rgba>,
    /// Override thumb border / focus ring colour.
    pub thumb_border: Option<Rgba>,
    /// Override thumb border thickness in logical pixels.
    pub thumb_border_width: Option<f32>,
    /// Override track height in logical pixels.
    pub track_height: Option<f32>,
    /// Override thumb width in logical pixels.
    pub thumb_width: Option<f32>,
    /// Override thumb height in logical pixels.
    pub thumb_height: Option<f32>,
    /// Override label and readout text colour.
    pub fg: Option<Rgba>,
    /// Override label font size in logical pixels.
    pub font_size: Option<f32>,
}

/// Fully resolved visual properties for [`Slider`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedSliderStyle {
    /// Unfilled track colour.
    pub track_bg: Rgba,
    /// Active fill colour.
    pub fill_bg: Rgba,
    /// Thumb fill colour.
    pub thumb_bg: Rgba,
    /// Thumb border or focus ring colour.
    pub thumb_border: Rgba,
    /// Thumb border or focus ring thickness in logical pixels.
    pub thumb_border_width: f32,
    /// Track height in logical pixels.
    pub track_height: f32,
    /// Pill thumb width in logical pixels.
    pub thumb_width: f32,
    /// Pill thumb height in logical pixels.
    pub thumb_height: f32,
    /// Label text colour.
    pub fg: Rgba,
    /// Label font size in logical pixels.
    pub font_size: f32,
}

/// Pure style-resolution function for [`Slider`].
#[must_use]
pub fn resolve_slider_style(
    theme: &EayTheme,
    size: ControlSize,
    state: ControlState,
    overrides: SliderStyle,
) -> ResolvedSliderStyle {
    let c = &theme.colors;
    let (default_track_h, default_thumb_w, default_thumb_h, default_font) = match size {
        ControlSize::Sm => (4.0, 12.0, 12.0, theme.type_scale.small),
        ControlSize::Md => (6.0, 16.0, 16.0, theme.type_scale.body),
        ControlSize::Lg => (8.0, 20.0, 20.0, theme.type_scale.label),
    };

    let (default_track, default_fill, default_thumb, default_fg) = if state.disabled {
        (c.surface, c.border_strong, c.elevated, c.text_muted)
    } else {
        (c.elevated, c.accent, c.on_accent, c.text)
    };

    let (default_thumb_border, default_thumb_border_w) = if state.focused && !state.disabled {
        (c.focus_ring, FOCUS_RING_W)
    } else if state.disabled {
        (c.border, BORDER_W)
    } else {
        (c.accent, BORDER_W)
    };

    ResolvedSliderStyle {
        track_bg: overrides.track_bg.unwrap_or(default_track),
        fill_bg: overrides.fill_bg.unwrap_or(default_fill),
        thumb_bg: overrides.thumb_bg.unwrap_or(default_thumb),
        thumb_border: overrides.thumb_border.unwrap_or(default_thumb_border),
        thumb_border_width: overrides
            .thumb_border_width
            .unwrap_or(default_thumb_border_w),
        track_height: overrides.track_height.unwrap_or(default_track_h),
        thumb_width: overrides.thumb_width.unwrap_or(default_thumb_w),
        thumb_height: overrides.thumb_height.unwrap_or(default_thumb_h),
        fg: overrides.fg.unwrap_or(default_fg),
        font_size: overrides.font_size.unwrap_or(default_font),
    }
}

/// Continuous or stepped range slider with accent fill, pill thumb, and optional label/readout.
#[derive(Debug, Clone)]
pub struct Slider<'a> {
    value: f32,
    min: f32,
    max: f32,
    step: Option<f32>,
    width: f32,
    label: Option<Cow<'a, str>>,
    show_value: bool,
    size: ControlSize,
    state: ControlState,
    on_click: Option<ActionId>,
    on_change: Option<ActionId>,
    glass: bool,
    rtl: bool,
    style: SliderStyle,
}

impl<'a> Slider<'a> {
    /// Creates a new [`Slider`] for `value` within `[min, max]`.
    #[must_use]
    pub fn new(value: f32, min: f32, max: f32) -> Self {
        Self {
            value,
            min,
            max,
            step: None,
            width: SLIDER_DEFAULT_WIDTH,
            label: None,
            show_value: true,
            size: ControlSize::Md,
            state: ControlState::default(),
            on_click: None,
            on_change: None,
            glass: false,
            rtl: false,
            style: SliderStyle::default(),
        }
    }

    /// Right-to-left track: the minimum sits at the right edge and `ArrowLeft` raises the value.
    #[must_use]
    pub const fn rtl(mut self, rtl: bool) -> Self {
        self.rtl = rtl;
        self
    }

    /// Sets an optional quantization step (e.g. `5.0` or `0.1`).
    #[must_use]
    pub fn step(mut self, step: f32) -> Self {
        self.step = Some(step);
        self
    }

    /// Sets the track width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(48.0);
        self
    }

    /// Attaches an optional label rendered above the slider track.
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Controls whether the numeric value readout is displayed.
    #[must_use]
    pub fn show_value(mut self, show: bool) -> Self {
        self.show_value = show;
        self
    }

    /// Sets the control size tier (`Sm`, `Md`, `Lg`).
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the interactive [`ControlState`] (`focused`, `disabled`).
    #[must_use]
    pub fn state(mut self, state: ControlState) -> Self {
        self.state = state;
        self
    }

    /// Marks the slider as keyboard-focused.
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.state.focused = focused;
        self
    }

    /// Marks the slider as disabled (muted and non-interactive).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.state.disabled = disabled;
        self
    }

    /// Attaches a click action ID on the slider track (ignored when disabled).
    #[must_use]
    pub fn on_click(mut self, action: impl Into<Action>) -> Self {
        self.on_click = Some(action.into().id());
        self
    }

    /// Attaches a drag/seek action ID dispatched via `EayApp::on_drag(action, ratio_x, ratio_y)`.
    #[must_use]
    pub fn on_change(mut self, action: impl Into<Action>) -> Self {
        self.on_change = Some(action.into().id());
        self
    }

    /// Turns the thumb into a glass lens while it is dragged: it grows and
    /// shows the track and fill through it, then settles back on release.
    #[must_use]
    pub fn glass(mut self, glass: bool) -> Self {
        self.glass = glass;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: SliderStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the slider node tree into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        if !self.state.disabled
            && crate::auto::is_auto(self.on_change)
            && crate::auto::is_auto(self.on_click)
        {
            let span = self.max - self.min;
            let mut r = normalize_slider_ratio(self.value, self.min, self.max);
            let seed = ("slider", self.min.to_bits(), self.max.to_bits());
            self.on_change = Some(crate::auto::ratio(arena, &mut r, seed));
            self.on_click = None;
            self.value = self.min + r * span;
        }
        let s = resolve_slider_style(theme, self.size, self.state, self.style);
        let snapped = step_slider_value(self.value, self.min, self.max, self.step);
        let raw_ratio = normalize_slider_ratio(snapped, self.min, self.max);
        let interactive_act = self.on_change.or(self.on_click);
        let is_dragging = interactive_act.is_some()
            && arena.active_action == interactive_act
            && !self.state.disabled;
        let is_hovered = interactive_act.is_some()
            && arena.hovered_action == interactive_act
            && !self.state.disabled;
        let usable_w = (self.width - s.thumb_width).max(1.0);
        let pose = match interactive_act {
            Some(act) => {
                let key = 0x511D_0000_0000_0000 | act;
                let target = raw_ratio + slide_overshoot(arena, act) / usable_w;
                let thumb = Thumb {
                    key,
                    unit: usable_w,
                    rest: (s.thumb_width, s.thumb_height),
                    lifted: slider_lifted(&s, self.glass),
                    flex: Flex::Thumb,
                    hop: false,
                };
                let follow =
                    slider_follow(arena, &thumb, target, is_dragging && self.step.is_none());
                thumb.step(arena, target, follow, is_dragging)
            }
            None => ThumbPose {
                pos: raw_ratio,
                lift: 0.0,
                size: (s.thumb_width, s.thumb_height),
            },
        };

        let rail_h = s.thumb_height.max(22.0);
        let thumb_x = usable_w * pose.pos + s.thumb_width * 0.5;
        let max_fill = self.width.max(s.track_height);
        let fill_w = thumb_x.clamp(s.track_height, max_fill);
        let track_top = ((rail_h - s.track_height) * 0.5).max(0.0);
        let (thumb_w, thumb_h) = pose.size;

        let fill = div()
            .w(fill_w)
            .h(s.track_height)
            .bg(s.fill_bg)
            .rounded(theme.radius.full)
            .build(arena);

        let track = div()
            .row()
            .absolute()
            .inset(Some(track_top), None, None, Some(0.0))
            .w(self.width)
            .h(s.track_height)
            .bg(s.track_bg)
            .border(BORDER_W, theme.colors.border)
            .rounded(theme.radius.full)
            .clip()
            .child(fill)
            .build(arena);

        let thumb_border_w = if is_dragging || is_hovered {
            FOCUS_RING_W
        } else {
            s.thumb_border_width
        };
        let thumb_border = if is_dragging {
            theme.colors.focus_ring
        } else {
            s.thumb_border
        };

        let lens = if self.glass { pose.lift } else { 0.0 };
        // The ring fades with the fill so the held thumb is all lens.
        let ring = thumb_border.with_alpha(thumb_border.a * crate::lens_pose(lens, 0.0).0);
        let thumb = div()
            .absolute()
            .inset(
                Some((rail_h - thumb_h) * 0.5),
                None,
                None,
                Some(thumb_x - thumb_w * 0.5),
            )
            .w(thumb_w)
            .h(thumb_h)
            .border(thumb_border_w, ring)
            .rounded(theme.radius.full)
            .box_shadow(theme.shadow.sm);
        let thumb =
            crate::glass_lens::lens_thumb(arena, thumb, s.thumb_bg, lens, thumb_h).build(arena);

        let mut slider_rail = div().row().w(self.width).h(rail_h).children([track, thumb]);

        if !self.state.disabled {
            if let Some(action) = self.on_change {
                slider_rail = slider_rail.on_drag(Action::from_id(action));
            } else if let Some(action) = self.on_click {
                slider_rail = slider_rail.on_click(Action::from_id(action));
            }
        }

        if let Some(act) = interactive_act.filter(|_| !self.state.disabled) {
            let span = (self.max - self.min).max(f32::EPSILON);
            let step = self.step.filter(|s| *s > 0.0).map_or(0.01, |s| s / span);
            arena.bind_adjust(
                act,
                eayui_core::AdjustSpec {
                    ratio: raw_ratio,
                    step,
                    page: (step * 10.0).min(1.0),
                    rtl: self.rtl,
                },
            );
        }

        let rail_node = slider_rail
            .accessible(
                eayui_core::Accessible::new(
                    eayui_core::AccessRole::Slider,
                    self.label.as_deref().unwrap_or("Slider"),
                )
                .value(format!("{snapped:.1}"))
                .numeric_range(f64::from(snapped), f64::from(self.min), f64::from(self.max))
                .disabled(self.state.disabled),
            )
            .build(arena);

        if self.label.is_none() && !self.show_value {
            return rail_node;
        }

        let mut header_children = Vec::new();
        if let Some(lbl) = self.label {
            header_children.push(text_medium(arena, lbl, s.fg, s.font_size));
        }
        header_children.push(div().grow(1.0).build(arena));
        if self.show_value {
            let formatted = if (snapped.fract()).abs() < 1e-4 {
                format!("{snapped:.0}")
            } else {
                format!("{snapped:.1}")
            };
            header_children.push(text_mono(
                arena,
                formatted,
                theme.colors.text_secondary,
                theme.type_scale.small,
            ));
        }

        let header = div()
            .row()
            .items_center()
            .w(self.width)
            .children(header_children)
            .build(arena);

        div()
            .col()
            .gap(theme.space.xs)
            .children([header, rail_node])
            .build(arena)
    }
}

/// Size of a held slider thumb.
pub(super) fn slider_lifted(s: &ResolvedSliderStyle, glass: bool) -> (f32, f32) {
    let (w, h) = if glass { (2.0, 1.5) } else { (1.3, 1.2) };
    (s.thumb_width * w, s.thumb_height * h)
}

/// Pixels the thumb gives past the end of the rail while `action` is dragged beyond it.
pub(super) fn slide_overshoot(arena: &UiArena, action: ActionId) -> f32 {
    let drag = arena.drag.filter(|d| d.source == action);
    drag.map_or(0.0, |d| {
        let b = d.source_bounds;
        rubber_band(d.pos.0 - d.pos.0.clamp(b.x, b.x + b.width), 10.0)
    })
}

/// Tight under the finger, loose while catching up after a press elsewhere.
pub(super) fn slider_follow(arena: &UiArena, thumb: &Thumb, target: f32, held: bool) -> Spring {
    if !held {
        return tuned(0.30, 0.82);
    }
    let gap = (Thumb::now(arena, thumb.key, target) - target).abs() * thumb.unit;
    let t = ((gap / thumb.lifted.0 - 0.4) / 1.2).clamp(0.0, 1.0);
    tuned(0.085 + 0.16 * t * t * (3.0 - 2.0 * t), 0.92)
}
