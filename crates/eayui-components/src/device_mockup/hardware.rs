//! Pure-GPU 3D hardware chassis builders for iPhone, Android, Tablet, and Laptop.

use eayui_core::{BorderRadius, BoxShadow, EayTheme, NodeId, Rgba, UiArena, div};

use super::chrome::{
    ScreenChrome, build_android_buttons, build_iphone_buttons, build_screen_canvas,
    build_tablet_hardware,
};
use super::{FinishPalette, Pose3d, rgb};

/// Resolved geometry and theme parameters shared across hardware builders.
pub(crate) struct BuildParams {
    pub track: u64,
    pub scale: f32,
    pub is_landscape: bool,
    pub show_status_bar: bool,
    pub show_reflection: bool,
    pub screen_bg: Rgba,
    pub screen: NodeId,
    pub palette: FinishPalette,
    pub pose: Pose3d,
}

/// Builds a 3D iPhone Pro chassis with Dynamic Island and extruded titanium buttons.
pub(crate) fn build_iphone(arena: &mut UiArena, theme: &EayTheme, p: BuildParams) -> NodeId {
    let s = p.scale;
    let (w, h) = if p.is_landscape {
        (544.0 * s, 266.0 * s)
    } else {
        (266.0 * s, 544.0 * s)
    };
    let outer_r = 42.0 * s;
    let frame_pad = 4.5 * s;
    let bezel_pad = 7.5 * s;
    let inner_r = (outer_r - frame_pad - bezel_pad).max(12.0 * s);

    let screen_box = build_screen_canvas(arena, theme, &p, inner_r, ScreenChrome::Iphone);
    let side_buttons = build_iphone_buttons(arena, p.palette, s, p.is_landscape, w, h);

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
            extras: side_buttons,
            scale: s,
        },
    )
}

/// Builds a 3D Android flagship chassis with centered punch-hole camera and side rocker.
pub(crate) fn build_android(arena: &mut UiArena, theme: &EayTheme, p: BuildParams) -> NodeId {
    let s = p.scale;
    let (w, h) = if p.is_landscape {
        (552.0 * s, 268.0 * s)
    } else {
        (268.0 * s, 552.0 * s)
    };
    let outer_r = 26.0 * s;
    let frame_pad = 4.0 * s;
    let bezel_pad = 6.0 * s;
    let inner_r = (outer_r - frame_pad - bezel_pad).max(10.0 * s);

    let screen_box = build_screen_canvas(arena, theme, &p, inner_r, ScreenChrome::Android);
    let side_buttons = build_android_buttons(arena, p.palette, s, p.is_landscape, w, h);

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
            extras: side_buttons,
            scale: s,
        },
    )
}

/// Builds a 3D Tablet Pro chassis with flat chamfered aluminum rails and magnetic stylus dock.
pub(crate) fn build_tablet(arena: &mut UiArena, theme: &EayTheme, p: BuildParams) -> NodeId {
    let s = p.scale;
    let (w, h) = if p.is_landscape {
        (516.0 * s, 360.0 * s)
    } else {
        (360.0 * s, 494.0 * s)
    };
    let outer_r = 24.0 * s;
    let frame_pad = 4.5 * s;
    let bezel_pad = 11.0 * s;
    let inner_r = (outer_r - frame_pad - bezel_pad).max(8.0 * s);

    let screen_box = build_screen_canvas(arena, theme, &p, inner_r, ScreenChrome::Tablet);
    let extras = build_tablet_hardware(arena, p.palette, s, w, h);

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
            extras,
            scale: s,
        },
    )
}

