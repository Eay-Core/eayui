//! Watches, foldable, monitor, TV and handheld console for [`super::DeviceMockup`].

use std::f32::consts::{PI, TAU};

use eayui_core::{
    AccessRole, Accessible, Action, BorderRadius, BoxShadow, Canvas, CursorStyle, EayTheme,
    Gradient, NodeId, Rgba, UiArena, div,
};

use super::chrome::{ScreenChrome, build_android_buttons, build_screen_canvas};
use super::hardware::{BuildParams, SlabSpec, wrap_3d_slab};
use super::{CLEAR, FinishPalette, rgb};

/// Builds a watch with its strap: a rounded square, or a circle with a minute ring.
pub(crate) fn build_watch(
    arena: &mut UiArena,
    theme: &EayTheme,
    p: BuildParams,
    round: bool,
) -> NodeId {
    let s = p.scale;
    let pal = p.palette;
    let (w, h, outer_r, bezel_pad) = if round {
        (236.0 * s, 236.0 * s, 118.0 * s, 17.0 * s)
    } else {
        (212.0 * s, 254.0 * s, 64.0 * s, 9.0 * s)
    };
    let frame_pad = 5.0 * s;
    let inner_r = outer_r - frame_pad - bezel_pad;
    let inside = 2.0 * (frame_pad + bezel_pad);
    let size = (w - inside, h - inside);
    let screen_box = build_screen_canvas(arena, theme, &p, size, inner_r, ScreenChrome::Plain);

    // The strap passes under the case and is darker where it bends away.
    let strap_w = if round { 128.0 } else { 158.0 } * s;
    let strap_h = 104.0 * s;
    let far = p.band.lerp(rgb(0, 0, 0), 0.55);
    let mut under = Vec::new();
    for top in [true, false] {
        let (angle, r) = if top {
            (180.0, BorderRadius::only(34.0 * s, 34.0 * s, 0.0, 0.0))
        } else {
            (0.0, BorderRadius::only(0.0, 0.0, 34.0 * s, 34.0 * s))
        };
        let y = if top {
            30.0 * s - strap_h
        } else {
            h - 30.0 * s
        };
        under.push(
            div()
                .absolute()
                .inset(Some(y), None, None, Some((w - strap_w) * 0.5))
                .w(strap_w)
                .h(strap_h)
                .rounded_corners(r)
                .bg_gradient(Gradient::linear(angle, far, p.band))
                .shadow_inset(1.5 * s, 0.0, 3.0 * s, 0.0, Rgba::rgba8(255, 255, 255, 46))
                .shadow_inset(-1.5 * s, 0.0, 3.0 * s, 0.0, Rgba::rgba8(0, 0, 0, 110))
                .translate(p.pose.depth_x * 0.5, p.pose.depth_y * 0.5)
                .box_shadow(BoxShadow::new(
                    p.pose.shadow_x * 0.6,
                    p.pose.shadow_y * 0.5,
                    20.0 * s,
                    -3.0 * s,
                    Rgba::rgba8(0, 0, 0, 120),
                ))
                .build(arena),
        );
    }

    // The crown with its grooves, and the key below it.
    let mut extras = Vec::new();
    let groove = Rgba::rgba8(0, 0, 0, 90);
    let grooves: Vec<NodeId> = (0..7)
        .map(|_| div().w_full().h(1.0 * s).bg(groove).build(arena))
        .collect();
    let crown_h = 38.0 * s;
    let crown_y = if round { 0.5 } else { 0.3 } * h - crown_h * 0.5;
    extras.push(
        div()
            .absolute()
            .inset(Some(crown_y), Some(-8.0 * s), None, None)
            .w(12.0 * s)
            .h(crown_h)
            .col()
            .justify_between()
            .py(5.0 * s)
            .rounded_r(5.0 * s)
            .bg_linear_3(180.0, pal.frame_dark, pal.frame_light, pal.frame_dark)
            .children(grooves)
            .build(arena),
    );
    if !round {
        extras.push(
            div()
                .absolute()
                .inset(Some(h * 0.5), Some(-2.6 * s), None, None)
                .w(4.0 * s)
                .h(58.0 * s)
                .rounded_r(2.5 * s)
                .bg(pal.button_fill)
                .build(arena),
        );
    }
    let mut face = Vec::new();
    if round {
        let d = w - 2.0 * frame_pad;
        let ring = Canvas::new(d, d).paint(move |c| {
            let m = d * 0.5;
            for k in 0..60 {
                let a = k as f32 / 60.0 * TAU;
                let long = k % 5 == 0;
                let (r0, r1) = (m - 4.0 * s, m - if long { 12.0 } else { 8.5 } * s);
                let at = |r: f32| (m + r * a.sin(), m - r * a.cos());
                let color = Rgba::rgba8(255, 255, 255, if long { 190 } else { 80 });
                c.line(at(r0), at(r1), if long { 1.8 } else { 1.0 } * s, color);
            }
        });
        let ring = ring.style(|d| d.absolute().inset_all(0.0));
        face.push(ring.build(arena));
    }

    wrap_3d_slab(
        arena,
        SlabSpec {
            track: p.track,
            w,
            h,
            outer_r: BorderRadius::all(outer_r),
            frame_pad,
            bezel_pad,
            palette: pal,
            pose: p.pose,
            screen_box,
            under,
            extras,
            face,
            pad: (24.0 * s, 24.0 * s + strap_h - 30.0 * s),
            scale: s,
        },
    )
}

