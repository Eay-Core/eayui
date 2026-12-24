//! Drawing of [`super::HardwareSwitch`].

use super::{BLACK, Material, SwitchKind, WHITE, Wall, disc, rgb, shadow};
use crate::glass_lens::is_dark;
use eayui_core::{
    BoxShadow, Canvas, CanvasPainter, DivBuilder, Gradient, NodeId, Rgba, UiArena, div,
};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, FRAC_PI_6, TAU};

/// CSS angle of a gradient that runs away from the light.
const AWAY: f32 = 150.0;
const INK: Material = Material {
    light: rgb(74, 76, 82),
    mid: rgb(38, 39, 43),
    dark: rgb(21, 22, 25),
    deep: rgb(9, 9, 11),
};

/// One switch as it is seen this frame.
pub(super) struct Body {
    pub kind: SwitchKind,
    pub w: f32,
    pub h: f32,
    /// The size everything else is a part of.
    pub s: f32,
    /// Where the top of something as high as the unit appears next to its foot.
    pub view: (f32, f32),
    /// `0.0` off, `1.0` on; passes both a little.
    pub on: f32,
    pub lit: f32,
    pub held: f32,
    pub plastic: Material,
    pub metal: Material,
    pub glow: Rgba,
    pub dark: bool,
}

/// A rectangle `[x, y, w, h]`.
fn rect([x, y, w, h]: [f32; 4], r: f32) -> DivBuilder {
    div()
        .absolute()
        .inset(Some(y), None, None, Some(x))
        .w(w)
        .h(h)
        .rounded(r)
}

fn grow([x, y, w, h]: [f32; 4], by: f32) -> [f32; 4] {
    [x - by, y - by, w + by * 2.0, h + by * 2.0]
}

pub(super) fn paint(arena: &mut UiArena, b: &Body) -> Vec<NodeId> {
    let mut out = Vec::new();
    match b.kind {
        SwitchKind::Rocker => rocker(arena, b, &mut out),
        SwitchKind::Wall => wall(arena, b, &mut out),
        SwitchKind::Lever => lever(arena, b, &mut out),
        SwitchKind::Push => push(arena, b, &mut out),
        SwitchKind::Slide => slide(arena, b, &mut out),
        SwitchKind::Breaker => breaker(arena, b, &mut out),
    }
    out
}

impl Body {
    fn canvas(&self, arena: &mut UiArena, f: impl FnOnce(&mut CanvasPainter)) -> NodeId {
        Canvas::new(self.w, self.h)
            .paint(f)
            .style(|d| d.absolute().inset_all(0.0))
            .build(arena)
    }

    /// A plate that lies on the panel: bright edge, face, shadow.
    fn plate(
        &self,
        arena: &mut UiArena,
        at: [f32; 4],
        r: f32,
        m: &Material,
        out: &mut Vec<NodeId>,
    ) {
        let s = self.s;
        let shade = if self.dark { 0.5 } else { 0.26 };
        out.push(
            rect(at, r)
                .bg_gradient(Gradient::linear_3(
                    AWAY,
                    m.light.lerp(WHITE, 0.3),
                    m.mid,
                    m.deep,
                ))
                .box_shadow(BoxShadow::new(
                    s * 0.02,
                    s * 0.06,
                    s * 0.24,
                    s * -0.04,
                    BLACK.with_alpha(shade * 1.3),
                ))
                .box_shadow(BoxShadow::new(
                    0.0,
                    s * 0.012,
                    s * 0.025,
                    0.0,
                    BLACK.with_alpha(shade),
                ))
                .build(arena),
        );
        let edge = (s * 0.014).max(1.0);
        out.push(
            rect(grow(at, -edge), r - edge)
                .bg_gradient(Gradient::linear(
                    AWAY,
                    m.mid.lerp(m.light, 0.4),
                    m.mid.lerp(m.dark, 0.4),
                ))
                .build(arena),
        );
    }

    /// A hole in a plate.
    fn well(&self, arena: &mut UiArena, at: [f32; 4], r: f32, out: &mut Vec<NodeId>) {
        let s = self.s;
        out.push(
            rect(at, r)
                .bg(INK.deep)
                .shadow_inset(0.0, s * 0.03, s * 0.06, 0.0, BLACK.with_alpha(0.9))
                .box_shadow(BoxShadow::new(0.0, 1.0, 0.0, 0.0, WHITE.with_alpha(0.16)))
                .build(arena),
        );
    }

