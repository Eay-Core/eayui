//! Copyable `ui!` Macro and Builder snippets for Device Mockups blocks (`#63..=#65`).

use crate::code_syntax::CodeSyntax;

/// Returns the formatted Rust snippet for a Device Mockup block (`71..=73`).
pub(super) fn device_snippet(index: usize, syntax: CodeSyntax) -> Option<&'static str> {
    let pair = match index {
        71 => (STUDIO_UI, STUDIO_BUILDER),
        72 => (TRIO_UI, TRIO_BUILDER),
        73 => (COMPARE_UI, COMPARE_BUILDER),
        _ => return None,
    };
    Some(match syntax {
        CodeSyntax::UiMacro => pair.0,
        CodeSyntax::Builder => pair.1,
    })
}

const STUDIO_UI: &str = r#"use eayui_components::{
    Badge, BadgeTone, DeviceFinish, DeviceKind, DeviceMockup, DeviceTilt, ProgressBar, ui,
};

let screen = ui!(arena, theme =>
    Column(
        w_full,
        h_full,
        p: 14.0,
        gap: 10.0,
        children: [
            Badge("Live GPU", tone: BadgeTone::Accent),
            Text("120 FPS · 1.4ms", weight: SemiBold),
            ProgressBar(180.0, 0.92),
        ],
    )
);

let mockup = ui!(arena, theme =>
    DeviceMockup::new(DeviceKind::Iphone, screen)
        .id(1)
        .finish(DeviceFinish::Titanium)
        .tilt(DeviceTilt::Interactive3d)
        .scale(0.88)
        .show_reflection(true)
);"#;

const STUDIO_BUILDER: &str = r#"use eayui_components::{
    Badge, BadgeTone, DeviceFinish, DeviceKind, DeviceMockup, DeviceTilt, ProgressBar,
};
use eayui_core::{div, text_semibold};

let screen = div()
    .col()
    .w_full()
    .h_full()
    .p(14.0)
    .gap(10.0)
    .children([
        Badge::new("Live GPU").tone(BadgeTone::Accent).build(arena, theme),
        text_semibold(arena, "120 FPS · 1.4ms", theme.colors.text, 18.0),
        ProgressBar::new(180.0, 0.92).build(arena, theme),
    ])
    .build(arena);

let mockup = DeviceMockup::new(DeviceKind::Iphone, screen)
    .id(1)
    .finish(DeviceFinish::Titanium)
    .tilt(DeviceTilt::Interactive3d)
    .scale(0.88)
    .show_reflection(true)
    .build(arena, theme);"#;

const TRIO_UI: &str = r#"use eayui_components::{
    DeviceFinish, DeviceKind, DeviceMockup, DeviceTilt, ui,
};

let hero_stage = ui!(arena, theme =>
    Row(
        wrap,
        w_full,
        items_end,
        justify_center,
        gap: 16.0,
        children: [
            DeviceMockup::new(DeviceKind::Laptop, desktop_screen)
                .id(1).finish(DeviceFinish::SpaceBlack).tilt(DeviceTilt::AngleRight).scale(0.72),
            DeviceMockup::new(DeviceKind::Tablet, tablet_screen)
                .id(2).finish(DeviceFinish::SpaceBlack).tilt(DeviceTilt::Interactive3d).landscape(true).scale(0.62),
            DeviceMockup::new(DeviceKind::Iphone, mobile_screen)
                .id(3).finish(DeviceFinish::SpaceBlack).tilt(DeviceTilt::AngleLeft).scale(0.56),
        ],
    )
);"#;

const TRIO_BUILDER: &str = r#"use eayui_components::{DeviceFinish, DeviceKind, DeviceMockup, DeviceTilt};
use eayui_core::div;

let laptop = DeviceMockup::new(DeviceKind::Laptop, desktop_screen)
    .id(1)
    .finish(DeviceFinish::SpaceBlack)
    .tilt(DeviceTilt::AngleRight)
    .scale(0.72)
    .build(arena, theme);

let tablet = DeviceMockup::new(DeviceKind::Tablet, tablet_screen)
    .id(2)
    .finish(DeviceFinish::SpaceBlack)
    .tilt(DeviceTilt::Interactive3d)
    .landscape(true)
    .scale(0.62)
    .build(arena, theme);

let phone = DeviceMockup::new(DeviceKind::Iphone, mobile_screen)
    .id(3)
    .finish(DeviceFinish::SpaceBlack)
    .tilt(DeviceTilt::AngleLeft)
    .scale(0.56)
    .build(arena, theme);

let hero_stage = div()
    .row()
    .wrap()
    .items_end()
    .justify_center()
    .gap(16.0)
    .children([laptop, tablet, phone])
    .build(arena);"#;

const COMPARE_UI: &str = r#"use eayui_components::{
    DeviceFinish, DeviceKind, DeviceMockup, DeviceTilt, ui,
};

let compare = ui!(arena, theme =>
    Row(
        wrap,
        w_full,
        items_center,
        justify_center,
        gap: 24.0,
        children: [
            DeviceMockup::new(DeviceKind::Iphone, ios_screen)
                .id(10).finish(DeviceFinish::DesertGold).tilt(DeviceTilt::AngleRight).scale(0.82),
            DeviceMockup::new(DeviceKind::Android, android_screen)
                .id(11).finish(DeviceFinish::SpaceBlack).tilt(DeviceTilt::AngleLeft).scale(0.82),
        ],
    )
);"#;

const COMPARE_BUILDER: &str = r#"use eayui_components::{DeviceFinish, DeviceKind, DeviceMockup, DeviceTilt};
use eayui_core::div;

let iphone = DeviceMockup::new(DeviceKind::Iphone, ios_screen)
    .id(10)
    .finish(DeviceFinish::DesertGold)
    .tilt(DeviceTilt::AngleRight)
    .scale(0.82)
    .build(arena, theme);

let android = DeviceMockup::new(DeviceKind::Android, android_screen)
    .id(11)
    .finish(DeviceFinish::SpaceBlack)
    .tilt(DeviceTilt::AngleLeft)
    .scale(0.82)
    .build(arena, theme);

let compare = div()
    .row()
    .wrap()
    .items_center()
    .justify_center()
    .gap(24.0)
    .children([iphone, android])
    .build(arena);"#;