/// Builds a phone that opens like a book. `p.fold` goes from open (`0.0`) to closed (`1.0`).
pub(crate) fn build_foldable(arena: &mut UiArena, theme: &EayTheme, mut p: BuildParams) -> NodeId {
    let s = p.scale;
    let fold = p.fold.clamp(0.0, 1.0);
    let (open_w, closed_w, h) = (476.0 * s, 226.0 * s, 436.0 * s);
    let w = open_w + (closed_w - open_w) * fold;
    let outer_r = 24.0 * s;
    let (frame_pad, bezel_pad) = (4.0 * s, 7.0 * s);
    let inside = 2.0 * (frame_pad + bezel_pad);
    let inner_r = outer_r - frame_pad - bezel_pad;
    // Closed, two halves lie on each other.
    p.pose.depth_x *= 1.0 + fold * 0.7;
    p.pose.depth_y *= 1.0 + fold * 0.7;
    // The page grows with the screen instead of being stretched to it.
    p.screen_width = p
        .screen_width
        .map(|lw| lw * (w - inside) / (open_w - inside));
    let size = (w - inside, h - inside);
    let screen_box = build_screen_canvas(arena, theme, &p, size, inner_r, ScreenChrome::Foldable);

    let mut extras = build_android_buttons(arena, p.palette, s, false, w, h);
    if fold < 0.98 {
        for top in [true, false] {
            let y = Some(-1.4 * s);
            let (t, b) = if top { (y, None) } else { (None, y) };
            extras.push(
                div()
                    .absolute()
                    .inset(t, None, b, Some(w * 0.5 - 17.0 * s))
                    .w(34.0 * s)
                    .h(4.0 * s)
                    .rounded(2.0 * s)
                    .bg(p.palette.side_wall_deep)
                    .opacity(1.0 - fold)
                    .build(arena),
            );
        }
    }
    wrap_3d_slab(
        arena,
        SlabSpec {
            track: p.track,
            w,
            h,
            outer_r: BorderRadius::all(outer_r),
            frame_pad,
            bezel_pad,
            palette: p.palette,
            pose: p.pose,
            screen_box,
            under: Vec::new(),
            extras,
            face: Vec::new(),
            pad: (22.0 * s, 20.0 * s),
            scale: s,
        },
    )
}