    /// A paddle that rocks in `at`: the half pressed in lies in the hole, the other half
    /// stands out of it and shows its front.
    fn paddle(
        &self,
        arena: &mut UiArena,
        at: [f32; 4],
        r: f32,
        m: &Material,
        out: &mut Vec<NodeId>,
    ) {
        let [x, y, w, h] = at;
        let (on, off) = (self.on, 1.0 - self.on);
        // How far a raised edge appears above where it is.
        let lift = -self.view.1 * self.s * 0.2;
        let top = y - lift * off.max(-0.1) * 0.55;
        let bottom = y + h - lift * on.max(-0.1);
        let middle = y + h * 0.5 - lift * 0.22;
        // The front of the lower half, and below it the shadow it throws.
        if bottom < y + h {
            out.push(
                rect([x, bottom - r * 2.0, w, y + h - bottom + r * 2.0], r)
                    .bg_gradient(Gradient::linear_3(90.0, m.mid, m.dark, m.deep))
                    .build(arena),
            );
        }
        // A half that leans back gets more light than one that leans forward.
        let (upper, lower) = (0.52 + 0.36 * on, 0.72 - 0.34 * on);
        let shade = |t: f32| m.at(t);
        out.push(
            rect([x, top, w, bottom - top], r)
                .bg(shade(lower))
                .box_shadow(BoxShadow::new(
                    0.0,
                    self.s * 0.02,
                    self.s * 0.05,
                    0.0,
                    BLACK.with_alpha(0.5),
                ))
                .build(arena),
        );
        out.push(
            rect([x, top, w, middle - top], 0.0)
                .rounded_corners(eayui_core::BorderRadius::top(r))
                .bg_gradient(Gradient::linear(
                    180.0,
                    shade(upper - 0.06),
                    shade(upper + 0.08),
                ))
                .build(arena),
        );
        out.push(
            rect([x, middle, w, bottom - middle], 0.0)
                .rounded_corners(eayui_core::BorderRadius::bottom(r))
                .bg_gradient(Gradient::linear(
                    180.0,
                    shade(lower + 0.08),
                    shade(lower - 0.06),
                ))
                .build(arena),
        );
        // Light on the edges.
        let line = |arena: &mut UiArena, y: f32, a: f32| {
            rect([x + r, y, w - r * 2.0, 1.0], 0.0)
                .bg(WHITE.with_alpha(a.clamp(0.0, 1.0)))
                .build(arena)
        };
        out.push(line(arena, top + 0.5, 0.2 + 0.4 * off));
        out.push(line(arena, middle, 0.12));
        out.push(line(arena, bottom - 1.0, 0.1 + 0.3 * on));
    }
}

fn rocker(arena: &mut UiArena, b: &Body, out: &mut Vec<NodeId>) {
    let (s, w, h) = (b.s, b.w, b.h);
    let r = s * 0.1;
    let hole = [s * 0.075, s * 0.075, w - s * 0.15, h - s * 0.15];
    b.plate(arena, [0.0, 0.0, w, h], r, &INK, out);
    b.well(arena, hole, r * 0.55, out);
    let [x, y, pw, ph] = grow(hole, -s * 0.018);
    b.paddle(arena, [x, y, pw, ph], r * 0.42, &b.plastic, out);
    if b.lit > 0.01 {
        // The lamp shines through the paddle.
        out.push(
            rect([x, y, pw, ph - s * 0.1], r * 0.42)
                .bg_gradient(Gradient::radial_at(
                    [0.5, 0.26],
                    0.75,
                    b.glow.with_alpha(0.75 * b.lit),
                    b.glow.with_alpha(0.12 * b.lit),
                ))
                .build(arena),
        );
    }
    let ink = if !is_dark(b.plastic.mid) {
        BLACK.with_alpha(0.62)
    } else {
        WHITE.with_alpha(0.62)
    };
    let sink = -b.view.1 * s * 0.2;
    out.push(b.canvas(arena, |c| {
        let (cx, thick) = (w * 0.5, s * 0.034);
        let up = y + ph * 0.25 - sink * 0.35 * (1.0 - b.on);
        let down = y + ph * 0.73 - sink * 0.6 * b.on;
        let i = ink.lerp(WHITE, b.lit);
        if b.lit > 0.01 {
            let halo = b.glow.with_alpha(0.35 * b.lit);
            c.line((cx, up - s * 0.09), (cx, up + s * 0.09), thick * 2.6, halo);
        }
        c.line((cx, up - s * 0.08), (cx, up + s * 0.08), thick, i);
        c.arc((cx, down), s * 0.085, s * 0.085 - thick, 0.0, TAU, ink);
    }));
}

