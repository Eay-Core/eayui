//! Glass thumbs: the knob of a [`crate::Switch`] or [`crate::Slider`] that
//! turns into a small [`LiquidGlass::LENS`] while it is held.

use eayui_core::{DivBuilder, EayTheme, LiquidGlass, Rgba, UiArena};

/// Pose of a thumb at lens progress `t` (`0` resting, `1` held): how much of
/// its solid fill is left, and its scale when it grows by `grow` at full hold.
#[must_use]
pub fn lens_pose(t: f32, grow: f32) -> (f32, f32) {
    let t = t.clamp(0.0, 1.0);
    (1.0 - t, 1.0 + grow * t)
}

/// Whether `theme` is a dark theme (its canvas is darker than mid grey).
pub(crate) fn theme_is_dark(theme: &EayTheme) -> bool {
    is_dark(theme.colors.canvas)
}

/// Whether `c` is darker than mid grey.
pub(crate) fn is_dark(c: Rgba) -> bool {
    0.299 * c.r + 0.587 * c.g + 0.114 * c.b < 0.5
}

/// Colours for content on a glass surface that follows the page behind it. Without glass it
/// is simply the theme.
pub(crate) struct OnGlass {
    /// `0` over light content, `1` over dark.
    pub(crate) darkness: f32,
    pub(crate) text: Rgba,
    /// Fill of a recess in the glass.
    pub(crate) shade: Rgba,
}

impl OnGlass {
    /// `key` is the one the surface passes to [`DivBuilder::watch_backdrop`].
    pub(crate) fn new(arena: &mut UiArena, theme: &EayTheme, key: u64, glass: bool) -> Self {
        let c = &theme.colors;
        let dark_theme = theme_is_dark(theme);
        let darkness = if glass {
            arena.backdrop_darkness(key, dark_theme)
        } else {
            f32::from(u8::from(dark_theme))
        };
        let (light, dark) = if dark_theme {
            (c.text, c.canvas)
        } else {
            (c.canvas, c.text)
        };
        Self {
            darkness,
            text: if glass {
                dark.lerp(light, darkness)
            } else {
                c.text_secondary
            },
            shade: dark.with_alpha(0.09 + 0.41 * darkness),
        }
    }
}

/// Fills `thumb`, `height` px high, with `fill` at rest; as `lift` rises the fill clears to a
/// glass lens. With reduced transparency the thumb keeps its fill.
pub(crate) fn lens_thumb(
    arena: &UiArena,
    thumb: DivBuilder,
    fill: Rgba,
    lift: f32,
    height: f32,
) -> DivBuilder {
    if lift <= 0.01 || arena.reduced_transparency {
        return thumb.bg(fill);
    }
    thumb
        .liquid_glass(LiquidGlass::LENS.scaled(height / 35.0).presence(lift))
        .bg(fill.with_alpha(fill.a * lens_pose(lift, 0.0).0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use eayui_core::div;

    #[test]
    fn lens_pose_should_clear_the_fill_and_grow_as_the_thumb_is_held() {
        assert_eq!(lens_pose(0.0, 0.3), (1.0, 1.0));
        assert_eq!(lens_pose(1.0, 0.3), (0.0, 1.3));
        let (solid, scale) = lens_pose(0.5, 0.3);
        assert!((solid - 0.5).abs() < 1e-6 && (scale - 1.15).abs() < 1e-6);
        assert_eq!(lens_pose(4.0, 0.3), lens_pose(1.0, 0.3));
    }

    #[test]
    fn lens_thumb_should_be_glass_only_while_held_and_transparency_is_allowed() {
        let mut arena = UiArena::default();
        let white = Rgba::rgba8(255, 255, 255, 255);
        let rest = lens_thumb(&arena, div(), white, 0.0, 35.0).build(&mut arena);
        assert!(arena.nodes[rest].style.liquid_glass.is_none());
        assert_eq!(arena.nodes[rest].style.bg, Some(white));

        let held = lens_thumb(&arena, div(), white, 1.0, 35.0).build(&mut arena);
        assert_eq!(
            arena.nodes[held].style.liquid_glass,
            Some(Box::new(LiquidGlass::LENS))
        );
        assert_eq!(arena.nodes[held].style.bg.map(|c| c.a), Some(0.0));

        arena.reduced_transparency = true;
        let solid = lens_thumb(&arena, div(), white, 1.0, 35.0).build(&mut arena);
        assert!(arena.nodes[solid].style.liquid_glass.is_none());
        assert_eq!(arena.nodes[solid].style.bg, Some(white));
    }
}
