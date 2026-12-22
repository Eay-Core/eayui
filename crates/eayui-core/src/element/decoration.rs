use crate::theme::Rgba;

/// Per-side spacing values (`top`, `right`, `bottom`, `left`) in logical pixels.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct EdgeInsets {
    /// Top inset in logical pixels.
    pub top: f32,
    /// Right inset in logical pixels.
    pub right: f32,
    /// Bottom inset in logical pixels.
    pub bottom: f32,
    /// Left inset in logical pixels.
    pub left: f32,
}

impl From<f32> for EdgeInsets {
    /// Uniform inset on all four sides, the same as [`EdgeInsets::all`].
    fn from(value: f32) -> Self {
        Self::all(value)
    }
}

impl EdgeInsets {
    /// Zero insets on all four sides.
    pub const ZERO: Self = Self {
        top: 0.0,
        right: 0.0,
        bottom: 0.0,
        left: 0.0,
    };

    /// Uniform inset on all four sides.
    #[must_use]
    pub const fn all(v: f32) -> Self {
        Self {
            top: v,
            right: v,
            bottom: v,
            left: v,
        }
    }

    /// Symmetric horizontal (`x`) and vertical (`y`) insets.
    #[must_use]
    pub const fn symmetric(x: f32, y: f32) -> Self {
        Self {
            top: y,
            right: x,
            bottom: y,
            left: x,
        }
    }

    /// Explicit per-side insets `[top, right, bottom, left]`.
    #[must_use]
    pub const fn only(top: f32, right: f32, bottom: f32, left: f32) -> Self {
        Self {
            top,
            right,
            bottom,
            left,
        }
    }
}

/// Per-corner border radii (`top_left`, `top_right`, `bottom_right`, `bottom_left`) in logical pixels.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct BorderRadius {
    /// Top-left corner radius in logical pixels.
    pub top_left: f32,
    /// Top-right corner radius in logical pixels.
    pub top_right: f32,
    /// Bottom-right corner radius in logical pixels.
    pub bottom_right: f32,
    /// Bottom-left corner radius in logical pixels.
    pub bottom_left: f32,
}

impl BorderRadius {
    /// Sharp corners (`0.0` on all four corners).
    pub const ZERO: Self = Self {
        top_left: 0.0,
        top_right: 0.0,
        bottom_right: 0.0,
        bottom_left: 0.0,
    };

    /// Uniform corner radius on all four corners.
    #[must_use]
    pub const fn all(r: f32) -> Self {
        Self {
            top_left: r,
            top_right: r,
            bottom_right: r,
            bottom_left: r,
        }
    }

    /// Flutter-style alias for [`Self::all`].
    #[must_use]
    pub const fn circular(r: f32) -> Self {
        Self::all(r)
    }

    /// Explicit per-corner radii (`top_left`, `top_right`, `bottom_right`, `bottom_left`).
    #[must_use]
    pub const fn only(tl: f32, tr: f32, br: f32, bl: f32) -> Self {
        Self {
            top_left: tl,
            top_right: tr,
            bottom_right: br,
            bottom_left: bl,
        }
    }

    /// Rounds only the top corners (`top_left` and `top_right`).
    #[must_use]
    pub const fn top(r: f32) -> Self {
        Self::only(r, r, 0.0, 0.0)
    }

    /// Rounds only the bottom corners (`bottom_right` and `bottom_left`).
    #[must_use]
    pub const fn bottom(r: f32) -> Self {
        Self::only(0.0, 0.0, r, r)
    }

    /// Rounds only the left corners (`top_left` and `bottom_left`).
    #[must_use]
    pub const fn left(r: f32) -> Self {
        Self::only(r, 0.0, 0.0, r)
    }

    /// Rounds only the right corners (`top_right` and `bottom_right`).
    #[must_use]
    pub const fn right(r: f32) -> Self {
        Self::only(0.0, r, r, 0.0)
    }

    /// Converts to shader-ordered `[top_left, top_right, bottom_right, bottom_left]`.
    #[must_use]
    pub const fn to_array(self) -> [f32; 4] {
        [
            self.top_left,
            self.top_right,
            self.bottom_right,
            self.bottom_left,
        ]
    }

    /// Returns `true` if any corner has a positive radius.
    #[must_use]
    pub fn is_rounded(self) -> bool {
        self.top_left > 0.0
            || self.top_right > 0.0
            || self.bottom_right > 0.0
            || self.bottom_left > 0.0
    }