fn wall(arena: &mut UiArena, b: &Body, out: &mut Vec<NodeId>) {
    let (s, w, h) = (b.s, b.w, b.h);
    let hole = [w * 0.5 - s * 0.2, h * 0.5 - s * 0.36, s * 0.4, s * 0.72];
    b.plate(arena, [0.0, 0.0, w, h], s * 0.07, &b.plastic, out);
    b.well(arena, hole, s * 0.035, out);
    b.paddle(arena, grow(hole, -s * 0.012), s * 0.025, &b.plastic, out);
    for (y, turn) in [(h * 0.09, 0.5_f32), (h * 0.91, 2.0)] {
        let r = s * 0.034;
        out.push(
            disc((w * 0.5, y), r)
                .bg_gradient(Gradient::linear(AWAY, b.metal.light, b.metal.dark))
                .box_shadow(BoxShadow::new(0.0, 0.5, 1.5, 0.0, BLACK.with_alpha(0.5)))
                .build(arena),
        );
        out.push(b.canvas(arena, |c| {
            let (dx, dy) = (turn.cos() * r * 0.8, turn.sin() * r * 0.8);
            let m = (w * 0.5, y);
            let ends = ((m.0 - dx, m.1 - dy), (m.0 + dx, m.1 + dy));
            c.line(ends.0, ends.1, r * 0.34, BLACK.with_alpha(0.6));
        }));
    }
    // A small lamp in the paddle, as in a switch you look for in the dark.
    let lamp = [w * 0.5 - s * 0.05, hole[1] + s * 0.1, s * 0.1, s * 0.02];
    out.push(
        rect(lamp, s * 0.01)
            .bg(b.plastic.deep.lerp(b.glow, 0.15 + 0.85 * b.lit))
            .box_shadow(BoxShadow::new(
                0.0,
                0.0,
                s * 0.08,
                s * 0.01,
                b.glow.with_alpha(0.75 * b.lit),
            ))
            .build(arena),
    );
}

fn lever(arena: &mut UiArena, b: &Body, out: &mut Vec<NodeId>) {
    let (s, w, h) = (b.s, b.w, b.h);
    let m = &b.metal;
    let c = (w * 0.5, h * 0.55);
    // Washer, nut, collar.
    let alpha = if b.dark { 0.85 } else { 0.45 };
    out.push(shadow((c.0 + s * 0.04, c.1 + s * 0.08), s * 0.5, alpha).build(arena));
    out.push(
        disc(c, s * 0.36)
            .bg_gradient(Gradient::linear_3(AWAY, m.light, m.mid, m.dark))
            .build(arena),
    );
    out.push(
        disc(c, s * 0.34)
            .bg_gradient(Gradient::linear(AWAY, m.mid, m.mid.lerp(m.light, 0.5)))
            .build(arena),
    );
    let at = |z: f32| (c.0 + b.view.0 * s * z, c.1 + b.view.1 * s * z);
    let nut = s * 0.27;
    let corner = |p: (f32, f32), k: usize| {
        let a = FRAC_PI_6 * 0.6 + k as f32 * FRAC_PI_3;
        (p.0 + nut * a.cos(), p.1 + nut * a.sin())
    };
    // The lever leans up when on, down when off.
    let lean = (b.on * 2.0 - 1.0) * 0.8;
    let long = s * 0.6;
    let foot = at(0.12);
    let tip_z = 0.12 + 0.44 * lean.cos();
    let tip = (at(tip_z).0, at(tip_z).1 - long * lean.sin());
    out.push(b.canvas(arena, |cv| {
        let (low, high) = (at(0.0), at(0.09));
        for k in 0..6 {
            let quad = [
                corner(low, k),
                corner(low, k + 1),
                corner(high, k + 1),
                corner(high, k),
            ];
            let a = FRAC_PI_6 * 0.6 + (k as f32 + 0.5) * FRAC_PI_3;
            let lit = 0.3 + 0.55 * (a - 2.4).cos().max(0.0);
            cv.triangle(quad[0], quad[1], quad[2], m.at(lit));
            cv.triangle(quad[0], quad[2], quad[3], m.at(lit));
        }
        for k in 0..6 {
            cv.triangle(
                high,
                corner(high, k),
                corner(high, k + 1),
                m.mid.lerp(m.light, 0.45),
            );
        }
        for k in 0..6 {
            cv.line(
                corner(high, k),
                corner(high, k + 1),
                1.0,
                m.light.lerp(WHITE, 0.3),
            );
        }
        cv.arc(high, s * 0.17, 0.0, 0.0, TAU, m.dark);
        cv.arc(high, s * 0.155, 0.0, 0.0, TAU, INK.deep);
    }));
    // The shadow of the lever on the plate.
    out.push(shadow((tip.0 + s * 0.1, tip.1 + s * 0.2), s * 0.22, 0.45).build(arena));
    out.push(b.canvas(arena, |cv| {
        // A stick of discs, thicker towards the tip: dark side, body, line of light.
        let n = 30;
        for (width, shift, color) in [
            (1.0, 0.0, m.deep),
            (0.86, -0.1, m.dark),
            (0.66, -0.2, m.mid),
            (0.4, -0.3, m.light),
            (0.14, -0.38, WHITE),
        ] {
            for i in 0..=n {
                let t = i as f32 / n as f32;
                let r = s * (0.062 + 0.05 * t);
                let p = (
                    foot.0 + (tip.0 - foot.0) * t + shift * r,
                    foot.1 + (tip.1 - foot.1) * t,
                );
                cv.arc(p, r * width, 0.0, 0.0, TAU, color);
            }
        }
    }));
    let r = s * 0.118;
    out.push(
        disc(tip, r)
            .bg_gradient(Gradient::radial_at(
                [0.36, 0.3],
                0.75,
                m.light.lerp(WHITE, 0.6),
                m.dark,
            ))
            .build(arena),
    );
    // The lamp above the nut.
    let lamp = (c.0 + s * 0.32, c.1 - s * 0.4);
    out.push(
        disc(lamp, s * 0.05)
            .bg_gradient(Gradient::radial_at(
                [0.4, 0.35],
                0.7,
                INK.light.lerp(b.glow.lerp(WHITE, 0.55), b.lit),
                INK.dark.lerp(b.glow, b.lit),
            ))
            .border(1.0, m.dark)
            .box_shadow(BoxShadow::new(
                0.0,
                0.0,
                s * 0.16,
                s * 0.02,
                b.glow.with_alpha(0.7 * b.lit),
            ))
            .build(arena),
    );
}

