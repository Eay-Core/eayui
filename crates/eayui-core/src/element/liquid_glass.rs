//! [`LiquidGlass`]: refracting glass material (optics ported from
//! `rust-glass`, MIT/Apache-2.0, <https://github.com/nannndev/rust-glass>).

use super::{BoxStyle, DivBuilder};
use crate::Rgba;

/// Optical parameters of a liquid-glass surface. Lengths are logical pixels.
///
/// The surface is flat in the middle and curves down near its outline, so the
/// edge shows the backdrop from further inside (bent, colour-split and lit by
/// a rim). Start from a preset such as [`LiquidGlass::REGULAR`] and tweak.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct LiquidGlass {
    /// How far the curved edge bends the backdrop towards the middle.
    pub refraction: f32,
    /// Width of the curved edge, measured inwards from the outline.
    pub depth: f32,
    /// Opposite bend in a thin ring right at the outline.
    pub outer_refraction: f32,
    /// Width of that outer ring.
    pub outer_depth: f32,
    /// Colour separation at the edge, as a fraction of the bend.
    pub dispersion: f32,
    /// Backdrop blur radius (`0` = crystal clear).
    pub blur: f32,
    /// Backdrop saturation (`1` keeps it unchanged).
    pub saturation: f32,
    /// Backdrop brightness range `(darkest, brightest)` on light glass.
    pub light_range: (f32, f32),
    /// Backdrop brightness range on dark glass.
    pub dark_range: (f32, f32),
    /// Strength of the bright edge that catches the light.
    pub rim: f32,
    /// Width of the bright edge.
    pub rim_width: f32,
    /// Part of the rim that shows regardless of the light direction.
    pub rim_base: f32,
    /// Strength of the thin dark line just inside the outline.
    pub dark_edge: f32,
    /// Glow on the side facing away from the light.
    pub inner_glow: f32,
    /// Shade on the side facing the light.
    pub inner_shadow: f32,
    /// Optional colour tint; its alpha is the strength.
    pub tint: Option<Rgba>,
    /// Dark glass (uses [`Self::dark_range`] and lightens its edge band).
    pub dark: bool,
}

impl LiquidGlass {
    /// Controls and bars, readable over any content.
    pub const REGULAR: Self = Self {
        refraction: 17.0,
        depth: 13.0,
        outer_refraction: 3.0,
        outer_depth: 4.0,
        dispersion: 0.10,
        blur: 4.2,
        saturation: 1.45,
        light_range: (0.62, 1.0),
        dark_range: (0.06, 0.52),
        rim: 0.75,
        rim_width: 0.8,
        rim_base: 0.34,
        dark_edge: 0.22,
        inner_glow: 0.16,
        inner_shadow: 0.05,
        tint: None,
        dark: false,
    };

    /// Clear glass that stays transparent, for controls over photos and video.
    pub const CLEAR: Self = Self {
        refraction: 24.0,
        depth: 18.0,
        outer_refraction: 4.0,
        dispersion: 0.20,
        blur: 0.5,
        saturation: 1.25,
        light_range: (0.10, 1.0),
        dark_range: (0.04, 0.92),
        rim: 0.85,
        inner_glow: 0.12,
        inner_shadow: 0.07,
        ..Self::REGULAR
    };

    /// Menus, sheets and panels: thicker, blurrier, softer light.
    pub const THICK: Self = Self {
        refraction: 34.0,
        depth: 26.0,
        outer_depth: 5.0,
        blur: 11.0,
        saturation: 1.6,
        light_range: (0.68, 1.0),
        dark_range: (0.09, 0.44),
        inner_glow: 0.10,
        ..Self::REGULAR
    };

    /// A small magnifying lens (slider / switch thumbs while held).
    pub const LENS: Self = Self {
        refraction: 20.0,
        depth: 9.4,
        outer_refraction: 6.0,
        outer_depth: 1.6,
        dispersion: 0.17,
        blur: 0.0,
        saturation: 1.06,
        light_range: (0.15, 1.0),
        dark_range: (0.06, 1.0),
        rim: 1.0,
        rim_width: 0.75,
        rim_base: 0.06,
        dark_edge: 0.92,
        inner_glow: 0.20,
        inner_shadow: 0.09,
        ..Self::REGULAR
    };

    /// Returns the material tinted with `color` (alpha = strength).
    #[must_use]
    pub const fn tinted(mut self, color: Rgba) -> Self {
        self.tint = Some(color);
        self
    }

    /// Returns the dark-glass variant when `dark` is true.
    #[must_use]
    pub const fn dark(mut self, dark: bool) -> Self {
        self.dark = dark;
        self
    }
}

/// Puts `glass` on `style`. Unless `keep_fill`, the node's own opaque fill is
/// dropped and its hover fill becomes a faint white sheen, so a themed
/// component (button, card) turns into glass instead of covering it.
pub(crate) fn apply_glass(style: &mut BoxStyle, glass: LiquidGlass, keep_fill: bool) {
    style.liquid_glass = Some(glass);
    if !keep_fill {
        style.bg = None;
        style.gradient = None;
        if style.hover_bg.is_some() {
            style.hover_bg = Some(Rgba::rgba8(255, 255, 255, 22));
        }
    }
}

impl DivBuilder {
    /// Renders this container as refracting [`LiquidGlass`] over whatever was
    /// painted behind it. Keep the container's own `bg` empty or translucent.
    pub fn liquid_glass(mut self, glass: LiquidGlass) -> Self {
        self.style.liquid_glass = Some(glass);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BoxDecoration, UiArena, decorate_node, div};

    #[test]
    fn decoration_glass_should_drop_the_component_fill_unless_a_colour_is_given() {
        let mut arena = UiArena::default();
        let red = Rgba::rgba8(255, 0, 0, 255);
        let id = div()
            .bg(red)
            .decoration(BoxDecoration::new().liquid_glass(LiquidGlass::CLEAR))
            .build(&mut arena);
        assert!(arena.nodes[id].style.bg.is_none());
        assert_eq!(arena.nodes[id].style.liquid_glass, Some(LiquidGlass::CLEAR));

        let tint = red.with_alpha(0.2);
        let id = div().bg(red).build(&mut arena);
        decorate_node(
            &mut arena,
            id,
            BoxDecoration::new()
                .color(tint)
                .liquid_glass(LiquidGlass::REGULAR),
        );
        assert_eq!(arena.nodes[id].style.bg, Some(tint));
    }
}
