//! 21 deterministic GPU scenes covering every SDF mode, text, images, backdrop blur,
//! liquid glass, vector paths, icons, and full components in dark and light themes (#121).

use eayui_components::{
    AlertBanner, Badge, Button, ButtonVariant, Card, Checkbox, CheckboxState, Icon, IconKind,
    IconStyle, Image, ProgressBar, Slider, StatTile, Switch, TextInput,
};
use eayui_core::element::{
    BorderRadius, BorderSides, BoxDecoration, BoxShadow, Canvas, DecorationImage, Gradient,
    ImageFit, LiquidGlass, NodeId, Outline, PathBuilder, StrokeStyle, UiArena, div, text,
    text_bold, text_mono, text_semibold,
};
use eayui_core::theme::{EayTheme, Rgba};

pub const SCENE_W: u32 = 320;
pub const SCENE_H: u32 = 200;

pub type SceneFn = fn(&mut UiArena, &EayTheme) -> NodeId;

pub struct SceneSpec {
    pub name: &'static str,
    pub dark: bool,
    pub build: SceneFn,
}

pub fn all_scenes() -> Vec<SceneSpec> {
    vec![
        SceneSpec {
            name: "01_sdf_rect_fill_border",
            dark: true,
            build: scene_sdf_rect,
        },
        SceneSpec {
            name: "02_sdf_gradient_linear",
            dark: true,
            build: scene_gradient_linear,
        },
        SceneSpec {
            name: "03_sdf_gradient_radial",
            dark: true,
            build: scene_gradient_radial,
        },
        SceneSpec {
            name: "04_sdf_shadow_layered",
            dark: true,
            build: scene_shadow_layered,
        },
        SceneSpec {
            name: "05_sdf_line_arc_tri",
            dark: true,
            build: scene_line_arc_tri,
        },
        SceneSpec {
            name: "06_sdf_dashed_outline",
            dark: true,
            build: scene_dashed_outline,
        },
        SceneSpec {
            name: "07_text_weights_mono",
            dark: true,
            build: scene_text_weights,
        },
        SceneSpec {
            name: "08_vector_path_canvas",
            dark: true,
            build: scene_vector_path,
        },
        SceneSpec {
            name: "09_image_raster",
            dark: true,
            build: scene_image_raster,
        },
        SceneSpec {
            name: "10_backdrop_blur",
            dark: true,
            build: scene_backdrop_blur,
        },
        SceneSpec {
            name: "11_liquid_glass_dark",
            dark: true,
            build: scene_liquid_glass_dark,
        },
        SceneSpec {
            name: "12_liquid_glass_light",
            dark: false,
            build: scene_liquid_glass_light,
        },
        SceneSpec {
            name: "13_buttons_dark",
            dark: true,
            build: scene_buttons,
        },
        SceneSpec {
            name: "14_buttons_light",
            dark: false,
            build: scene_buttons,
        },
        SceneSpec {
            name: "15_card_stat_dark",
            dark: true,
            build: scene_card_stat,
        },
        SceneSpec {
            name: "16_card_stat_light",
            dark: false,
            build: scene_card_stat,
        },
        SceneSpec {
            name: "17_form_controls_dark",
            dark: true,
            build: scene_form_controls,
        },
        SceneSpec {
            name: "18_form_controls_light",
            dark: false,
            build: scene_form_controls,
        },
        SceneSpec {
            name: "19_alert_progress_dark",
            dark: true,
            build: scene_alert_progress,
        },
        SceneSpec {
            name: "20_icons_styles",
            dark: true,
            build: scene_icons_styles,
        },
        SceneSpec {
            name: "21_glass_drops_tab_bar",
            dark: false,
            build: scene_glass_drops,
        },
    ]
}

fn root_box(t: &EayTheme, children: Vec<NodeId>) -> eayui_core::element::DivBuilder {
    div()
        .col()
        .w_full()
        .h_full()
        .p(16.0)
        .gap(10.0)
        .bg(t.colors.canvas)
        .children(children)
}

