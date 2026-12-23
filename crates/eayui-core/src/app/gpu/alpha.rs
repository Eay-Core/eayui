//! Transparent window surfaces (#271).

/// Alpha mode for a window surface, and whether what is behind the window shows through it.
pub(super) fn surface_alpha(
    offered: &[wgpu::CompositeAlphaMode],
    backend: wgpu::Backend,
    transparent: bool,
) -> Option<(wgpu::CompositeAlphaMode, bool)> {
    use wgpu::CompositeAlphaMode::{Opaque, PreMultiplied};
    // wgpu lists only `Opaque` for both, but a WebGPU canvas takes `PreMultiplied`, and a GL one
    // is blended by its alpha whatever the mode says.
    if transparent && backend == wgpu::Backend::BrowserWebGpu {
        return Some((PreMultiplied, true));
    }
    let mode = pick_alpha_mode(offered, transparent)?;
    let through = transparent && (mode != Opaque || backend == wgpu::Backend::Gl);
    Some((mode, through))
}

/// The platform's first choice, or for a transparent window one that lets the desktop show
/// through. Falls back to the first when there is none.
fn pick_alpha_mode(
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

/// `color` as the surface stores it. See-through: premultiplied, so zero alpha is clear whatever
/// the RGB. Otherwise the canvas has no alpha.
pub(super) fn canvas_color(color: wgpu::Color, see_through: bool) -> wgpu::Color {
    if !see_through {
        return wgpu::Color { a: 1.0, ..color };
    }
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
    fn browser_canvases_can_be_transparent() {
        use wgpu::Backend::{BrowserWebGpu, Dx12, Gl};
        let only = [Opaque];
        assert_eq!(
            surface_alpha(&only, BrowserWebGpu, true),
            Some((PreMultiplied, true))
        );
        assert_eq!(surface_alpha(&only, Gl, true), Some((Opaque, true)));
        assert_eq!(surface_alpha(&only, Dx12, true), Some((Opaque, false)));
        for backend in [BrowserWebGpu, Gl, Dx12] {
            assert_eq!(surface_alpha(&only, backend, false), Some((Opaque, false)));
        }
    }

    #[test]
    fn white_at_zero_alpha_is_clear() {
        let white = wgpu::Color {
            a: 0.0,
            ..wgpu::Color::WHITE
        };
        assert_eq!(canvas_color(white, true), wgpu::Color::TRANSPARENT);
        assert_eq!(canvas_color(white, false), wgpu::Color::WHITE);
    }
}
