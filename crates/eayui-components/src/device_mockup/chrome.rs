//! Screen canvas chrome, status bars, camera cutouts, specular glass sheen,
//! and extruded hardware side buttons for [`super::DeviceMockup`].

use std::f32::consts::PI;

use eayui_core::{EayTheme, Gradient, NodeId, Rgba, UiArena, div, text_semibold};

use super::hardware::BuildParams;
use super::{CLEAR, FinishPalette, Pose3d, rgb};

/// Device chrome preset determining status bar height, camera cutout, and home pill.
#[derive(Debug, Clone, Copy)]
pub(super) enum ScreenChrome {
    Iphone,
    Android,
    Tablet,
    Laptop,
    Foldable,
    /// A menu bar like a laptop, but no camera notch.
    Monitor,
    /// Nothing but the screen: watches, TVs and consoles.
    Plain,
}

/// Builds the clipped live screen canvas of `(width, height)`, top OS status bar, hardware camera cutout,
/// home indicator bar, and non-blocking pointer-reactive specular glass reflection.
pub(super) fn build_screen_canvas(
    arena: &mut UiArena,
    theme: &EayTheme,
    p: &BuildParams,
    (width, height): (f32, f32),
    radius: f32,
    chrome: ScreenChrome,
) -> NodeId {
    let s = p.scale;
    let mut layers = Vec::with_capacity(5);

    // 1. Live user UI content filling the device viewport.
    let top_inset = match (chrome, p.show_status_bar) {
        (ScreenChrome::Iphone, true) if !p.is_landscape => 30.0 * s,
        (ScreenChrome::Android, true) if !p.is_landscape => 24.0 * s,
        (ScreenChrome::Foldable, true) => 24.0 * s,
        (ScreenChrome::Tablet, true) => 20.0 * s,
        (ScreenChrome::Laptop | ScreenChrome::Monitor, true) => 22.0 * s,
        _ => 0.0,
    };
    let bottom_inset = match chrome {
        ScreenChrome::Laptop | ScreenChrome::Monitor | ScreenChrome::Plain => 0.0,
        _ => 14.0 * s,
    };
    layers.push(
        div()
            .col()
            .w_full()
            .h_full()
            .pt(top_inset)
            .pb(bottom_inset)
            .child(fit_screen(
                arena,
                p,
                width,
                height - top_inset - bottom_inset,
            ))
            .build(arena),
    );

    // 2. Optional top OS status bar / macOS menu bar.
    if p.show_status_bar && !matches!(chrome, ScreenChrome::Plain) {
        layers.push(build_status_bar(arena, theme, chrome, s, p.is_landscape));
    }

    // 3. Hardware camera cutout (Dynamic Island / punch-hole / MacBook notch).
    if let Some(cutout) = build_camera_cutout(arena, chrome, s, p.is_landscape, p.fold) {
        layers.push(cutout);
    }

    // 4. Bottom gesture home pill for touch devices.
    if bottom_inset > 0.0 {
        let bar_w = match chrome {
            ScreenChrome::Tablet => 112.0 * s,
            _ => 86.0 * s,
        };
        layers.push(
            div()
                .absolute()
                .inset(None, Some(0.0), Some(5.0 * s), Some(0.0))
                .row()
                .justify_center()
                .child(
                    div()
                        .w(bar_w)
                        .h(3.5 * s)
                        .rounded(99.0)
                        .bg(theme.colors.text.with_alpha(0.32))
                        .build(arena),
                )
                .build(arena),
        );
    }

    // The crease, and the shade of a half that is on its way.
    if matches!(chrome, ScreenChrome::Foldable) && p.fold < 0.98 {
        layers.push(build_crease(arena, p.fold, s));
    }

    // 5. Non-pointer-blocking diagonal specular glass reflection.
    if p.show_reflection {
        layers.push(build_glass_sheen(arena, p.pose, radius));
    }

    div()
        .col()
        .w_full()
        .h_full()
        .bg(p.screen_bg)
        .rounded(radius)
        .clip()
        .children(layers)
        .build(arena)
}

/// The app inside: as wide as the screen, or laid out at `screen_width` and scaled to fit.
fn fit_screen(arena: &mut UiArena, p: &BuildParams, width: f32, height: f32) -> NodeId {
    let Some(own) = p.screen_width else {
        return p.screen;
    };
    let fit = width / own.max(1.0);
    let tall = height / fit;
    let page = div()
        .absolute()
        .inset(
            Some((height - tall) * 0.5),
            None,
            None,
            Some((width - own) * 0.5),
        )
        .col()
        .w(own)
        .h(tall)
        .scale(fit)
        .child(p.screen)
        .build(arena);
    div().w(width).h(height).child(page).build(arena)
}

