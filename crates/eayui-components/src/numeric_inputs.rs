//! Numeric and multi-line form controls: [`Slider`], [`Stepper`], and [`TextArea`].

use std::borrow::Cow;

use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena, div, text};

use crate::{BORDER_W, ControlSize, ControlState, FOCUS_RING_W};

/// Default track width for [`Slider`] in logical pixels.
const SLIDER_DEFAULT_WIDTH: f32 = 240.0;
/// Caret bar width in logical pixels for [`TextArea`].
const TEXTAREA_CARET_W: f32 = 2.0;
/// Line-height multiplier used to derive [`TextArea`] height from `min_rows`.
const TEXTAREA_LINE_HEIGHT_FACTOR: f32 = 1.45;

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
            style: SliderStyle::default(),
        }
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
    pub fn on_click(mut self, action: ActionId) -> Self {
        self.on_click = Some(action);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: SliderStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the slider node tree into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_slider_style(theme, self.size, self.state, self.style);
        let snapped = step_slider_value(self.value, self.min, self.max, self.step);
        let raw_ratio = normalize_slider_ratio(snapped, self.min, self.max);
        let ratio = if let Some(act) = self.on_click {
            arena.animate_value(0x511D_0000_0000_0000 | act, raw_ratio)
        } else {
            raw_ratio
        };

        let usable_w = (self.width - s.thumb_width).max(0.0);
        let thumb_left = usable_w * ratio;
        let fill_w = (thumb_left + s.thumb_width * 0.5).clamp(s.track_height, self.width);
        let track_top = ((s.thumb_height - s.track_height) * 0.5).max(0.0);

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
            .child(fill)
            .build(arena);

        let thumb = div()
            .absolute()
            .inset(Some(0.0), None, None, Some(thumb_left))
            .w(s.thumb_width)
            .h(s.thumb_height)
            .bg(s.thumb_bg)
            .border(s.thumb_border_width, s.thumb_border)
            .rounded(theme.radius.full)
            .build(arena);

        let mut slider_rail = div()
            .row()
            .w(self.width)
            .h(s.thumb_height)
            .children([track, thumb]);

        if !self.state.disabled
            && let Some(action) = self.on_click
        {
            slider_rail = slider_rail.on_click(action);
        }

        let rail_node = slider_rail.build(arena);

        if self.label.is_none() && !self.show_value {
            return rail_node;
        }

        let mut header_children = Vec::new();
        if let Some(lbl) = self.label {
            header_children.push(text(arena, lbl, s.fg, s.font_size));
        }
        header_children.push(div().grow(1.0).build(arena));
        if self.show_value {
            let formatted = if (snapped.fract()).abs() < 1e-4 {
                format!("{snapped:.0}")
            } else {
                format!("{snapped:.1}")
            };
            header_children.push(text(
                arena,
                formatted,
                theme.colors.text_secondary,
                theme.type_scale.small,
            ));
        }

        let header = div()
            .row()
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

// ---------------------------------------------------------------------------
// Stepper
// ---------------------------------------------------------------------------

/// Clamps `value` to `[min, max]` (swapping if `min > max`).
#[must_use]
pub fn clamp_stepper_value(value: i64, min: i64, max: i64) -> i64 {
    let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
    value.clamp(lo, hi)
}

/// Per-instance style overrides for [`Stepper`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StepperStyle {
    /// Override outer container background colour.
    pub bg: Option<Rgba>,
    /// Override button surface colour.
    pub button_bg: Option<Rgba>,
    /// Override button hover colour.
    pub button_hover_bg: Option<Rgba>,
    /// Override border / focus ring colour.
    pub border: Option<Rgba>,
    /// Override border / focus ring width in logical pixels.
    pub border_width: Option<f32>,
    /// Override value and button text colour.
    pub fg: Option<Rgba>,
    /// Override muted text colour for disabled bounds.
    pub disabled_fg: Option<Rgba>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override button square size in logical pixels.
    pub button_size: Option<f32>,
    /// Override readout font size in logical pixels.
    pub font_size: Option<f32>,
}

