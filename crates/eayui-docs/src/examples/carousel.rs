use crate::previews::{
    ACT_PREVIEW_CAROUSEL_API_DOT_BASE, ACT_PREVIEW_CAROUSEL_API_NEXT,
    ACT_PREVIEW_CAROUSEL_API_PREV, ACT_PREVIEW_CAROUSEL_AUTO_NEXT, ACT_PREVIEW_CAROUSEL_AUTO_PREV,
    ACT_PREVIEW_CAROUSEL_AUTO_TOGGLE, ACT_PREVIEW_CAROUSEL_RTL_NEXT, ACT_PREVIEW_CAROUSEL_RTL_PREV,
    ACT_PREVIEW_CAROUSEL_SIZE_NEXT, ACT_PREVIEW_CAROUSEL_SIZE_PREV,
    ACT_PREVIEW_CAROUSEL_SPACE_NEXT, ACT_PREVIEW_CAROUSEL_SPACE_PREV,
    ACT_PREVIEW_CAROUSEL_VERT_NEXT, ACT_PREVIEW_CAROUSEL_VERT_PREV,
};
use crate::{
    ANCHOR_CAROUSEL_API, ANCHOR_CAROUSEL_COMPOSITION, ANCHOR_CAROUSEL_ORIENTATION,
    ANCHOR_CAROUSEL_PLUGINS, ANCHOR_CAROUSEL_RTL, ANCHOR_CAROUSEL_SIZES, ANCHOR_CAROUSEL_SPACING,
    DocsApp,
};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, Carousel, CarouselApi, CarouselDirection,
    CarouselItem, CarouselOrientation, ControlSize,
};
use eayui_core::{NodeId, UiArena, div, text, text_bold, text_mono, text_semibold};

