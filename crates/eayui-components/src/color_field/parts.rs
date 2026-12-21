//! Drawing pieces shared by the [`super::ColorField`] variants: SV area,
//! hue / alpha / channel tracks, checkerboard, and the thumb.

use eayui_core::Action;
use eayui_core::{ActionId, EayTheme, Gradient, NodeId, Rgba, UiArena, div};

use super::HsvColor;

pub(super) const TRACK_H: f32 = 12.0;
pub(super) const THUMB: f32 = 16.0;

// Pure white / black are part of the HSV model itself, not theme colours.
const WHITE: Rgba = Rgba::hex(0xFFFFFF);
const BLACK: Rgba = Rgba::hex(0x000000);

/// Circular thumb with a white ring, filled with `fill`, centred on `(cx, cy)`.
pub(super) fn thumb(arena: &mut UiArena, theme: &EayTheme, cx: f32, cy: f32, fill: Rgba) -> NodeId {
    div()
        .absolute()
        .inset(Some(cy - THUMB / 2.0), None, None, Some(cx - THUMB / 2.0))
        .w(THUMB)
        .h(THUMB)
        .bg(fill.with_alpha(1.0))
        .border(2.5, WHITE)
        .rounded(theme.radius.full)
        .box_shadow(theme.shadow.sm)
        .build(arena)
}

/// Saturation (x) / value (y) square for `color`'s hue.
pub(super) fn sv_area(
    arena: &mut UiArena,
    theme: &EayTheme,
    color: HsvColor,
    w: f32,
    h: f32,
    action: ActionId,
) -> NodeId {
    let shade = div()
        .absolute()
        .inset(Some(0.0), None, None, Some(0.0))
        .w(w)
        .h(h)
        .rounded(theme.radius.md)
        .bg_linear(180.0, BLACK.with_alpha(0.0), BLACK)
        .build(arena);
    let knob = thumb(
        arena,
        theme,
        color.s * w,
        (1.0 - color.v) * h,
        color.to_rgba(),
    );
    div()
        .w(w)
        .h(h)
        .shrink_0()
        .rounded(theme.radius.md)
        .bg_linear(90.0, WHITE, color.hue_rgba())
        .on_drag(Action::from_id(action))
        .accessible(
            eayui_core::Accessible::new(
                eayui_core::AccessRole::Slider,
                "Saturation and brightness",
            )
            .value(format!("{:.0}% / {:.0}%", color.s * 100.0, color.v * 100.0)),
        )
        .children([shade, knob])
        .build(arena)
}

/// Track wrapper: a `w × THUMB` drag target holding a rounded clipped `track`
/// and a thumb at `ratio`.
#[allow(clippy::too_many_arguments)]
fn track_shell(
    arena: &mut UiArena,
    theme: &EayTheme,
    w: f32,
    ratio: f32,
    track: NodeId,
    fill: Rgba,
    action: ActionId,
    a11y: eayui_core::Accessible,
) -> NodeId {
    let rail = div()
        .absolute()
        .inset(Some((THUMB - TRACK_H) / 2.0), None, None, Some(0.0))
        .w(w)
        .h(TRACK_H)
        .rounded(theme.radius.full)
        .clip()
        .child(track)
        .build(arena);
    let knob = thumb(arena, theme, ratio.clamp(0.0, 1.0) * w, THUMB / 2.0, fill);
    div()
        .w(w)
        .h(THUMB)
        .shrink_0()
        .on_drag(Action::from_id(action))
        .accessible(a11y)
        .children([rail, knob])
        .build(arena)
}

/// Rainbow hue track (three 3-stop gradient segments, since gradients cap at 3 stops).
pub(super) fn hue_track(
    arena: &mut UiArena,
    theme: &EayTheme,
    color: HsvColor,
    w: f32,
    action: ActionId,
) -> NodeId {
    let hue = |h: f32| HsvColor::new(h, 1.0, 1.0, 1.0).to_rgba();
    let seg_w = w / 3.0;
    let segs: Vec<NodeId> = [
        (0.0, 60.0, 120.0),
        (120.0, 180.0, 240.0),
        (240.0, 300.0, 359.9),
    ]
    .iter()
    .map(|&(a, b, c)| {
        div()
            .w(seg_w)
            .h(TRACK_H)
            .bg_gradient(Gradient::linear_3(90.0, hue(a), hue(b), hue(c)))
            .build(arena)
    })
    .collect();
    let track = div().row().w(w).h(TRACK_H).children(segs).build(arena);
    track_shell(
        arena,
        theme,
        w,
        color.h / 360.0,
        track,
        color.hue_rgba(),
        action,
        eayui_core::Accessible::new(eayui_core::AccessRole::Slider, "Hue").numeric_range(
            f64::from(color.h),
            0.0,
            360.0,
        ),
    )
}