/// Builds a desktop monitor on its foot, or a wide TV on two legs.
pub(crate) fn build_display(
    arena: &mut UiArena,
    theme: &EayTheme,
    mut p: BuildParams,
    tv: bool,
) -> NodeId {
    let s = p.scale;
    let pal = p.palette;
    let (w, h, r, frame_pad, bezel_pad) = if tv {
        (704.0 * s, 402.0 * s, 9.0 * s, 2.0 * s, 4.0 * s)
    } else {
        (620.0 * s, 366.0 * s, 16.0 * s, 4.0 * s, 9.0 * s)
    };
    let inside = 2.0 * (frame_pad + bezel_pad);
    let inner_r = (r - frame_pad - bezel_pad).max(3.0 * s);
    let chrome = if tv {
        ScreenChrome::Plain
    } else {
        ScreenChrome::Monitor
    };
    // Something this heavy stands still: it is thin, and it does not lean.
    p.pose.depth_x *= 0.5;
    p.pose.depth_y *= 0.4;
    let turn = p.pose.rotate_deg * 0.2;
    p.pose.rotate_deg = 0.0;
    let size = (w - inside, h - inside);
    let screen_box = build_screen_canvas(arena, theme, &p, size, inner_r, chrome);
    let lift = p.pose.lift_scale;
    p.pose.lift_scale = 1.0;
    let panel = wrap_3d_slab(
        arena,
        SlabSpec {
            track: p.track ^ 1,
            w,
            h,
            outer_r: BorderRadius::all(r),
            frame_pad,
            bezel_pad,
            palette: pal,
            pose: p.pose,
            screen_box,
            under: Vec::new(),
            extras: Vec::new(),
            face: Vec::new(),
            pad: (0.0, 0.0),
            scale: s,
        },
    );

    let floor = |blur: f32| {
        let dark = Rgba::rgba8(0, 0, 0, 130);
        BoxShadow::new(p.pose.shadow_x * 0.3, 6.0 * s, blur * s, -2.0 * s, dark)
    };
    let foot = if tv {
        let leg = |arena: &mut UiArena| {
            let neck = div()
                .w(5.0 * s)
                .h(20.0 * s)
                .bg_linear(90.0, pal.frame_dark, pal.side_wall_deep)
                .build(arena);
            let sole = div()
                .w(86.0 * s)
                .h(5.0 * s)
                .rounded(2.5 * s)
                .bg_linear(180.0, pal.frame_mid, pal.side_wall_deep)
                .box_shadow(floor(12.0))
                .build(arena);
            div()
                .col()
                .items_center()
                .children([neck, sole])
                .build(arena)
        };
        let legs = [leg(arena), leg(arena)];
        div()
            .row()
            .w(w * 0.82)
            .justify_between()
            .children(legs)
            .build(arena)
    } else {
        let neck = div()
            .w(128.0 * s)
            .h(74.0 * s)
            .bg_linear_3(180.0, pal.side_wall_deep, pal.frame_mid, pal.frame_light)
            .shadow_inset(2.0 * s, 0.0, 4.0 * s, 0.0, pal.rim_highlight)
            .shadow_inset(-2.0 * s, 0.0, 6.0 * s, 0.0, Rgba::rgba8(0, 0, 0, 100))
            .build(arena);
        let base = div()
            .w(206.0 * s)
            .h(10.0 * s)
            .rounded_corners(BorderRadius::only(4.0 * s, 4.0 * s, 6.0 * s, 6.0 * s))
            .bg_linear_3(180.0, pal.frame_light, pal.frame_mid, pal.frame_dark)
            .shadow_inset(0.0, 1.0, 1.5, 0.0, pal.rim_highlight)
            .box_shadow(floor(22.0))
            .build(arena);
        div()
            .col()
            .items_center()
            .children([neck, base])
            .build(arena)
    };
    div()
        .col()
        .items_center()
        .px(16.0 * s)
        .py(18.0 * s)
        .track_bounds(p.track)
        .rotate(turn)
        .scale(lift)
        .children([panel, foot])
        .build(arena)
}

/// Builds a handheld console: a wide screen between a stick, a direction pad and four keys.
pub(crate) fn build_handheld(arena: &mut UiArena, theme: &EayTheme, p: BuildParams) -> NodeId {
    let s = p.scale;
    let pal = p.palette;
    let (w, h, grip) = (676.0 * s, 280.0 * s, 124.0 * s);
    let frame_pad = 4.0 * s;
    let outer_r = 74.0 * s;
    let screen_w = w - 2.0 * (frame_pad + grip);
    let screen_h = h - 2.0 * (frame_pad + 14.0 * s);
    let size = (screen_w, screen_h);
    let screen = build_screen_canvas(arena, theme, &p, size, 7.0 * s, ScreenChrome::Plain);
    let screen = div()
        .w(screen_w)
        .h(screen_h)
        .shrink_0()
        .child(screen)
        .build(arena);

    let grips = [true, false].map(|left| {
        let stick = build_stick(arena, pal, s);
        let keys = if left {
            build_pad(arena, pal, s, p.pad)
        } else {
            build_keys(arena, pal, s, p.pad.map(|pad| pad[4]))
        };
        let kids = if left { [stick, keys] } else { [keys, stick] };
        div()
            .col()
            .w(grip)
            .h_full()
            .shrink_0()
            .items_center()
            .justify_between()
            .py(28.0 * s)
            .children(kids)
            .build(arena)
    });
    let [left, right] = grips;
    let inside = div()
        .row()
        .w_full()
        .h_full()
        .items_center()
        .children([left, screen, right])
        .build(arena);

    let extras = [w * 0.1, w * 0.9 - 92.0 * s]
        .into_iter()
        .map(|x| {
            div()
                .absolute()
                .inset(Some(-4.0 * s), None, None, Some(x))
                .w(92.0 * s)
                .h(10.0 * s)
                .rounded_t(7.0 * s)
                .bg(pal.side_wall_mid)
                .build(arena)
        })
        .collect();
    wrap_3d_slab(
        arena,
        SlabSpec {
            track: p.track,
            w,
            h,
            outer_r: BorderRadius::all(outer_r),
            frame_pad,
            bezel_pad: 0.0,
            palette: pal,
            pose: p.pose,
            screen_box: inside,
            under: Vec::new(),
            extras,
            face: Vec::new(),
            pad: (22.0 * s, 20.0 * s),
            scale: s,
        },
    )
}

