use super::{Category, ComponentDoc, ComponentId};

/// Documentation metadata for the 8 visual effect & showcase components.
pub(super) const DOCS: &[ComponentDoc] = &[
    ComponentDoc {
        id: ComponentId::BentoGrid,
        slug: "bento-grid",
        name: "BentoGrid",
        category: Category::Effects,
        summary: "Responsive bento-box tile grid: tiles span several columns, and the column count follows the viewport breakpoint down to one column on phones.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{BentoGrid, BentoItem};\nuse eayui_core::Responsive;",
        code_example: r#"BentoGrid::new(Responsive::new(1).md(2).lg(4))
    .item(BentoItem::new(hero).span(2).height(220.0))
    .item(BentoItem::new(stat_a))
    .item(BentoItem::new(stat_b))
    .item(BentoItem::new(chart).span(4).height(180.0))
    .build(arena, theme)"#,
        props: &[
            (
                "new",
                "Responsive<usize>",
                "Column count per breakpoint (a plain `usize` also works).",
            ),
            (
                "BentoItem::span",
                "usize",
                "Columns the tile covers; clamped to the current column count.",
            ),
            ("BentoItem::height", "f32", "Tile height in logical pixels."),
            (
                "gap",
                "f32",
                "Gap between tiles (default `theme.space.md`).",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::GlowCard,
        slug: "glow-card",
        name: "GlowCard",
        category: Category::Effects,
        summary: "Spotlight card: a soft radial glow follows the pointer across the surface and the border warms up, fading out when the pointer leaves.",
        supports_control_matrix: false,
        import_path: "use eayui_components::GlowCard;",
        code_example: r#"GlowCard::new(1, content)
    .color(theme.colors.accent)
    .size(0.6)
    .build(arena, theme)"#,
        props: &[
            ("new", "(u64, NodeId)", "Stable key plus the card content."),
            (
                "color",
                "Rgba",
                "Glow colour (default `theme.colors.accent`).",
            ),
            (
                "size",
                "f32",
                "Glow radius relative to the card size (default `0.6`).",
            ),
            (
                "padding",
                "f32",
                "Inner padding (default `theme.space.lg`).",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::BorderBeam,
        slug: "border-beam",
        name: "BorderBeam",
        category: Category::Effects,
        summary: "A bright comet of light orbits the container border on a GPU conic gradient. Freezes to a static border under reduced motion.",
        supports_control_matrix: false,
        import_path: "use eayui_components::BorderBeam;",
        code_example: r#"BorderBeam::new(content)
    .width(1.5)
    .period_secs(4.0)
    .colors(theme.colors.info, theme.colors.accent)
    .build(arena, theme)"#,
        props: &[
            ("width", "f32", "Beam / border thickness (default `1.5`)."),
            (
                "period_secs",
                "f32",
                "Seconds per full orbit (default `4.0`).",
            ),
            (
                "colors",
                "(Rgba, Rgba)",
                "Tail and head colours of the beam.",
            ),
            (
                "padding",
                "f32",
                "Inner padding (default `theme.space.lg`).",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::Countdown,
        slug: "countdown",
        name: "Countdown",
        category: Category::Effects,
        summary: "Launch or sale countdown in day / hour / minute / second tiles; each number rolls up when it changes.",
        supports_control_matrix: false,
        import_path: "use eayui_components::Countdown;",
        code_example: r#"let remaining = deadline.saturating_sub(now_secs);
Countdown::new(7, remaining)
    .show_days(true)
    .labels(true)
    .size(28.0)
    .build(arena, theme)"#,
        props: &[
            (
                "new",
                "(u64, u64)",
                "Stable key and remaining seconds (pass a fresh value every frame).",
            ),
            ("show_days", "bool", "Shows the day tile (default `true`)."),
            (
                "labels",
                "bool",
                "Captions under each tile (default `true`).",
            ),
            ("size", "f32", "Digit font size (default `28.0`)."),
        ],
    },
    ComponentDoc {
        id: ComponentId::IconDock,
        slug: "icon-dock",
        name: "IconDock",
        category: Category::Effects,
        summary: "macOS-style launcher dock: icons magnify as the pointer approaches, push their neighbours aside and show their label; running apps get a dot.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{DockItem, IconDock, IconKind};",
        code_example: r#"IconDock::new(1, [
    DockItem::new(IconKind::Home, "Home", ACT_HOME).active(true),
    DockItem::new(IconKind::Search, "Search", ACT_SEARCH),
    DockItem::new(IconKind::Settings, "Settings", ACT_SETTINGS),
])
.sizes(40.0, 64.0)
.build(arena, theme)"#,
        props: &[
            (
                "new",
                "(u64, [DockItem])",
                "Stable key plus the launcher entries.",
            ),
            (
                "DockItem::new",
                "(IconKind, &str, ActionId)",
                "Icon, hover label and click action.",
            ),
            (
                "DockItem::active",
                "bool",
                "Shows the running dot under the icon.",
            ),
            (
                "sizes",
                "(f32, f32)",
                "Resting and fully magnified tile size (default `40` / `64`).",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::OrbitingCircles,
        slug: "orbiting-circles",
        name: "OrbitingCircles",
        category: Category::Effects,
        summary: "A centre element with rings of icons or avatars orbiting around it; alternate rings spin in opposite directions.",
        supports_control_matrix: false,
        import_path: "use eayui_components::OrbitingCircles;",
        code_example: r#"OrbitingCircles::new(logo)
    .orbit(56.0, 12.0, [rust, wgpu, wasm])
    .orbit(104.0, 20.0, [mac, win, linux, web])
    .item_size(32.0)
    .build(arena, theme)"#,
        props: &[
            (
                "orbit",
                "(radius, period_secs, items)",
                "Adds a ring; every second ring orbits counter-clockwise.",
            ),
            (
                "item_size",
                "f32",
                "Box each orbiter is centred in (default `36`).",
            ),
            (
                "show_paths",
                "bool",
                "Draws the faint circular paths (default `true`).",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::PulseRings,
        slug: "pulse-rings",
        name: "PulseRings",
        category: Category::Effects,
        summary: "Beacon with staggered rings that expand and fade from a coloured core, for live, recording or call-to-action states.",
        supports_control_matrix: false,
        import_path: "use eayui_components::PulseRings;",
        code_example: r#"PulseRings::new(icon)
    .size(48.0)
    .rings(3)
    .period_secs(2.4)
    .color(theme.colors.danger)
    .build(arena, theme)"#,
        props: &[
            ("size", "f32", "Core diameter (default `48`)."),
            ("rings", "usize", "Number of staggered rings (default `3`)."),
            (
                "period_secs",
                "f32",
                "Seconds for one ring to expand and fade (default `2.4`).",
            ),
            (
                "color",
                "Rgba",
                "Core and ring colour (default `theme.colors.accent`).",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::WordRotate,
        slug: "word-rotate",
        name: "WordRotate",
        category: Category::Effects,
        summary: "Hero headline word that cycles through a list, sliding each new word up into place.",
        supports_control_matrix: false,
        import_path: "use eayui_components::WordRotate;",
        code_example: r#"WordRotate::new(1, ["web", "desktop", "mobile"])
    .interval_secs(2.2)
    .size(32.0)
    .build(arena, theme)"#,
        props: &[
            ("new", "(u64, [&str])", "Stable key and the words to cycle."),
            (
                "interval_secs",
                "f32",
                "Seconds each word stays (default `2.2`).",
            ),
            ("size", "f32", "Font size (default `28`)."),
            (
                "color",
                "Rgba",
                "Text colour (default `theme.colors.accent`).",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::AnimatedIcon,
        slug: "animated-icon",
        name: "AnimatedIcon",
        category: Category::Effects,
        summary: "Any icon in the set with a spin, pulse, bounce, wiggle, heartbeat or fade motion, looping or only on hover.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{AnimatedIcon, IconMotion};",
        code_example: r#"AnimatedIcon::new(IconKind::Bell)
    .size(24.0)
    .motion(IconMotion::Wiggle)
    .period(1.2)
    .on_hover(1) // omit to loop forever
    .build(arena, theme)"#,
        props: &[
            ("new", "IconKind", "Outline icon to animate (16px)."),
            (
                "from_icon",
                "(Icon, f32)",
                "Animate a styled `Icon` (fill, duotone, gradient) of the given size.",
            ),
            ("size", "f32", "Icon size in px (default `16`)."),
            (
                "motion",
                "IconMotion",
                "`Spin`, `Pulse`, `Bounce`, `Wiggle`, `Beat` or `Fade` (default `Spin`).",
            ),
            ("period", "f32", "Seconds per cycle (default `1.0`)."),
            (
                "on_hover",
                "u64",
                "Only animate while hovered; key must be unique on screen.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::GlassPanel,
        slug: "glass-panel",
        name: "GlassPanel",
        category: Category::Effects,
        summary: "Liquid glass container that bends, colour-splits and rim-lights the content behind it (optics ported from rust-glass). Any div can use it via `.liquid_glass(..)`, and any component via `.decoration(BoxDecoration::new().liquid_glass(..))`. It sees only this window; to see the desktop through a transparent window, use `div().system_glass(SystemGlass::REGULAR)`. Try the playground below.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{GlassPanel, LiquidGlass};",
        code_example: r#"GlassPanel::new(content)
    .material(LiquidGlass::CLEAR)
    .radius(28.0)
    .build(arena, theme)

// or on any container:
div().liquid_glass(LiquidGlass::THICK).rounded(20.0).child(menu).build(arena)"#,
        props: &[
            ("new", "NodeId", "Content drawn on top of the glass."),
            (
                "material",
                "LiquidGlass",
                "`REGULAR` (default), `CLEAR`, `THICK` or `LENS`; every field is public for tweaking.",
            ),
            ("radius", "f32", "Corner radius (default `24`)."),
            ("padding", "f32", "Inner padding (default `20`)."),
            (
                "dark",
                "bool",
                "Force dark/light glass (default follows the theme).",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::PatternBackground,
        slug: "pattern-background",
        name: "PatternBackground",
        category: Category::Effects,
        summary: "Dot, grid or plus pattern that fades towards its edges and swells under the pointer. Put it behind a hero or section.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{PatternBackground, PatternKind};",
        code_example: r#"div()
    .w(width)
    .h(320.0)
    .child(
        PatternBackground::new(width, 320.0)
            .kind(PatternKind::Dots)
            .gap(24.0)
            .fade(0.6)
            .interactive(1) // pointer lens; unique key
            .build(arena, theme),
    )
    .build(arena)"#,
        props: &[
            ("new", "(f32, f32)", "Width and height to cover, in px."),
            ("kind", "PatternKind", "`Dots` (default), `Grid` or `Plus`."),
            ("gap", "f32", "Cell pitch in px (default `24`)."),
            (
                "size",
                "f32",
                "Dot radius / line width / plus thickness (default `1.5`).",
            ),
            (
                "color",
                "Rgba",
                "Mark colour (default muted text at low alpha).",
            ),
            (
                "accent",
                "Rgba",
                "Colour under the pointer lens (default `theme.colors.accent`).",
            ),
            (
                "fade",
                "f32",
                "Edge fade `0..1` (default `0.6`; `0` = no fade).",
            ),
            (
                "focus",
                "(f32, f32)",
                "Centre of the solid area, normalised (default `0.5, 0.35`).",
            ),
            (
                "offset",
                "(f32, f32)",
                "Shift the pattern, e.g. scroll parallax; wraps every `gap`.",
            ),
            (
                "interactive",
                "u64",
                "Enable the pointer lens; key must be unique on screen.",
            ),
            ("lens_radius", "f32", "Lens radius in px (default `160`)."),
        ],
    },
    ComponentDoc {
        id: ComponentId::DeviceMockup,
        slug: "device-mockup",
        name: "DeviceMockup",
        category: Category::Effects,
        summary: "Sculpted 3D hardware frames for phones, a foldable, tablet, laptop, monitor, TV, watches and a handheld console, with extruded metallic depth, physical buttons, camera cutouts, specular glass reflection, and spring-damped 3D pointer parallax.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{DeviceFinish, DeviceKind, DeviceMockup, DeviceTilt};",
        code_example: r#"DeviceMockup::new(DeviceKind::Iphone, screen_node)
    .id(1)
    .screen_width(390.0)
    .finish(DeviceFinish::Titanium)
    .tilt(DeviceTilt::Interactive3d)
    .scale(0.9)
    .show_reflection(true)
    .build(arena, theme)"#,
        props: &[
            (
                "new",
                "(DeviceKind, NodeId)",
                "One of `DeviceKind::ALL` (`Iphone`, `Android`, `Foldable`, `Tablet`, `Laptop`, `Monitor`, `Tv`, `Watch`, `RoundWatch`, `Handheld`) and live screen content.",
            ),
            (
                "screen_width",
                "f32",
                "Lays the content out this wide and scales it to the screen, as on the real device.",
            ),
            ("band", "Rgba", "Colour of a watch strap."),
            ("folded", "bool", "Closes a foldable on a spring."),
            (
                "on_pad",
                "([Action; 4], Action)",
                "Up, right, down, left and the main key of a handheld.",
            ),
            (
                "finish",
                "DeviceFinish",
                "Metallic frame finish (`Titanium`, `SpaceBlack`, `Silver`, `DesertGold`).",
            ),
            (
                "tilt",
                "DeviceTilt",
                "`Interactive3d` (spring parallax), `AngleLeft`, `AngleRight`, or `Flat`.",
            ),
            (
                "landscape",
                "bool",
                "Rotates phones and tablets between portrait and landscape.",
            ),
            (
                "scale",
                "f32",
                "Uniform scale factor (`0.25..=1.5`, default `1.0`).",
            ),
            (
                "show_status_bar",
                "bool",
                "Renders the top OS status / menu bar overlay (default `true`).",
            ),
            (
                "show_reflection",
                "bool",
                "Renders pointer-reactive diagonal glass sheen (default `true`).",
            ),
        ],
    },
];