    /// Returns radii expanded by `delta` on corners that are non-zero (or clamped at `0.0`).
    #[must_use]
    pub fn expanded(self, delta: f32) -> Self {
        let adj = |r: f32| {
            if r > 0.0 || delta < 0.0 {
                (r + delta).max(0.0)
            } else {
                0.0
            }
        };
        Self {
            top_left: adj(self.top_left),
            top_right: adj(self.top_right),
            bottom_right: adj(self.bottom_right),
            bottom_left: adj(self.bottom_left),
        }
    }
}

/// Visual stroke pattern applied to container borders.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum BorderStyle {
    /// Continuous solid border stroke.
    #[default]
    Solid,
    /// Repeating dashed segments with explicit dash and gap lengths in logical pixels.
    Dashed {
        /// Dash segment length in logical pixels.
        dash: f32,
        /// Gap between consecutive dashes in logical pixels.
        gap: f32,
    },
    /// Repeating circular dots spaced along the border perimeter.
    Dotted {
        /// Dot diameter in logical pixels.
        dot: f32,
        /// Gap between consecutive dots in logical pixels.
        gap: f32,
    },
}

/// Per-side border widths (`top`, `right`, `bottom`, `left`), colour, and stroke pattern.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct BorderSides {
    /// Top border thickness in logical pixels.
    pub top: f32,
    /// Right border thickness in logical pixels.
    pub right: f32,
    /// Bottom border thickness in logical pixels.
    pub bottom: f32,
    /// Left border thickness in logical pixels.
    pub left: f32,
    /// Border stroke colour.
    pub color: Rgba,
    /// Solid, dashed, or dotted stroke pattern.
    pub style: BorderStyle,
}

impl BorderSides {
    /// Uniform solid border on all four sides.
    #[must_use]
    pub const fn all(width: f32, color: Rgba) -> Self {
        Self {
            top: width,
            right: width,
            bottom: width,
            left: width,
            color,
            style: BorderStyle::Solid,
        }
    }

    /// Explicit per-side solid border widths `[top, right, bottom, left]`.
    #[must_use]
    pub const fn only(top: f32, right: f32, bottom: f32, left: f32, color: Rgba) -> Self {
        Self {
            top,
            right,
            bottom,
            left,
            color,
            style: BorderStyle::Solid,
        }
    }

    /// Uniform dashed border on all four sides.
    #[must_use]
    pub const fn dashed(width: f32, color: Rgba, dash: f32, gap: f32) -> Self {
        Self {
            top: width,
            right: width,
            bottom: width,
            left: width,
            color,
            style: BorderStyle::Dashed { dash, gap },
        }
    }

    /// Uniform dotted border on all four sides.
    #[must_use]
    pub const fn dotted(width: f32, color: Rgba, dot: f32, gap: f32) -> Self {
        Self {
            top: width,
            right: width,
            bottom: width,
            left: width,
            color,
            style: BorderStyle::Dotted { dot, gap },
        }
    }

    /// Converts side widths to `[top, right, bottom, left]`.
    #[must_use]
    pub const fn widths_array(self) -> [f32; 4] {
        [self.top, self.right, self.bottom, self.left]
    }
}

/// Full CSS / Flutter-grade box shadow supporting X/Y offset, blur, spread, layering, and inset mode.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct BoxShadow {
    /// Horizontal offset in logical pixels.
    pub offset_x: f32,
    /// Vertical offset in logical pixels.
    pub offset_y: f32,
    /// Gaussian-like blur radius in logical pixels.
    pub blur: f32,
    /// Expansion (positive) or contraction (negative) in logical pixels.
    pub spread: f32,
    /// Shadow RGBA colour.
    pub color: Rgba,
    /// When `true`, renders an inner shadow clipped inside the box (`box-shadow: inset ...`).
    pub inset: bool,
}

impl BoxShadow {
    /// Constructs an outer drop shadow with full CSS parameters.
    #[must_use]
    pub const fn new(offset_x: f32, offset_y: f32, blur: f32, spread: f32, color: Rgba) -> Self {
        Self {
            offset_x,
            offset_y,
            blur,
            spread,
            color,
            inset: false,
        }
    }

    /// Constructs a standard outer drop shadow with zero spread.
    #[must_use]
    pub const fn drop(offset_x: f32, offset_y: f32, blur: f32, color: Rgba) -> Self {
        Self::new(offset_x, offset_y, blur, 0.0, color)
    }