fn build_stick(arena: &mut UiArena, pal: FinishPalette, s: f32) -> NodeId {
    let cap = div()
        .w(40.0 * s)
        .h(40.0 * s)
        .rounded(20.0 * s)
        .bg_gradient(Gradient::radial_stops(
            [0.4, 0.35],
            0.8,
            &[rgb(74, 77, 86), rgb(30, 32, 38)],
        ))
        .border(2.0 * s, rgb(52, 55, 62))
        .box_shadow(BoxShadow::new(0.0, 3.0 * s, 6.0 * s, 0.0, rgb(0, 0, 0)))
        .build(arena);
    div()
        .row()
        .items_center()
        .justify_center()
        .w(60.0 * s)
        .h(60.0 * s)
        .rounded(30.0 * s)
        .bg(rgb(5, 6, 8))
        .border(1.5 * s, pal.frame_dark)
        .child(cap)
        .build(arena)
}

/// The colour of keys on a console, a little lighter than its body.
const KEY: Rgba = rgb(44, 47, 54);

/// A key at `(x, y)` in its cluster. Without an action it is only drawn.
fn build_key(
    arena: &mut UiArena,
    [x, y, w, h]: [f32; 4],
    radius: f32,
    mark: (NodeId, &'static str),
    action: Option<Action>,
) -> NodeId {
    let mut key = div()
        .absolute()
        .inset(Some(y), None, None, Some(x))
        .w(w)
        .h(h)
        .row()
        .items_center()
        .justify_center()
        .rounded(radius)
        .bg(KEY)
        .shadow_inset(0.0, 1.0, 1.5, 0.0, Rgba::rgba8(255, 255, 255, 40))
        .child(mark.0);
    if let Some(action) = action {
        key = key
            .hover_bg(rgb(68, 72, 82))
            .press_scale(0.92)
            .cursor(CursorStyle::Pointer)
            .on_click(action)
            .accessible(Accessible::new(AccessRole::Button, mark.1));
    }
    key.build(arena)
}

fn build_pad(arena: &mut UiArena, pal: FinishPalette, s: f32, pad: Option<[Action; 5]>) -> NodeId {
    let k = 27.0 * s;
    let arm = |arena: &mut UiArena, n: usize| {
        let (col, row, label) = [
            (1.0, 0.0, "Up"),
            (2.0, 1.0, "Right"),
            (1.0, 2.0, "Down"),
            (0.0, 1.0, "Left"),
        ][n];
        let light = pal.frame_light.with_alpha(0.75);
        let arrow = Canvas::new(9.0 * s, 9.0 * s).paint(move |c| {
            let a = n as f32 * PI * 0.5;
            let at = |turn: f32| {
                let a = a + turn;
                (4.5 * s + 4.0 * s * a.sin(), 4.5 * s - 4.0 * s * a.cos())
            };
            c.triangle(at(0.0), at(TAU / 3.0), at(-TAU / 3.0), light);
        });
        let arrow = arrow.build(arena);
        let action = pad.map(|pad| pad[n]);
        build_key(
            arena,
            [col * k, row * k, k, k],
            5.0 * s,
            (arrow, label),
            action,
        )
    };
    let arms = [0, 1, 2, 3].map(|n| arm(arena, n));
    let middle = div()
        .absolute()
        .inset(Some(k - 1.0), None, None, Some(k - 1.0))
        .w(k + 2.0)
        .h(k + 2.0)
        .bg(KEY)
        .build(arena);
    div()
        .w(k * 3.0)
        .h(k * 3.0)
        .child(middle)
        .children(arms)
        .build(arena)
}

fn build_keys(arena: &mut UiArena, pal: FinishPalette, s: f32, main: Option<Action>) -> NodeId {
    let (k, d) = (27.0 * s, 29.0 * s);
    let spots = [(1.0, 0.0), (2.0, 1.0), (1.0, 2.0), (0.0, 1.0)];
    let keys = spots.into_iter().enumerate().map(|(n, (col, row))| {
        // The key on the right is the main one, so it carries the colour.
        let first = n == 1;
        let color = if first {
            pal.frame_light
        } else {
            rgb(104, 108, 120)
        };
        let dot = div().w(8.0 * s).h(8.0 * s).rounded(4.0 * s);
        let dot = if first {
            dot.bg(color)
        } else {
            dot.border(1.5 * s, color)
        };
        let dot = dot.build(arena);
        let place = [col * k - 1.0 * s, row * k - 1.0 * s, d, d];
        build_key(
            arena,
            place,
            d * 0.5,
            (dot, "Main key"),
            main.filter(|_| first),
        )
    });
    let keys: Vec<NodeId> = keys.collect();
    div()
        .w(k * 3.0)
        .h(k * 3.0)
        .bg(CLEAR)
        .children(keys)
        .build(arena)
}
