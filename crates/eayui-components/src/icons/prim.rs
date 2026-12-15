//! Shared SDF rect primitives for outline / fill icon glyphs.

use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div};

use super::IconStyle;

/// Drawing context passed into glyph builders.
pub(super) struct Ctx<'a> {
    pub arena: &'a mut UiArena,
    pub theme: &'a EayTheme,
    pub s: f32,
    pub stroke: f32,
    pub fg: Rgba,
    pub style: IconStyle,
}

impl Ctx<'_> {
    pub(super) fn filled(&self) -> bool {
        self.style == IconStyle::Fill
    }

    pub(super) fn bar(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32) -> NodeId {
        div()
            .absolute()
            .inset(Some(y), None, None, Some(x))
            .w(w)
            .h(h)
            .bg(self.fg)
            .rounded(r)
            .build(self.arena)
    }

    pub(super) fn dot(&mut self, cx: f32, cy: f32, d: f32) -> NodeId {
        let half = d * 0.5;
        div()
            .absolute()
            .inset(Some(cy - half), None, None, Some(cx - half))
            .w(d)
            .h(d)
            .bg(self.fg)
            .rounded(half)
            .build(self.arena)
    }

    /// Rounded rect: border in Outline, solid fill in Fill.
    pub(super) fn box_shape(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32) -> NodeId {
        let mut b = div()
            .absolute()
            .inset(Some(y), None, None, Some(x))
            .w(w)
            .h(h)
            .rounded(r);
        b = if self.filled() {
            b.bg(self.fg)
        } else {
            b.border(self.stroke, self.fg)
        };
        b.build(self.arena)
    }

    /// Circle / pill ring or disc.
    pub(super) fn circle(&mut self, x: f32, y: f32, d: f32) -> NodeId {
        self.box_shape(x, y, d, d, d * 0.5)
    }

    /// Hollow ring always (useful inside Fill icons for cutouts via surface).
    pub(super) fn ring(&mut self, x: f32, y: f32, d: f32) -> NodeId {
        div()
            .absolute()
            .inset(Some(y), None, None, Some(x))
            .w(d)
            .h(d)
            .border(self.stroke, self.fg)
            .rounded(d * 0.5)
            .build(self.arena)
    }

    pub(super) fn surface_disc(&mut self, x: f32, y: f32, d: f32) -> NodeId {
        div()
            .absolute()
            .inset(Some(y), None, None, Some(x))
            .w(d)
            .h(d)
            .bg(self.theme.colors.surface)
            .rounded(d * 0.5)
            .build(self.arena)
    }
}