impl DocsApp {
    pub(super) fn examples_carousel(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        // Helper for numbered square-like carousel cards matching shadcn's 1..=5 cards.
        let make_num_slides = |arena: &mut UiArena, count: usize, subtitle: &str| -> Vec<NodeId> {
            (1..=count)
                .map(|n| {
                    let body = div()
                        .col()
                        .items_center()
                        .justify_center()
                        .gap(4.0)
                        .children([
                            text_bold(arena, &n.to_string(), c.text, 26.0),
                            text(arena, subtitle, c.text_muted, t.type_scale.caption),
                        ])
                        .build(arena);
                    CarouselItem::new(body).build(arena, t)
                })
                .collect()
        };

        // 1. Composition anatomy diagram
        let comp_lines = [
            "Carousel",
            "├── CarouselContent (spring-animated clipped track)",
            "│   ├── CarouselItem",
            "│   └── CarouselItem",
            "├── CarouselPrevious (ArrowLeft / ChevronUp)",
            "└── CarouselNext (ArrowRight / ChevronDown)",
        ];
        let comp_nodes: Vec<NodeId> = comp_lines
            .into_iter()
            .map(|line| text_mono(arena, line, c.text, t.type_scale.small))
            .collect();
        let comp_box = div()
            .col()
            .w_full()
            .gap(4.0)
            .p(t.space.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children(comp_nodes)
            .build(arena);
        let sec_composition = div()
            .col()
            .w_full()
            .anchor(ANCHOR_CAROUSEL_COMPOSITION)
            .child(self.example_frame(
                arena,
                "Composition",
                "Compose Carousel with CarouselItem slides, CarouselPrevious/CarouselNext buttons, and CarouselOptions.",
                comp_box,
            ))
            .build(arena);

        // 2. Sizes (basis-1/3)
        let size_slides = make_num_slides(arena, 5, "basis-1/3");
        let size_carousel = Carousel::new(
            size_slides,
            self.preview.carousel_size_slide,
            ACT_PREVIEW_CAROUSEL_SIZE_PREV,
            ACT_PREVIEW_CAROUSEL_SIZE_NEXT,
        )
        .id(0xCA05_0010)
        .size(440.0, 148.0)
        .basis(1.0 / 3.0)
        .spacing(12.0)
        .loop_slides(false)
        .build(arena, t);
        let sec_sizes = div()
            .col()
            .w_full()
            .anchor(ANCHOR_CAROUSEL_SIZES)
            .child(self.example_frame(
                arena,
                "Sizes (basis-1/3)",
                "Use .basis(1.0 / 3.0) to show 3 items side-by-side in the viewport with smooth spring steps.",
                size_carousel,
            ))
            .build(arena);

        // 3. Spacing (pl-4 / -ml-4 -> 16px)
        let space_slides = make_num_slides(arena, 5, "gap 16px");
        let space_carousel = Carousel::new(
            space_slides,
            self.preview.carousel_space_slide,
            ACT_PREVIEW_CAROUSEL_SPACE_PREV,
            ACT_PREVIEW_CAROUSEL_SPACE_NEXT,
        )
        .id(0xCA05_0020)
        .size(440.0, 148.0)
        .basis(0.5)
        .spacing(16.0)
        .loop_slides(false)
        .build(arena, t);
        let sec_spacing = div()
            .col()
            .w_full()
            .anchor(ANCHOR_CAROUSEL_SPACING)
            .child(self.example_frame(
                arena,
                "Spacing (16px)",
                "Set .spacing(16.0) alongside .basis(0.5) to control the gutter between adjacent items.",
                space_carousel,
            ))
            .build(arena);

        // 4. Orientation (Vertical)
        let vert_slides = make_num_slides(arena, 5, "vertical");
        let vert_carousel = Carousel::new(
            vert_slides,
            self.preview.carousel_vert_slide,
            ACT_PREVIEW_CAROUSEL_VERT_PREV,
            ACT_PREVIEW_CAROUSEL_VERT_NEXT,
        )
        .id(0xCA05_0030)
        .size(340.0, 200.0)
        .basis(0.5)
        .spacing(10.0)
        .orientation(CarouselOrientation::Vertical)
        .loop_slides(false)
        .build(arena, t);
        let sec_orientation = div()
            .col()
            .w_full()
            .anchor(ANCHOR_CAROUSEL_ORIENTATION)
            .child(self.example_frame(
                arena,
                "Orientation (Vertical)",
                "Pass .orientation(CarouselOrientation::Vertical) to slide along the Y axis with ChevronUp/ChevronDown buttons.",
                vert_carousel,
            ))
            .build(arena);

        // 5. API & Events (CarouselApi live state readout)
        let mut api = CarouselApi::new(5).with_loop(false);
        api.scroll_to(self.preview.carousel_api_slide);
        let api_slides = make_num_slides(arena, 5, "CarouselApi");
        let api_carousel = Carousel::new(
            api_slides,
            api.selected_snap(),
            ACT_PREVIEW_CAROUSEL_API_PREV,
            ACT_PREVIEW_CAROUSEL_API_NEXT,
        )
        .id(0xCA05_0040)
        .size(360.0, 152.0)
        .loop_slides(false)
        .show_counter(true)
        .on_select_dot(ACT_PREVIEW_CAROUSEL_API_DOT_BASE)
        .build(arena, t);

        let api_status = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([
                Badge::new(format!("snap: {}", api.selected_snap()))
                    .tone(BadgeTone::Accent)
                    .build(arena, t),
                Badge::new(format!("count: {}", api.snap_count()))
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
                Badge::new(format!("canPrev: {}", api.can_scroll_prev()))
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
                Badge::new(format!("canNext: {}", api.can_scroll_next()))
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
            ])
            .build(arena);

        let api_stack = div()
            .col()
            .items_center()
            .gap(t.space.sm)
            .children([api_carousel, api_status])
            .build(arena);
        let sec_api = div()
            .col()
            .w_full()
            .anchor(ANCHOR_CAROUSEL_API)
            .child(self.example_frame(
                arena,
                "API & Events (CarouselApi)",
                "Track selected_snap(), snap_count(), can_scroll_prev(), and can_scroll_next() with clickable dots.",
                api_stack,
            ))
            .build(arena);

        // 6. Plugins (Autoplay)
        let auto_slides = [
            ("GPU Spring", "Critically damped 120 FPS glide"),
            ("Zero React", "Pure Rust wgpu + taffy layout"),
            ("Autoplay", "Timed advance with live progress bar"),
            ("Looping", "Seamless wrap-around slide index"),
        ]
        .into_iter()
        .enumerate()
        .map(|(idx, (title, sub))| {
            let body = div()
                .col()
                .items_center()
                .justify_center()
                .gap(4.0)
                .children([
                    Badge::new(format!("0{}", idx + 1))
                        .tone(BadgeTone::Accent)
                        .build(arena, t),
                    text_semibold(arena, title, c.text, t.type_scale.body),
                    text(arena, sub, c.text_muted, t.type_scale.caption),
                ])
                .build(arena);
            CarouselItem::new(body).elevated(true).build(arena, t)
        })
        .collect::<Vec<_>>();

        let auto_carousel = Carousel::new(
            auto_slides,
            self.preview.carousel_auto_slide,
            ACT_PREVIEW_CAROUSEL_AUTO_PREV,
            ACT_PREVIEW_CAROUSEL_AUTO_NEXT,
        )
        .id(0xCA05_0050)
        .size(360.0, 156.0)
        .loop_slides(true)
        .autoplay(2.6, self.preview.carousel_auto_paused)
        .build(arena, t);

        let auto_ctrl = Button::new(if self.preview.carousel_auto_paused {
            "Resume Autoplay"
        } else {
            "Pause Autoplay"
        })
        .variant(ButtonVariant::Outline)
        .size(ControlSize::Sm)
        .on_click(ACT_PREVIEW_CAROUSEL_AUTO_TOGGLE)
        .build(arena, t);

        let auto_stack = div()
            .col()
            .items_center()
            .gap(t.space.sm)
            .children([auto_carousel, auto_ctrl])
            .build(arena);
        let sec_plugins = div()
            .col()
            .w_full()
            .anchor(ANCHOR_CAROUSEL_PLUGINS)
            .child(self.example_frame(
                arena,
                "Plugins (Autoplay)",
                "Enable .autoplay(delay_secs, paused) for smooth timed progression with a GPU progress bar.",
                auto_stack,
            ))
            .build(arena);

        // 7. RTL (Right-to-Left)
        let rtl_slides = make_num_slides(arena, 5, "dir=\"rtl\"");
        let rtl_carousel = Carousel::new(
            rtl_slides,
            self.preview.carousel_rtl_slide,
            ACT_PREVIEW_CAROUSEL_RTL_PREV,
            ACT_PREVIEW_CAROUSEL_RTL_NEXT,
        )
        .id(0xCA05_0060)
        .size(380.0, 148.0)
        .basis(0.5)
        .spacing(12.0)
        .direction(CarouselDirection::Rtl)
        .loop_slides(false)
        .show_counter(true)
        .build(arena, t);
        let sec_rtl = div()
            .col()
            .w_full()
            .anchor(ANCHOR_CAROUSEL_RTL)
            .child(self.example_frame(
                arena,
                "RTL (Right-to-Left)",
                "Set .direction(CarouselDirection::Rtl) to reverse slide progression and mirror navigation arrows.",
                rtl_carousel,
            ))
            .build(arena);

        vec![
            sec_composition,
            sec_sizes,
            sec_spacing,
            sec_orientation,
            sec_api,
            sec_plugins,
            sec_rtl,
        ]
    }

}
