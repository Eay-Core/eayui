//! Fit, overlay, and gallery examples for the `Image` docs page.

use super::*;
use eayui_components::ui;

impl DocsApp {
    /// Builds the fit, overlay, and gallery examples (in that order).
    pub(crate) fn examples_image_layout(&self, arena: &mut UiArena) -> [NodeId; 3] {
        let t = &self.theme;
        let c = &t.colors;
        let fit_body = ui!(arena, t =>
            Row(
                wrap,
                items_end,
                justify_center,
                gap: 14.0,
                children: [
                    // 5. Object Fit & Shapes
                    Image(
                        DEMO_PHOTOS[0].id,
                        size: (156.0, 108.0),
                        fit: ImageFit::Cover,
                        badge: "Cover",
                        caption: "Cover · Rounded",
                    ),
                    Image(
                        DEMO_PHOTOS[1].id,
                        size: (156.0, 108.0),
                        fit: ImageFit::Contain,
                        badge: "Contain",
                        shape: ImageShape::Square,
                        caption: "Contain · Square",
                    ),
                    Column(
                        items_center,
                        gap: 6.0,
                        children: [
                            Image(
                                DEMO_PHOTOS[3].id,
                                size: (108.0, 108.0),
                                shape: ImageShape::Circle,
                            ),
                            Text("1:1 · Circle", color: c.text_muted, size: t.type_scale.caption),
                        ],
                    ),
                    Image(
                        DEMO_PHOTOS[2].id,
                        size: (156.0, 74.0),
                        shape: ImageShape::Pill,
                        caption: "Pill crop",
                    ),
                ],
            )
        );
        let ex_fit = self.anchored_img_example(
            arena,
            ANCHOR_IMAGE_FIT,
            "Object Fit & Geometry Shapes",
            "Combine ImageFit (Cover, Contain, Fill), aspect_ratio(w / h), and ImageShape (Rounded, Square, Circle, Pill).",
            fit_body,
        );
        let overlays_body = ui!(arena, t =>
            Row(
                wrap,
                items_start,
                justify_center,
                gap: 14.0,
                children: [
                    // 6. Captions, Badges & Custom Overlay
                    Image(
                        DEMO_PHOTOS[0].id,
                        size: (204.0, 130.0),
                        badge: "4K",
                        caption: "Alpine ridge at dusk",
                        caption_overlay: true,
                    ),
                    Image(
                        DEMO_PHOTOS[2].id,
                        size: (204.0, 130.0),
                        badge: "RAW",
                        opacity: 0.85,
                        caption: "Emerald Valley · 85% opacity",
                    ),
                    Image(
                        DEMO_PHOTOS[1].id,
                        size: (204.0, 130.0),
                        overlay: Container(
                            absolute,
                            inset: (None, None, Some(8.0), Some(8.0)),
                            child: Badge("LIVE GPU", tone: BadgeTone::Accent),
                        ),
                        caption: "Custom .overlay(node)",
                    ),
                ],
            )
        );
        let ex_overlays = self.anchored_img_example(
            arena,
            ANCHOR_IMAGE_OVERLAYS,
            "Captions, Badges & Custom Overlays",
            "Pair images with gradient caption scrims, figcaption labels, corner badges, opacity, or arbitrary GPU overlays.",
            overlays_body,
        );
        let gallery_body = ui!(arena, t =>
            Column(
                items_center,
                gap: 12.0,
                children: [
                    Row(
                        wrap,
                        justify_center,
                        gap: 10.0,
                        children: [
                            // 7. Interactive Gallery + Full-Viewport GPU Lightbox
                            for (i, p) in DEMO_PHOTOS.iter().enumerate() {
                                Image(
                                    p.id,
                                    size: (162.0, 114.0),
                                    fit: ImageFit::Cover,
                                    badge: p.badge,
                                    caption: p.title,
                                    caption_overlay: true,
                                    zoomable: true,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Img(
                                        crate::ImgMsg::LightboxOpen(i),
                                    )),
                                )
                            }
                        ],
                    ),
                    Row(
                        items_center,
                        gap: 6.0,
                        px: 10.0,
                        py: 5.0,
                        bg: c.surface,
                        border: (1.0, c.border),
                        rounded: t.radius.sm,
                        children: [
                            Icon(IconKind::Eye, size: 12.0, color: Rgba::rgba8(96, 165, 250, 255)),
                            Text(
                                "Click any thumbnail to launch ImageLightbox with spring zoom (- / 1:1 / +), Contain/Cover toggle, and < / > navigation.",
                                color: c.text_secondary,
                                size: 11.0,
                            ),
                        ],
                    ),
                ],
            )
        );
        let ex_gallery = self.anchored_img_example(
            arena,
            ANCHOR_IMAGE_LIGHTBOX,
            "Gallery & GPU Lightbox",
            "Wire zoomable(true) and on_click to open ImageLightbox over the viewport.",
            gallery_body,
        );
        [ex_fit, ex_overlays, ex_gallery]
    }
}
