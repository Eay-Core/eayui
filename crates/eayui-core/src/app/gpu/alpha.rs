//! Transparent window surfaces (#271).

/// Alpha mode for a window surface: the platform's first choice, or for a transparent window one
/// that lets the desktop show through. Falls back to the first when there is none.
pub(super) fn pick_alpha_mode(
    offered: &[wgpu::CompositeAlphaMode],
    transparent: bool,
) -> Option<wgpu::CompositeAlphaMode> {
    use wgpu::CompositeAlphaMode::{Inherit, PostMultiplied, PreMultiplied};
    // The framebuffer holds premultiplied colours. Metal offers only `PostMultiplied`, but that
    // just makes the layer non-opaque, and Core Animation expects premultiplied colours too.
    let wanted: &[_] = if cfg!(target_vendor = "apple") {
        &[PreMultiplied, PostMultiplied]
    } else {
        &[PreMultiplied, Inherit]
    };
    wanted
        .iter()
        .find(|mode| transparent && offered.contains(mode))
        .or(offered.first())
        .copied()
}

/// `color` as a non-opaque surface stores it, so zero alpha is clear whatever the RGB.
pub(super) fn premultiplied(color: wgpu::Color) -> wgpu::Color {
    wgpu::Color {
        r: color.r * color.a,
        g: color.g * color.a,
        b: color.b * color.a,
        a: color.a,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wgpu::CompositeAlphaMode::{Opaque, PreMultiplied};

    #[test]
    fn only_transparent_windows_leave_the_first_alpha_mode() {
        let offered = [Opaque, PreMultiplied];
        assert_eq!(pick_alpha_mode(&offered, false), Some(Opaque));
        assert_eq!(pick_alpha_mode(&offered, true), Some(PreMultiplied));
        assert_eq!(pick_alpha_mode(&[Opaque], true), Some(Opaque));
        assert_eq!(pick_alpha_mode(&[], true), None);
    }

    #[test]
    fn white_at_zero_alpha_is_clear() {
        let white = wgpu::Color {
            a: 0.0,
            ..wgpu::Color::WHITE
        };
        assert_eq!(premultiplied(white), wgpu::Color::TRANSPARENT);
        assert_eq!(premultiplied(wgpu::Color::WHITE), wgpu::Color::WHITE);
    }
}