/// Fully resolved visual properties for [`Stepper`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedStepperStyle {
    /// Outer container background colour.
    pub bg: Rgba,
    /// Step button background colour.
    pub button_bg: Rgba,
    /// Step button hover colour, if interactive.
    pub button_hover_bg: Option<Rgba>,
    /// Outer border / focus ring colour.
    pub border: Rgba,
    /// Outer border / focus ring width in logical pixels.
    pub border_width: f32,
    /// Active foreground colour.
    pub fg: Rgba,
    /// Disabled foreground colour.
    pub disabled_fg: Rgba,
    /// Outer corner radius in logical pixels.
    pub radius: f32,
    /// Step button side length in logical pixels.
    pub button_size: f32,
    /// Value readout font size in logical pixels.
    pub font_size: f32,
}

/// Pure style-resolution function for [`Stepper`].
#[must_use]
pub fn resolve_stepper_style(
    theme: &EayTheme,
    size: ControlSize,
    state: ControlState,
    overrides: StepperStyle,
) -> ResolvedStepperStyle {
    let c = &theme.colors;
    let (default_btn_size, default_font) = match size {
        ControlSize::Sm => (24.0, theme.type_scale.small),
        ControlSize::Md => (30.0, theme.type_scale.body),
        ControlSize::Lg => (36.0, theme.type_scale.label),
    };

    let (default_bg, default_btn_bg, default_hover, default_fg) = if state.disabled {
        (c.surface, c.surface, None, c.text_muted)
    } else {
        (c.surface, c.elevated, Some(c.hover), c.text)
    };

    let (default_border, default_border_w) = if state.focused && !state.disabled {
        (c.focus_ring, FOCUS_RING_W)
    } else {
        (c.border, BORDER_W)
    };

    ResolvedStepperStyle {
        bg: overrides.bg.unwrap_or(default_bg),
        button_bg: overrides.button_bg.unwrap_or(default_btn_bg),
        button_hover_bg: overrides.button_hover_bg.or(default_hover),
        border: overrides.border.unwrap_or(default_border),
        border_width: overrides.border_width.unwrap_or(default_border_w),
        fg: overrides.fg.unwrap_or(default_fg),
        disabled_fg: overrides.disabled_fg.unwrap_or(c.text_muted),
        radius: overrides.radius.unwrap_or(theme.radius.md),
        button_size: overrides.button_size.unwrap_or(default_btn_size),
        font_size: overrides.font_size.unwrap_or(default_font),
    }
}

/// Numeric `-` / `+` stepper with min/max clamping and automatic disabled bounds.
#[derive(Debug, Clone)]
pub struct Stepper<'a> {
    value: i64,
    min: i64,
    max: i64,
    label: Option<Cow<'a, str>>,
    size: ControlSize,
    state: ControlState,
    on_decrement: Option<ActionId>,
    on_increment: Option<ActionId>,
    style: StepperStyle,
}

impl<'a> Stepper<'a> {
    /// Creates a new [`Stepper`] with `value` clamped to `[min, max]`.
    #[must_use]
    pub fn new(value: i64, min: i64, max: i64) -> Self {
        Self {
            value,
            min,
            max,
            label: None,
            size: ControlSize::Md,
            state: ControlState::default(),
            on_decrement: None,
            on_increment: None,
            style: StepperStyle::default(),
        }
    }

    /// Attaches an optional label beside the stepper.
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = Some(label.into());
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

