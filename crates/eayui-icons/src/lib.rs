//! Smooth rounded-corner GPU SDF icons (1,064 glyphs across 47 categories).
//!
//! Every [`IconKind`] renders cleanly in both [`IconStyle::Outline`] (rounded-cap strokes)
//! and [`IconStyle::Fill`] (solid silhouettes with crisp interior cutouts) directly on
//! [`eayui_core::UiArena`] with zero external font or SVG dependencies.

#![deny(missing_docs)]

mod category;
mod glyphs;
mod kinds;
mod prim;
#[cfg(test)]
mod tests;

pub use category::{IconCategory, IconStyle};
pub use kinds::IconKind;

use eayui_core::{EayTheme, NodeId, Rgba, UiArena, UiMount, div};
use prim::Ctx;

/// Builder for a crisp GPU-rendered rounded-line [`Icon`].
#[derive(Debug, Clone, Copy)]
pub struct Icon {
    kind: IconKind,
    size: f32,
    color: Option<Rgba>,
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
            style: IconStyle::Outline,
            stroke_width: None,
        }
    }

    /// Convenience: solid filled variant of `kind`.
    #[must_use]
    pub const fn filled(kind: IconKind) -> Self {
        Self {
            kind,
            size: 14.0,
            color: None,
            style: IconStyle::Fill,
            stroke_width: None,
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

    /// Selects Outline (default) or Fill (solid) rendering.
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
        let mut ctx = Ctx {
            arena,
            theme,
            s,
            stroke,
            fg: color,
            style: self.style,
        };
        let parts = glyphs::dispatch(&mut ctx, self.kind);
        div().w(s).h(s).shrink_0().children(parts).build(arena)
    }
}

impl UiMount for Icon {
    fn mount(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        self.build(arena, theme)
    }
}
