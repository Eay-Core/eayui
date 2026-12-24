//! Live GPU showcase for `BoxDecoration` (gradients, layered & inset shadows,
//! per-corner radii, dashed/dotted/per-side borders, rings, ClipRRect, transforms,
//! GPU `DecorationImage` textures, and 2-pass `backdrop_blur` glassmorphism).

use crate::catalog::ComponentId;
use eayui_components::ui;
use eayui_core::{
    BorderRadius, BorderSides, BoxDecoration, BoxShadow, DecorationImage, EayTheme, ImageFit,
    ImageId, NodeId, Outline, Rgba, UiArena,
};

pub(crate) const DEMO_MESH_IMG: ImageId = ImageId(90_001);

/// Lazily synthesizes a rich 192×128 procedural mesh-gradient + geometric grid RGBA8 texture.
pub(crate) fn ensure_demo_texture(arena: &mut UiArena) {
    arena.images.ensure_with(DEMO_MESH_IMG, || {
        let w = 192u32;
        let h = 128u32;
        let mut px = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            let v = y as f32 / (h - 1) as f32;
            for x in 0..w {
                let u = x as f32 / (w - 1) as f32;
                let wave = ((u * 5.0 + v * 3.0).sin() * 0.5 + 0.5) * 0.28;
                let orb1 = (1.0 - ((u - 0.25).hypot(v - 0.30) * 1.9).min(1.0)).powi(2);
                let orb2 = (1.0 - ((u - 0.78).hypot(v - 0.72) * 1.7).min(1.0)).powi(2);
                let grid = if x % 24 == 0 || y % 24 == 0 {
                    0.10
                } else {
                    0.0
                };
                let r = (0.10 + orb1 * 0.58 + orb2 * 0.14 + wave * 0.22 + grid).clamp(0.0, 1.0);
                let g = (0.12 + orb1 * 0.24 + orb2 * 0.62 + wave * 0.18 + grid).clamp(0.0, 1.0);
                let b = (0.24 + orb1 * 0.72 + orb2 * 0.55 + wave * 0.35 + grid).clamp(0.0, 1.0);
                px.push((r * 255.0) as u8);
                px.push((g * 255.0) as u8);
                px.push((b * 255.0) as u8);
                px.push(255);
            }
        }
        (w, h, px)
    });
}