    /// Constructs an inner (inset) shadow rendered inside the container's bounds.
    #[must_use]
    pub const fn inset(offset_x: f32, offset_y: f32, blur: f32, spread: f32, color: Rgba) -> Self {
        Self {
            offset_x,
            offset_y,
            blur,
            spread,
            color,
            inset: true,
        }
    }
}

/// Outer focus ring / CSS `outline` drawn outside the container's border without affecting layout.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Outline {
    /// Ring stroke thickness in logical pixels.
    pub width: f32,
    /// Gap between the container's outer edge and the ring's inner edge in logical pixels.
    pub offset: f32,
    /// Ring RGBA colour.
    pub color: Rgba,
}

impl Outline {
    /// Constructs an outer focus ring with explicit `width`, `offset`, and `color`.
    #[must_use]
    pub const fn new(width: f32, offset: f32, color: Rgba) -> Self {
        Self {
            width,
            offset,
            color,
        }
    }
}

/// Single colour stop along a [`Gradient`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GradientStop {
    /// Normalized position along the gradient (`0.0..=1.0`).
    pub offset: f32,
    /// Stop RGBA colour.
    pub color: Rgba,
}

impl GradientStop {
    /// Creates a gradient stop at normalized `offset` (`0.0..=1.0`).
    #[must_use]
    pub const fn new(offset: f32, color: Rgba) -> Self {
        Self { offset, color }
    }
}

/// GPU-accelerated linear, radial, or conic (sweep) gradient supporting 2 to 5 colour stops.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Gradient {
    /// Directional linear gradient with CSS-style `angle_deg` (`0` = bottom-to-top, `90` = left-to-right, `180` = top-to-bottom).
    Linear {
        /// Gradient direction in degrees (CSS convention: `90` = to right, `135` = to bottom-right, `180` = to bottom).
        angle_deg: f32,
        /// Up to 5 evenly-spaced colour stops.
        stops: [GradientStop; 5],
        /// Number of active stops (`2..=5`).
        stop_count: u8,
    },
    /// Elliptical/circular radial gradient radiating from normalized `center` (`0.0..=1.0`).
    Radial {
        /// Normalized center `(cx, cy)` inside the box (`[0.5, 0.5]` = exact center).
        center: [f32; 2],
        /// Normalized radius relative to box size (`0.5` = touches closest edge, `0.75` = corner fill).
        radius: f32,
        /// Up to 5 evenly-spaced colour stops.
        stops: [GradientStop; 5],
        /// Number of active stops (`2..=5`).
        stop_count: u8,
    },
    /// Sweep / conic gradient rotating clockwise around normalized `center` starting at `start_deg`.
    Conic {
        /// Normalized center `(cx, cy)` inside the box.
        center: [f32; 2],
        /// Starting angle in degrees (`0` = 12 o'clock / top).
        start_deg: f32,
        /// Up to 5 evenly-spaced colour stops around `0..360` degrees.
        stops: [GradientStop; 5],
        /// Number of active stops (`2..=5`).
        stop_count: u8,
    },
}

impl Gradient {
    fn pack_stops(colors: &[Rgba]) -> ([GradientStop; 5], u8) {
        let first = colors.first().copied().unwrap_or(Rgba::rgba8(0, 0, 0, 0));
        let last = colors.last().copied().unwrap_or(first);
        if colors.len() <= 1 {
            return (
                [
                    GradientStop::new(0.0, first),
                    GradientStop::new(1.0, last),
                    GradientStop::new(1.0, last),
                    GradientStop::new(1.0, last),
                    GradientStop::new(1.0, last),
                ],
                2,
            );
        }
        let n = colors.len().min(5);
        let denom = (n - 1) as f32;
        let mut out = [GradientStop::new(1.0, colors[n - 1]); 5];
        for (i, slot) in out.iter_mut().take(n).enumerate() {
            *slot = GradientStop::new(i as f32 / denom, colors[i]);
        }
        (out, n as u8)
    }

    /// Creates a 2-stop linear gradient at `angle_deg` (CSS convention: `90` = left-to-right, `135` = diagonal).
    #[must_use]
    pub const fn linear(angle_deg: f32, start: Rgba, end: Rgba) -> Self {
        Self::Linear {
            angle_deg,
            stops: [
                GradientStop::new(0.0, start),
                GradientStop::new(1.0, end),
                GradientStop::new(1.0, end),
                GradientStop::new(1.0, end),
                GradientStop::new(1.0, end),
            ],
            stop_count: 2,
        }
    }

