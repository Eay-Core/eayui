use crate::DocsApp;
use crate::previews::decoration_preview::{DEMO_MESH_IMG, ensure_demo_texture};
use eayui_components::{
    AlertBanner, Badge, BadgeTone, Button, ButtonVariant, Card, DecorateNode, DecoratedBox,
    StatTile, TextInput, ui,
};
use eayui_core::{
    BorderRadius, BorderSides, BoxDecoration, BoxShadow, DecorationImage, EdgeInsets, Gradient,
    ImageFit, NodeId, Outline, Rgba, UiArena,
};

impl DocsApp {
    pub(super) fn examples_box_decoration(&self, arena: &mut UiArena) -> Vec<NodeId> {
        ensure_demo_texture(arena);
        let t = &self.theme;
        let c = &t.colors;
        let white = Rgba::rgba8(255, 255, 255, 255);
        let sub = Rgba::rgba8(240, 245, 255, 215);
        let grad_row = ui!(arena, t =>
            Row(
                wrap,
                gap: 12.0,
                children: [
                    // Example 1: Gradients (Linear, Radial, Conic)
                    Column(
                        w: 140.0,
                        h: 84.0,
                        p: 10.0,
                        justify_between,
                        rounded: 10.0,
                        bg_linear_3: (
                            125.0,
                            Rgba::rgba8(14, 165, 233, 255),
                            Rgba::rgba8(99, 102, 241, 255),
                            Rgba::rgba8(217, 70, 239, 255),
                        ),
                        children: [
                            Text("Linear 3-Stop", color: white, size: 12.0, weight: SemiBold),
                            Text("125deg", color: sub, size: 10.5, family: Mono),
                        ],
                    ),
                    Column(
                        w: 140.0,
                        h: 84.0,
                        p: 10.0,
                        justify_between,
                        rounded: 10.0,
                        bg_gradient: Gradient::radial_3(
                            [0.32, 0.30],
                            0.85,
                            Rgba::rgba8(52, 211, 153, 255),
                            Rgba::rgba8(16, 185, 129, 255),
                            Rgba::rgba8(6, 78, 59, 255),
                        ),
                        children: [
                            Text("Radial Spot", color: white, size: 12.0, weight: SemiBold),
                            Text("center 0.3,0.3", color: sub, size: 10.5, family: Mono),
                        ],
                    ),
                    Column(
                        w: 140.0,
                        h: 84.0,
                        p: 10.0,
                        justify_between,
                        rounded: 10.0,
                        bg_gradient: Gradient::conic_3(
                            0.0,
                            Rgba::rgba8(244, 63, 94, 255),
                            Rgba::rgba8(245, 158, 11, 255),
                            Rgba::rgba8(99, 102, 241, 255),
                        ),
                        children: [
                            Text("Conic Sweep", color: white, size: 12.0, weight: SemiBold),
                            Text("0..360deg", color: sub, size: 10.5, family: Mono),
                        ],
                    ),
                ],
            )
        );
        let border_row = ui!(arena, t =>
            Row(
                wrap,
                gap: 14.0,
                children: [
                    // Example 2: Per-Corner Radius + Per-Side, Dashed, Dotted Borders + Outline Ring
                    Column(
                        w: 136.0,
                        h: 76.0,
                        p: 10.0,
                        justify_center,
                        bg: c.surface,
                        rounded_t: 16.0,
                        border_top: (3.0, c.accent),
                        children: [
                            Text("Top Accent", color: c.text, size: 12.0, weight: Medium),
                            Text("rounded_t(16)", color: c.text_muted, size: 10.0, family: Mono),
                        ],
                    ),
                    Column(
                        w: 136.0,
                        h: 76.0,
                        p: 10.0,
                        justify_center,
                        bg: c.surface,
                        rounded_corners: BorderRadius::only(18.0, 4.0, 18.0, 4.0),
                        border_dashed: (1.5, c.accent, 6.0, 4.0),
                        children: [
                            Text("Dashed Leaf", color: c.text, size: 12.0, weight: Medium),
                            Text("only(18,4,18,4)", color: c.text_muted, size: 10.0, family: Mono),
                        ],
                    ),
                    Column(
                        w: 136.0,
                        h: 76.0,
                        p: 10.0,
                        justify_center,
                        bg: c.surface,
                        rounded: 12.0,
                        border_dotted: (2.0, c.text_muted, 2.5, 4.0),
                        outline: Outline::new(2.0, 3.0, c.accent),
                        children: [
                            Text("Dotted + Ring", color: c.text, size: 12.0, weight: Medium),
                            Text("ring_offset(2,3)", color: c.text_muted, size: 10.0, family: Mono),
                        ],
                    ),
                ],
            )
        );
        let shadow_row = ui!(arena, t =>
            Row(
                wrap,
                gap: 14.0,
                children: [
                    // Example 3: Shadows (Layered Drop, Offset-X/Spread, Inset) + ClipRRect + Transform
                    Column(
                        w: 136.0,
                        h: 76.0,
                        p: 10.0,
                        justify_center,
                        bg: c.elevated,
                        rounded: 12.0,
                        border: (1.0, c.border),
                        box_shadows: [
                            BoxShadow::new(0.0, 2.0, 6.0, 0.0, Rgba::rgba8(0, 0, 0, 90)),
                            BoxShadow::new(8.0, 14.0, 26.0, -4.0, Rgba::rgba8(99, 102, 241, 115)),
                        ],
                        children: [
                            Text("Layered + X", color: c.text, size: 12.0, weight: Medium),
                            Text("ox:8 spread:-4", color: c.text_muted, size: 10.0, family: Mono),
                        ],
                    ),
                    Column(
                        w: 136.0,
                        h: 76.0,
                        padding: EdgeInsets::only(10.0, 12.0, 10.0, 12.0),
                        justify_center,
                        bg: c.canvas,
                        rounded: 12.0,
                        border: (1.0, c.border),
                        shadow_inset: (0.0, 3.0, 12.0, 1.0, Rgba::rgba8(0, 0, 0, 130)),
                        children: [
                            Text("Inset Sunken", color: c.text, size: 12.0, weight: Medium),
                            Text("inset blur:12", color: c.text_muted, size: 10.0, family: Mono),
                        ],
                    ),
                    Column(
                        w: 136.0,
                        h: 76.0,
                        rounded: 18.0,
                        clip,
                        bg: c.elevated,
                        border: (1.0, c.border),
                        rotate: 3.5,
                        children: [
                            Container(
                                w_full,
                                h: 22.0,
                                bg_linear: (
                                    90.0,
                                    Rgba::rgba8(245, 158, 11, 255),
                                    Rgba::rgba8(239, 68, 68, 255),
                                ),
                            ),
                            Container(
                                p: 8.0,
                                child: Text("ClipRRect + 3.5°", color: c.text, size: 11.0),
                            ),
                        ],
                    ),
                ],
            )
        );

        // Example 4: GPU DecorationImage Fit Modes (Cover, Contain, Fill)
        let mk_fit = |arena: &mut UiArena, label: &str, fit: ImageFit| {
            ui!(arena, t =>
                Column(
                    items_center,
                    gap: 5.0,
                    children: [
                        Container(
                            w: 132.0,
                            h: 72.0,
                            decoration: BoxDecoration::new()
                                .color(c.elevated)
                                .image(DecorationImage::new(DEMO_MESH_IMG, fit))
                                .border_radius(BorderRadius::all(10.0))
                                .border(BorderSides::all(1.0, c.border)),
                        ),
                        Text(label, color: c.text_muted, size: 10.5, family: Mono),
                    ],
                )
            )
        };
        let img_row = ui!(arena, t =>
            Row(
                wrap,
                gap: 12.0,
                children: [
                    mk_fit(arena, "ImageFit::Cover", ImageFit::Cover),
                    mk_fit(arena, "ImageFit::Contain", ImageFit::Contain),
                    mk_fit(arena, "ImageFit::Fill", ImageFit::Fill),
                ],
            )
        );

        let widgets_showcase = ui!(arena, t =>
            Column(
                w_full,
                gap: 14.0,
                children: [
                    Row(
                        wrap,
                        items_center,
                        gap: 12.0,
                        children: [
                            // Example 5: Decorating Real Widgets (.decoration(), DecorateNode & DecoratedBox)
                            Button(
                                "Deploy Shader",
                                variant: ButtonVariant::Primary,
                                decoration: BoxDecoration::new()
                                    .gradient(Gradient::linear_3(
                                        120.0,
                                        Rgba::rgba8(14, 165, 233, 255),
                                        Rgba::rgba8(99, 102, 241, 255),
                                        Rgba::rgba8(217, 70, 239, 255),
                                    ))
                                    .border_radius(BorderRadius::all(999.0))
                                    .shadow(BoxShadow::new(
                                        0.0,
                                        8.0,
                                        20.0,
                                        -4.0,
                                        Rgba::rgba8(99, 102, 241, 130),
                                    )),
                            ),
                            ui!(arena, t =>
                                Button("Chained .with_ring()", variant: ButtonVariant::Outline)
                            )
                                .with_ring(arena, 2.0, 3.0, Rgba::rgba8(16, 185, 129, 220))
                                .with_shadow(
                                    arena,
                                    BoxShadow::new(
                                        0.0,
                                        4.0,
                                        12.0,
                                        0.0,
                                        Rgba::rgba8(16, 185, 129, 55),
                                    ),
                                ),
                            Badge(
                                "GPU Glass",
                                tone: BadgeTone::Accent,
                                decoration: BoxDecoration::new()
                                    .gradient(Gradient::linear(
                                        90.0,
                                        Rgba::rgba8(99, 102, 241, 64),
                                        Rgba::rgba8(236, 72, 153, 64),
                                    ))
                                    .border(BorderSides::all(1.0, Rgba::rgba8(165, 180, 252, 140)))
                                    .border_radius(BorderRadius::all(999.0)),
                            ),
                            DecoratedBox(
                                Badge("DecoratedBox Wrapper"),
                                BoxDecoration::new()
                                    .border(BorderSides::dashed(1.5, c.accent, 5.0, 3.0))
                                    .border_radius(BorderRadius::all(10.0)),
                                padding: EdgeInsets::all(4.0),
                            ),
                        ],
                    ),
                    Row(
                        wrap,
                        items_start,
                        gap: 14.0,
                        children: [
                            StatTile(
                                "Decorated Widgets",
                                "106+",
                                tag: ("Universal", BadgeTone::Success),
                                decoration: BoxDecoration::new()
                                    .gradient(Gradient::linear(
                                        135.0,
                                        c.elevated,
                                        Rgba::rgba8(99, 102, 241, 32),
                                    ))
                                    .border(BorderSides::only(
                                        2.0,
                                        1.0,
                                        1.0,
                                        1.0,
                                        Rgba::rgba8(99, 102, 241, 170),
                                    ))
                                    .shadow(BoxShadow::new(
                                        0.0,
                                        10.0,
                                        24.0,
                                        -6.0,
                                        Rgba::rgba8(0, 0, 0, 95),
                                    )),
                            ),
                            Card(
                                "Gradient Surface Card",
                                subtitle: "Direct .decoration() on Card",
                                width: 230.0,
                                child: Text(
                                    "Works natively with Card, StatTile, AlertBanner, Toast, Modal, TextInput & Button.",
                                    color: c.text_secondary,
                                    size: 12.0,
                                ),
                                decoration: BoxDecoration::new()
                                    .gradient(Gradient::linear(
                                        160.0,
                                        c.surface,
                                        Rgba::rgba8(14, 165, 233, 28),
                                    ))
                                    .border_radius(BorderRadius::only(18.0, 6.0, 18.0, 6.0))
                                    .border(BorderSides::all(1.0, Rgba::rgba8(56, 189, 248, 120)))
                                    .shadow(BoxShadow::new(
                                        0.0,
                                        12.0,
                                        24.0,
                                        -8.0,
                                        Rgba::rgba8(14, 165, 233, 70),
                                    )),
                            ),
                        ],
                    ),
                    AlertBanner(
                        "Left-Accent Decorated AlertBanner",
                        "Per-side 4px accent border + subtle elevation applied via .decoration(BoxDecoration).",
                        tone: BadgeTone::Accent,
                        decoration: BoxDecoration::new()
                            .border(BorderSides::only(1.0, 1.0, 1.0, 4.0, c.accent))
                            .border_radius(BorderRadius::only(4.0, 12.0, 12.0, 4.0))
                            .shadow(BoxShadow::new(
                                0.0,
                                6.0,
                                16.0,
                                -4.0,
                                Rgba::rgba8(0, 0, 0, 75),
                            )),
                    ),
                    TextInput(
                        "https://github.com/Eay-Core/eayui",
                        label: "Decorated TextInput (Inset Depth + Focus Ring)",
                        width: 340.0,
                        decoration: BoxDecoration::new()
                            .border_radius(BorderRadius::all(10.0))
                            .shadow(BoxShadow::inset(
                                0.0,
                                2.0,
                                8.0,
                                0.0,
                                Rgba::rgba8(0, 0, 0, 110),
                            ))
                            .outline(Outline::new(1.5, 2.0, c.accent.with_alpha(0.65))),
                    ),
                ],
            )
        );

        vec![
            self.example_frame(
                arena,
                "Decorating Real Widgets (.decoration(), DecorateNode & DecoratedBox)",
                "Apply BoxDecoration directly via .decoration() on core widgets, chain .decorate()/.with_*() on any built NodeId, or wrap any child in DecoratedBox.",
                widgets_showcase,
            ),
            self.example_frame(
                arena,
                "GPU Gradients (Linear, Radial, Conic)",
                "2-stop and 3-stop gradients evaluated per-pixel in the SDF fragment shader.",
                grad_row,
            ),
            self.example_frame(
                arena,
                "Per-Corner Radii, Per-Side / Dashed / Dotted Borders & Rings",
                "Independent corner radii, per-side widths, perimeter-wrapped dashes/dots, and non-shifting focus rings.",
                border_row,
            ),
            self.example_frame(
                arena,
                "Layered & Inset Shadows, ClipRRect & 2D Transforms",
                "Multi-layer offset/spread shadows, inner inset depth, rounded child clipping, and center-pivoted rotation.",
                shadow_row,
            ),
            self.example_frame(
                arena,
                "GPU Texture DecorationImage (Cover, Contain, Fill)",
                "RGBA8 textures uploaded lazily to VRAM and masked cleanly to any per-corner BorderRadius.",
                img_row,
            ),
        ]
    }
}
