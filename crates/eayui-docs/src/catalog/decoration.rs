use super::{Category, ComponentDoc, ComponentId};

pub(super) const DOCS: &[ComponentDoc] = &[ComponentDoc {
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
}];
