use super::{Category, ComponentDoc, ComponentId};

/// Documentation metadata for the 4 kinetic components.
pub(super) const DOCS: &[ComponentDoc] = &[
    ComponentDoc {
        id: ComponentId::KineticText,
        slug: "kinetic-text",
        name: "KineticText",
        category: Category::Effects,
        summary: "Headline whose letters keep moving in a loop: a wave, a hop, a swing, a swell or a jitter. The layout around it stays still.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{KineticMotion, KineticText};",
        code_example: r#"KineticText::new("Keep it moving")
    .motion(KineticMotion::Wave)
    .size(44.0)
    .highlight(theme.colors.chart[0])
    .build(arena, theme)"#,
        props: &[
            ("new", "impl Into<String>", "The text to animate."),
            (
                "motion",
                "KineticMotion",
                "`Wave` (default), `Bounce`, `Swing`, `Pulse` or `Shake`.",
            ),
            (
                "amplitude",
                "f32",
                "Strength of the motion as a multiple of the default (`1.0`).",
            ),
            (
                "period_secs",
                "f32",
                "Length of one loop in seconds (default `1.6`).",
            ),
            (
                "lag",
                "f32",
                "Share of a loop each letter trails the one before (default `0.08`).",
            ),
            (
                "highlight",
                "Rgba",
                "Colour letters take on at the peak of their motion.",
            ),
            (
                "size / color / weight",
                "f32 / Rgba / FontWeight",
                "Text style (defaults: title size, `text` colour, heading weight).",
            ),
            (
                "paused / centered",
                "bool",
                "Holds the letters at rest, or centres the lines.",
            ),
            ("style", "KineticTextStyle", "All style overrides at once."),
        ],
    },
    ComponentDoc {
        id: ComponentId::ScrambleText,
        slug: "scramble-text",
        name: "ScrambleText",
        category: Category::Effects,
        summary: "Text that decodes itself out of flickering random characters. Plays on appearance, when the text changes, on a counter, or on hover.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{ScrambleOrder, ScrambleText};",
        code_example: r#"ScrambleText::new(1, "ACCESS GRANTED")
    .order(ScrambleOrder::Forward)
    .duration_ms(1100)
    .replay(runs)
    .build(arena, theme)"#,
        props: &[
            (
                "new",
                "(u64, impl Into<String>)",
                "Stable key and the text. New text plays the effect again.",
            ),
            (
                "order",
                "ScrambleOrder",
                "`Forward` (default), `Backward`, `Center` or `Random`.",
            ),
            (
                "glyphs",
                "impl Into<String>",
                "Characters shown while scrambling.",
            ),
            (
                "duration_ms / delay_ms",
                "u32",
                "Length of the run (default `1100`) and the wait before it.",
            ),
            ("replay", "u64", "Plays again whenever this value changes."),
            (
                "on_hover",
                "bool",
                "Plays again each time the pointer enters.",
            ),
            (
                "mono",
                "bool",
                "Monospace font (default) or the interface font.",
            ),
            (
                "size / color / noise / weight",
                "f32 / Rgba / Rgba / FontWeight",
                "Text style; `noise` colours the unsettled letters.",
            ),
            ("centered", "bool", "Centres the wrapped lines."),
            ("style", "ScrambleTextStyle", "All style overrides at once."),
        ],
    },
    ComponentDoc {
        id: ComponentId::SpinText,
        slug: "spin-text",
        name: "SpinText",
        category: Category::Effects,
        summary: "Text set around a slowly turning circle, like a rotating badge. An optional child stays upright in the middle.",
        supports_control_matrix: false,
        import_path: "use eayui_components::SpinText;",
        code_example: r#"let arrow = Icon::new(IconKind::ArrowUpRight).build(arena, theme);
SpinText::new("MADE IN RUST • ")
    .repeat(3)
    .diameter(180.0)
    .period_secs(14.0)
    .child(arrow)
    .build(arena, theme)"#,
        props: &[
            (
                "new",
                "impl Into<String>",
                "The text. End it with a separator for a clean seam.",
            ),
            ("child", "NodeId", "Upright content in the middle."),
            (
                "diameter",
                "f32",
                "Outer size in logical pixels (default `160`).",
            ),
            (
                "period_secs",
                "f32",
                "Seconds per full turn (default `14`).",
            ),
            (
                "repeat",
                "usize",
                "How often the text is written around the ring.",
            ),
            (
                "arc",
                "f32",
                "Degrees covered (default `360`); shorter arcs centre on top.",
            ),
            (
                "reverse / paused",
                "bool",
                "Turns anticlockwise, or holds still.",
            ),
            (
                "size / color / weight",
                "f32 / Rgba / FontWeight",
                "Text style. The size fits the ring by default.",
            ),
            (
                "style",
                "SpinTextStyle",
                "Style overrides, including `bg` and `border` for a disc.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::SwipeDeck,
        slug: "swipe-deck",
        name: "SwipeDeck",
        category: Category::Effects,
        summary: "Stack of cards. Drag the top card and it tilts with the pointer, then flies off or springs back. Buttons underneath do the same from the keyboard.",
        supports_control_matrix: false,
        import_path: "use eayui_components::SwipeDeck;",
        code_example: r#"// Advance `top` in both handlers.
SwipeDeck::new(1)
    .children(cards)
    .index(top)
    .on_left(Msg::Skip)
    .on_right(Msg::Keep)
    .size(260.0, 300.0)
    .build(arena, theme)"#,
        props: &[
            ("new", "u64", "Stable key, unique on screen."),
            (
                "children",
                "impl IntoIterator<Item = NodeId>",
                "Content of each card, top card first.",
            ),
            (
                "index",
                "usize",
                "Top card when the app owns the order. Without it and the actions, the deck cycles by itself.",
            ),
            (
                "on_left / on_right",
                "impl Into<Action>",
                "Message for each side. A side without one resists.",
            ),
            ("size", "(f32, f32)", "Card size (default `260` by `300`)."),
            (
                "threshold",
                "f32",
                "Share of the width a drag must cover (default `0.35`).",
            ),
            (
                "tilt",
                "f32",
                "Degrees of lean at the threshold (default `14`).",
            ),
            (
                "depth",
                "usize",
                "Cards peeking out underneath (default `2`).",
            ),
            (
                "labels",
                "(impl Into<String>, impl Into<String>)",
                "Names of the two sides (default `Skip` and `Keep`).",
            ),
            (
                "controls",
                "bool",
                "Shows the buttons under the stack (default `true`).",
            ),
            ("spring", "Spring", "Physics of the return."),
            (
                "style",
                "SwipeDeckStyle",
                "Surface, radius and side colours.",
            ),
        ],
    },
];
