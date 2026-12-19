//! Full HSV colour picker ([`ColorField`]) with four variants — `Panel`,
//! `Compact`, `Sliders` and `Popover` — plus the [`HsvColor`] model and a
//! ready-made [`ColorFieldState`] that applies drag / click actions.
//!
//! The swatch-only picker lives in [`crate::ColorPicker`].
//!
//! # Actions
//! A field reserves `base .. base + 48`:
//! `base + COLOR_FIELD_SV` (2D drag), `+ HUE`, `+ ALPHA`, `+ RED/GREEN/BLUE`
//! (1D drags, `ratio_x`), `+ TOGGLE` (popover trigger), `+ FORMAT` (readout
//! format cycle), and `+ SWATCH + i` (preset swatch clicks).

mod parts;
mod view;

pub use view::{
    ColorField, ColorFieldStyle, ColorFieldVariant, ResolvedColorFieldStyle,
    resolve_color_field_style,
};

use eayui_core::{Action, ActionId, Rgba};

/// 2D saturation / value area drag (`ratio_x` = saturation, `ratio_y` = 1 - value).
pub const COLOR_FIELD_SV: ActionId = 0;
/// Hue track drag (`ratio_x` = hue / 360).
pub const COLOR_FIELD_HUE: ActionId = 1;
/// Alpha track drag (`ratio_x` = opacity).
pub const COLOR_FIELD_ALPHA: ActionId = 2;
/// Red channel slider drag.
pub const COLOR_FIELD_RED: ActionId = 3;
/// Green channel slider drag.
pub const COLOR_FIELD_GREEN: ActionId = 4;
/// Blue channel slider drag.
pub const COLOR_FIELD_BLUE: ActionId = 5;
/// Popover trigger click (toggles `open`).
pub const COLOR_FIELD_TOGGLE: ActionId = 6;
/// Readout click (cycles [`ColorFormat`]).
pub const COLOR_FIELD_FORMAT: ActionId = 7;
/// First preset swatch click; swatch `i` emits `base + COLOR_FIELD_SWATCH + i`.
pub const COLOR_FIELD_SWATCH: ActionId = 16;
/// Number of action ids a [`ColorField`] reserves.
pub const COLOR_FIELD_ACTIONS: ActionId = 48;

/// Colour in hue / saturation / value space (`h` in degrees `0..360`, the rest `0..=1`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HsvColor {
    /// Hue in degrees, `0.0..360.0`.
    pub h: f32,
    /// Saturation, `0.0..=1.0`.
    pub s: f32,
    /// Value / brightness, `0.0..=1.0`.
    pub v: f32,
    /// Opacity, `0.0..=1.0`.
    pub a: f32,
}

impl HsvColor {
    /// Creates a colour, clamping every channel into range.
    #[must_use]
    pub fn new(h: f32, s: f32, v: f32, a: f32) -> Self {
        Self {
            h: h.rem_euclid(360.0),
            s: s.clamp(0.0, 1.0),
            v: v.clamp(0.0, 1.0),
            a: a.clamp(0.0, 1.0),
        }
    }

    /// Converts an [`Rgba`] to HSV (greys get hue `0`).
    #[must_use]
    pub fn from_rgba(c: Rgba) -> Self {
        let (r, g, b) = (
            c.r.clamp(0.0, 1.0),
            c.g.clamp(0.0, 1.0),
            c.b.clamp(0.0, 1.0),
        );
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let d = max - min;
        let h = if d <= f32::EPSILON {
            0.0
        } else if max == r {
            60.0 * ((g - b) / d).rem_euclid(6.0)
        } else if max == g {
            60.0 * ((b - r) / d + 2.0)
        } else {
            60.0 * ((r - g) / d + 4.0)
        };
        let s = if max <= f32::EPSILON { 0.0 } else { d / max };
        Self::new(h, s, max, c.a)
    }

    /// Converts back to [`Rgba`].
    #[must_use]
    pub fn to_rgba(self) -> Rgba {
        let c = self.v * self.s;
        let hp = self.h.rem_euclid(360.0) / 60.0;
        let x = c * (1.0 - (hp.rem_euclid(2.0) - 1.0).abs());
        let (r, g, b) = match hp as u32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        let m = self.v - c;
        Rgba {
            r: r + m,
            g: g + m,
            b: b + m,
            a: self.a,
        }
    }

    /// Fully saturated, fully bright colour of this hue (the SV area's base).
    #[must_use]
    pub fn hue_rgba(self) -> Rgba {
        Self::new(self.h, 1.0, 1.0, 1.0).to_rgba()
    }

    /// `(h, s, l)` with `s`/`l` in `0..=1`.
    #[must_use]
    pub fn to_hsl(self) -> (f32, f32, f32) {
        let l = self.v * (1.0 - self.s / 2.0);
        let s = if l <= 0.0 || l >= 1.0 {
            0.0
        } else {
            (self.v - l) / l.min(1.0 - l)
        };
        (self.h, s, l)
    }