fn scene_sdf_rect(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let a = div()
        .w(120.0)
        .h(70.0)
        .decoration(
            BoxDecoration::new()
                .color(t.colors.accent)
                .border_radius(BorderRadius::only(24.0, 6.0, 24.0, 6.0))
                .border(BorderSides::all(2.0, t.colors.text)),
        )
        .build(arena);
    let b = div()
        .w(120.0)
        .h(70.0)
        .decoration(
            BoxDecoration::new()
                .color(t.colors.surface)
                .border_radius(BorderRadius::circular(35.0))
                .border(BorderSides::all(3.0, t.colors.success)),
        )
        .build(arena);
    let row = div().row().gap(16.0).children([a, b]).build(arena);
    root_box(t, vec![row]).build(arena)
}

fn scene_gradient_linear(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let g = Gradient::linear(45.0, Rgba::hex(0x3E63DD), Rgba::hex(0xEC4899));
    let card = div()
        .w(288.0)
        .h(168.0)
        .decoration(
            BoxDecoration::new()
                .gradient(g)
                .border_radius(BorderRadius::circular(16.0)),
        )
        .build(arena);
    root_box(t, vec![card]).build(arena)
}

fn scene_gradient_radial(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let g = Gradient::radial(Rgba::hex(0x22D3EE), Rgba::hex(0x0F172A));
    let card = div()
        .w(288.0)
        .h(168.0)
        .decoration(
            BoxDecoration::new()
                .gradient(g)
                .border_radius(BorderRadius::circular(16.0)),
        )
        .build(arena);
    root_box(t, vec![card]).build(arena)
}

fn scene_shadow_layered(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let elevated = div()
        .w(120.0)
        .h(90.0)
        .decoration(
            BoxDecoration::new()
                .color(t.colors.elevated)
                .border_radius(BorderRadius::circular(14.0))
                .shadow(BoxShadow::new(
                    0.0,
                    10.0,
                    24.0,
                    -4.0,
                    Rgba::rgba8(0, 0, 0, 160),
                ))
                .shadow(BoxShadow::new(
                    0.0,
                    2.0,
                    6.0,
                    0.0,
                    Rgba::rgba8(62, 99, 221, 90),
                )),
        )
        .build(arena);
    let inset = div()
        .w(120.0)
        .h(90.0)
        .decoration(
            BoxDecoration::new()
                .color(t.colors.surface)
                .border_radius(BorderRadius::circular(14.0))
                .shadow(BoxShadow::inset(
                    0.0,
                    4.0,
                    12.0,
                    0.0,
                    Rgba::rgba8(0, 0, 0, 180),
                )),
        )
        .build(arena);
    let row = div()
        .row()
        .gap(24.0)
        .p(12.0)
        .children([elevated, inset])
        .build(arena);
    root_box(t, vec![row]).build(arena)
}

fn scene_line_arc_tri(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = Canvas::new(288.0, 168.0)
        .paint(|p| {
            p.fill_rounded_rect([4.0, 4.0, 280.0, 160.0], 12.0, t.colors.surface);
            p.stroke_rounded_rect([16.0, 16.0, 76.0, 56.0], 10.0, 2.5, t.colors.accent);
            p.line((110.0, 24.0), (260.0, 24.0), 3.0, t.colors.success);
            p.dashed_line((110.0, 50.0), (260.0, 50.0), 2.5, 8.0, t.colors.warning);
            p.arc((64.0, 120.0), 32.0, -1.5, 2.4, 5.0, Rgba::hex(0x38BDF8));
            p.triangle(
                (150.0, 148.0),
                (195.0, 84.0),
                (240.0, 148.0),
                Rgba::hex(0xF472B6),
            );
        })
        .build(arena);
    root_box(t, vec![c]).build(arena)
}

fn scene_dashed_outline(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let box_node = div()
        .w(220.0)
        .h(100.0)
        .decoration(
            BoxDecoration::new()
                .color(t.colors.surface)
                .border_radius(BorderRadius::circular(12.0))
                .border(BorderSides::dashed(2.0, t.colors.warning, 8.0, 5.0))
                .outline(Outline::new(2.0, 5.0, t.colors.accent)),
        )
        .build(arena);
    let wrap = div().p(16.0).child(box_node).build(arena);
    root_box(t, vec![wrap]).build(arena)
}

