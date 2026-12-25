use crate::{
    ANCHOR_CAROUSEL_API, ANCHOR_CAROUSEL_COMPOSITION, ANCHOR_CAROUSEL_ORIENTATION,
    ANCHOR_CAROUSEL_PLUGINS, ANCHOR_CAROUSEL_RTL, ANCHOR_CAROUSEL_SIZES, ANCHOR_CAROUSEL_SPACING,
    DocsApp,
};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, Carousel, CarouselApi, CarouselDirection,
    CarouselItem, CarouselOrientation, ControlSize, ui,
};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    pub(super) fn examples_carousel(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        // Helper for numbered square-like carousel cards matching shadcn's 1..=5 cards.
        let make_num_slides =
            |arena: &mut UiArena, count: usize, subtitle: &str| -> Vec<NodeId> {
                (1..=count).map(|n| ui!(arena, t =>
                CarouselItem(
                    Column(
                        items_center,
                        justify_center,
                        gap: 4.0,
                        children: [
                            Text(n.to_string(), color: c.text, size: 26.0, weight: Bold),
                            Text(subtitle, color: c.text_muted, size: t.type_scale.caption),
                        ],
                    ),
                )
            )).collect()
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
        let comp_box = ui!(arena, t =>
            Column(
                w_full,
                gap: 4.0,
                p: t.space.md,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.md,
                children: [
                    for line in comp_lines.into_iter() {
                        Text(line, color: c.text, size: t.type_scale.small, family: Mono)
                    }
                ],
            )
        );
        let sec_composition = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CAROUSEL_COMPOSITION,
                child: self.example_frame(
                    arena,
                    "Composition",
                    "Compose Carousel with CarouselItem slides, CarouselPrevious/CarouselNext buttons, and CarouselOptions.",
                    comp_box,
                ),
            )
        );

        // 2. Sizes (basis-1/3)
        let size_slides = make_num_slides(arena, 5, "basis-1/3");
        let size_carousel = ui!(arena, t =>
            Carousel(
                size_slides,
                self.preview.carousel_size_slide,
                crate::Msg::Preview(crate::PreviewMsg::CarouselSizePrev),
                crate::Msg::Preview(crate::PreviewMsg::CarouselSizeNext),
                id: 0xCA05_0010,
                size: (440.0, 148.0),
                basis: 1.0 / 3.0,
                spacing: 12.0,
                loop_slides: false,
            )
        );
        let sec_sizes = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CAROUSEL_SIZES,
                child: self.example_frame(
                    arena,
                    "Sizes (basis-1/3)",
                    "Use .basis(1.0 / 3.0) to show 3 items side-by-side in the viewport with smooth spring steps.",
                    size_carousel,
                ),
            )
        );

        // 3. Spacing (pl-4 / -ml-4 -> 16px)
        let space_slides = make_num_slides(arena, 5, "gap 16px");
        let space_carousel = ui!(arena, t =>
            Carousel(
                space_slides,
                self.preview.carousel_space_slide,
                crate::Msg::Preview(crate::PreviewMsg::CarouselSpacePrev),
                crate::Msg::Preview(crate::PreviewMsg::CarouselSpaceNext),
                id: 0xCA05_0020,
                size: (440.0, 148.0),
                basis: 0.5,
                spacing: 16.0,
                loop_slides: false,
            )
        );
        let sec_spacing = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CAROUSEL_SPACING,
                child: self.example_frame(
                    arena,
                    "Spacing (16px)",
                    "Set .spacing(16.0) alongside .basis(0.5) to control the gutter between adjacent items.",
                    space_carousel,
                ),
            )
        );

        // 4. Orientation (Vertical)
        let vert_slides = make_num_slides(arena, 5, "vertical");
        let vert_carousel = ui!(arena, t =>
            Carousel(
                vert_slides,
                self.preview.carousel_vert_slide,
                crate::Msg::Preview(crate::PreviewMsg::CarouselVertPrev),
                crate::Msg::Preview(crate::PreviewMsg::CarouselVertNext),
                id: 0xCA05_0030,
                size: (340.0, 200.0),
                basis: 0.5,
                spacing: 10.0,
                orientation: CarouselOrientation::Vertical,
                loop_slides: false,
            )
        );
        let sec_orientation = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CAROUSEL_ORIENTATION,
                child: self.example_frame(
                arena,
                "Orientation (Vertical)",
                "Pass .orientation(CarouselOrientation::Vertical) to slide along the Y axis with ChevronUp/ChevronDown buttons.",
                vert_carousel,
                ),
            )
        );

        // 5. API & Events (CarouselApi live state readout)
        let mut api = CarouselApi::new(5).with_loop(false);
        api.scroll_to(self.preview.carousel_api_slide);
        let api_slides = make_num_slides(arena, 5, "CarouselApi");

        let api_stack = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.sm,
                children: [
                    Carousel(
                        api_slides,
                        api.selected_snap(),
                        crate::Msg::Preview(crate::PreviewMsg::CarouselApiPrev),
                        crate::Msg::Preview(crate::PreviewMsg::CarouselApiNext),
                        id: 0xCA05_0040,
                        size: (360.0, 152.0),
                        loop_slides: false,
                        show_counter: true,
                        on_select_dot: |i| crate::Msg::Preview(crate::PreviewMsg::CarouselApiDot(i)),
                    ),
                    Row(
                        items_center,
                        gap: t.space.sm,
                        children: [
                            Badge(
                                format!("snap: {}", api.selected_snap()),
                                tone: BadgeTone::Accent,
                            ),
                            Badge(format!("count: {}", api.snap_count()), tone: BadgeTone::Neutral),
                            Badge(
                                format!("canPrev: {}", api.can_scroll_prev()),
                                tone: BadgeTone::Neutral,
                            ),
                            Badge(
                                format!("canNext: {}", api.can_scroll_next()),
                                tone: BadgeTone::Neutral,
                            ),
                        ],
                    ),
                ],
            )
        );
        let sec_api = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CAROUSEL_API,
                child: self.example_frame(
                    arena,
                    "API & Events (CarouselApi)",
                    "Track selected_snap(), snap_count(), can_scroll_prev(), and can_scroll_next() with clickable dots.",
                    api_stack,
                ),
            )
        );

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
            ui!(arena, t =>
                CarouselItem(
                    Column(
                        items_center,
                        justify_center,
                        gap: 4.0,
                        children: [
                            Badge(format!("0{}", idx + 1), tone: BadgeTone::Accent),
                            Text(title, color: c.text, size: t.type_scale.body, weight: SemiBold),
                            Text(sub, color: c.text_muted, size: t.type_scale.caption),
                        ],
                    ),
                    elevated: true,
                )
            )
        })
        .collect::<Vec<_>>();

        let auto_stack = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.sm,
                children: [
                    Carousel(
                        auto_slides,
                        self.preview.carousel_auto_slide,
                        crate::Msg::Preview(crate::PreviewMsg::CarouselAutoPrev),
                        crate::Msg::Preview(crate::PreviewMsg::CarouselAutoNext),
                        id: 0xCA05_0050,
                        size: (360.0, 156.0),
                        loop_slides: true,
                        autoplay: (2.6, self.preview.carousel_auto_paused),
                    ),
                    Button(
                        if self.preview.carousel_auto_paused {
                            "Resume Autoplay"
                        } else {
                            "Pause Autoplay"
                        },
                        variant: ButtonVariant::Outline,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::CarouselAutoToggle),
                    ),
                ],
            )
        );
        let sec_plugins = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CAROUSEL_PLUGINS,
                child: self.example_frame(
                    arena,
                    "Plugins (Autoplay)",
                    "Enable .autoplay(delay_secs, paused) for smooth timed progression with a GPU progress bar.",
                    auto_stack,
                ),
            )
        );

        // 7. RTL (Right-to-Left)
        let rtl_slides = make_num_slides(arena, 5, "dir=\"rtl\"");
        let rtl_carousel = ui!(arena, t =>
            Carousel(
                rtl_slides,
                self.preview.carousel_rtl_slide,
                crate::Msg::Preview(crate::PreviewMsg::CarouselRtlPrev),
                crate::Msg::Preview(crate::PreviewMsg::CarouselRtlNext),
                id: 0xCA05_0060,
                size: (380.0, 148.0),
                basis: 0.5,
                spacing: 12.0,
                direction: CarouselDirection::Rtl,
                loop_slides: false,
                show_counter: true,
            )
        );
        let sec_rtl = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CAROUSEL_RTL,
                child: self.example_frame(
                    arena,
                    "RTL (Right-to-Left)",
                    "Set .direction(CarouselDirection::Rtl) to reverse slide progression and mirror navigation arrows.",
                    rtl_carousel,
                ),
            )
        );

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