/// Builds a sculpted 3D Laptop (lid + camera notch + hinge cylinder + tapered keyboard deck).
pub(crate) fn build_laptop(arena: &mut UiArena, theme: &EayTheme, p: BuildParams) -> NodeId {
    let s = p.scale;
    let lid_w = 508.0 * s;
    let lid_h = 326.0 * s;
    let deck_w = lid_w + 68.0 * s;
    let outer_r = BorderRadius {
        top_left: 16.0 * s,
        top_right: 16.0 * s,
        bottom_right: 4.0 * s,
        bottom_left: 4.0 * s,
    };
    let frame_pad = 4.0 * s;
    let bezel_pad = 8.0 * s;
    let inner_r = 6.0 * s;
    let pal = p.palette;
    let pose = p.pose;

    let screen_box = build_screen_canvas(arena, theme, &p, inner_r, ScreenChrome::Laptop);

    // Extruded back slab for the display lid.
    let lid_back = div()
        .absolute()
        .inset(Some(0.0), None, None, Some(0.0))
        .w(lid_w)
        .h(lid_h)
        .rounded_corners(outer_r)
        .bg_linear_3(145.0, pal.side_wall_mid, pal.side_wall_deep, pal.bezel_black)
        .translate(pose.depth_x * 0.72, pose.depth_y * 0.32)
        .box_shadow(BoxShadow::new(
            pose.shadow_x * 0.7,
            pose.shadow_y * 0.5,
            24.0 * s,
            -4.0 * s,
            Rgba::rgba8(0, 0, 0, 115),
        ))
        .build(arena);

    let lid_bezel = div()
        .col()
        .w_full()
        .h_full()
        .p(bezel_pad)
        .bg(pal.bezel_black)
        .rounded_corners(BorderRadius {
            top_left: (16.0 * s - frame_pad).max(4.0),
            top_right: (16.0 * s - frame_pad).max(4.0),
            bottom_right: 2.0 * s,
            bottom_left: 2.0 * s,
        })
        .child(screen_box)
        .build(arena);

    let lid_front = div()
        .col()
        .w(lid_w)
        .h(lid_h)
        .p(frame_pad)
        .rounded_corners(outer_r)
        .bg_linear_3(135.0, pal.frame_light, pal.frame_mid, pal.frame_dark)
        .shadow_inset(1.0, 1.0, 2.0, 0.0, pal.rim_highlight)
        .shadow_inset(-1.0, -1.0, 2.0, 0.0, Rgba::rgba8(0, 0, 0, 120))
        .child(lid_bezel)
        .build(arena);

    let lid_stack = div()
        .col()
        .w(lid_w)
        .h(lid_h)
        .children([lid_back, lid_front])
        .build(arena);

    // Metallic recessed hinge cylinder connecting lid and deck.
    let hinge = div()
        .w(lid_w * 0.74)
        .h(7.0 * s)
        .bg_linear_3(180.0, rgb(14, 15, 18), rgb(54, 58, 66), pal.hinge_dark)
        .rounded_b(4.0 * s)
        .shadow_inset(0.0, 1.0, 2.0, 0.0, Rgba::rgba8(255, 255, 255, 50))
        .build(arena);

    // Sculpted 3D lower aluminum deck: angled keyboard surface + front metallic thickness lip.
    let deck = build_laptop_deck(arena, pal, pose, deck_w, s);

    let pad_x = 24.0 * s;
    let pad_y = 18.0 * s;
    div()
        .col()
        .items_center()
        .px(pad_x)
        .py(pad_y)
        .track_bounds(p.track)
        .rotate(pose.rotate_deg * 0.65)
        .scale(pose.lift_scale)
        .children([lid_stack, hinge, deck])
        .build(arena)
}

/// Builds the angled keyboard deck, trackpad recess, thumb-scoop lip, and floor shadow.
fn build_laptop_deck(
    arena: &mut UiArena,
    pal: FinishPalette,
    pose: Pose3d,
    deck_w: f32,
    s: f32,
) -> NodeId {
    // 3 rows of subtle recessed keycaps for authentic 3D perspective depth.
    let mut key_rows = Vec::with_capacity(3);
    for row in 0..3 {
        let count = if row == 2 { 11 } else { 13 };
        let mut keys = Vec::with_capacity(count);
        for col in 0..count {
            let grow = if row == 2 && col == 5 { 4.2 } else { 1.0 };
            keys.push(
                div()
                    .h(4.2 * s)
                    .grow(grow)
                    .bg(Rgba::rgba8(14, 16, 20, 210))
                    .rounded(1.5 * s)
                    .build(arena),
            );
        }
        key_rows.push(
            div()
                .row()
                .w_full()
                .gap(2.5 * s)
                .children(keys)
                .build(arena),
        );
    }

    let keyboard_well = div()
        .col()
        .w(deck_w * 0.72)
        .px(5.0 * s)
        .py(3.5 * s)
        .gap(2.5 * s)
        .bg(Rgba::rgba8(10, 11, 14, 95))
        .rounded(4.0 * s)
        .shadow_inset(0.0, 1.0, 2.0, 0.0, Rgba::rgba8(0, 0, 0, 110))
        .children(key_rows)
        .build(arena);

    let trackpad = div()
        .w(deck_w * 0.24)
        .h(7.0 * s)
        .rounded(3.0 * s)
        .bg(pal.deck_top.lerp(rgb(0, 0, 0), 0.12))
        .border(1.0, Rgba::rgba8(0, 0, 0, 48))
        .build(arena);

    let deck_surface = div()
        .col()
        .items_center()
        .w(deck_w - 8.0 * s)
        .pt(5.0 * s)
        .pb(4.0 * s)
        .gap(4.0 * s)
        .rounded_t(6.0 * s)
        .bg_linear_3(180.0, pal.frame_dark, pal.deck_top, pal.deck_front_light)
        .shadow_inset(0.0, 1.0, 1.5, 0.0, pal.rim_highlight)
        .children([keyboard_well, trackpad])
        .build(arena);

    // Thumb-scoop notch centered on the front aluminum thickness edge.
    let thumb_notch = div()
        .w(68.0 * s)
        .h(5.0 * s)
        .rounded_b(5.0 * s)
        .bg_linear(180.0, pal.frame_dark, pal.side_wall_deep)
        .shadow_inset(0.0, 1.0, 2.0, 0.0, Rgba::rgba8(0, 0, 0, 140))
        .build(arena);

    let front_lip = div()
        .col()
        .items_center()
        .w(deck_w)
        .h(13.0 * s)
        .rounded_corners(BorderRadius {
            top_left: 2.0 * s,
            top_right: 2.0 * s,
            bottom_right: 11.0 * s,
            bottom_left: 11.0 * s,
        })
        .bg_linear_3(
            90.0,
            pal.deck_front_dark,
            pal.deck_front_light,
            pal.deck_front_dark,
        )
        .shadow_inset(0.0, 1.0, 1.5, 0.0, pal.rim_highlight)
        .shadow_inset(0.0, -2.0, 3.0, 0.0, Rgba::rgba8(0, 0, 0, 130))
        .box_shadow(BoxShadow::new(
            pose.shadow_x * 0.45,
            10.0 * s + pose.depth_y * 0.4,
            26.0 * s,
            -2.0 * s,
            Rgba::rgba8(0, 0, 0, 155),
        ))
        .box_shadow(BoxShadow::new(
            0.0,
            3.0 * s,
            6.0 * s,
            0.0,
            Rgba::rgba8(0, 0, 0, 110),
        ))
        .child(thumb_notch)
        .build(arena);

    div()
        .col()
        .items_center()
        .w(deck_w)
        .children([deck_surface, front_lip])
        .build(arena)
}