fn scene_text_weights(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let lines = vec![
        text(arena, "Geist Regular 14px", t.colors.text, 14.0),
        text_semibold(arena, "Geist SemiBold 16px", t.colors.accent, 16.0),
        text_bold(arena, "Geist Bold 18px", t.colors.text, 18.0),
        text_mono(
            arena,
            "JetBrains Mono 13px { 0xFF }",
            t.colors.text_muted,
            13.0,
        ),
    ];
    root_box(t, lines).build(arena)
}

fn scene_vector_path(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let mut pb = PathBuilder::new();
    pb.move_to(30.0, 130.0)
        .cubic_to(70.0, 20.0, 150.0, 20.0, 190.0, 130.0)
        .quad_to(110.0, 95.0, 30.0, 130.0)
        .close();
    let path = pb.finish();
    let stroke = StrokeStyle::new(3.0);
    let c = Canvas::new(288.0, 168.0)
        .paint(|p| {
            p.fill_path(&path, Rgba::hex(0x6366F1));
            p.stroke_path(&path, &stroke, Rgba::hex(0x38BDF8));
        })
        .build(arena);
    root_box(t, vec![c]).build(arena)
}

fn checker_pixels() -> (u32, u32, Vec<u8>) {
    let (w, h) = (64u32, 64u32);
    let mut pixels = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let off = ((y * w + x) * 4) as usize;
            let alt = ((x / 8) + (y / 8)) % 2 == 0;
            pixels[off] = if alt { 62 } else { 236 };
            pixels[off + 1] = if alt { 99 } else { 72 };
            pixels[off + 2] = if alt { 221 } else { 153 };
            pixels[off + 3] = 255;
        }
    }
    (w, h, pixels)
}

fn scene_image_raster(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let img_id = eayui_core::element::ImageId(0xBEEF_1210);
    let (w, h, pixels) = checker_pixels();
    arena.images.insert(img_id, w, h, pixels);
    let widget = Image::new(img_id)
        .size(100.0, 100.0)
        .radius(14.0)
        .build(arena, t);
    let dec_box = div()
        .w(120.0)
        .h(100.0)
        .decoration(
            BoxDecoration::new()
                .image(DecorationImage::new(img_id, ImageFit::Cover))
                .border_radius(BorderRadius::circular(18.0)),
        )
        .build(arena);
    let row = div()
        .row()
        .gap(20.0)
        .children([widget, dec_box])
        .build(arena);
    root_box(t, vec![row]).build(arena)
}

fn colorful_backdrop(arena: &mut UiArena, overlay: NodeId) -> NodeId {
    let stripes = div()
        .row()
        .w_full()
        .h_full()
        .children([
            div().w(80.0).h_full().bg(Rgba::hex(0x3E63DD)).build(arena),
            div().w(80.0).h_full().bg(Rgba::hex(0xEC4899)).build(arena),
            div().w(80.0).h_full().bg(Rgba::hex(0x10B981)).build(arena),
            div().w(80.0).h_full().bg(Rgba::hex(0xF59E0B)).build(arena),
        ])
        .build(arena);
    div()
        .w_full()
        .h_full()
        .children([stripes, overlay])
        .build(arena)
}

fn scene_backdrop_blur(arena: &mut UiArena, _t: &EayTheme) -> NodeId {
    let frosted = div()
        .absolute()
        .inset(Some(36.0), Some(40.0), Some(36.0), Some(40.0))
        .decoration(
            BoxDecoration::new()
                .color(Rgba::rgba8(15, 23, 42, 110))
                .border_radius(BorderRadius::circular(18.0))
                .border(BorderSides::all(1.0, Rgba::rgba8(255, 255, 255, 80)))
                .backdrop_blur(14.0),
        )
        .build(arena);
    colorful_backdrop(arena, frosted)
}

fn scene_liquid_glass_dark(arena: &mut UiArena, _t: &EayTheme) -> NodeId {
    let glass = div()
        .absolute()
        .inset(Some(36.0), Some(40.0), Some(36.0), Some(40.0))
        .decoration(
            BoxDecoration::new()
                .border_radius(BorderRadius::circular(22.0))
                .liquid_glass(LiquidGlass::REGULAR.dark(true)),
        )
        .build(arena);
    colorful_backdrop(arena, glass)
}

