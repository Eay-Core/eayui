//! Playgrounds for buttons, switches, sliders and knobs.

use super::{Knobs, play};
use crate::Msg;
use crate::catalog::ComponentId as Id;
use eayui_components::*;
use eayui_core::NodeId;

pub(super) const SIZES: [ControlSize; 3] = [ControlSize::Md, ControlSize::Sm, ControlSize::Lg];
const FINISHES: [DeviceFinish; 4] = [
    DeviceFinish::Titanium,
    DeviceFinish::SpaceBlack,
    DeviceFinish::Silver,
    DeviceFinish::DesertGold,
];

pub(super) fn draw(k: &mut Knobs, id: Id) -> Option<NodeId> {
    Some(match id {
        Id::Button => button(k),
        Id::ButtonGroup => button_group(k),
        Id::SplitButton => {
            let label = k.text("label", "Merge");
            let open = k.flag("open", true);
            play!(
                k,
                SplitButton::new(label, Msg::Press)
                    .open(open)
                    .on_toggle(k.toggle("open"))
                    .item(SplitItem::new("Squash and merge", Msg::Press))
                    .item(SplitItem::new("Rebase and merge", Msg::Press))
            )
        }
        Id::CopyButton => {
            let label = k.text("label", "Copy link");
            let copied = k.flag("copied", false);
            play!(k, CopyButton::new(label, k.toggle("copied")).copied(copied))
        }
        Id::FloatingActionButton => fab(k),
        Id::Checkbox => {
            let checked = k.pick(
                "checked",
                &[
                    CheckboxState::Checked,
                    CheckboxState::Unchecked,
                    CheckboxState::Indeterminate,
                ],
            );
            play!(k, Checkbox::new(checked).on_click(Msg::Press);
                label: text("Email me about new devices"),
                description: text("One mail for every sign in we have not seen before."),
                size: pick(&SIZES),
                card: flag(false),
                full_width: flag(false),
                invalid: flag(false),
                disabled: flag(false))
        }
        Id::Switch => {
            let label = k.text("label", "Background refresh");
            let on = k.flag("on", true);
            play!(k, Switch::new(label, on).on_click(k.toggle("on"));
                description: text("Fetch new mail while the app is closed."),
                size: pick(&SIZES),
                card: flag(false),
                glass: flag(false),
                full_width: flag(false),
                invalid: flag(false),
                disabled: flag(false))
        }
        Id::RadioGroup => {
            let selected = k.index("selected", 3);
            play!(k, RadioGroup::new([
                    RadioItem::new("Standard", k.set("selected", 0))
                        .description("Three to five days"),
                    RadioItem::new("Express", k.set("selected", 1)).description("Tomorrow"),
                    RadioItem::new("Pick up", k.set("selected", 2))
                        .description("From a shop near you"),
                ], Some(selected));
                orientation: pick(&[RadioOrientation::Vertical, RadioOrientation::Horizontal]),
                size: pick(&SIZES),
                disabled: flag(false))
        }
        Id::Toggle => {
            let label = k.text("label", "Bold");
            let pressed = k.flag("pressed", false);
            play!(k, Toggle::new(label, pressed).on_click(k.toggle("pressed"));
                icon: pick(&[IconKind::Bold, IconKind::Italic, IconKind::Star]),
                variant: pick(&[ToggleVariant::Default, ToggleVariant::Outline]),
                size: pick(&SIZES),
                disabled: flag(false))
        }
        Id::ToggleGroup => {
            let bold = k.flag("bold", true);
            let italic = k.flag("italic", false);
            let underline = k.flag("underline", false);
            play!(k, ToggleGroup::new([
                    ToggleGroupItem::new("Bold", bold, k.toggle("bold")).icon(IconKind::Bold),
                    ToggleGroupItem::new("Italic", italic, k.toggle("italic"))
                        .icon(IconKind::Italic),
                    ToggleGroupItem::new("Underline", underline, k.toggle("underline"))
                        .icon(IconKind::Underline),
                ]);
                size: pick(&SIZES))
        }
        Id::SegmentedControl => {
            let active = k.index("active", 3);
            play!(k, SegmentedControl::new([
                    SegmentOption::new("Day", k.set("active", 0)),
                    SegmentOption::new("Week", k.set("active", 1)).badge("7"),
                    SegmentOption::new("Month", k.set("active", 2)),
                ], active);
                size: pick(&[SegmentedSize::Md, SegmentedSize::Sm, SegmentedSize::Lg]),
                glass: flag(false),
                full_width: flag(false),
                disabled: flag(false))
        }
        Id::Slider => {
            let value = k.num("value", 60.0, 0.0, 100.0);
            play!(k, Slider::new(value, 0.0, 100.0).on_change(k.drag("value"));
                label: text("Brightness"),
                width: num(320.0, 160.0, 480.0),
                step: num(1.0, 1.0, 25.0),
                size: pick(&SIZES),
                show_value: flag(true),
                glass: flag(false),
                disabled: flag(false))
        }
        Id::RangeSlider => {
            let low = k.num("low", 20.0, 0.0, 100.0);
            let high = k.num("high", 70.0, 0.0, 100.0);
            play!(k, RangeSlider::new(low, high, 0.0, 100.0)
                    .on_change_low(k.drag("low"))
                    .on_change_high(k.drag("high"));
                label: text("Price range"),
                width: num(320.0, 160.0, 480.0),
                step: num(1.0, 1.0, 25.0),
                size: pick(&SIZES),
                show_value: flag(true),
                disabled: flag(false))
        }
        Id::Stepper => {
            let value = k.index("value", 10) as i64;
            play!(k, Stepper::new(value, 0, 9)
                    .on_decrement(k.step("value", -1))
                    .on_increment(k.step("value", 1));
                label: text("Guests"),
                size: pick(&SIZES),
                disabled: flag(false))
        }
        Id::Rating => {
            let max = k.int("max", 5, 3, 10);
            let value = k.num("value", 3.5, 0.0, 10.0);
            play!(k, Rating::new(0, max).value_f32(value);
                label: text("Your stay"),
                size: pick(&SIZES),
                show_value: flag(true),
                read_only: flag(true))
        }
        Id::Chips => {
            let all = k.flag("all", true);
            let unread = k.flag("unread", false);
            let starred = k.flag("starred", false);
            play!(k, Chips::new([
                    ChipItem::new("All", all).on_click(k.toggle("all")),
                    ChipItem::new("Unread", unread).on_click(k.toggle("unread")),
                    ChipItem::new("Starred", starred).on_click(k.toggle("starred")),
                ]);
                stretch: flag(false))
        }
        Id::Label => {
            let text = k.text("text", "Workspace name");
            play!(k, Label::new(text);
                leading_icon: icon(),
                required: flag(true),
                optional: flag(false),
                invalid: flag(false),
                disabled: flag(false))
        }
        Id::RotaryKnob => {
            let value = k.num("value", 64.0, 0.0, 100.0);
            play!(k, RotaryKnob::new(value).range(0.0, 100.0).on_drag(k.drag("value"));
                label: text("Gain"),
                unit: text("%"),
                precision: int(0, 0, 3),
                size: pick(&[RotaryKnobSize::Md, RotaryKnobSize::Sm, RotaryKnobSize::Lg]),
                tone: pick(&[
                    RotaryKnobTone::Accent,
                    RotaryKnobTone::Success,
                    RotaryKnobTone::Warning,
                    RotaryKnobTone::Danger,
                ]),
                show_ticks: flag(true),
                disabled: flag(false))
        }
        Id::HardwareKnob => hardware_knob(k),
        Id::HardwareSwitch => {
            let label = k.text("label", "Pump");
            let on = k.flag("on", true);
            play!(k, HardwareSwitch::new(label, on).on_click(k.toggle("on"));
                kind: pick(&[
                    SwitchKind::Rocker,
                    SwitchKind::Lever,
                    SwitchKind::Push,
                    SwitchKind::Slide,
                    SwitchKind::Wall,
                    SwitchKind::Breaker,
                ]),
                finish: pick(&FINISHES),
                tilt: pick(&[DeviceTilt::Flat, DeviceTilt::AngleLeft, DeviceTilt::AngleRight]),
                size: num(96.0, 60.0, 180.0),
                stiffness: num(1.0, 0.4, 2.0),
                lamp: flag(true),
                hide_label: flag(false),
                disabled: flag(false))
        }
        _ => return None,
    })
}