/// Checkerboard used behind translucent colours.
pub(super) fn checker(arena: &mut UiArena, theme: &EayTheme, w: f32, h: f32) -> NodeId {
    const CELL: f32 = 6.0;
    let c = &theme.colors;
    let cols = (w / CELL).ceil() as usize;
    let rows_n = (h / CELL).ceil() as usize;
    let rows: Vec<NodeId> = (0..rows_n)
        .map(|r| {
            let cells: Vec<NodeId> = (0..cols)
                .map(|i| {
                    let col = if (i + r) % 2 == 0 {
                        c.border_strong
                    } else {
                        c.elevated
                    };
                    div().w(CELL).h(CELL).shrink_0().bg(col).build(arena)
                })
                .collect();
            div().row().children(cells).build(arena)
        })
        .collect();
    div().col().w(w).h(h).clip().children(rows).build(arena)
}

/// Opacity track: checkerboard under a transparent → opaque ramp of `color`.
pub(super) fn alpha_track(
    arena: &mut UiArena,
    theme: &EayTheme,
    color: HsvColor,
    w: f32,
    action: ActionId,
) -> NodeId {
    let solid = color.to_rgba().with_alpha(1.0);
    let ramp = div()
        .absolute()
        .inset(Some(0.0), None, None, Some(0.0))
        .w(w)
        .h(TRACK_H)
        .bg_linear(90.0, solid.with_alpha(0.0), solid)
        .build(arena);
    let board = checker(arena, theme, w, TRACK_H);
    let track = div().w(w).h(TRACK_H).children([board, ramp]).build(arena);
    track_shell(
        arena,
        theme,
        w,
        color.a,
        track,
        color.to_rgba(),
        action,
        eayui_core::Accessible::new(eayui_core::AccessRole::Slider, "Alpha").numeric_range(
            f64::from(color.a * 100.0),
            0.0,
            100.0,
        ),
    )
}

/// RGB channel track (`channel`: `0 = r`, `1 = g`, `2 = b`).
pub(super) fn channel_track(
    arena: &mut UiArena,
    theme: &EayTheme,
    color: HsvColor,
    channel: usize,
    w: f32,
    action: ActionId,
) -> NodeId {
    let lo = color.with_channel(channel, 0.0).to_rgba().with_alpha(1.0);
    let hi = color.with_channel(channel, 1.0).to_rgba().with_alpha(1.0);
    let rgba = color.to_rgba();
    let value = [rgba.r, rgba.g, rgba.b][channel.min(2)];
    let name = ["Red", "Green", "Blue"][channel.min(2)];
    let track = div().w(w).h(TRACK_H).bg_linear(90.0, lo, hi).build(arena);
    track_shell(
        arena,
        theme,
        w,
        value,
        track,
        rgba,
        action,
        eayui_core::Accessible::new(eayui_core::AccessRole::Slider, name).numeric_range(
            f64::from(value * 255.0),
            0.0,
            255.0,
        ),
    )
}

/// Colour chip over a checkerboard so translucency is visible.
pub(super) fn preview_chip(
    arena: &mut UiArena,
    theme: &EayTheme,
    color: HsvColor,
    w: f32,
    h: f32,
    radius: f32,
) -> NodeId {
    let board = checker(arena, theme, w, h);
    let fill = div()
        .absolute()
        .inset(Some(0.0), None, None, Some(0.0))
        .w(w)
        .h(h)
        .bg(color.to_rgba())
        .build(arena);
    div()
        .w(w)
        .h(h)
        .shrink_0()
        .rounded(radius)
        .clip()
        .border(1.0, theme.colors.border_strong)
        .children([board, fill])
        .build(arena)
}
