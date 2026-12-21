use super::{Category, ComponentDoc, ComponentId};

pub(super) const DOCS: &[ComponentDoc] = &[
    ComponentDoc {
        id: ComponentId::BoxDecoration,
        slug: "box-decoration",
        name: "BoxDecoration",
        category: Category::LayoutViews,
        summary: "Full CSS & Flutter-grade GPU decoration usable on div() and ALL 106+ widgets via .decoration(), universal DecorateNode chaining on any NodeId, and Flutter-style DecoratedBox wrappers.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{BorderRadius, BorderSides, BoxDecoration, BoxShadow, Button, Card, DecorateNode, DecoratedBox, Gradient, Outline};",
        code_example: "// 1) Direct .decoration() on core widgets (Button, Card, Badge, StatTile, AlertBanner, Toast, Modal, TextInput)\nlet cta = Button::new(\"Deploy\")\n    .decoration(BoxDecoration::new()\n        .gradient(Gradient::linear(135.0, indigo, pink))\n        .shadow(BoxShadow::new(0.0, 10.0, 24.0, -4.0, glow)))\n    .build(arena, theme);\n\n// 2) Universal DecorateNode trait on ANY built component NodeId\nlet ringed = any_widget.build(arena, theme)\n    .decorate(arena, BoxDecoration::new().backdrop_blur(14.0))\n    .with_ring(arena, 2.0, 3.0, accent);\n\n// 3) Flutter-style DecoratedBox wrapper\nlet wrapped = DecoratedBox::new(child, deco).padding(EdgeInsets::all(8.0)).build(arena);",
        props: &[
            (
                "widget.decoration(BoxDecoration)",
                "BoxDecoration",
                "Direct builder method on div(), Button, Card, Badge, StatTile, AlertBanner, Toast, Modal & TextInput",
            ),
            (
                "node.decorate(arena, deco) / .with_*()",
                "DecorateNode",
                "Universal trait on NodeId — decorate ANY of the 106+ components in one chained line",
            ),
            (
                "DecoratedBox::new(child, deco)",
                "DecoratedBox",
                "Flutter-style wrapper container with padding, margin, sizing, ClipRRect, and 2D transform",
            ),
            (
                "bg_linear / bg_radial / bg_conic",
                "Gradient",
                "2-stop and 3-stop GPU linear, radial, and conic gradients",
            ),
            (
                "box_shadow / shadow_inset / shadow_layered",
                "BoxShadow",
                "Layered outer drop shadows (offset X/Y, blur, spread) and inner inset shadows",
            ),
            (
                "rounded_corners / border_dashed / outline",
                "BorderRadius / Sides",
                "Per-corner radii, per-side/dashed/dotted borders, and non-shifting outer rings",
            ),
            (
                "pt..pl / margin / clip / scale / rotate",
                "EdgeInsets / f32",
                "Per-side spacing, automatic ClipRRect clipping, and 2D GPU scale/rotation",
            ),
            (
                "bg_image / backdrop_blur",
                "DecorationImage, f32",
                "GPU RGBA8 texture fill (Cover/Contain/Fill) and 2-pass Gaussian frosted glass",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::Canvas,
        slug: "canvas",
        name: "Canvas",
        category: Category::DataDisplay,
        summary: "Sized, clipped custom-paint node whose CanvasPainter callback draws GPU SDF arcs, lines, dashed lines, triangles, and filled/stroked rounded rects in local coordinates.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Canvas, CanvasPainter};",
        code_example: "Canvas::new(160.0, 160.0)\n    .paint(|p: &mut CanvasPainter| {\n        let center = (80.0, 80.0);\n        p.arc(center, 64.0, 54.0, 0.0, std::f32::consts::TAU, theme.colors.border);\n        p.arc(center, 64.0, 54.0, -std::f32::consts::FRAC_PI_2, 4.2, theme.colors.accent);\n        p.dashed_line((20.0, 80.0), (140.0, 80.0), 1.2, 4.0, theme.colors.text_muted);\n        p.triangle((80.0, 26.0), (74.0, 38.0), (86.0, 38.0), theme.colors.text);\n    })\n    .build(arena)",
        props: &[
            (
                "Canvas::new(width, height)",
                "f32, f32",
                "Creates a clipped canvas node of fixed logical width and height.",
            ),
            (
                "paint(|p: &mut CanvasPainter| ...)",
                "FnOnce",
                "Records drawing primitives in local coordinates (origin top-left); calling twice appends in order.",
            ),
            (
                "style(|div| ...)",
                "FnOnce(DivBuilder)",
                "Customizes the underlying container (margin, border, opacity, transform, z-order).",
            ),
            (
                "p.arc(center, r, inner_r, start, sweep, color)",
                "CanvasPainter",
                "Draws a filled disk (inner_r = 0) or ring/donut arc in radians.",
            ),
            (
                "p.line / p.dashed_line",
                "CanvasPainter",
                "Draws anti-aliased solid or dashed line segments between two local points.",
            ),
            (
                "p.triangle(a, b, c, color)",
                "CanvasPainter",
                "Draws a filled triangle for arrowheads, needle tips, and polygon fans.",
            ),
            (
                "p.fill_rounded_rect / p.stroke_rounded_rect",
                "CanvasPainter",
                "Draws filled or outlined rounded rectangles for frames, bars, and graph nodes.",
            ),
        ],
    },
];