/// The line where a foldable screen bends, with shade beside it while it moves.
fn build_crease(arena: &mut UiArena, fold: f32, s: f32) -> NodeId {
    let open = 1.0 - fold.clamp(0.0, 1.0);
    let moving = (fold.clamp(0.0, 1.0) * PI).sin();
    let dark = |a: f32| Rgba::rgba8(0, 0, 0, (a * 255.0) as u8);
    let light = Rgba::rgba8(255, 255, 255, (open * 16.0) as u8);
    let shade = div()
        .grow(1.0)
        .basis_0()
        .h_full()
        .bg_linear(90.0, dark(moving * 0.7), dark(moving * 0.15))
        .build(arena);
    let line = div()
        .w(14.0 * s)
        .h_full()
        .bg_linear_3(90.0, CLEAR, light, dark(open * 0.16))
        .build(arena);
    let other = div()
        .grow(1.0)
        .basis_0()
        .h_full()
        .bg_linear(90.0, dark(moving * 0.35), CLEAR)
        .build(arena);
    div()
        .absolute()
        .inset_all(0.0)
        .row()
        .children([shade, line, other])
        .build(arena)
}

fn build_status_bar(
    arena: &mut UiArena,
    theme: &EayTheme,
    chrome: ScreenChrome,
    s: f32,
    is_landscape: bool,
) -> NodeId {
    let fg = theme.colors.text.with_alpha(0.86);
    let dim = theme.colors.text.with_alpha(0.45);
    let font = (9.5 * s).max(7.5);
    let h = match chrome {
        ScreenChrome::Iphone if !is_landscape => 28.0 * s,
        ScreenChrome::Android if !is_landscape => 24.0 * s,
        ScreenChrome::Foldable => 24.0 * s,
        _ => 20.0 * s,
    };

    let left = match chrome {
        ScreenChrome::Laptop | ScreenChrome::Monitor => {
            let dot = div()
                .w(5.5 * s)
                .h(5.5 * s)
                .rounded(99.0)
                .bg(fg)
                .build(arena);
            let lbl = text_semibold(arena, "Studio", fg, font);
            div()
                .row()
                .items_center()
                .gap(6.0 * s)
                .children([dot, lbl])
                .build(arena)
        }
        ScreenChrome::Android | ScreenChrome::Foldable => text_semibold(arena, "12:30", fg, font),
        _ => text_semibold(arena, "9:41", fg, font),
    };

    let b1 = div().w(2.0 * s).h(4.0 * s).rounded(1.0).bg(fg).build(arena);
    let b2 = div().w(2.0 * s).h(6.0 * s).rounded(1.0).bg(fg).build(arena);
    let b3 = div().w(2.0 * s).h(8.0 * s).rounded(1.0).bg(fg).build(arena);
    let bars = div()
        .row()
        .items_end()
        .gap(1.5 * s)
        .children([b1, b2, b3])
        .build(arena);
    let bat_fill = div()
        .w(11.0 * s)
        .h(5.0 * s)
        .rounded(1.5 * s)
        .bg(fg)
        .build(arena);
    let battery = div()
        .row()
        .items_center()
        .w(16.0 * s)
        .h(8.5 * s)
        .p(1.2 * s)
        .rounded(2.5 * s)
        .border(1.0, dim)
        .child(bat_fill)
        .build(arena);
    // A laptop menu bar shows a clock, not cellular bars.
    let desk = matches!(chrome, ScreenChrome::Laptop | ScreenChrome::Monitor);
    let status = if desk {
        text_semibold(arena, "Mon 9:41", fg, font)
    } else {
        bars
    };
    let right = div()
        .row()
        .items_center()
        .gap(5.0 * s)
        .children([status, battery])
        .build(arena);

    let bg = if desk {
        theme.colors.surface.with_alpha(0.75)
    } else {
        CLEAR
    };

    div()
        .absolute()
        .inset(Some(0.0), Some(0.0), None, Some(0.0))
        .row()
        .items_center()
        .justify_between()
        .h(h)
        .px(16.0 * s)
        .bg(bg)
        .children([left, right])
        .build(arena)
}