    /// Marks the stepper as keyboard-focused.
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.state.focused = focused;
        self
    }

    /// Marks the stepper as disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.state.disabled = disabled;
        self
    }

    /// Attaches the action fired when `-` is clicked (disabled at `min`).
    #[must_use]
    pub fn on_decrement(mut self, action: ActionId) -> Self {
        self.on_decrement = Some(action);
        self
    }

    /// Attaches the action fired when `+` is clicked (disabled at `max`).
    #[must_use]
    pub fn on_increment(mut self, action: ActionId) -> Self {
        self.on_increment = Some(action);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: StepperStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the stepper node tree into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_stepper_style(theme, self.size, self.state, self.style);
        let (lo, hi) = if self.min <= self.max {
            (self.min, self.max)
        } else {
            (self.max, self.min)
        };
        let clamped = clamp_stepper_value(self.value, lo, hi);
        let can_dec = !self.state.disabled && clamped > lo;
        let can_inc = !self.state.disabled && clamped < hi;

        let dec_txt = text(
            arena,
            "-",
            if can_dec { s.fg } else { s.disabled_fg },
            s.font_size,
        );
        let mut dec_btn = div()
            .row()
            .items_center()
            .justify_center()
            .w(s.button_size)
            .h(s.button_size)
            .bg(if can_dec {
                s.button_bg
            } else {
                theme.colors.surface
            })
            .rounded(theme.radius.sm)
            .child(dec_txt);
        if can_dec {
            if let Some(hbg) = s.button_hover_bg {
                dec_btn = dec_btn.hover_bg(hbg);
            }
            if let Some(act) = self.on_decrement {
                dec_btn = dec_btn.on_click(act);
            }
        }
        let dec_node = dec_btn.build(arena);

        let val_txt = text(arena, clamped.to_string(), s.fg, s.font_size);
        let val_box = div()
            .row()
            .px(theme.space.md)
            .py(theme.space.xs)
            .child(val_txt)
            .build(arena);

        let inc_txt = text(
            arena,
            "+",
            if can_inc { s.fg } else { s.disabled_fg },
            s.font_size,
        );
        let mut inc_btn = div()
            .row()
            .items_center()
            .justify_center()
            .w(s.button_size)
            .h(s.button_size)
            .bg(if can_inc {
                s.button_bg
            } else {
                theme.colors.surface
            })
            .rounded(theme.radius.sm)
            .child(inc_txt);
        if can_inc {
            if let Some(hbg) = s.button_hover_bg {
                inc_btn = inc_btn.hover_bg(hbg);
            }
            if let Some(act) = self.on_increment {
                inc_btn = inc_btn.on_click(act);
            }
        }
        let inc_node = inc_btn.build(arena);

        let control = div()
            .row()
            .items_center()
            .gap(theme.space.xs)
            .p(theme.space.xs)
            .bg(s.bg)
            .border(s.border_width, s.border)
            .rounded(s.radius)
            .children([dec_node, val_box, inc_node])
            .build(arena);

        if let Some(lbl) = self.label {
            let lbl_node = text(arena, lbl, s.fg, s.font_size);
            return div()
                .row()
                .items_center()
                .gap(theme.space.md)
                .children([lbl_node, control])
                .build(arena);
        }

        control
    }
}

// ---------------------------------------------------------------------------
// TextArea
// ---------------------------------------------------------------------------

/// Computes the minimum logical height of a [`TextArea`] from `min_rows`,
/// `font_size`, and vertical padding.
#[must_use]
pub fn compute_text_area_height(min_rows: usize, font_size: f32, pad_y: f32) -> f32 {
    let rows = min_rows.max(1) as f32;
    let line_h = (font_size * TEXTAREA_LINE_HEIGHT_FACTOR).max(font_size);
    rows * line_h + pad_y * 2.0
}

/// Per-instance style overrides for [`TextArea`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TextAreaStyle {
    /// Override background fill colour.
    pub bg: Option<Rgba>,
    /// Override hover background colour.
    pub hover_bg: Option<Rgba>,
    /// Override text colour.
    pub fg: Option<Rgba>,
    /// Override border / focus ring colour.
    pub border: Option<Rgba>,
    /// Override border / focus ring thickness in logical pixels.
    pub border_width: Option<f32>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override horizontal inner padding in logical pixels.
    pub pad_x: Option<f32>,
    /// Override vertical inner padding in logical pixels.
    pub pad_y: Option<f32>,
    /// Override text font size in logical pixels.
    pub font_size: Option<f32>,
    /// Override explicit container height in logical pixels.
    pub height: Option<f32>,
}

/// Fully resolved visual properties for [`TextArea`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedTextAreaStyle {
    /// Background fill colour.
    pub bg: Rgba,
    /// Hover background colour, if interactive.
    pub hover_bg: Option<Rgba>,
    /// Text foreground colour.
    pub fg: Rgba,
    /// Border or focus ring colour.
    pub border: Rgba,
    /// Border or focus ring thickness in logical pixels.
    pub border_width: f32,
    /// Corner radius in logical pixels.
    pub radius: f32,
    /// Horizontal inner padding in logical pixels.
    pub pad_x: f32,
    /// Vertical inner padding in logical pixels.
    pub pad_y: f32,
    /// Text font size in logical pixels.
    pub font_size: f32,
    /// Container height in logical pixels.
    pub height: f32,
}

