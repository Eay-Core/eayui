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
        id: ComponentId::HardwareFader,
        slug: "hardware-fader",
        name: "HardwareFader",
        category: Category::Hardware,
        summary: "The sliding control of a mixing desk. It moves from where it is when you take hold of it, holds on to its steps, gives a little at its ends, and lights its slot up to the cap.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{DeviceFinish, HardwareFader, HardwareStyle};",
        code_example: r#"HardwareFader::new(gain)
    .range(-12.0, 12.0)
    .length(180.0)
    .label("Voice")
    .unit(" dB")
    // `EayApp::on_drag` gets the new position as `ratio_x`: gain = ratio_x * 24.0 - 12.0
    .on_drag(Msg::Gain)
    .build(arena, theme)"#,
        props: &[
            (
                "new",
                "f32",
                "The value. Without `on_drag` the fader keeps its own value and this is where it starts.",
            ),
            (
                "range",
                "(f32, f32)",
                "Values at the bottom and at the top (default `0..=100`).",
            ),
            (
                "length",
                "f32",
                "How far the cap slides, in pixels (default `180`).",
            ),
            (
                "steps",
                "u32",
                "Steps it holds on to from end to end; `0` slides smoothly.",
            ),
            (
                "marks",
                "[&str; N]",
                "Words or numbers next to it, from the bottom up.",
            ),
            (
                "lamp",
                "bool",
                "Lights the slot up to the cap (default `true`).",
            ),
            (
                "finish",
                "DeviceFinish",
                "Metal of the cap, unless `style.body` paints it.",
            ),
            (
                "label / unit / precision / readout",
                "&str / &str / usize / bool",
                "Label under it, and the value with its unit and decimals.",
            ),
            ("disabled", "bool", "Fades it and stops it from sliding."),
            (
                "style",
                "HardwareStyle",
                "Colours: `body`, `glow`, `mark` and `text`.",
            ),
            (
                "on_drag",
                "Action",
                "Runs while it slides, with the position `0..=1` from the bottom up as `ratio_x`. Arrow keys, `PageUp`, `Home` and `End` send it too.",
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
        id: ComponentId::Keycap,
        slug: "keycap",
        name: "Keycap",
        category: Category::Hardware,
        summary: "A key of a mechanical keyboard with sloped sides and a hollow top. It goes down under the finger and comes back with a small bounce. Any width, an icon or two signs, and light from below.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{HardwareStyle, IconKind, Keycap};",
        code_example: r#"Keycap::new("Return")
    .icon(IconKind::CornerDownLeft)
    .width(2.25)
    .lit(true)
    .down(real_key_is_down)
    .on_press(Msg::Send)
    .build(arena, theme)"#,
        props: &[
            (
                "new",
                "&str",
                "What is printed on it, and its name for screen readers.",
            ),
            (
                "on_press",
                "Action",
                "Pressed, by the pointer or the keyboard. Without it the key still goes down.",
            ),
            (
                "down",
                "bool",
                "Holds it down from outside, for example while the real key is held.",
            ),
            (
                "width",
                "f32",
                "How many keys wide it is: `1.5` for Tab, `6.25` for the space bar.",
            ),
            (
                "size",
                "f32",
                "Height in pixels, which is also the width of one key (default `56`).",
            ),
            ("second", "&str", "A smaller sign above the label."),
            ("icon", "IconKind", "An icon in place of the label."),
            (
                "lit",
                "bool",
                "Lets light out from under it and through its signs.",
            ),
            ("disabled", "bool", "Fades it and keeps it up."),
            (
                "style",
                "HardwareStyle",
                "Colours: `body`, `glow`, `mark` and `text`.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::VuMeter,
        slug: "vu-meter",
        name: "VuMeter",
        category: Category::Hardware,
        summary: "How loud it is, on a lit paper dial with a needle that has a weight, or on a ladder of green, amber and red lamps. With other marks it is any gauge.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{HardwareStyle, VuKind, VuMeter};",
        code_example: r#"// In every frame, with the level of this moment, 0.0..=1.0.
VuMeter::new(level)
    .kind(VuKind::Needle)
    .label("L")
    .peak(0.78)
    .build(arena, theme)"#,
        props: &[
            (
                "new",
                "f32",
                "The level right now, `0.0..=1.0`. The needle swings after it.",
            ),
            ("kind", "VuKind", "`Needle` or `Ladder`."),
            ("peak", "f32", "Where the red part starts (default `0.78`)."),
            (
                "marks",
                "[&str; N]",
                "What is printed on the dial, spread over the swing.",
            ),
            (
                "label",
                "&str",
                "Word on the dial or under the ladder (default `VU`).",
            ),
            (
                "lit",
                "bool",
                "The light behind the dial, and all lamps (default `true`).",
            ),
            (
                "size",
                "f32",
                "Width of a dial or height of a ladder, in pixels.",
            ),
            (
                "style",
                "HardwareStyle",
                "`body` paints the frame, `glow` the light and the lower lamps.",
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
        id: ComponentId::CassetteTape,
        slug: "cassette-tape",
        name: "CassetteTape",
        category: Category::Hardware,
        summary: "A tape with two reels: the thin one turns faster, and the tape goes from one to the other as the song goes on. Solid with a paper label, or clear. A tap plays or stops it.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{CassetteKind, CassetteStyle, CassetteTape};",
        code_example: r#"CassetteTape::new(playing)
    .title("Copper Windows")
    .side("A")
    .progress(at / length)
    .on_toggle(Msg::PlayOrStop)
    .build(arena, theme)"#,
        props: &[
            (
                "new",
                "bool",
                "Whether it plays. Without `on_toggle` it keeps that itself and this is how it starts.",
            ),
            ("on_toggle", "Action", "Tapped: play or stop."),
            (
                "progress",
                "f32",
                "How much of the tape has been played, `0.0..=1.0`.",
            ),
            (
                "kind",
                "CassetteKind",
                "`Classic` with a paper label, or `Clear`.",
            ),
            ("title / side", "&str", "What is written on it."),
            ("size", "f32", "Width in pixels (default `280`)."),
            (
                "style",
                "CassetteStyle",
                "Colours of the `shell`, the `paper` and its `stripe`.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::FlipBoard,
        slug: "flip-board",
        name: "FlipBoard",
        category: Category::Hardware,
        summary: "Letters on flaps, as on the board of a railway station. Give it a new text and every letter that differs falls over, one after the other. For clocks, scores and departures.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{FlipBoard, FlipBoardStyle};",
        code_example: r#"FlipBoard::new(format!("{hours:02}:{minutes:02}"))
    .size(96.0)
    .build(arena, theme)"#,
        props: &[
            (
                "new",
                "&str",
                "The text. `:` takes a narrow place without a flap.",
            ),
            (
                "places",
                "usize",
                "Keeps at least this many places, so a short word leaves empty ones.",
            ),
            (
                "size",
                "f32",
                "Height of a letter with its flaps, in pixels (default `72`).",
            ),
            ("flip_ms", "f32", "How long one flap falls (default `420`)."),
            (
                "style",
                "FlipBoardStyle",
                "Colours of the `flap` and the `ink`.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::BankCard,
        slug: "bank-card",
        name: "BankCard",
        category: Category::Hardware,
        summary: "A payment card with a chip that tilts to the pointer with a shine across it, and turns over in perspective to its security code. Digits that are not given are dots.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{BankCard, BankCardStyle};",
        code_example: r#"// A card on file: pass its last four digits only.
BankCard::new("4242", "Ada Lindqvist")
    .bank("Northwind")
    .expires("09/29")
    // Turn it over while the code is typed.
    .flipped(code_has_focus)
    .on_flip(Msg::TurnCard)
    .build(arena, theme)"#,
        props: &[
            (
                "new",
                "(&str, &str)",
                "The number, or its end, and the name of the holder.",
            ),
            ("flipped", "bool", "Shows the back."),
            (
                "on_flip",
                "Action",
                "Tapped. Without it the card turns over by itself.",
            ),
            (
                "bank / expires",
                "&str",
                "Name of the bank, and until when it is valid.",
            ),
            (
                "code",
                "&str",
                "Security code on the back; dots without one.",
            ),
            ("size", "f32", "Width in pixels (default `340`)."),
            (
                "style",
                "BankCardStyle",
                "Colours: `from` and `to` across the card, and the `ink`.",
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
