//! Interactive 3D Device Mockups showcase views (`#63`, `#64`, `#65`).

use super::screens::{
    build_mobile_compare_screen, build_studio_screen, build_trio_screen, studio_stage_bg,
};
use crate::DocsApp;
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Button, ButtonVariant, ControlSize, DeviceFinish, DeviceKind,
    DeviceMockup, DeviceTilt, IconKind,
};
use eayui_core::{NodeId, UiArena, auto_set_action, auto_toggle_action, div};

const FINISHES: [DeviceFinish; 4] = [
    DeviceFinish::Titanium,
    DeviceFinish::SpaceBlack,
    DeviceFinish::Silver,
    DeviceFinish::DesertGold,
];

const KINDS: [DeviceKind; 4] = [
    DeviceKind::Iphone,
    DeviceKind::Android,
    DeviceKind::Tablet,
    DeviceKind::Laptop,
];

const TILTS: [DeviceTilt; 4] = [
    DeviceTilt::Interactive3d,
    DeviceTilt::AngleLeft,
    DeviceTilt::AngleRight,
    DeviceTilt::Flat,
];

/// Block #63: Interactive 3D Device Mockup Studio with live form-factor, finish,
/// tilt angle, landscape, and reflection controls + interactive micro-app screen.
pub(super) fn render_device_studio_3d(
    app: &DocsApp,
    arena: &mut UiArena,
    max_w: f32,
    order: usize,
) -> NodeId {
    const K_KIND: u64 = 0xD363_0001;
    const K_FIN: u64 = 0xD363_0002;
    const K_TILT: u64 = 0xD363_0003;
    const K_LAND: u64 = 0xD363_0004;
    const K_SHEEN: u64 = 0xD363_0005;
    const K_TAB: u64 = 0xD363_0006;
    const K_BOOST: u64 = 0xD363_0007;

    let t = &app.theme;
    let c = &t.colors;
    let kind_i = arena.auto_int(K_KIND, 0, 0, 3) as usize;
    let fin_i = arena.auto_int(K_FIN, 0, 0, 3) as usize;
    let tilt_i = arena.auto_int(K_TILT, 0, 0, 3) as usize;
    let landscape = arena.auto_bool(K_LAND, false);
    let sheen = arena.auto_bool(K_SHEEN, true);
    let app_tab = arena.auto_int(K_TAB, 0, 0, 2) as usize;
    let boost = arena.auto_bool(K_BOOST, true);

    let kind = KINDS[kind_i];
    let finish = FINISHES[fin_i];
    let tilt = TILTS[tilt_i];

    let seg = |arena: &mut UiArena, items: Vec<NodeId>| {
        div()
            .row()
            .wrap()
            .gap(4.0)
            .p(3.0)
            .rounded(t.radius.md)
            .bg(c.elevated)
            .border(1.0, c.border)
            .children(items)
            .build(arena)
    };

    let kind_btns = KINDS
        .iter()
        .enumerate()
        .map(|(i, k)| {
            Button::new(k.label())
                .size(ControlSize::Sm)
                .variant(if i == kind_i {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Ghost
                })
                .on_click(eayui_core::Action::from_id(auto_set_action(
                    K_KIND, i as u16,
                )))
                .build(arena, t)
        })
        .collect();

    let fin_btns = FINISHES
        .iter()
        .enumerate()
        .map(|(i, f)| {
            Button::new(f.label())
                .size(ControlSize::Sm)
                .variant(if i == fin_i {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                })
                .on_click(eayui_core::Action::from_id(auto_set_action(
                    K_FIN, i as u16,
                )))
                .build(arena, t)
        })
        .collect();

    let tilt_btns = TILTS
        .iter()
        .enumerate()
        .map(|(i, m)| {
            Button::new(m.label())
                .size(ControlSize::Sm)
                .variant(if i == tilt_i {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                })
                .on_click(eayui_core::Action::from_id(auto_set_action(
                    K_TILT, i as u16,
                )))
                .build(arena, t)
        })
        .collect();

    let orient_btn = Button::new(if landscape { "Landscape" } else { "Portrait" })
        .size(ControlSize::Sm)
        .variant(if landscape {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Outline
        })
        .leading_icon(IconKind::RotateCw)
        .on_click(eayui_core::Action::from_id(auto_toggle_action(K_LAND)))
        .build(arena, t);

    let sheen_btn = Button::new(if sheen {
        "Glass Sheen: On"
    } else {
        "Glass Sheen: Off"
    })
    .size(ControlSize::Sm)
    .variant(if sheen {
        ButtonVariant::Secondary
    } else {
        ButtonVariant::Outline
    })
    .leading_icon(IconKind::Sparkles)
    .on_click(eayui_core::Action::from_id(auto_toggle_action(K_SHEEN)))
    .build(arena, t);

    let mut row2 = vec![seg(arena, tilt_btns)];
    if !matches!(kind, DeviceKind::Laptop) {
        row2.push(orient_btn);
    }
    row2.push(sheen_btn);

    let toolbar = div()
        .col()
        .w_full()
        .gap(8.0)
        .children([
            div()
                .row()
                .wrap()
                .items_center()
                .justify_between()
                .gap(8.0)
                .children([seg(arena, kind_btns), seg(arena, fin_btns)])
                .build(arena),
            div()
                .row()
                .wrap()
                .items_center()
                .gap(8.0)
                .children(row2)
                .build(arena),
        ])
        .build(arena);

    let is_wide = matches!(kind, DeviceKind::Laptop)
        || (matches!(kind, DeviceKind::Tablet) && !landscape)
        || (matches!(kind, DeviceKind::Iphone | DeviceKind::Android) && landscape);

    let screen = build_studio_screen(arena, t, kind, app_tab, boost, is_wide, K_TAB, K_BOOST);

    let eff_landscape = match kind {
        DeviceKind::Tablet => !landscape,
        DeviceKind::Laptop => true,
        _ => landscape,
    };
    let scale = match kind {
        DeviceKind::Iphone | DeviceKind::Android => {
            if eff_landscape {
                (max_w / 680.0).clamp(0.58, 0.92)
            } else {
                0.86
            }
        }
        DeviceKind::Tablet => (max_w / 660.0).clamp(0.58, 0.92),
        DeviceKind::Laptop => (max_w / 700.0).clamp(0.56, 0.94),
    };

    let device = DeviceMockup::new(kind, screen)
        .id(0xD363_9999)
        .finish(finish)
        .tilt(tilt)
        .landscape(eff_landscape)
        .scale(scale)
        .show_reflection(sheen)
        .build(arena, t);

    let animated = AnimatedSwitcher::new(0xD363_517C, kind_i as u64 + 1, device)
        .preset(AnimatePreset::Scale)
        .distance(10.0)
        .motion(t.motion)
        .build(arena);

    let stage = studio_stage_bg(
        arena,
        t,
        animated,
        "Hover & move pointer across chassis for live 3D parallax",
    );

    let body = div()
        .col()
        .w_full()
        .gap(14.0)
        .p(16.0)
        .children([toolbar, stage])
        .build(arena);

    app.block_card(
        arena,
        71,
        "device-studio-3d",
        "3D Device Mockup Studio",
        "Switch iPhone, Android, Tablet & Laptop live with metallic finishes, 3D spring parallax, and clickable screens.",
        body,
        max_w,
        order,
    )
}