fn button(k: &mut Knobs) -> NodeId {
    let label = k.text("label", "Continue");
    play!(k, Button::new(label).on_click(Msg::Press);
        variant: pick(&[
            ButtonVariant::Primary,
            ButtonVariant::Secondary,
            ButtonVariant::Outline,
            ButtonVariant::Ghost,
            ButtonVariant::Link,
            ButtonVariant::Danger,
        ]),
        size: pick(&[
            ButtonSize::Default,
            ButtonSize::Xs,
            ButtonSize::Sm,
            ButtonSize::Lg,
        ]),
        leading_icon: icon(),
        rounded_full: flag(false),
        full_width: flag(false),
        loading: flag(false),
        focused: flag(false),
        disabled: flag(false))
}

fn button_group(k: &mut Knobs) -> NodeId {
    let variant = k.pick(
        "variant",
        &[
            ButtonVariant::Outline,
            ButtonVariant::Secondary,
            ButtonVariant::Primary,
        ],
    );
    let buttons = ["Reply", "Forward", "Archive"].map(|label| {
        Button::new(label)
            .variant(variant)
            .on_click(Msg::Press)
            .build(k.arena, k.theme)
    });
    k.given(
        "buttons",
        "[\"Reply\", \"Forward\", \"Archive\"]\
         .map(|label| Button::new(label).variant(variant).on_click(Msg::Press).build(arena, theme))",
    );
    play!(k, ButtonGroup::new(buttons);
        orientation: pick(&[
            ButtonGroupOrientation::Horizontal,
            ButtonGroupOrientation::Vertical,
        ]),
        auto_dividers: flag(false))
}