fn build_camera_cutout(
    arena: &mut UiArena,
    chrome: ScreenChrome,
    s: f32,
    is_landscape: bool,
    fold: f32,
) -> Option<NodeId> {
    let lens_ring = |arena: &mut UiArena, d: f32| {
        let glint = div()
            .w(d * 0.34)
            .h(d * 0.34)
            .rounded(99.0)
            .bg(Rgba::rgba8(120, 172, 255, 130))
            .build(arena);
        div()
            .row()
            .items_center()
            .justify_center()
            .w(d)
            .h(d)
            .rounded(99.0)
            .bg(rgb(14, 24, 46))
            .border(1.0, Rgba::rgba8(64, 96, 150, 90))
            .child(glint)
            .build(arena)
    };

    match chrome {
        ScreenChrome::Iphone => {
            if is_landscape {
                let lens = lens_ring(arena, 6.5 * s);
                let pill = div()
                    .col()
                    .items_center()
                    .justify_center()
                    .w(19.0 * s)
                    .h(68.0 * s)
                    .rounded(99.0)
                    .bg(rgb(6, 7, 10))
                    .child(lens)
                    .build(arena);
                Some(
                    div()
                        .absolute()
                        .inset(Some(0.0), None, Some(0.0), Some(8.0 * s))
                        .col()
                        .justify_center()
                        .child(pill)
                        .build(arena),
                )
            } else {
                let lens = lens_ring(arena, 7.0 * s);
                let pill = div()
                    .row()
                    .items_center()
                    .justify_end()
                    .w(74.0 * s)
                    .h(20.0 * s)
                    .pr(6.0 * s)
                    .rounded(99.0)
                    .bg(rgb(6, 7, 10))
                    .shadow_inset(0.0, 0.5, 1.5, 0.0, Rgba::rgba8(255, 255, 255, 22))
                    .child(lens)
                    .build(arena);
                Some(
                    div()
                        .absolute()
                        .inset(Some(7.0 * s), Some(0.0), None, Some(0.0))
                        .row()
                        .justify_center()
                        .child(pill)
                        .build(arena),
                )
            }
        }
        ScreenChrome::Android => {
            let dot = lens_ring(arena, 9.5 * s);
            let outer = div()
                .row()
                .items_center()
                .justify_center()
                .w(12.0 * s)
                .h(12.0 * s)
                .rounded(99.0)
                .bg(rgb(6, 7, 10))
                .child(dot)
                .build(arena);
            Some(
                div()
                    .absolute()
                    .inset(Some(7.0 * s), Some(0.0), None, Some(0.0))
                    .row()
                    .justify_center()
                    .child(outer)
                    .build(arena),
            )
        }
        ScreenChrome::Laptop => {
            let lens = lens_ring(arena, 5.5 * s);
            let notch = div()
                .row()
                .items_center()
                .justify_center()
                .w(74.0 * s)
                .h(15.0 * s)
                .rounded_b(7.0 * s)
                .bg(rgb(10, 11, 14))
                .child(lens)
                .build(arena);
            Some(
                div()
                    .absolute()
                    .inset(Some(0.0), Some(0.0), None, Some(0.0))
                    .row()
                    .justify_center()
                    .child(notch)
                    .build(arena),
            )
        }
        // Beside the crease when open, and in the middle of the outer screen when closed.
        ScreenChrome::Foldable => {
            let lens = lens_ring(arena, 9.5 * s);
            Some(
                div()
                    .absolute()
                    .inset(Some(7.0 * s), Some(0.0), None, Some(0.0))
                    .row()
                    .justify_center()
                    .child(lens)
                    .translate(118.0 * s * (1.0 - fold), 0.0)
                    .build(arena),
            )
        }
        ScreenChrome::Tablet | ScreenChrome::Monitor | ScreenChrome::Plain => None,
    }
}