/// Block #64: 3D Cross-Platform Hero Stage (Laptop + Tablet + iPhone synced).
pub(super) fn render_device_showcase_trio(
    app: &DocsApp,
    arena: &mut UiArena,
    max_w: f32,
    order: usize,
) -> NodeId {
    const K_SCENE: u64 = 0xD364_0001;
    const K_FIN: u64 = 0xD364_0002;
    let t = &app.theme;
    let c = &t.colors;
    let scene_i = arena.auto_int(K_SCENE, 0, 0, 2) as usize;
    let fin_i = arena.auto_int(K_FIN, 1, 0, 3) as usize;
    let finish = FINISHES[fin_i];

    let scene_names = ["Analytics", "Storefront", "Team Chat"];
    let scene_btns: Vec<NodeId> = scene_names
        .iter()
        .enumerate()
        .map(|(i, lbl)| {
            Button::new(*lbl)
                .size(ControlSize::Sm)
                .variant(if i == scene_i {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Ghost
                })
                .on_click(eayui_core::Action::from_id(auto_set_action(
                    K_SCENE, i as u16,
                )))
                .build(arena, t)
        })
        .collect();

    let fin_btns: Vec<NodeId> = FINISHES
        .iter()
        .enumerate()
        .map(|(i, f)| {
            Button::new(f.label())
                .size(ControlSize::Sm)
                .variant(if i == fin_i {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                })
                .on_click(eayui_core::Action::from_id(auto_set_action(
                    K_FIN, i as u16,
                )))
                .build(arena, t)
        })
        .collect();

    let controls = div()
        .row()
        .wrap()
        .w_full()
        .items_center()
        .justify_between()
        .gap(8.0)
        .children([
            div()
                .row()
                .gap(4.0)
                .p(3.0)
                .rounded(t.radius.md)
                .bg(c.elevated)
                .border(1.0, c.border)
                .children(scene_btns)
                .build(arena),
            div()
                .row()
                .gap(4.0)
                .p(3.0)
                .rounded(t.radius.md)
                .bg(c.elevated)
                .border(1.0, c.border)
                .children(fin_btns)
                .build(arena),
        ])
        .build(arena);

    let base_s = (max_w / 1020.0).clamp(0.48, 0.72);
    let laptop_screen = build_trio_screen(arena, t, scene_i, "Desktop · macOS", true);
    let tablet_screen = build_trio_screen(arena, t, scene_i, "Tablet · iPadOS", true);
    let phone_screen = build_trio_screen(arena, t, scene_i, "iOS", false);

    let laptop = DeviceMockup::new(DeviceKind::Laptop, laptop_screen)
        .id(0xD364_A001)
        .finish(finish)
        .tilt(DeviceTilt::AngleRight)
        .scale(base_s)
        .build(arena, t);

    let tablet = DeviceMockup::new(DeviceKind::Tablet, tablet_screen)
        .id(0xD364_A002)
        .finish(finish)
        .tilt(DeviceTilt::Interactive3d)
        .landscape(true)
        .scale(base_s * 0.86)
        .build(arena, t);

    let phone = DeviceMockup::new(DeviceKind::Iphone, phone_screen)
        .id(0xD364_A003)
        .finish(finish)
        .tilt(DeviceTilt::AngleLeft)
        .scale(base_s * 0.78)
        .build(arena, t);

    let row = div()
        .row()
        .wrap()
        .w_full()
        .items_end()
        .justify_center()
        .gap(12.0)
        .children([laptop, tablet, phone])
        .build(arena);

    let switched = AnimatedSwitcher::new(0xD364_517C, scene_i as u64 + 1, row)
        .preset(AnimatePreset::Fade)
        .motion(t.motion)
        .build(arena);

    let stage = studio_stage_bg(
        arena,
        t,
        switched,
        "One Rust UI codebase running across Laptop, Tablet & iPhone — hover Tablet for 3D parallax",
    );

    let body = div()
        .col()
        .w_full()
        .gap(14.0)
        .p(16.0)
        .children([controls, stage])
        .build(arena);

    app.block_card(
        arena,
        72,
        "device-showcase-trio",
        "3D Cross-Platform Hero Stage",
        "MacBook Pro + iPad Pro + iPhone Pro in coordinated 3D perspective with synced live app views.",
        body,
        max_w,
        order,
    )
}

