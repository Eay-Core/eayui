use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div};

use crate::BORDER_W;

/// Preset shape for a [`Skeleton`] loading placeholder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SkeletonShape {
    /// Rectangular content block (`radius.md`).
    #[default]
    Block,
    /// Thin text-line placeholder (`radius.sm`).
    Line,
    /// Circular avatar/icon placeholder (`radius.full`).
    Circle,
}

/// Per-instance style overrides for [`Skeleton`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SkeletonStyle {
    /// Override placeholder fill colour (defaults to `theme.colors.elevated`).
    pub bg: Option<Rgba>,
    /// Override optional subtle border colour.
    pub border: Option<Rgba>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Fully resolved visual properties for [`Skeleton`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedSkeletonStyle {
    /// Placeholder fill colour.
    pub bg: Rgba,
    /// Optional subtle border colour.
    pub border: Option<Rgba>,
    /// Corner radius in logical pixels.
    pub radius: f32,
}

/// Pure style-resolution function for [`Skeleton`].
#[must_use]
pub fn resolve_skeleton_style(
    theme: &EayTheme,
    shape: SkeletonShape,
    overrides: SkeletonStyle,
) -> ResolvedSkeletonStyle {
    let default_radius = match shape {
        SkeletonShape::Block => theme.radius.md,
        SkeletonShape::Line => theme.radius.sm,
        SkeletonShape::Circle => theme.radius.full,
    };
    ResolvedSkeletonStyle {
        bg: overrides.bg.unwrap_or(theme.colors.elevated),
        border: overrides.border,
        radius: overrides.radius.unwrap_or(default_radius),
    }
}

/// Loading placeholder block, line, pill, or circle with smooth GPU shimmer pulse.
#[derive(Debug, Clone, Copy)]
pub struct Skeleton {
    shape: SkeletonShape,
    width: f32,
    height: f32,
    full_width: bool,
    pill: bool,
    animate: bool,
    phase_offset: f32,
    style: SkeletonStyle,
}

impl Skeleton {
    /// Creates a rectangular [`Skeleton`] with explicit `width` and `height`.
    #[must_use]
    pub fn new(width: f32, height: f32) -> Self {
        Self::block(width, height)
    }

    /// Creates a rectangular block [`Skeleton`] with explicit `width` and `height`.
    #[must_use]
    pub fn block(width: f32, height: f32) -> Self {
        Self {
            shape: SkeletonShape::Block,
            width: width.max(4.0),
            height: height.max(4.0),
            full_width: false,
            pill: false,
            animate: true,
            phase_offset: 0.0,
            style: SkeletonStyle::default(),
        }
    }

    /// Creates a text-line [`Skeleton`] with `width` and default `12px` height.
    #[must_use]
    pub fn line(width: f32) -> Self {
        Self {
            shape: SkeletonShape::Line,
            width: width.max(8.0),
            height: 12.0,
            full_width: false,
            pill: false,
            animate: true,
            phase_offset: 0.0,
            style: SkeletonStyle::default(),
        }
    }

    /// Creates a circular [`Skeleton`] with `diameter`.
    #[must_use]
    pub fn circle(diameter: f32) -> Self {
        let d = diameter.max(8.0);
        Self {
            shape: SkeletonShape::Circle,
            width: d,
            height: d,
            full_width: false,
            pill: false,
            animate: true,
            phase_offset: 0.0,
            style: SkeletonStyle::default(),
        }
    }

    /// Stretches the skeleton to `100%` of its parent container width.
    #[must_use]
    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    /// Rounds the skeleton corners into a full pill (`radius = theme.radius.full`).
    #[must_use]
    pub fn pill(mut self) -> Self {
        self.pill = true;
        self
    }

    /// Overrides the placeholder height in logical pixels.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(4.0);
        self
    }

    /// Overrides the corner radius in logical pixels.
    #[must_use]
    pub fn radius(mut self, radius: f32) -> Self {
        self.style.radius = Some(radius);
        self
    }

    /// Enables or disables live shimmer pulse modulation (default `true`).
    #[must_use]
    pub fn animate(mut self, animate: bool) -> Self {
        self.animate = animate;
        self
    }

    /// Offsets the shimmer sine phase in radians for staggered wave layouts.
    #[must_use]
    pub fn phase_offset(mut self, radians: f32) -> Self {
        self.phase_offset = radians;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: SkeletonStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the skeleton node into `arena` with subtle live shimmer modulation.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_skeleton_style(theme, self.shape, self.style);
        let fill_bg = if self.animate && !arena.reduced_motion {
            arena.wants_continuous_frame = true;
            let pulse = ((arena.elapsed_secs * 2.6 + self.phase_offset).sin() * 0.5 + 0.5) * 0.55;
            let hi = theme.colors.hover;
            Rgba {
                r: s.bg.r + (hi.r - s.bg.r) * pulse,
                g: s.bg.g + (hi.g - s.bg.g) * pulse,
                b: s.bg.b + (hi.b - s.bg.b) * pulse,
                a: s.bg.a,
            }
        } else {
            s.bg
        };
        let radius = if self.pill {
            theme.radius.full
        } else {
            s.radius
        };
        let mut node = div().h(self.height).bg(fill_bg).rounded(radius);
        if self.full_width {
            node = node.w_full();
        } else {
            node = node.w(self.width).shrink_0();
        }
        if let Some(border) = s.border {
            node = node.border(BORDER_W, border);
        }
        node.build(arena)
    }
}