    /// Creates a 3-stop linear gradient (`start` -> `mid` at `0.5` -> `end`).
    #[must_use]
    pub const fn linear_3(angle_deg: f32, start: Rgba, mid: Rgba, end: Rgba) -> Self {
        Self::Linear {
            angle_deg,
            stops: [
                GradientStop::new(0.0, start),
                GradientStop::new(0.5, mid),
                GradientStop::new(1.0, end),
                GradientStop::new(1.0, end),
                GradientStop::new(1.0, end),
            ],
            stop_count: 3,
        }
    }

    /// Creates a 2-to-5-stop evenly spaced linear gradient at `angle_deg`.
    #[must_use]
    pub fn linear_stops(angle_deg: f32, colors: &[Rgba]) -> Self {
        let (stops, stop_count) = Self::pack_stops(colors);
        Self::Linear {
            angle_deg,
            stops,
            stop_count,
        }
    }

    /// Creates a centered 2-stop radial gradient (`inner` -> `outer`).
    #[must_use]
    pub const fn radial(inner: Rgba, outer: Rgba) -> Self {
        Self::radial_at([0.5, 0.5], 0.72, inner, outer)
    }

    /// Creates a positioned 2-stop radial gradient at normalized `center` and `radius`.
    #[must_use]
    pub const fn radial_at(center: [f32; 2], radius: f32, inner: Rgba, outer: Rgba) -> Self {
        Self::Radial {
            center,
            radius,
            stops: [
                GradientStop::new(0.0, inner),
                GradientStop::new(1.0, outer),
                GradientStop::new(1.0, outer),
                GradientStop::new(1.0, outer),
                GradientStop::new(1.0, outer),
            ],
            stop_count: 2,
        }
    }

    /// Creates a positioned 3-stop radial gradient (`inner` -> `mid` -> `outer`).
    #[must_use]
    pub const fn radial_3(
        center: [f32; 2],
        radius: f32,
        inner: Rgba,
        mid: Rgba,
        outer: Rgba,
    ) -> Self {
        Self::Radial {
            center,
            radius,
            stops: [
                GradientStop::new(0.0, inner),
                GradientStop::new(0.5, mid),
                GradientStop::new(1.0, outer),
                GradientStop::new(1.0, outer),
                GradientStop::new(1.0, outer),
            ],
            stop_count: 3,
        }
    }

    /// Creates a positioned 2-to-5-stop evenly spaced radial gradient.
    #[must_use]
    pub fn radial_stops(center: [f32; 2], radius: f32, colors: &[Rgba]) -> Self {
        let (stops, stop_count) = Self::pack_stops(colors);
        Self::Radial {
            center,
            radius,
            stops,
            stop_count,
        }
    }

    /// Creates a centered 2-stop conic / sweep gradient starting at `start_deg`.
    #[must_use]
    pub const fn conic(start_deg: f32, start: Rgba, end: Rgba) -> Self {
        Self::Conic {
            center: [0.5, 0.5],
            start_deg,
            stops: [
                GradientStop::new(0.0, start),
                GradientStop::new(1.0, end),
                GradientStop::new(1.0, end),
                GradientStop::new(1.0, end),
                GradientStop::new(1.0, end),
            ],
            stop_count: 2,
        }
    }

    /// Creates a centered 3-stop conic / sweep gradient (`c0` -> `c1` -> `c2`).
    #[must_use]
    pub const fn conic_3(start_deg: f32, c0: Rgba, c1: Rgba, c2: Rgba) -> Self {
        Self::Conic {
            center: [0.5, 0.5],
            start_deg,
            stops: [
                GradientStop::new(0.0, c0),
                GradientStop::new(0.5, c1),
                GradientStop::new(1.0, c2),
                GradientStop::new(1.0, c2),
                GradientStop::new(1.0, c2),
            ],
            stop_count: 3,
        }
    }

    /// Creates a centered 2-to-5-stop evenly spaced conic / sweep gradient starting at `start_deg`.
    #[must_use]
    pub fn conic_stops(start_deg: f32, colors: &[Rgba]) -> Self {
        let (stops, stop_count) = Self::pack_stops(colors);
        Self::Conic {
            center: [0.5, 0.5],
            start_deg,
            stops,
            stop_count,
        }
    }
}