/// Builds the main live preview for `ComponentId::BoxDecoration`.
pub(super) fn build_decoration_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    id: ComponentId,
) -> Option<NodeId> {
    if id != ComponentId::BoxDecoration {
        return None;
    }
    ensure_demo_texture(arena);
    let c = &theme.colors;
    let white = Rgba::rgba8(255, 255, 255, 255);
    let white_sub = Rgba::rgba8(240, 244, 255, 215);

    Some(ui!(arena, theme =>
        Column(
            w_full,
            max_w: 520.0,
            gap: 14.0,
            children: [
                Row(
                    w_full,
                    h: 156.0,
                    items_center,
                    justify_center,
                    rounded: 12.0,
                    clip,
                    bg_linear: (135.0, Rgba::rgba8(15, 23, 42, 255), Rgba::rgba8(30, 27, 75, 255)),
                    border: (1.0, c.border),
                    children: [
                        // 1. Hero Glassmorphism Card floating over colorful gradient orbs (`backdrop_blur`)
                        Container(
                            absolute,
                            inset: (Some(14.0), None, None, Some(28.0)),
                            w: 110.0,
                            h: 110.0,
                            rounded: 55.0,
                            bg_radial: (Rgba::rgba8(99, 102, 241, 255), Rgba::rgba8(99, 102, 241, 0)),
                        ),
                        Container(
                            absolute,
                            inset: (Some(24.0), Some(32.0), None, None),
                            w: 120.0,
                            h: 120.0,
                            rounded: 60.0,
                            bg_radial: (Rgba::rgba8(236, 72, 153, 245), Rgba::rgba8(236, 72, 153, 0)),
                        ),
                        Container(
                            absolute,
                            inset: (None, None, Some(6.0), Some(160.0)),
                            w: 104.0,
                            h: 104.0,
                            rounded: 52.0,
                            bg_radial: (Rgba::rgba8(20, 184, 166, 235), Rgba::rgba8(20, 184, 166, 0)),
                        ),
                        Column(
                            w: 340.0,
                            p: 16.0,
                            gap: 5.0,
                            decoration: BoxDecoration::new()
                                .backdrop_blur(14.0)
                                .color(Rgba::rgba8(24, 24, 32, 118))
                                .border_radius(BorderRadius::all(14.0))
                                .border(BorderSides::all(1.0, Rgba::rgba8(255, 255, 255, 68)))
                                .shadow(BoxShadow::new(
                                    0.0,
                                    14.0,
                                    28.0,
                                    -6.0,
                                    Rgba::rgba8(0, 0, 0, 140),
                                ))
                                .shadow(BoxShadow::inset(
                                    0.0,
                                    1.0,
                                    8.0,
                                    0.0,
                                    Rgba::rgba8(255, 255, 255, 36),
                                )),
                            children: [
                                Text("backdrop_blur(14.0)", color: white, size: 11.0, family: Mono),
                                Text(
                                    "Frosted Glass + Multi-Shadow",
                                    color: white,
                                    size: 15.0,
                                    weight: SemiBold,
                                ),
                                Text(
                                    "2-pass Gaussian blur masked to exact SDF corners with translucent tint and hairline ring.",
                                    color: white_sub,
                                    size: 12.0,
                                ),
                            ],
                        ),
                    ],
                ),
                Row(
                    w_full,
                    gap: 12.0,
                    children: [
                        Column(
                            grow: 1.0,
                            basis_0,
                            h: 92.0,
                            p: 12.0,
                            justify_between,
                            bg_linear_3: (
                                135.0,
                                Rgba::rgba8(79, 70, 229, 255),
                                Rgba::rgba8(168, 85, 247, 255),
                                Rgba::rgba8(236, 72, 153, 255),
                            ),
                            rounded_corners: BorderRadius::only(18.0, 4.0, 18.0, 4.0),
                            shadow_layered,
                            children: [
                                // 2. Compact 3-tile row: 3-Stop Gradient, Dashed + Ring + Per-Corner, GPU DecorationImage + Transform
                                Text("3-Stop Linear", color: white, size: 12.0, weight: SemiBold),
                                Text("135deg", color: white_sub, size: 10.5, family: Mono),
                            ],
                        ),
                        Column(
                            grow: 1.0,
                            basis_0,
                            h: 92.0,
                            p: 12.0,
                            justify_between,
                            bg: c.elevated,
                            rounded: 12.0,
                            border_dashed: (1.5, c.accent, 6.0, 4.0),
                            shadow_inset: (0.0, 2.0, 10.0, 0.0, Rgba::rgba8(0, 0, 0, 90)),
                            outline: Outline::new(1.5, 3.0, c.accent.with_alpha(0.45)),
                            children: [
                                Text("Dashed + Ring", color: c.text, size: 12.0, weight: SemiBold),
                                Text("inset shadow", color: c.text_muted, size: 10.5, family: Mono),
                            ],
                        ),
                        Column(
                            grow: 1.0,
                            basis_0,
                            h: 92.0,
                            p: 12.0,
                            justify_between,
                            items_start,
                            decoration: BoxDecoration::new()
                                .image(DecorationImage::new(DEMO_MESH_IMG, ImageFit::Cover))
                                .border_radius(BorderRadius::all(12.0))
                                .border(BorderSides::all(1.0, Rgba::rgba8(255, 255, 255, 55))),
                            clip,
                            children: [
                                Container(
                                    px: 7.0,
                                    py: 3.0,
                                    rounded: 999.0,
                                    bg: Rgba::rgba8(15, 23, 42, 190),
                                    border: (1.0, Rgba::rgba8(255, 255, 255, 80)),
                                    rotate: -6.0,
                                    child: Text(
                                        "ROT -6°",
                                        color: white,
                                        size: 10.0,
                                        weight: Medium,
                                    ),
                                ),
                                Text("GPU Image Cover", color: white, size: 10.5, family: Mono),
                            ],
                        ),
                    ],
                ),
            ],
        )
    ))
}