    /// Formats the colour in `format` (alpha is appended only when below 1).
    #[must_use]
    pub fn format(self, format: ColorFormat) -> String {
        let c = self.to_rgba();
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        let translucent = self.a < 0.999;
        match format {
            ColorFormat::Hex => {
                let mut s = format!("#{:02X}{:02X}{:02X}", byte(c.r), byte(c.g), byte(c.b));
                if translucent {
                    s.push_str(&format!("{:02X}", byte(self.a)));
                }
                s
            }
            ColorFormat::Rgb if translucent => format!(
                "rgba({}, {}, {}, {:.2})",
                byte(c.r),
                byte(c.g),
                byte(c.b),
                self.a
            ),
            ColorFormat::Rgb => format!("rgb({}, {}, {})", byte(c.r), byte(c.g), byte(c.b)),
            ColorFormat::Hsl => {
                let (h, s, l) = self.to_hsl();
                let (s, l) = ((s * 100.0).round(), (l * 100.0).round());
                if translucent {
                    format!("hsla({:.0}, {s}%, {l}%, {:.2})", h, self.a)
                } else {
                    format!("hsl({:.0}, {s}%, {l}%)", h)
                }
            }
        }
    }

    /// Replaces one RGB channel (`0 = r`, `1 = g`, `2 = b`), keeping hue for greys.
    #[must_use]
    pub fn with_channel(self, channel: usize, value: f32) -> Self {
        let mut c = self.to_rgba();
        let v = value.clamp(0.0, 1.0);
        match channel {
            0 => c.r = v,
            1 => c.g = v,
            _ => c.b = v,
        }
        let mut next = Self::from_rgba(c);
        if next.s <= f32::EPSILON || next.v <= f32::EPSILON {
            next.h = self.h;
        }
        next
    }
}

/// Text format of the colour readout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColorFormat {
    /// `#RRGGBB` / `#RRGGBBAA`.
    #[default]
    Hex,
    /// `rgb(…)` / `rgba(…)`.
    Rgb,
    /// `hsl(…)` / `hsla(…)`.
    Hsl,
}

impl ColorFormat {
    /// Short label (`"HEX"`, `"RGB"`, `"HSL"`).
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Hex => "HEX",
            Self::Rgb => "RGB",
            Self::Hsl => "HSL",
        }
    }

    /// Next format in the `Hex → Rgb → Hsl` cycle.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Hex => Self::Rgb,
            Self::Rgb => Self::Hsl,
            Self::Hsl => Self::Hex,
        }
    }
}

/// App-side state for one [`ColorField`]: feed it the field's drags and clicks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorFieldState {
    /// Current colour.
    pub color: HsvColor,
    /// Readout format.
    pub format: ColorFormat,
    /// Whether the `Popover` variant's panel is open.
    pub open: bool,
}

impl ColorFieldState {
    /// Starts from `color` with a hex readout and a closed popover.
    #[must_use]
    pub fn new(color: Rgba) -> Self {
        Self {
            color: HsvColor::from_rgba(color),
            format: ColorFormat::Hex,
            open: false,
        }
    }

    /// Applies a drag from the field built with `base`. Returns `true` if handled.
    pub fn handle_drag(
        &mut self,
        base: ActionId,
        action: impl Into<Action>,
        rx: f32,
        ry: f32,
    ) -> bool {
        let action = action.into().id();
        let Some(off) = action.checked_sub(base) else {
            return false;
        };
        let (rx, ry) = (rx.clamp(0.0, 1.0), ry.clamp(0.0, 1.0));
        let c = self.color;
        self.color = match off {
            COLOR_FIELD_SV => HsvColor::new(c.h, rx, 1.0 - ry, c.a),
            // Cap just below 360 so the thumb stays on the red end instead of wrapping to 0.
            COLOR_FIELD_HUE => HsvColor::new((rx * 360.0).min(359.9), c.s, c.v, c.a),
            COLOR_FIELD_ALPHA => HsvColor::new(c.h, c.s, c.v, rx),
            COLOR_FIELD_RED => c.with_channel(0, rx),
            COLOR_FIELD_GREEN => c.with_channel(1, rx),
            COLOR_FIELD_BLUE => c.with_channel(2, rx),
            _ => return false,
        };
        true
    }

    /// Applies a click from the field built with `base`; `swatches` must match
    /// the field's `.swatches(..)`. Returns `true` if handled.
    pub fn handle_click(
        &mut self,
        base: ActionId,
        action: impl Into<Action>,
        swatches: &[Rgba],
    ) -> bool {
        let action = action.into().id();
        let Some(off) = action.checked_sub(base) else {
            return false;
        };
        match off {
            COLOR_FIELD_TOGGLE => self.open = !self.open,
            COLOR_FIELD_FORMAT => self.format = self.format.next(),
            o if (COLOR_FIELD_SWATCH..COLOR_FIELD_ACTIONS).contains(&o) => {
                let Some(&c) = swatches.get((o - COLOR_FIELD_SWATCH) as usize) else {
                    return false;
                };
                self.color = HsvColor::from_rgba(c);
            }
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests;
