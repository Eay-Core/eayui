use crate::DocsApp;
use crate::anchors::{ANCHOR_AR_PORTRAIT, ANCHOR_AR_RTL, ANCHOR_AR_SQUARE};
use eayui_components::{AspectRatio, compute_aspect_height};
use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_mono};

/// Builds a rich pure-GPU SDF editorial artwork card wrapped inside [`AspectRatio`].
pub(crate) fn build_aspect_media_card(
    arena: &mut UiArena,
    theme: &EayTheme,
    width: f32,
    ratio: f32,
    ratio_tag: &str,
    caption: &str,
    is_rtl: bool,
) -> NodeId {
    let c = &theme.colors;
    let h = compute_aspect_height(width, ratio);

    let sky_top = Rgba::rgba8(24, 24, 32, 255);
    let sky_mid = Rgba::rgba8(39, 39, 52, 255);
    let horizon = Rgba::rgba8(63, 63, 82, 255);
    let ridge_far = Rgba::rgba8(30, 30, 40, 255);
    let ridge_near = Rgba::rgba8(18, 18, 24, 255);
    let orb_glow = c.accent.with_alpha(0.24);
    let orb_core = Rgba::rgba8(244, 244, 248, 235);

    let orb_sz = (width.min(h) * 0.24).clamp(24.0, 56.0);
    let glow_sz = orb_sz * 1.85;
    let orb_x = if is_rtl { width * 0.24 } else { width * 0.68 };
    let orb_y = h * 0.22;

    let mut layers = vec![
        // Layered atmospheric bands
        div()
            .absolute()
            .inset(Some(0.0), Some(0.0), None, Some(0.0))
            .h(h * 0.45)
            .bg(sky_top)
            .build(arena),
        div()
            .absolute()
            .inset(Some(h * 0.38), Some(0.0), None, Some(0.0))
            .h(h * 0.34)
            .bg(sky_mid)
            .build(arena),
        div()
            .absolute()
            .inset(Some(h * 0.62), Some(0.0), None, Some(0.0))
            .h(h * 0.22)
            .bg(horizon)
            .build(arena),
        // Soft luminous orb
        div()
            .absolute()
            .inset(
                Some(orb_y - (glow_sz - orb_sz) * 0.5),
                None,
                None,
                Some(orb_x - (glow_sz - orb_sz) * 0.5),
            )
            .w(glow_sz)
            .h(glow_sz)
            .bg(orb_glow)
            .rounded(glow_sz * 0.5)
            .build(arena),
        div()
            .absolute()
            .inset(Some(orb_y), None, None, Some(orb_x))
            .w(orb_sz)
            .h(orb_sz)
            .bg(orb_core)
            .rounded(orb_sz * 0.5)
            .build(arena),
        // Layered architectural / mountain silhouettes
        div()
            .absolute()
            .inset(Some(h * 0.64), None, None, Some(-width * 0.08))
            .w(width * 0.72)
            .h(h * 0.48)
            .bg(ridge_far)
            .rounded(width * 0.26)
            .build(arena),
        div()
            .absolute()
            .inset(Some(h * 0.72), None, None, Some(width * 0.32))
            .w(width * 0.82)
            .h(h * 0.46)
            .bg(ridge_near)
            .rounded(width * 0.28)
            .build(arena),
    ];

    // Ratio pill overlay in top corner
    let pill = div()
        .row()
        .px(8.0)
        .py(3.0)
        .bg(Rgba::rgba8(9, 9, 11, 200))
        .border(1.0, Rgba::rgba8(255, 255, 255, 36))
        .rounded(theme.radius.sm)
        .child(text_mono(
            arena,
            ratio_tag,
            Rgba::rgba8(244, 244, 245, 255),
            10.5,
        ))
        .build(arena);
    let (pill_r, pill_l) = if is_rtl {
        (Some(10.0), None)
    } else {
        (None, Some(10.0))
    };
    layers.push(
        div()
            .absolute()
            .inset(Some(10.0), pill_r, None, pill_l)
            .child(pill)
            .build(arena),
    );

    // Bottom editorial caption bar
    let dims = format!("{}x{}", width.round() as i32, h.round() as i32);
    let cap_items = if is_rtl {
        [
            text_mono(arena, dims, Rgba::rgba8(161, 161, 170, 255), 10.5),
            text_medium(
                arena,
                caption,
                Rgba::rgba8(244, 244, 245, 255),
                theme.type_scale.caption,
            ),
        ]
    } else {
        [
            text_medium(
                arena,
                caption,
                Rgba::rgba8(244, 244, 245, 255),
                theme.type_scale.caption,
            ),
            text_mono(arena, dims, Rgba::rgba8(161, 161, 170, 255), 10.5),
        ]
    };
    layers.push(
        div()
            .absolute()
            .inset(None, Some(0.0), Some(0.0), Some(0.0))
            .row()
            .px(12.0)
            .py(8.0)
            .items_center()
            .justify_between()
            .bg(Rgba::rgba8(9, 9, 11, 175))
            .children(cap_items)
            .build(arena),
    );

    let canvas = div().w(width).h(h).children(layers).build(arena);
    AspectRatio::new(width, ratio, canvas)
        .radius(theme.radius.lg)
        .bg(sky_top)
        .build(arena, theme)
}

impl DocsApp {
    pub(super) fn examples_aspect_ratio(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        // 1. Square (1 / 1)
        let sq_card = build_aspect_media_card(arena, t, 240.0, 1.0, "1 / 1", "Square Cover", false);
        let sec_square = div()
            .col()
            .w_full()
            .anchor(ANCHOR_AR_SQUARE)
            .child(self.example_frame(
                arena,
                "Square",
                "A square aspect ratio container using ratio = 1.0 / 1.0 for avatars, album covers, and gallery tiles.",
                sq_card,
            ))
            .build(arena);

        // 2. Portrait (9 / 16)
        let port_card = build_aspect_media_card(
            arena,
            t,
            180.0,
            9.0 / 16.0,
            "9 / 16",
            "Portrait Frame",
            false,
        );
        let sec_portrait = div()
            .col()
            .w_full()
            .anchor(ANCHOR_AR_PORTRAIT)
            .child(self.example_frame(
                arena,
                "Portrait",
                "A vertical portrait container using ratio = 9.0 / 16.0 for stories, mobile previews, and posters.",
                port_card,
            ))
            .build(arena);

        // 3. RTL
        let rtl_card = build_aspect_media_card(
            arena,
            t,
            320.0,
            16.0 / 9.0,
            "16 / 9  RTL",
            "dir=\"rtl\" Media Frame",
            true,
        );
        let rtl_body = div()
            .col()
            .items_end()
            .gap(8.0)
            .children([
                rtl_card,
                text(
                    arena,
                    "Mirrors overlay ratio badge, focal orb placement, and footer metadata alignment for RTL layouts.",
                    c.text_muted,
                    t.type_scale.caption,
                ),
            ])
            .build(arena);
        let sec_rtl = div()
            .col()
            .w_full()
            .anchor(ANCHOR_AR_RTL)
            .child(self.example_frame(
                arena,
                "RTL",
                "Right-to-left aspect ratio media frame with mirrored overlay badges and caption flow.",
                rtl_body,
            ))
            .build(arena);

        vec![sec_square, sec_portrait, sec_rtl]
    }
}
