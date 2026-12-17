//! Smooth rounded-corner GPU SDF icons (1,064 glyphs across 47 categories).
//!
//! Every [`IconKind`] renders cleanly in [`IconStyle::Outline`] (rounded-cap strokes),
//! [`IconStyle::Fill`] (solid silhouettes with crisp interior cutouts), and
//! [`IconStyle::Duotone`] (two-tone translucent fills beneath crisp outlines), with full
//! support for custom secondary colours and seamless per-pixel GPU gradients directly on
//! [`eayui_core::UiArena`] with zero external font or SVG dependencies.

#![deny(missing_docs)]

mod category;
mod glyphs;
mod kinds;
mod paint;
mod prim;
#[cfg(test)]
mod tests;

pub use category::{IconCategory, IconStyle};
pub use kinds::IconKind;

use eayui_core::{EayTheme, Gradient, NodeId, Rgba, UiArena, UiMount, div};
use paint::IconPaint;
use prim::Ctx;

/// Default opacity applied to the translucent back fill layer in [`IconStyle::Duotone`].
const DEFAULT_DUOTONE_OPACITY: f32 = 0.24;

/// Builder for a crisp GPU-rendered rounded-line, filled, duotone, or gradient [`Icon`].
#[derive(Debug, Clone, Copy)]
pub struct Icon {
    kind: IconKind,
    size: f32,
    color: Option<Rgba>,
    secondary_color: Option<Rgba>,
    secondary_opacity: f32,
    gradient: Option<Gradient>,
    style: IconStyle,
    stroke_width: Option<f32>,
}

impl Icon {
    /// Creates a new outline [`Icon`] of `kind` with default `14px` size.
    #[must_use]
    pub const fn new(kind: IconKind) -> Self {
        Self {
            kind,
            size: 14.0,
            color: None,
            secondary_color: None,
            secondary_opacity: DEFAULT_DUOTONE_OPACITY,
            gradient: None,
            style: IconStyle::Outline,
            stroke_width: None,
        }
    }

    /// Convenience: solid filled variant of `kind`.
    #[must_use]
    pub const fn filled(kind: IconKind) -> Self {
        Self {
            style: IconStyle::Fill,
            ..Self::new(kind)
        }
    }

    /// Convenience: two-tone ([`IconStyle::Duotone`]) variant of `kind`.
    #[must_use]
    pub const fn duotone(kind: IconKind) -> Self {
        Self {
            style: IconStyle::Duotone,
            ..Self::new(kind)
        }
    }

    /// Sets the icon square size in logical pixels.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(8.0);
        self
    }

    /// Overrides the icon foreground colour (defaults to `theme.colors.text`).
    #[must_use]
    pub fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }

    /// Sets a custom secondary colour for two-tone fills and interior detail accents.
    #[must_use]
    pub fn secondary_color(mut self, color: Rgba) -> Self {
        self.secondary_color = Some(color);
        self
    }

    /// Sets the opacity (`0.0..=1.0`) of the translucent fill layer in [`IconStyle::Duotone`]
    /// (defaults to `0.24`).
    #[must_use]
    pub fn secondary_opacity(mut self, opacity: f32) -> Self {
        self.secondary_opacity = opacity.clamp(0.0, 1.0);
        self
    }

    /// Applies an icon-wide GPU [`Gradient`] projected seamlessly across every SDF primitive.
    #[must_use]
    pub fn gradient(mut self, gradient: Gradient) -> Self {
        self.gradient = Some(gradient);
        self
    }

    /// Convenience shorthand for a 2-stop linear [`Gradient`] across the icon (`angle_deg` in CSS degrees, e.g. `135.0`).
    #[must_use]
    pub fn linear_gradient(mut self, angle_deg: f32, start: Rgba, end: Rgba) -> Self {
        self.gradient = Some(Gradient::linear(angle_deg, start, end));
        self
    }

    /// Selects [`IconStyle::Outline`], [`IconStyle::Fill`], or [`IconStyle::Duotone`] rendering.
    #[must_use]
    pub fn style(mut self, style: IconStyle) -> Self {
        self.style = style;
        self
    }

    /// Overrides the line stroke thickness in logical pixels (defaults to proportional scaling).
    #[must_use]
    pub fn stroke_width(mut self, width: f32) -> Self {
        self.stroke_width = Some(width.clamp(0.8, 4.0));
        self
    }

    /// Emits the GPU SDF icon container into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = self.size;
        let color = self.color.unwrap_or(theme.colors.text);
        let stroke = self
            .stroke_width
            .unwrap_or_else(|| (s * 0.088).clamp(1.25, 2.35));
        let paint = IconPaint {
            fg: color,
            secondary: self.secondary_color,
            secondary_opacity: self.secondary_opacity,
            gradient: self.gradient,
        };

        let mut parts = Vec::new();
        if self.style == IconStyle::Duotone {
            let mut fill_ctx = Ctx::new(arena, theme, s, stroke, paint, IconStyle::Duotone, true);
            let mut fill_parts = glyphs::dispatch(&mut fill_ctx, self.kind);
            if let Some(noop) = fill_ctx.noop {
                fill_parts.retain(|&id| id != noop);
            }
            parts.extend(fill_parts);
        }

        let mut ctx = Ctx::new(arena, theme, s, stroke, paint, self.style, false);
        let mut fg_parts = glyphs::dispatch(&mut ctx, self.kind);
        if let Some(noop) = ctx.noop {
            fg_parts.retain(|&id| id != noop);
        }
        parts.extend(fg_parts);

        div().w(s).h(s).shrink_0().children(parts).build(arena)
    }
}

impl UiMount for Icon {
    fn mount(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        self.build(arena, theme)
    }
}
