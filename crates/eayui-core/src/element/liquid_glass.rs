//! [`LiquidGlass`]: refracting glass material (optics ported from
//! `rust-glass`, MIT/Apache-2.0, <https://github.com/nannndev/rust-glass>).

use super::{BoxStyle, DivBuilder, UiArena};
use crate::{Rgba, Spring};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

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
    /// How far corners blend into the sides: `0` is a circular corner, `1` the continuous
    /// corner of Apple's shapes.
    pub smoothing: f32,
    /// Opacity of the drop shadow the glass casts itself (`0` = none).
    pub shadow: f32,
    /// Softness of that shadow.
    pub shadow_blur: f32,
    /// Downward offset of that shadow.
    pub shadow_y: f32,
    /// How much colour of the light passing through the glass the shadow carries
    /// (`0` is gray).
    pub shadow_tint: f32,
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
        smoothing: 0.0,
        shadow: 0.0,
        shadow_blur: 16.0,
        shadow_y: 6.0,
        shadow_tint: 0.35,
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
        shadow: 0.17,
        shadow_blur: 9.0,
        shadow_y: 5.0,
        shadow_tint: 0.95,
        ..Self::REGULAR
    };

    /// The held selection of a tab bar: a clear blob that stands out from the bar.
    pub const BLOB: Self = Self {
        refraction: 14.0,
        depth: 12.0,
        outer_refraction: 0.0,
        outer_depth: 2.0,
        dispersion: 0.45,
        light_range: (0.0, 1.0),
        dark_range: (0.0, 1.0),
        saturation: 1.05,
        rim: 0.55,
        rim_width: 0.6,
        rim_base: 0.12,
        dark_edge: 0.0,
        inner_glow: 0.05,
        inner_shadow: 0.0,
        smoothing: 1.0,
        shadow: 0.13,
        shadow_blur: 11.0,
        shadow_tint: 0.2,
        ..Self::LENS
    };

    /// Returns the material tinted with `color` (alpha = strength).
    #[must_use]
    pub const fn tinted(mut self, color: Rgba) -> Self {
        self.tint = Some(color);
        self
    }

    /// Returns the same look for a surface `k` times as large. The presets are made for
    /// controls about 35 px high.
    #[must_use]
    pub fn scaled(mut self, k: f32) -> Self {
        self.refraction *= k;
        self.depth *= k;
        self.outer_refraction *= k;
        self.outer_depth *= k;
        self.rim_width *= k.max(1.0).sqrt();
        self.shadow_blur *= k;
        self.shadow_y *= k;
        self
    }

    /// Returns the glass partly formed: `0` leaves the backdrop untouched, `1` is the full
    /// material. Animate it to let glass appear by thickening instead of fading in.
    #[must_use]
    pub fn presence(mut self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let range = |(lo, hi): (f32, f32)| (lo * t, 1.0 + (hi - 1.0) * t);
        self.refraction *= t;
        self.outer_refraction *= t;
        self.blur *= t;
        self.saturation = 1.0 + (self.saturation - 1.0) * t;
        self.light_range = range(self.light_range);
        self.dark_range = range(self.dark_range);
        self.rim *= t;
        self.dark_edge *= t;
        self.inner_glow *= t;
        self.inner_shadow *= t;
        self.shadow *= t;
        self.tint = self.tint.map(|c| c.with_alpha(c.a * t));
        self
    }

    /// Returns glass that floats over the page: continuous corners and a soft shadow coloured
    /// by the light that passes through.
    #[must_use]
    pub const fn floating(mut self) -> Self {
        self.smoothing = 1.0;
        self.shadow = 0.16;
        self
    }

    /// Returns glass between light (`0`) and dark (`1`), for fading from one to the other; see
    /// [`crate::UiArena::backdrop_darkness`].
    #[must_use]
    pub fn darkness(mut self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let mix = |a: f32, b: f32| a + (b - a) * t;
        let (light, dark) = (self.light_range, self.dark_range);
        self.light_range = (mix(light.0, dark.0), mix(light.1, dark.1));
        self.dark_range = self.light_range;
        self.dark = t >= 0.5;
        self
    }

    /// How far the shadow reaches past the outline.
    pub(crate) fn shadow_reach(&self) -> f32 {
        if self.shadow > 0.0 {
            self.shadow_blur * 1.6 + self.shadow_y.abs()
        } else {
            0.0
        }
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
    style.liquid_glass = Some(Box::new(glass));
    if !keep_fill {
        style.bg = None;
        style.gradient = None;
        if style.hover_bg.is_some() {
            style.hover_bg = Some(Rgba::rgba8(255, 255, 255, 22));
        }
    }
}