/// Block #65: iPhone vs Android 3D side-by-side comparator.
pub(super) fn render_device_mobile_compare(
    app: &DocsApp,
    arena: &mut UiArena,
    max_w: f32,
    order: usize,
) -> NodeId {
    const K_ANGLE: u64 = 0xD365_0001;
    const K_VIEW: u64 = 0xD365_0002;
    const K_PLAY: u64 = 0xD365_0003;
    let t = &app.theme;
    let c = &t.colors;
    let angle_mode = arena.auto_int(K_ANGLE, 0, 0, 2) as usize;
    let view_mode = arena.auto_int(K_VIEW, 0, 0, 1) as usize;
    let playing = arena.auto_bool(K_PLAY, true);

    let (t_left, t_right) = match angle_mode {
        0 => (DeviceTilt::AngleRight, DeviceTilt::AngleLeft),
        1 => (DeviceTilt::Interactive3d, DeviceTilt::Interactive3d),
        _ => (DeviceTilt::Flat, DeviceTilt::Flat),
    };

    let angle_btns: Vec<NodeId> = ["Hero V-Angle", "Dual Interactive 3D", "Flat QA"]
        .iter()
        .enumerate()
        .map(|(i, lbl)| {
            Button::new(*lbl)
                .size(ControlSize::Sm)
                .variant(if i == angle_mode {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Ghost
                })
                .on_click(eayui_core::Action::from_id(auto_set_action(
                    K_ANGLE, i as u16,
                )))
                .build(arena, t)
        })
        .collect();

    let view_btns: Vec<NodeId> = ["Now Playing", "Mobile Pay"]
        .iter()
        .enumerate()
        .map(|(i, lbl)| {
            Button::new(*lbl)
                .size(ControlSize::Sm)
                .variant(if i == view_mode {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                })
                .on_click(eayui_core::Action::from_id(auto_set_action(
                    K_VIEW, i as u16,
                )))
                .build(arena, t)
        })
        .collect();

    let controls = div()
        .row()
        .wrap()
        .w_full()
        .items_center()
        .justify_between()
        .gap(8.0)
        .children([
            div()
                .row()
                .gap(4.0)
                .p(3.0)
                .rounded(t.radius.md)
                .bg(c.elevated)
                .border(1.0, c.border)
                .children(angle_btns)
                .build(arena),
            div()
                .row()
                .gap(4.0)
                .p(3.0)
                .rounded(t.radius.md)
                .bg(c.elevated)
                .border(1.0, c.border)
                .children(view_btns)
                .build(arena),
        ])
        .build(arena);

    let s = (max_w / 760.0).clamp(0.64, 0.86);
    let ios_scr =
        build_mobile_compare_screen(arena, t, "iPhone 16 Pro · iOS", view_mode, playing, K_PLAY);
    let and_scr = build_mobile_compare_screen(
        arena,
        t,
        "Pixel 9 Pro · Android",
        view_mode,
        playing,
        K_PLAY,
    );

    let iphone = DeviceMockup::new(DeviceKind::Iphone, ios_scr)
        .id(0xD365_B001)
        .finish(DeviceFinish::DesertGold)
        .tilt(t_left)
        .scale(s)
        .build(arena, t);

    let android = DeviceMockup::new(DeviceKind::Android, and_scr)
        .id(0xD365_B002)
        .finish(DeviceFinish::SpaceBlack)
        .tilt(t_right)
        .scale(s)
        .build(arena, t);

    let duo = div()
        .row()
        .wrap()
        .w_full()
        .items_center()
        .justify_center()
        .gap(24.0)
        .children([iphone, android])
        .build(arena);

    let stage = studio_stage_bg(
        arena,
        t,
        duo,
        "Click buttons inside either phone screen — state stays synced live across both devices",
    );

    let body = div()
        .col()
        .w_full()
        .gap(14.0)
        .p(16.0)
        .children([controls, stage])
        .build(arena);

    app.block_card(
        arena,
        73,
        "device-mobile-compare",
        "iPhone vs Android 3D Comparator",
        "Side-by-side 3D iPhone (Dynamic Island) and Android (Punch-Hole) frames running synced interactive apps.",
        body,
        max_w,
        order,
    )
}
