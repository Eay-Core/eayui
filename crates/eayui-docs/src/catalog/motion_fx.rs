use super::{Category, ComponentDoc, ComponentId};

/// Documentation metadata for the 6 motion-first components.
pub(super) const DOCS: &[ComponentDoc] = &[
    ComponentDoc {
        id: ComponentId::TextReveal,
        slug: "text-reveal",
        name: "TextReveal",
        category: Category::Effects,
        summary: "Headline that assembles itself: each word or letter fades and slides into place a beat after the one before it. Plays once per key, or when scrolled into view.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{RevealUnit, TextReveal};",
        code_example: r#"TextReveal::new(1, "Interfaces that assemble themselves.")
    .by(RevealUnit::Word)
    .size(40.0)
    .stagger_ms(60)
    .centered(true)
    .build(arena, theme)"#,
        props: &[
            (
                "new",
                "(u64, impl Into<String>)",
                "Stable key and the text. Change the key to replay the entrance.",
            ),
            (
                "by",
                "RevealUnit",
                "`Word` (default) or `Char`. Letters stay grouped, so a word never wraps in the middle.",
            ),
            (
                "preset",
                "AnimatePreset",
                "Entrance of each piece (default `SlideUp`).",
            ),
            (
                "easing",
                "Easing",
                "Timing curve of each piece (default `EaseOutQuart`).",
            ),
            (
                "stagger_ms",
                "u32",
                "Gap between pieces (default `60` for words, `22` for letters).",
            ),
            (
                "duration_ms / delay_ms",
                "u32",
                "Length of each piece's entrance and the wait before the first one.",
            ),
            (
                "size / color / weight",
                "f32 / Rgba / FontWeight",
                "Text style (defaults: title size, `text` colour, heading weight).",
            ),
            ("centered", "bool", "Centres the wrapped lines."),
            (
                "on_view",
                "bool",
                "Holds the reveal until the text scrolls into view.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::RollingNumber,
        slug: "rolling-number",
        name: "RollingNumber",
        category: Category::Effects,
        summary: "Odometer counter: only the digits that changed roll, up when the value rises and down when it falls. Fixed-width slots keep the number from jittering sideways.",
        supports_control_matrix: false,
        import_path: "use eayui_components::RollingNumber;",
        code_example: r#"RollingNumber::new(1, balance)
    .prefix("$")
    .decimals(2)
    .size(40.0)
    .build(arena, theme)"#,
        props: &[
            (
                "new",
                "(u64, f64)",
                "Stable key and the value to show; pass the latest value every frame.",
            ),
            ("decimals", "u8", "Fixed decimal places (default `0`)."),
            ("grouping", "bool", "Thousands separators (default `true`)."),
            (
                "prefix / suffix",
                "impl Into<String>",
                "Static text around the number, such as `$` or `%`.",
            ),
            (
                "size / color / weight",
                "f32 / Rgba / FontWeight",
                "Text style (defaults: title size, `text` colour, heading weight).",
            ),
            (
                "spring",
                "Spring",
                "Physics of the roll (default `Spring::SMOOTH`; `Spring::BOUNCY` overshoots).",
            ),
            (
                "roll_in",
                "bool",
                "Rolls every digit up from zero on first appearance.",
            ),
            (
                "digit_width",
                "f32",
                "Slot width override for custom fonts wider than Geist.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::LoadingDots,
        slug: "loading-dots",
        name: "LoadingDots",
        category: Category::Effects,
        summary: "Row of dots that take turns moving: the typing / thinking indicator for waits too short or too vague for a progress bar.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{DotsMotion, LoadingDots};",
        code_example: r#"LoadingDots::new()
    .motion(DotsMotion::Bounce)
    .size(6.0)
    .color(theme.colors.text_muted)
    .build(arena, theme)"#,
        props: &[
            (
                "motion",
                "DotsMotion",
                "`Bounce` (default), `Pulse` or `Fade`.",
            ),
            ("count", "usize", "Number of dots (default `3`)."),
            (
                "size / gap",
                "f32",
                "Dot diameter (default `6`) and spacing (default two thirds of the size).",
            ),
            (
                "color",
                "Rgba",
                "Dot colour (default `theme.colors.text_muted`).",
            ),
            (
                "period_secs",
                "f32",
                "Seconds for one pass along the row, pause included (default `1.1`).",
            ),
            (
                "paused",
                "bool",
                "Holds the dots at rest and stops requesting frames.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::Swap,
        slug: "swap",
        name: "Swap",
        category: Category::Effects,
        summary: "Two states of one control trade places with a spring: sun and moon, play and pause, menu and close, copy and copied.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Swap, SwapMotion};",
        code_example: r#"let sun = Icon::new(IconKind::Sun).build(arena, theme);
let moon = Icon::new(IconKind::Moon).build(arena, theme);
Swap::new(1, is_dark, moon, sun)
    .motion(SwapMotion::Rotate)
    .build(arena)"#,
        props: &[
            (
                "new",
                "(u64, bool, NodeId, NodeId)",
                "Stable key, the active flag, the node shown while active, the node shown otherwise.",
            ),
            (
                "motion",
                "SwapMotion",
                "`Rotate` (default), `Fade`, `Scale` or `Slide`.",
            ),
            (
                "spring",
                "Spring",
                "Physics of the change (default `Spring::SNAPPY`).",
            ),
            (
                "distance",
                "f32",
                "Travel for `SwapMotion::Slide` (default `12`).",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::Magnetic,
        slug: "magnetic",
        name: "Magnetic",
        category: Category::Effects,
        summary: "Wrapper whose content leans a few pixels toward the pointer and springs back on leave. The hover area stays put, so the content never runs away.",
        supports_control_matrix: false,
        import_path: "use eayui_components::Magnetic;",
        code_example: r#"let cta = Button::new("Get started").build(arena, theme);
Magnetic::new(1, cta)
    .strength(0.3)
    .max_offset(10.0)
    .build(arena)"#,
        props: &[
            (
                "new",
                "(u64, NodeId)",
                "Stable key and the content to pull.",
            ),
            (
                "strength",
                "f32",
                "Share of the pointer's distance from the centre the content follows (default `0.3`).",
            ),
            (
                "max_offset",
                "f32",
                "Farthest the content may move in logical pixels (default `10`).",
            ),
            (
                "spring",
                "Spring",
                "Physics of the pull and the return (default lightly bouncy).",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::Confetti,
        slug: "confetti",
        name: "Confetti",
        category: Category::Effects,
        summary: "Wraps any element and throws a burst of paper from its centre whenever a counter changes. Takes no layout space and no pointer events; silent under reduced motion.",
        supports_control_matrix: false,
        import_path: "use eayui_components::Confetti;",
        code_example: r#"let done = Button::new("Complete").on_click(ACT_COMPLETE).build(arena, theme);
// Bump `completed` in your handler; every new value fires one burst.
Confetti::new(1, completed, done)
    .count(28)
    .build(arena, theme)"#,
        props: &[
            (
                "new",
                "(u64, u64, NodeId)",
                "Stable key, the burst counter, and the element the burst comes from.",
            ),
            (
                "count",
                "usize",
                "Number of pieces (default `28`, at most `200`).",
            ),
            (
                "power",
                "f32",
                "Initial speed in px/s; higher throws farther (default `520`).",
            ),
            (
                "gravity",
                "f32",
                "Downward pull in px/s² (default `900`; `0` for a weightless puff).",
            ),
            (
                "duration_ms",
                "u32",
                "How long a burst stays on screen (default `1400`).",
            ),
            (
                "particle_size",
                "f32",
                "Length of the largest piece (default `8`).",
            ),
            (
                "colors",
                "impl IntoIterator<Item = Rgba>",
                "Piece colours, used in turn (default: the theme chart palette).",
            ),
        ],
    },
];
