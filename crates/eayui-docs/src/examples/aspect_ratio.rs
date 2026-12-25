use crate::DocsApp;
use crate::anchors::{ANCHOR_AR_PORTRAIT, ANCHOR_AR_RTL, ANCHOR_AR_SQUARE};
use eayui_components::{AspectRatio, compute_aspect_height, ui};
use eayui_core::{EayTheme, NodeId, Rgba, UiArena};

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

    // Ratio pill overlay in top corner
    let pill = ui!(arena, theme =>
        Row(
            px: 8.0,
            py: 3.0,
            bg: Rgba::rgba8(9, 9, 11, 200),
            border: (1.0, Rgba::rgba8(255, 255, 255, 36)),
            rounded: theme.radius.sm,
            child: Text(
                ratio_tag,
                color: Rgba::rgba8(244, 244, 245, 255),
                size: 10.5,
                family: Mono,
            ),
        )
    );
    let (pill_r, pill_l) = if is_rtl {
        (Some(10.0), None)
    } else {
        (None, Some(10.0))
    };

    // Bottom editorial caption bar
    let dims = format!("{}x{}", width.round() as i32, h.round() as i32);
    let cap_items = if is_rtl {
        [
            ui!(arena, theme =>
                Text(dims, color: Rgba::rgba8(161, 161, 170, 255), size: 10.5, family: Mono)
            ),
            ui!(arena, theme =>
                Text(
                    caption,
                    color: Rgba::rgba8(244, 244, 245, 255),
                    size: theme.type_scale.caption,
                    weight: Medium,
                )
            ),
        ]
    } else {
        [
            ui!(arena, theme =>
                Text(
                    caption,
                    color: Rgba::rgba8(244, 244, 245, 255),
                    size: theme.type_scale.caption,
                    weight: Medium,
                )
            ),
            ui!(arena, theme =>
                Text(dims, color: Rgba::rgba8(161, 161, 170, 255), size: 10.5, family: Mono)
            ),
        ]
    };

    let canvas = ui!(arena, theme =>
        Container(
            w: width,
            h: h,
            children: [
                // Layered atmospheric bands
                Container(
                    absolute,
                    inset: (Some(0.0), Some(0.0), None, Some(0.0)),
                    h: h * 0.45,
                    bg: sky_top,
                ),
                Container(
                    absolute,
                    inset: (Some(h * 0.38), Some(0.0), None, Some(0.0)),
                    h: h * 0.34,
                    bg: sky_mid,
                ),
                Container(
                    absolute,
                    inset: (Some(h * 0.62), Some(0.0), None, Some(0.0)),
                    h: h * 0.22,
                    bg: horizon,
                ),
                // Soft luminous orb
                Container(
                    absolute,
                    inset: (
                        Some(orb_y - (glow_sz - orb_sz) * 0.5),
                        None,
                        None,
                        Some(orb_x - (glow_sz - orb_sz) * 0.5),
                    ),
                    w: glow_sz,
                    h: glow_sz,
                    bg: orb_glow,
                    rounded: glow_sz * 0.5,
                ),
                Container(
                    absolute,
                    inset: (Some(orb_y), None, None, Some(orb_x)),
                    w: orb_sz,
                    h: orb_sz,
                    bg: orb_core,
                    rounded: orb_sz * 0.5,
                ),
                // Layered architectural / mountain silhouettes
                Container(
                    absolute,
                    inset: (Some(h * 0.64), None, None, Some(-width * 0.08)),
                    w: width * 0.72,
                    h: h * 0.48,
                    bg: ridge_far,
                    rounded: width * 0.26,
                ),
                Container(
                    absolute,
                    inset: (Some(h * 0.72), None, None, Some(width * 0.32)),
                    w: width * 0.82,
                    h: h * 0.46,
                    bg: ridge_near,
                    rounded: width * 0.28,
                ),
                Container(
                    absolute,
                    inset: (Some(10.0), pill_r, None, pill_l),
                    child: pill,
                ),
                Row(
                    absolute,
                    inset: (None, Some(0.0), Some(0.0), Some(0.0)),
                    px: 12.0,
                    py: 8.0,
                    items_center,
                    justify_between,
                    bg: Rgba::rgba8(9, 9, 11, 175),
                    children: [..cap_items],
                ),
            ],
        )
    );
    ui!(arena, theme => AspectRatio(width, ratio, canvas, radius: theme.radius.lg, bg: sky_top))
}

impl DocsApp {
    pub(super) fn examples_aspect_ratio(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        // 1. Square (1 / 1)
        let sq_card = build_aspect_media_card(arena, t, 240.0, 1.0, "1 / 1", "Square Cover", false);
        let sec_square = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_AR_SQUARE,
                child: self.example_frame(
                    arena,
                    "Square",
                    "A square aspect ratio container using ratio = 1.0 / 1.0 for avatars, album covers, and gallery tiles.",
                    sq_card,
                ),
            )
        );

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
        let sec_portrait = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_AR_PORTRAIT,
                child: self.example_frame(
                    arena,
                    "Portrait",
                    "A vertical portrait container using ratio = 9.0 / 16.0 for stories, mobile previews, and posters.",
                    port_card,
                ),
            )
        );
        let rtl_body = ui!(arena, t =>
            Column(
                items_end,
                gap: 8.0,
                children: [
                    // 3. RTL
                    build_aspect_media_card(
                        arena,
                        t,
                        320.0,
                        16.0 / 9.0,
                        "16 / 9  RTL",
                        "dir=\"rtl\" Media Frame",
                        true,
                    ),
                    Text(
                        "Mirrors overlay ratio badge, focal orb placement, and footer metadata alignment for RTL layouts.",
                        color: c.text_muted,
                        size: t.type_scale.caption,
                    ),
                ],
            )
        );
        let sec_rtl = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_AR_RTL,
                child: self.example_frame(
                    arena,
                    "RTL",
                    "Right-to-left aspect ratio media frame with mirrored overlay badges and caption flow.",
                    rtl_body,
                ),
            )
        );

        vec![sec_square, sec_portrait, sec_rtl]
    }
}