/// Renders a non-pointer-blocking specular reflection sweep across the device glass.
fn build_glass_sheen(arena: &mut UiArena, pose: Pose3d, radius: f32) -> NodeId {
    let alpha = (0.11 * pose.sheen_strength).clamp(0.02, 0.16);
    let diag = Gradient::linear_stops(
        128.0 + pose.rotate_deg * 3.0,
        &[
            Rgba::rgba8(255, 255, 255, (alpha * 255.0) as u8),
            Rgba::rgba8(255, 255, 255, (alpha * 0.25 * 255.0) as u8),
            CLEAR,
            CLEAR,
        ],
    );
    let hotspot = Gradient::radial_stops(
        [pose.sheen_x, pose.sheen_y],
        0.58,
        &[
            Rgba::rgba8(255, 255, 255, (alpha * 0.85 * 255.0) as u8),
            CLEAR,
        ],
    );
    let layer_a = div()
        .absolute()
        .inset_all(0.0)
        .rounded(radius)
        .bg_gradient(diag)
        .build(arena);
    let layer_b = div()
        .absolute()
        .inset_all(0.0)
        .rounded(radius)
        .bg_gradient(hotspot)
        .build(arena);
    div()
        .absolute()
        .inset_all(0.0)
        .rounded(radius)
        .children([layer_a, layer_b])
        .build(arena)
}

/// Extruded titanium side buttons for iPhone Pro (Action, Volume Up/Down, Side).
pub(super) fn build_iphone_buttons(
    arena: &mut UiArena,
    pal: FinishPalette,
    s: f32,
    is_landscape: bool,
    w: f32,
    h: f32,
) -> Vec<NodeId> {
    if is_landscape {
        return vec![
            div()
                .absolute()
                .inset(Some(-2.5 * s), None, None, Some(w * 0.22))
                .w(28.0 * s)
                .h(3.5 * s)
                .rounded_t(2.0 * s)
                .bg(pal.button_fill)
                .build(arena),
            div()
                .absolute()
                .inset(Some(-2.5 * s), None, None, Some(w * 0.32))
                .w(28.0 * s)
                .h(3.5 * s)
                .rounded_t(2.0 * s)
                .bg(pal.button_fill)
                .build(arena),
        ];
    }
    let btn = |arena: &mut UiArena, top: f32, height: f32, left: bool| {
        let mut b = div().absolute().w(3.5 * s).h(height).bg(pal.button_fill);
        b = if left {
            b.inset(Some(top), None, None, Some(-2.6 * s))
                .rounded_l(2.0 * s)
        } else {
            b.inset(Some(top), Some(-2.6 * s), None, None)
                .rounded_r(2.0 * s)
        };
        b.build(arena)
    };
    vec![
        btn(arena, h * 0.17, 20.0 * s, true),
        btn(arena, h * 0.24, 38.0 * s, true),
        btn(arena, h * 0.33, 38.0 * s, true),
        btn(arena, h * 0.27, 54.0 * s, false),
    ]
}

/// Right-rail volume rocker and power key for Android flagship frames.
pub(super) fn build_android_buttons(
    arena: &mut UiArena,
    pal: FinishPalette,
    s: f32,
    is_landscape: bool,
    w: f32,
    h: f32,
) -> Vec<NodeId> {
    if is_landscape {
        return vec![
            div()
                .absolute()
                .inset(Some(-2.5 * s), None, None, Some(w * 0.28))
                .w(48.0 * s)
                .h(3.2 * s)
                .rounded_t(2.0 * s)
                .bg(pal.button_fill)
                .build(arena),
        ];
    }
    vec![
        div()
            .absolute()
            .inset(Some(h * 0.21), Some(-2.6 * s), None, None)
            .w(3.2 * s)
            .h(58.0 * s)
            .rounded_r(2.0 * s)
            .bg(pal.button_fill)
            .build(arena),
        div()
            .absolute()
            .inset(Some(h * 0.35), Some(-2.6 * s), None, None)
            .w(3.2 * s)
            .h(32.0 * s)
            .rounded_r(2.0 * s)
            .bg(pal.frame_light)
            .build(arena),
    ]
}

/// Magnetic stylus charging dock and top volume key for Tablet frames.
pub(super) fn build_tablet_hardware(
    arena: &mut UiArena,
    pal: FinishPalette,
    s: f32,
    w: f32,
    _h: f32,
) -> Vec<NodeId> {
    vec![
        div()
            .absolute()
            .inset(Some(-2.2 * s), None, None, Some(w * 0.36))
            .w(w * 0.28)
            .h(3.0 * s)
            .rounded_t(2.0 * s)
            .bg(pal.side_wall_deep)
            .build(arena),
        div()
            .absolute()
            .inset(Some(-2.4 * s), None, None, Some(w * 0.14))
            .w(24.0 * s)
            .h(3.0 * s)
            .rounded_t(2.0 * s)
            .bg(pal.button_fill)
            .build(arena),
    ]
}