/// Pure style-resolution function for [`TextArea`].
#[must_use]
pub fn resolve_text_area_style(
    theme: &EayTheme,
    size: ControlSize,
    state: ControlState,
    invalid: bool,
    is_empty: bool,
    min_rows: usize,
    overrides: TextAreaStyle,
) -> ResolvedTextAreaStyle {
    let c = &theme.colors;
    let (default_px, default_py, default_font) = match size {
        ControlSize::Sm => (theme.space.sm, theme.space.xs, theme.type_scale.small),
        ControlSize::Md => (theme.space.md, theme.space.sm, theme.type_scale.body),
        ControlSize::Lg => (theme.space.lg, theme.space.md, theme.type_scale.label),
    };

    let bg = if state.disabled {
        c.surface
    } else {
        c.elevated
    };
    let hover_bg = if state.disabled { None } else { Some(c.hover) };
    let fg = if state.disabled || is_empty {
        c.text_muted
    } else {
        c.text
    };

    let (border, border_width) = if invalid {
        (
            c.danger,
            if state.focused {
                FOCUS_RING_W
            } else {
                BORDER_W
            },
        )
    } else if state.focused && !state.disabled {
        (c.focus_ring, FOCUS_RING_W)
    } else {
        (c.border, BORDER_W)
    };

    let pad_y = overrides.pad_y.unwrap_or(default_py);
    let font_size = overrides.font_size.unwrap_or(default_font);
    let default_height = compute_text_area_height(min_rows, font_size, pad_y);

    ResolvedTextAreaStyle {
        bg: overrides.bg.unwrap_or(bg),
        hover_bg: overrides.hover_bg.or(hover_bg),
        fg: overrides.fg.unwrap_or(fg),
        border: overrides.border.unwrap_or(border),
        border_width: overrides.border_width.unwrap_or(border_width),
        radius: overrides.radius.unwrap_or(theme.radius.md),
        pad_x: overrides.pad_x.unwrap_or(default_px),
        pad_y,
        font_size,
        height: overrides.height.unwrap_or(default_height),
    }
}

/// Multi-line text input container with configurable `min_rows`, caret, focus ring, and invalid state.
#[derive(Debug, Clone)]
pub struct TextArea<'a> {
    value: Cow<'a, str>,
    placeholder: Cow<'a, str>,
    label: Option<Cow<'a, str>>,
    hint: Option<Cow<'a, str>>,
    min_rows: usize,
    width: Option<f32>,
    size: ControlSize,
    state: ControlState,
    invalid: bool,
    on_click: Option<ActionId>,
    style: TextAreaStyle,
}

impl<'a> TextArea<'a> {
    /// Creates a new [`TextArea`] displaying `value` (or `placeholder` when empty).
    #[must_use]
    pub fn new(value: impl Into<Cow<'a, str>>) -> Self {
        Self {
            value: value.into(),
            placeholder: Cow::Borrowed(""),
            label: None,
            hint: None,
            min_rows: 3,
            width: None,
            size: ControlSize::Md,
            state: ControlState::default(),
            invalid: false,
            on_click: None,
            style: TextAreaStyle::default(),
        }
    }

    /// Sets the placeholder text shown when `value` is empty.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets an optional label rendered above the text area.
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets an optional helper or validation message rendered below the text area.
    #[must_use]
    pub fn hint(mut self, hint: impl Into<Cow<'a, str>>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Sets the minimum visible row count (default `3`).
    #[must_use]
    pub fn min_rows(mut self, rows: usize) -> Self {
        self.min_rows = rows.max(1);
        self
    }

    /// Sets an explicit width in logical pixels (defaults to `flex_grow = 1.0`).
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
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

    /// Marks the text area as keyboard-focused (2px `focus_ring` + caret).
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.state.focused = focused;
        self
    }