fn fab(k: &mut Knobs) -> NodeId {
    let icon = k.pick("icon", &[IconKind::Plus, IconKind::Pencil, IconKind::Send]);
    let open = k.flag("open", false);
    play!(k, FloatingActionButton::new(icon, k.toggle("open")).speed_dial(open, [
            FabDialItem::new("Note", IconKind::FileText, Msg::Press),
            FabDialItem::new("Photo", IconKind::Camera, Msg::Press),
            FabDialItem::new("Voice", IconKind::Mic, Msg::Press),
        ]);
        label: text("New"),
        size: pick(&[
            FabSize::Regular,
            FabSize::Small,
            FabSize::Large,
            FabSize::Extended,
        ]),
        tone: pick(&[FabTone::Accent, FabTone::Surface, FabTone::Danger]),
        glass: flag(false))
}

fn hardware_knob(k: &mut Knobs) -> NodeId {
    let value = k.num("value", 40.0, 0.0, 100.0);
    play!(k, HardwareKnob::new(value).range(0.0, 100.0).on_drag(k.drag("value"));
        kind: pick(&[
            KnobKind::Machined,
            KnobKind::Soft,
            KnobKind::Skirted,
            KnobKind::Pointer,
            KnobKind::Halo,
            KnobKind::Jog,
        ]),
        finish: pick(&FINISHES),
        scale: pick(&[KnobScale::Ticks, KnobScale::Lamps, KnobScale::None]),
        tilt: pick(&[DeviceTilt::Flat, DeviceTilt::AngleLeft, DeviceTilt::AngleRight]),
        size: num(150.0, 90.0, 240.0),
        height: num(26.0, 8.0, 60.0),
        steps: int(0, 0, 24),
        sweep: num(270.0, 90.0, 330.0),
        label: text("Volume"),
        unit: text("%"),
        readout: flag(true),
        disabled: flag(false))
}