/// Which side a watched backdrop was on when it was last painted.
#[derive(Debug, Default)]
pub(crate) struct BackdropSides {
    /// By key: dark or not, and whether this frame asked for it.
    sides: RefCell<HashMap<u64, (bool, bool)>>,
    /// Painting changed a side, so a frame has to follow.
    flipped: Cell<bool>,
}

impl BackdropSides {
    pub(crate) fn begin_frame(&mut self) {
        self.flipped.set(false);
        self.sides
            .get_mut()
            .retain(|_, (_, used)| std::mem::take(used));
    }

    pub(crate) fn flipped(&self) -> bool {
        self.flipped.get()
    }
}

impl UiArena {
    /// How dark the page behind a node with [`DivBuilder::watch_backdrop`]`(key)` is: `0` for
    /// light, `1` for dark, and in between while it changes over. Pass it to
    /// [`LiquidGlass::darkness`] and blend the label colours with it, so both stay readable
    /// over any content. `initial` applies until the node has been painted once.
    pub fn backdrop_darkness(&mut self, key: u64, initial: bool) -> f32 {
        let sides = self.backdrop_sides.sides.get_mut();
        let side = sides.entry(key).or_insert((initial, true));
        side.1 = true;
        let target = if side.0 { 1.0 } else { 0.0 };
        self.animate_spring_with(
            0xDA2C_0000_0000_0000 ^ key,
            target,
            Spring::with_duration(0.35, 0.0),
        )
    }

    /// Notes the brightness painted behind the node that watches `key`.
    pub(crate) fn see_backdrop(&self, key: u64, luma: f32) {
        if let Some((dark, _)) = self.backdrop_sides.sides.borrow_mut().get_mut(&key) {
            // A gap between the two limits keeps mid tones from flickering.
            let now = if *dark { luma < 0.58 } else { luma < 0.42 };
            if std::mem::replace(dark, now) != now {
                self.backdrop_sides.flipped.set(true);
            }
        }
    }
}

impl DivBuilder {
    /// Renders this container as refracting [`LiquidGlass`] over whatever was
    /// painted behind it. Keep the container's own `bg` empty or translucent.
    pub fn liquid_glass(mut self, glass: LiquidGlass) -> Self {
        self.style.liquid_glass = Some(Box::new(glass));
        self
    }

    /// Renders the [`Self::glass_drop`]s inside this container as one body of [`LiquidGlass`]:
    /// drops closer than about `fuse` logical pixels run together like liquid. Animate the
    /// drops apart to let one split off another. The first 8 drops take part.
    pub fn glass_group(mut self, glass: LiquidGlass, fuse: f32) -> Self {
        self.style.liquid_glass = Some(Box::new(glass));
        self.style.glass_fuse = Some(fuse.max(0.0));
        self
    }

    /// Makes this node one shape of the [`Self::glass_group`] around it, with the node's own
    /// size, corners and transform. `tint` colours this shape (alpha = strength). Leave the
    /// node without a `bg`.
    pub fn glass_drop(mut self, tint: Option<Rgba>) -> Self {
        self.style.glass_drop = Some(tint.unwrap_or(Rgba::rgba8(0, 0, 0, 0)));
        self
    }

    /// Watches how bright the page behind this node is, for
    /// [`crate::UiArena::backdrop_darkness`] of the same `key`.
    pub fn watch_backdrop(mut self, key: u64) -> Self {
        self.style.backdrop_watch = Some(key);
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
        assert_eq!(
            arena.nodes[id].style.liquid_glass.as_deref(),
            Some(&LiquidGlass::CLEAR)
        );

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