fn push(arena: &mut UiArena, b: &Body, out: &mut Vec<NodeId>) {
    let (s, m) = (b.s, &b.metal);
    let c = (b.w * 0.5, b.h * 0.54);
    let alpha = if b.dark { 0.85 } else { 0.45 };
    out.push(shadow((c.0 + s * 0.04, c.1 + s * 0.09), s * 0.58, alpha).build(arena));
    out.push(
        disc(c, s * 0.44)
            .bg_gradient(Gradient::linear_3(
                AWAY,
                m.light.lerp(WHITE, 0.35),
                m.mid,
                m.deep,
            ))
            .build(arena),
    );
    out.push(
        disc(c, s * 0.42)
            .bg_gradient(Gradient::linear(AWAY, m.dark, m.mid.lerp(m.light, 0.5)))
            .build(arena),
    );
    out.push(disc(c, s * 0.38).bg(INK.deep).build(arena));
    out.push(
        disc(c, s * 0.365)
            .bg(INK.dark.lerp(b.glow, b.lit))
            .box_shadow(BoxShadow::new(
                0.0,
                0.0,
                s * 0.16,
                s * 0.015,
                b.glow.with_alpha(0.6 * b.lit),
            ))
            .build(arena),
    );
    // Held it goes in deeper than it stays.
    let high = s * (0.2 - 0.1 * b.on - 0.05 * b.held).max(0.02);
    let r = s * 0.32;
    let rise = (b.view.0 * high, b.view.1 * high);
    let wall = Wall { foot: c, r, rise };
    wall.smooth(arena, &b.plastic, out);
    let (top, p) = ((c.0 + rise.0, c.1 + rise.1), &b.plastic);
    out.push(
        disc(top, r)
            .bg_gradient(Gradient::linear_3(
                AWAY,
                p.light.lerp(WHITE, 0.3),
                p.mid,
                p.dark,
            ))
            .build(arena),
    );
    out.push(
        disc(top, r * 0.93)
            .bg_gradient(Gradient::linear(
                AWAY,
                p.mid.lerp(p.dark, 0.4),
                p.mid.lerp(p.light, 0.35),
            ))
            .build(arena),
    );
    let ink = if !is_dark(p.mid) { BLACK } else { WHITE };
    let ink = ink.with_alpha(0.5).lerp(b.glow, b.lit);
    out.push(b.canvas(arena, |cv| {
        let (ring, thick) = (r * 0.36, r * 0.095);
        let gap = 0.62;
        cv.arc(
            top,
            ring,
            ring - thick,
            -FRAC_PI_2 + gap,
            TAU - gap * 2.0,
            ink,
        );
        cv.line(
            (top.0, top.1 - ring * 1.18),
            (top.0, top.1 - ring * 0.1),
            thick,
            ink,
        );
    }));
}

