//! Fit, overlay, and gallery examples for the `Image` docs page.

use super::*;

impl DocsApp {
    /// Builds the fit, overlay, and gallery examples (in that order).
    pub(crate) fn examples_image_layout(&self, arena: &mut UiArena) -> [NodeId; 3] {
        let t = &self.theme;
        let c = &t.colors;
        // 5. Object Fit & Shapes
        let fit_cover = Image::new(DEMO_PHOTOS[0].id)
            .size(156.0, 108.0)
            .fit(ImageFit::Cover)
            .badge("Cover")
            .caption("Cover · Rounded")
            .build(arena, t);
        let fit_contain = Image::new(DEMO_PHOTOS[1].id)
            .size(156.0, 108.0)
            .fit(ImageFit::Contain)
            .badge("Contain")
            .shape(ImageShape::Square)
            .caption("Contain · Square")
            .build(arena, t);
        let fit_circle = div()
            .col()
            .items_center()
            .gap(6.0)
            .children([
                Image::new(DEMO_PHOTOS[3].id)
                    .size(108.0, 108.0)
                    .shape(ImageShape::Circle)
                    .build(arena, t),
                text(arena, "1:1 · Circle", c.text_muted, t.type_scale.caption),
            ])
            .build(arena);
        let fit_pill = Image::new(DEMO_PHOTOS[2].id)
            .size(156.0, 74.0)
            .shape(ImageShape::Pill)
            .caption("Pill crop")
            .build(arena, t);
        let fit_body = div()
            .row()
            .wrap()
            .items_end()
            .justify_center()
            .gap(14.0)
            .children([fit_cover, fit_contain, fit_circle, fit_pill])
            .build(arena);
        let ex_fit = self.anchored_img_example(
            arena,
            ANCHOR_IMAGE_FIT,
            "Object Fit & Geometry Shapes",
            "Combine ImageFit (Cover, Contain, Fill), aspect_ratio(w / h), and ImageShape (Rounded, Square, Circle, Pill).",
            fit_body,
        );

        // 6. Captions, Badges & Custom Overlay
        let scrim_cap = Image::new(DEMO_PHOTOS[0].id)
            .size(204.0, 130.0)
            .badge("4K")
            .caption("Alpine ridge at dusk")
            .caption_overlay(true)
            .build(arena, t);
        let below_cap = Image::new(DEMO_PHOTOS[2].id)
            .size(204.0, 130.0)
            .badge("RAW")
            .opacity(0.85)
            .caption("Emerald Valley · 85% opacity")
            .build(arena, t);
        let custom_ov = div()
            .absolute()
            .inset(None, None, Some(8.0), Some(8.0))
            .child(
                Badge::new("LIVE GPU")
                    .tone(BadgeTone::Accent)
                    .build(arena, t),
            )
            .build(arena);
        let with_ov = Image::new(DEMO_PHOTOS[1].id)
            .size(204.0, 130.0)
            .overlay(custom_ov)
            .caption("Custom .overlay(node)")
            .build(arena, t);
        let overlays_body = div()
            .row()
            .wrap()
            .items_start()
            .justify_center()
            .gap(14.0)
            .children([scrim_cap, below_cap, with_ov])
            .build(arena);
        let ex_overlays = self.anchored_img_example(
            arena,
            ANCHOR_IMAGE_OVERLAYS,
            "Captions, Badges & Custom Overlays",
            "Pair images with gradient caption scrims, figcaption labels, corner badges, opacity, or arbitrary GPU overlays.",
            overlays_body,
        );

        // 7. Interactive Gallery + Full-Viewport GPU Lightbox
        let gallery_cards: Vec<NodeId> = DEMO_PHOTOS
            .iter()
            .enumerate()
            .map(|(i, p)| {
                Image::new(p.id)
                    .size(162.0, 114.0)
                    .fit(ImageFit::Cover)
                    .badge(p.badge)
                    .caption(p.title)
                    .caption_overlay(true)
                    .zoomable(true)
                    .on_click(crate::Msg::Demo(crate::DemoMsg::Img(
                        crate::ImgMsg::LightboxOpen(i),
                    )))
                    .build(arena, t)
            })
            .collect();
        let gallery_hint = div()
            .row()
            .items_center()
            .gap(6.0)
            .px(10.0)
            .py(5.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.sm)
            .children([
                Icon::new(IconKind::Eye).size(12.0).color(Rgba::rgba8(96, 165, 250, 255)).build(arena, t),
                text(arena, "Click any thumbnail to launch ImageLightbox with spring zoom (- / 1:1 / +), Contain/Cover toggle, and < / > navigation.", c.text_secondary, 11.0),
            ])
            .build(arena);
        let gallery_row = div()
            .row()
            .wrap()
            .justify_center()
            .gap(10.0)
            .children(gallery_cards)
            .build(arena);
        let gallery_body = div()
            .col()
            .items_center()
            .gap(12.0)
            .children([gallery_row, gallery_hint])
            .build(arena);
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
