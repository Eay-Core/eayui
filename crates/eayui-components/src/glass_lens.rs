//! Glass thumbs: the knob of a [`crate::Switch`] or [`crate::Slider`] that
//! turns into a small [`LiquidGlass::LENS`] while it is held.

use eayui_core::{DivBuilder, EayTheme, LiquidGlass, Rgba, Spring, UiArena};

/// Pose of a thumb at lens progress `t` (`0` resting, `1` held): how much of
/// its solid fill is left, and its scale when it grows by `grow` at full hold.
#[must_use]
pub fn lens_pose(t: f32, grow: f32) -> (f32, f32) {
    let t = t.clamp(0.0, 1.0);
    (1.0 - t, 1.0 + grow * t)
}

/// Whether `theme` is a dark theme (its canvas is darker than mid grey).
pub(crate) fn theme_is_dark(theme: &EayTheme) -> bool {
    let c = theme.colors.canvas;
    0.299 * c.r + 0.587 * c.g + 0.114 * c.b < 0.5
}

/// Lens progress of the thumb keyed `key`: springs to `1` while `held`.
pub(crate) fn lens_progress(arena: &mut UiArena, key: u64, held: bool) -> f32 {
    let target = if held { 1.0 } else { 0.0 };
    arena
        .animate_spring_with(key, target, Spring::SNAPPY)
        .clamp(0.0, 1.0)
}

/// Fills `thumb` with `fill` at rest; as `t` rises the fill clears to a glass
/// lens and the thumb grows by `grow`. With reduced transparency the thumb
/// keeps its fill and only grows.
pub(crate) fn lens_thumb(
    arena: &UiArena,
    thumb: DivBuilder,
    fill: Rgba,
    t: f32,
    grow: f32,
) -> DivBuilder {
    if t <= 0.01 {
        return thumb.bg(fill);
    }
    let (solid, scale) = lens_pose(t, grow);
    if arena.reduced_transparency {
        return thumb.bg(fill).scale(scale);
    }
    thumb
        .liquid_glass(LiquidGlass::LENS)
        .bg(fill.with_alpha(fill.a * solid))
        .scale(scale)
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
        let rest = lens_thumb(&arena, div(), white, 0.0, 0.3).build(&mut arena);
        assert!(arena.nodes[rest].style.liquid_glass.is_none());
        assert_eq!(arena.nodes[rest].style.bg, Some(white));

        let held = lens_thumb(&arena, div(), white, 1.0, 0.3).build(&mut arena);
        assert_eq!(
            arena.nodes[held].style.liquid_glass,
            Some(LiquidGlass::LENS)
        );
        assert_eq!(arena.nodes[held].style.bg.map(|c| c.a), Some(0.0));
        assert!((arena.nodes[held].style.scale - 1.3).abs() < 1e-6);

        arena.reduced_transparency = true;
        let solid = lens_thumb(&arena, div(), white, 1.0, 0.3).build(&mut arena);
        assert!(arena.nodes[solid].style.liquid_glass.is_none());
        assert_eq!(arena.nodes[solid].style.bg, Some(white));
    }
}