/// Fused drops, continuous corners, coloured shadow and the selection of a tab bar.
fn scene_glass_drops(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let drop = |tint, w: f32| div().w(w).h(48.0).rounded(24.0).glass_drop(tint);
    let red = Rgba::hex(0xDC2626).with_alpha(0.8);
    let drops = [drop(None, 90.0), drop(Some(red), 48.0), drop(None, 48.0)].map(|d| d.build(arena));
    let group = div()
        .row()
        .gap(6.0)
        .glass_group(LiquidGlass::REGULAR.floating(), 18.0)
        .children(drops)
        .build(arena);
    let tabs = [("Home", IconKind::Home), ("Find", IconKind::Search)].map(|(label, icon)| {
        eayui_components::BottomNavItem::new(label, icon, eayui_core::Action::from_id(7))
    });
    let bar = eayui_components::FloatingTabBar::new(tabs, 0)
        .glass(true)
        .build(arena, t);
    let overlay = div()
        .absolute()
        .inset_all(0.0)
        .col()
        .items_center()
        .justify_center()
        .gap(24.0)
        .children([group, bar])
        .build(arena);
    colorful_backdrop(arena, overlay)
}

fn scene_liquid_glass_light(arena: &mut UiArena, _t: &EayTheme) -> NodeId {
    let glass = div()
        .absolute()
        .inset(Some(36.0), Some(40.0), Some(36.0), Some(40.0))
        .decoration(
            BoxDecoration::new()
                .border_radius(BorderRadius::circular(22.0))
                .liquid_glass(LiquidGlass::REGULAR.dark(false)),
        )
        .build(arena);
    colorful_backdrop(arena, glass)
}

fn scene_buttons(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let r1 = div()
        .row()
        .gap(8.0)
        .children([
            Button::new("Primary")
                .variant(ButtonVariant::Primary)
                .build(arena, t),
            Button::new("Secondary")
                .variant(ButtonVariant::Secondary)
                .build(arena, t),
            Button::new("Outline")
                .variant(ButtonVariant::Outline)
                .build(arena, t),
        ])
        .build(arena);
    let r2 = div()
        .row()
        .gap(8.0)
        .children([
            Button::new("Ghost")
                .variant(ButtonVariant::Ghost)
                .build(arena, t),
            Button::new("Danger")
                .variant(ButtonVariant::Danger)
                .build(arena, t),
        ])
        .build(arena);
    root_box(t, vec![r1, r2]).build(arena)
}

fn scene_card_stat(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let badge = Badge::new("Live").build(arena, t);
    let stat = StatTile::new("Active Users", "12,480").build(arena, t);
    let card = Card::new("Overview")
        .children([badge, stat])
        .build(arena, t);
    root_box(t, vec![card]).build(arena)
}

fn scene_form_controls(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let input = TextInput::new("eayui")
        .placeholder("Search…")
        .build(arena, t);
    let row = div()
        .row()
        .gap(14.0)
        .items_center()
        .children([
            Switch::new("GPU", true).build(arena, t),
            Checkbox::new(CheckboxState::Checked)
                .label("Enabled")
                .build(arena, t),
        ])
        .build(arena);
    let slider = Slider::new(0.65, 0.0, 1.0).width(240.0).build(arena, t);
    root_box(t, vec![input, row, slider]).build(arena)
}

fn scene_alert_progress(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let alert = AlertBanner::new("Build succeeded", "All 20 pixel scenes rendered cleanly.")
        .build(arena, t);
    let bar = ProgressBar::new(288.0, 0.72).build(arena, t);
    root_box(t, vec![alert, bar]).build(arena)
}

fn scene_icons_styles(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let row = div()
        .row()
        .gap(18.0)
        .items_center()
        .children([
            Icon::new(IconKind::Sparkles)
                .size(36.0)
                .color(t.colors.accent)
                .build(arena, t),
            Icon::filled(IconKind::Heart)
                .size(36.0)
                .color(t.colors.danger)
                .build(arena, t),
            Icon::duotone(IconKind::ShieldCheck)
                .size(36.0)
                .color(t.colors.success)
                .secondary_color(t.colors.accent)
                .build(arena, t),
            Icon::new(IconKind::Sun)
                .size(36.0)
                .style(IconStyle::Outline)
                .linear_gradient(45.0, Rgba::hex(0xF59E0B), Rgba::hex(0xEC4899))
                .build(arena, t),
        ])
        .build(arena);
    root_box(t, vec![row]).build(arena)
}
