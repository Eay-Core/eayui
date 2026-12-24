use super::{Category, ComponentDoc, ComponentId};

/// Documentation metadata for the knobs and switches modelled like real ones.
pub(super) const DOCS: &[ComponentDoc] = &[
    ComponentDoc {
        id: ComponentId::HardwareKnob,
        slug: "hardware-knob",
        name: "HardwareKnob",
        category: Category::FormControls,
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
        category: Category::FormControls,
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
];
