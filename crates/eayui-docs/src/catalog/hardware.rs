use super::{Category, ComponentDoc, ComponentId};

/// Documentation metadata for the components modelled like real things.
pub(super) const DOCS: &[ComponentDoc] = &[
    ComponentDoc {
        id: ComponentId::HardwareKnob,
        slug: "hardware-knob",
        name: "HardwareKnob",
        category: Category::Hardware,
        summary: "A 3D knob that turns round its middle: it holds on to each step, snaps to the next, gives a little at its ends, and leans to the pointer. Six shapes, four metals or any paint.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{DeviceFinish, HardwareKnob, HardwareStyle, KnobKind, KnobScale};",
        code_example: r#"HardwareKnob::new(volume)
    .range(0.0, 10.0)
    .kind(KnobKind::Machined)
    .finish(DeviceFinish::Titanium)
    .steps(10)
    .marks(["0", "5", "10"])
    .label("Volume")
    // `EayApp::on_drag` gets the new position as `ratio_x`: volume = ratio_x * 10.0
    .on_drag(Msg::Volume)
    .build(arena, theme)"#,
        props: &[
            (
                "new",
                "f32",
                "The value. Without `on_drag` the knob keeps its own value and this is where it starts.",
            ),
            (
                "kind",
                "KnobKind",
                "`Machined`, `Soft`, `Skirted`, `Pointer`, `Halo` (shows the value on glass) or `Jog`.",
            ),
            (
                "range",
                "(f32, f32)",
                "Values at the two ends (default `0..=100`).",
            ),
            (
                "steps",
                "u32",
                "Steps it clicks through from end to end; `0` turns smoothly.",
            ),
            ("sweep", "f32", "Degrees between the ends (default `270`)."),
            (
                "endless",
                "bool",
                "No ends: after the highest value comes the lowest.",
            ),
            (
                "slide",
                "bool",
                "Turns by dragging up or right instead of around it.",
            ),
            (
                "scale",
                "KnobScale",
                "What is printed around it: `Ticks`, `Lamps` that light up to the value, or `None`.",
            ),
            (
                "marks",
                "[&str; N]",
                "Words or numbers around it, spread from end to end.",
            ),
            (
                "finish",
                "DeviceFinish",
                "Metal: `Titanium`, `SpaceBlack`, `Silver` or `DesertGold`.",
            ),
            (
                "size / height",
                "f32",
                "Diameter in pixels, and how tall it stands (`1.0` is normal).",
            ),
            (
                "tilt",
                "DeviceTilt",
                "The side it is seen from; `Interactive3d` follows the pointer.",
            ),
            (
                "label / unit / precision / readout",
                "&str / &str / usize / bool",
                "Label under it, and the value with its unit and decimals.",
            ),
            (
                "style",
                "HardwareStyle",
                "Colours: `body`, `glow`, `mark` and `text`.",
            ),
            (
                "on_drag",
                "Action",
                "Runs while it turns, with the position `0..=1` as `ratio_x`. Arrow keys, `PageUp`, `Home` and `End` send it too.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::HardwareSwitch,
        slug: "hardware-switch",
        name: "HardwareSwitch",
        category: Category::Hardware,
        summary: "A 3D switch that leans under the finger and snaps over: rocker, lever, push button, slide, wall switch and breaker, with lamps that light up.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{DeviceFinish, HardwareStyle, HardwareSwitch, SwitchKind};",
        code_example: r#"HardwareSwitch::new("Main power", power)
    .kind(SwitchKind::Lever)
    .finish(DeviceFinish::Silver)
    .marks("ON", "OFF")
    .stiffness(0.7)
    .on_click(Msg::TogglePower)
    .build(arena, theme)"#,
        props: &[
            (
                "new",
                "(&str, bool)",
                "Label, and whether it is on. Without `on_click` the switch keeps its own state.",
            ),
            (
                "kind",
                "SwitchKind",
                "`Rocker`, `Lever`, `Push`, `Slide`, `Wall` or `Breaker`.",
            ),
            (
                "finish",
                "DeviceFinish",
                "Metal: `Titanium`, `SpaceBlack`, `Silver` or `DesertGold`.",
            ),
            ("lamp", "bool", "Lights up while it is on (default `true`)."),
            ("marks", "(&str, &str)", "Words for on and off next to it."),
            (
                "stiffness",
                "f32",
                "How hard it snaps, `0.0` soft to `1.0` stiff.",
            ),
            ("size", "f32", "Size in pixels; a rocker is this high."),
            (
                "tilt",
                "DeviceTilt",
                "The side it is seen from; `Interactive3d` follows the pointer.",
            ),
            (
                "hide_label",
                "bool",
                "Keeps the label for screen readers only.",
            ),
            (
                "style",
                "HardwareStyle",
                "Colours: `body`, `glow`, `mark` and `text`.",
            ),
            (
                "on_click",
                "Action",
                "Runs when it goes over, by a click, a drag or the keyboard.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::VinylRecord,
        slug: "vinyl-record",
        name: "VinylRecord",
        category: Category::Hardware,
        summary: "A record you can play with a tap and turn by hand. It picks up speed and runs out, its arm follows the grooves, and it comes in five kinds: bare, on a deck or out of its sleeve.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{VinylKind, VinylRecord, VinylStyle};",
        code_example: r#"VinylRecord::new(playing)
    .kind(VinylKind::Classic)
    .deck(true)
    .progress(at / length)
    .cover(cover)
    .label("Copper Windows")
    // A tap on it.
    .on_toggle(Msg::PlayOrStop)
    // A hand that turns it: `EayApp::on_drag` gets the new place as `ratio_x`,
    // so at = ratio_x * length
    .on_drag(Msg::Seek)
    .build(arena, theme)"#,
        props: &[
            (
                "new",
                "bool",
                "Whether it plays. Without `on_toggle` it keeps that itself and this is how it starts.",
            ),
            (
                "on_toggle",
                "Action",
                "Tapped, on the record or its arm: play or stop.",
            ),
            (
                "on_drag",
                "Action",
                "Turned by hand. `EayApp::on_drag` gets the new `progress`; eight turns go through the song. Without it the record still turns, and nothing is sent.",
            ),
            (
                "kind",
                "VinylKind",
                "`Classic`, `Picture` (the cover fills it), `Clear`, `Splatter` or `CompactDisc`.",
            ),
            ("deck", "bool", "Puts it on a record player."),
            (
                "sleeve",
                "NodeId",
                "Front of a sleeve that it slides out of while it plays.",
            ),
            (
                "progress",
                "f32",
                "How much of the song is over, `0.0..=1.0`: where the arm is.",
            ),
            (
                "cover",
                "NodeId",
                "Picture on it, cut to a circle: a square of `size * kind.cover_share()`.",
            ),
            (
                "size",
                "f32",
                "Diameter in pixels. The arm needs a fifth more width, the deck another fifth.",
            ),
            ("rpm", "f32", "Turns a minute (default `33.3`)."),
            (
                "arm / finish",
                "bool, DeviceFinish",
                "Shows the tone arm, and its metal.",
            ),
            ("label", "&str", "Name of the song for screen readers."),
            (
                "style",
                "VinylStyle",
                "Colours of the record, its label and the deck.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::DeviceMockup,
        slug: "device-mockup",
        name: "DeviceMockup",
        category: Category::Hardware,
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