    /// Marks the text area as disabled (muted and non-interactive).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.state.disabled = disabled;
        self
    }

    /// Marks the text area as invalid (`danger` border and hint colour).
    #[must_use]
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Attaches a click action ID to focus the text area.
    #[must_use]
    pub fn on_click(mut self, action: ActionId) -> Self {
        self.on_click = Some(action);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: TextAreaStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the text area node tree into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let is_empty = self.value.is_empty();
        let s = resolve_text_area_style(
            theme,
            self.size,
            self.state,
            self.invalid,
            is_empty,
            self.min_rows,
            self.style,
        );

        let display_str = if is_empty {
            self.placeholder.into_owned()
        } else {
            self.value.into_owned()
        };

        let txt_node = text(arena, display_str, s.fg, s.font_size);

        let content_node = if self.state.focused && !self.state.disabled {
            let caret = div()
                .w(TEXTAREA_CARET_W)
                .h(s.font_size + 2.0)
                .bg(theme.colors.focus_ring)
                .rounded(1.0)
                .build(arena);
            if is_empty {
                div().row().gap(2.0).children([caret, txt_node]).build(arena)
            } else {
                div().row().gap(2.0).children([txt_node, caret]).build(arena)
            }
        } else {
            txt_node
        };

        let mut box_builder = div()
            .col()
            .h(s.height)
            .px(s.pad_x)
            .py(s.pad_y)
            .bg(s.bg)
            .border(s.border_width, s.border)
            .rounded(s.radius)
            .clip()
            .child(content_node);

        if let Some(w) = self.width {
            box_builder = box_builder.w(w);
        } else {
            box_builder = box_builder.grow(1.0);
        }
        if let Some(hbg) = s.hover_bg {
            box_builder = box_builder.hover_bg(hbg);
        }
        if !self.state.disabled
            && let Some(action) = self.on_click
        {
            box_builder = box_builder.on_click(action);
        }

        let field = box_builder.build(arena);

        if self.label.is_none() && self.hint.is_none() {
            return field;
        }

        let mut wrapper = div().col().gap(theme.space.xs);
        if let Some(lbl) = self.label {
            wrapper = wrapper.child(text(
                arena,
                lbl,
                theme.colors.text_secondary,
                theme.type_scale.small,
            ));
        }
        wrapper = wrapper.child(field);
        if let Some(h) = self.hint {
            let hint_color = if self.invalid {
                theme.colors.danger
            } else {
                theme.colors.text_muted
            };
            wrapper = wrapper.child(text(arena, h, hint_color, theme.type_scale.caption));
        }
        wrapper.build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slider_helpers_should_normalize_and_snap_to_step() {
        assert!((normalize_slider_ratio(50.0, 0.0, 100.0) - 0.5).abs() < 1e-6);
        assert_eq!(normalize_slider_ratio(-10.0, 0.0, 100.0), 0.0);
        assert_eq!(normalize_slider_ratio(150.0, 0.0, 100.0), 1.0);
        assert_eq!(step_slider_value(23.0, 0.0, 100.0, Some(10.0)), 20.0);
        assert_eq!(step_slider_value(27.0, 0.0, 100.0, Some(10.0)), 30.0);
    }

    #[test]
    fn slider_style_should_apply_focus_ring_and_mute_when_disabled() {
        let t = EayTheme::dark();
        let focused = resolve_slider_style(
            &t,
            ControlSize::Md,
            ControlState {
                focused: true,
                disabled: false,
            },
            SliderStyle::default(),
        );
        assert_eq!(focused.thumb_border, t.colors.focus_ring);
        assert_eq!(focused.thumb_border_width, FOCUS_RING_W);

        let disabled = resolve_slider_style(
            &t,
            ControlSize::Sm,
            ControlState {
                focused: false,
                disabled: true,
            },
            SliderStyle::default(),
        );
        assert_eq!(disabled.fg, t.colors.text_muted);
    }

    #[test]
    fn stepper_should_clamp_and_disable_bounds_actions() {
        assert_eq!(clamp_stepper_value(-5, 0, 10), 0);
        assert_eq!(clamp_stepper_value(25, 0, 10), 10);

        let mut arena = UiArena::default();
        let t = EayTheme::dark();
        let at_min = Stepper::new(0, 0, 5)
            .on_decrement(1)
            .on_increment(2)
            .build(&mut arena, &t);
        let dec_btn = arena.nodes[at_min].children[0];
        let inc_btn = arena.nodes[at_min].children[2];
        assert_eq!(arena.nodes[dec_btn].on_click, None);
        assert_eq!(arena.nodes[inc_btn].on_click, Some(2));
    }

    #[test]
    fn text_area_should_scale_height_by_min_rows_and_flag_invalid_border() {
        let t = EayTheme::dark();
        let s3 = resolve_text_area_style(
            &t,
            ControlSize::Md,
            ControlState::default(),
            true,
            false,
            3,
            TextAreaStyle::default(),
        );
        let s6 = resolve_text_area_style(
            &t,
            ControlSize::Md,
            ControlState::default(),
            false,
            false,
            6,
            TextAreaStyle::default(),
        );
        assert_eq!(s3.border, t.colors.danger);
        assert!(s6.height > s3.height);
    }
}