/// A block that stands out of its slot by `z`, with ribs for the finger.
fn block(
    arena: &mut UiArena,
    b: &Body,
    at: [f32; 4],
    z: f32,
    upright: bool,
    out: &mut Vec<NodeId>,
) {
    let (s, p) = (b.s, &b.plastic);
    let [x, y, w, h] = at;
    let r = s * 0.045;
    let (dx, dy) = (b.view.0 * z, b.view.1 * z);
    let layers = (dx.hypot(dy) / 1.5).ceil().clamp(1.0, 16.0) as usize;
    for i in 0..layers {
        let t = i as f32 / layers as f32;
        let mut side = rect([x + dx * t, y + dy * t, w, h], r).bg(p.deep.lerp(p.dark, t));
        if i == 0 {
            side = side.box_shadow(BoxShadow::new(
                s * 0.02,
                s * 0.05,
                s * 0.08,
                0.0,
                BLACK.with_alpha(0.65),
            ));
        }
        out.push(side.build(arena));
    }
    let top = [x + dx, y + dy, w, h];
    out.push(
        rect(top, r)
            .bg_gradient(Gradient::linear_3(
                AWAY,
                p.light.lerp(WHITE, 0.3),
                p.mid,
                p.dark,
            ))
            .build(arena),
    );
    out.push(
        rect(grow(top, -1.0), r - 1.0)
            .bg_gradient(Gradient::linear(AWAY, p.mid.lerp(p.light, 0.35), p.mid))
            .build(arena),
    );
    let n = 5;
    let (dark, light) = (BLACK.with_alpha(0.42), WHITE.with_alpha(0.28));
    let thick = (s * 0.014).max(1.0);
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32 * 0.6 + 0.2;
        for (shift, color) in [(0.0, dark), (thick, light)] {
            let rib = if upright {
                [top[0] + w * 0.16, top[1] + h * t + shift, w * 0.68, thick]
            } else {
                [top[0] + w * t + shift, top[1] + h * 0.18, thick, h * 0.64]
            };
            out.push(rect(rib, 0.0).bg(color).build(arena));
        }
    }
}

fn slide(arena: &mut UiArena, b: &Body, out: &mut Vec<NodeId>) {
    let (s, w, h) = (b.s, b.w, b.h);
    b.plate(arena, [0.0, 0.0, w, h], s * 0.1, &b.metal, out);
    let hole = [s * 0.12, s * 0.12, w - s * 0.24, h - s * 0.24];
    b.well(arena, hole, s * 0.05, out);
    // The floor of the slot shows its colour where the block has left.
    out.push(
        rect(grow(hole, -s * 0.02), s * 0.035)
            .bg_gradient(Gradient::linear(
                90.0,
                b.glow.with_alpha(b.lit),
                b.glow.with_alpha(b.lit * 0.55),
            ))
            .shadow_inset(0.0, s * 0.03, s * 0.05, 0.0, BLACK.with_alpha(0.55))
            .build(arena),
    );
    let wide = s * 0.42;
    let x = hole[0] + (hole[2] - wide) * b.on;
    let z = s * (0.13 - 0.02 * b.held);
    block(arena, b, [x, hole[1], wide, hole[3]], z, false, out);
}

fn breaker(arena: &mut UiArena, b: &Body, out: &mut Vec<NodeId>) {
    let (s, w, h) = (b.s, b.w, b.h);
    b.plate(arena, [0.0, 0.0, w, h], s * 0.05, &INK, out);
    let hole = [w * 0.5 - s * 0.15, h * 0.32, s * 0.3, h * 0.6];
    b.well(arena, hole, s * 0.03, out);
    // The flag behind the window: green once the handle is up.
    let window = [w * 0.5 - s * 0.15, h * 0.09, s * 0.3, s * 0.14];
    let red = rgb(214, 58, 48);
    let flag = red.lerp(rgb(52, 190, 104), b.on.clamp(0.0, 1.0));
    out.push(
        rect(window, s * 0.02)
            .bg(flag)
            .shadow_inset(0.0, s * 0.02, s * 0.04, 0.0, BLACK.with_alpha(0.6))
            .box_shadow(BoxShadow::new(
                0.0,
                0.0,
                s * 0.1,
                0.0,
                flag.with_alpha(0.55 * b.lit),
            ))
            .build(arena),
    );
    let tall = s * 0.34;
    let y = hole[1] + (hole[3] - tall) * (1.0 - b.on);
    let z = s * (0.2 - 0.03 * b.held);
    block(arena, b, [hole[0], y, hole[2], tall], z, true, out);
}