struct SlabSpec {
    track: u64,
    w: f32,
    h: f32,
    outer_r: BorderRadius,
    frame_pad: f32,
    bezel_pad: f32,
    palette: FinishPalette,
    pose: Pose3d,
    screen_box: NodeId,
    extras: Vec<NodeId>,
    scale: f32,
}

/// Wraps a device front bezel in a 2-step 3D extruded metallic chassis + studio drop shadow.
fn wrap_3d_slab(arena: &mut UiArena, spec: SlabSpec) -> NodeId {
    let pal = spec.palette;
    let pose = spec.pose;
    let s = spec.scale;

    // Deepest back extrusion wall (gives tangible 3D metallic thickness around curved corners).
    let wall_deep = div()
        .absolute()
        .inset(Some(0.0), None, None, Some(0.0))
        .w(spec.w)
        .h(spec.h)
        .rounded_corners(spec.outer_r)
        .bg_linear_3(140.0, pal.side_wall_mid, pal.side_wall_deep, pal.bezel_black)
        .translate(pose.depth_x, pose.depth_y)
        .box_shadow(BoxShadow::new(
            pose.shadow_x,
            pose.shadow_y,
            32.0 * s,
            -4.0 * s,
            Rgba::rgba8(0, 0, 0, 155),
        ))
        .box_shadow(BoxShadow::new(
            pose.shadow_x * 0.35,
            pose.shadow_y * 0.35,
            10.0 * s,
            -1.0 * s,
            Rgba::rgba8(0, 0, 0, 110),
        ))
        .build(arena);

    // Mid-depth chamfer step so the 3D metallic side wall looks smoothly extruded.
    let wall_mid = div()
        .absolute()
        .inset(Some(0.0), None, None, Some(0.0))
        .w(spec.w)
        .h(spec.h)
        .rounded_corners(spec.outer_r)
        .bg_linear_3(135.0, pal.frame_mid, pal.side_wall_mid, pal.side_wall_deep)
        .translate(pose.depth_x * 0.5, pose.depth_y * 0.5)
        .build(arena);

    let bezel_r = BorderRadius {
        top_left: (spec.outer_r.top_left - spec.frame_pad).max(4.0),
        top_right: (spec.outer_r.top_right - spec.frame_pad).max(4.0),
        bottom_right: (spec.outer_r.bottom_right - spec.frame_pad).max(4.0),
        bottom_left: (spec.outer_r.bottom_left - spec.frame_pad).max(4.0),
    };
    let bezel = div()
        .col()
        .w_full()
        .h_full()
        .p(spec.bezel_pad)
        .bg(pal.bezel_black)
        .rounded_corners(bezel_r)
        .shadow_inset(0.0, 0.0, 2.0, 0.0, Rgba::rgba8(255, 255, 255, 26))
        .child(spec.screen_box)
        .build(arena);

    // Front brushed metallic frame with specular chamfer highlight.
    let front_shell = div()
        .col()
        .w(spec.w)
        .h(spec.h)
        .p(spec.frame_pad)
        .rounded_corners(spec.outer_r)
        .bg_linear_3(135.0, pal.frame_light, pal.frame_mid, pal.frame_dark)
        .shadow_inset(1.2, 1.2, 2.5, 0.0, pal.rim_highlight)
        .shadow_inset(-1.2, -1.2, 2.5, 0.0, Rgba::rgba8(0, 0, 0, 125))
        .child(bezel)
        .build(arena);

    let mut stack_children = Vec::with_capacity(3 + spec.extras.len());
    stack_children.push(wall_deep);
    stack_children.push(wall_mid);
    stack_children.extend(spec.extras);
    stack_children.push(front_shell);

    let body = div()
        .col()
        .w(spec.w)
        .h(spec.h)
        .children(stack_children)
        .build(arena);

    let pad_x = 22.0 * s;
    let pad_y = 20.0 * s;
    div()
        .col()
        .items_center()
        .px(pad_x)
        .py(pad_y)
        .track_bounds(spec.track)
        .rotate(pose.rotate_deg)
        .scale(pose.lift_scale)
        .child(body)
        .build(arena)
}
