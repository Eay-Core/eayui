//! Drawing of [`super::HardwareKnob`]: what is printed around it, its wall and its top.

use super::{
    BLACK, KnobKind, KnobScale, LIGHT, Material, ResolvedHardwareStyle, WHITE, Wall, disc,
};
use eayui_core::{
    BoxShadow, Canvas, CanvasPainter, EayTheme, Gradient, NodeId, Rgba, UiArena, div, text_medium,
};
use std::borrow::Cow;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// CSS angle of a gradient that runs away from [`LIGHT`].
const AWAY: f32 = 150.0;

/// One knob as it is seen this frame.
pub(super) struct Dial {
    pub kind: KnobKind,
    /// Middle of its foot, across and down.
    pub c: f32,
    pub r: f32,
    /// From the foot to the top.
    pub rise: (f32, f32),
    /// Where the pointer points.
    pub angle: f32,
    pub body: Material,
    pub metal: Material,
    pub glow: Rgba,
    pub dark: bool,
}

impl Dial {
    fn at_height(&self, t: f32) -> (f32, f32) {
        (self.c + self.rise.0 * t, self.c + self.rise.1 * t)
    }

    pub fn top(&self) -> (f32, f32) {
        self.at_height(1.0)
    }

    fn wall(&self, from: f32, to: f32, r: f32) -> Wall {
        Wall {
            foot: self.at_height(from),
            r,
            rise: (self.rise.0 * (to - from), self.rise.1 * (to - from)),
        }
    }

    /// Paints over everything so far.
    fn overlay(&self, arena: &mut UiArena, paint: impl FnOnce(&mut CanvasPainter)) -> NodeId {
        Canvas::new(self.c * 2.0, self.c * 2.0)
            .paint(paint)
            .style(|n| n.absolute().inset_all(0.0))
            .build(arena)
    }
}

/// What is printed around a knob.
pub(super) struct Print<'a> {
    pub scale: KnobScale,
    pub marks: &'a [Cow<'a, str>],
    pub steps: u32,
    pub first: f32,
    pub sweep: f32,
    pub endless: bool,
    pub ratio: f32,
}

/// The point `r` away from `c` in direction `a`.
fn polar(c: (f32, f32), r: f32, a: f32) -> (f32, f32) {
    (c.0 + r * a.cos(), c.1 + r * a.sin())
}

pub(super) fn paint_scale(
    arena: &mut UiArena,
    theme: &EayTheme,
    d: &Dial,
    s: &ResolvedHardwareStyle,
    p: Print<'_>,
) -> Vec<NodeId> {
    let (c, r) = ((d.c, d.c), d.r);
    let mut out = Vec::new();
    let gaps = match p.steps {
        1..=60 => p.steps as usize,
        _ => 30,
    };
    let count = if p.endless { gaps } else { gaps + 1 };
    let lit = p.ratio.clamp(0.0, 1.0);
    let ring = d.kind == KnobKind::Halo;
    if ring || p.scale != KnobScale::None {
        let canvas = Canvas::new(d.c * 2.0, d.c * 2.0).paint(|cv| {
            if ring {
                let (start, sweep) = (p.first, p.sweep);
                cv.arc(c, r * 1.2, r * 1.09, start, sweep, s.mark.with_alpha(0.22));
                if p.endless {
                    // Nothing to fill up to: a comet follows the pointer.
                    for i in 0..12 {
                        let a = d.angle - 0.9 + i as f32 * 0.075;
                        let fade = (i as f32 + 1.0) / 12.0;
                        cv.arc(
                            c,
                            r * 1.2,
                            r * 1.09,
                            a,
                            0.08,
                            s.glow.with_alpha(fade * fade),
                        );
                    }
                } else if lit > 0.002 {
                    cv.arc(
                        c,
                        r * 1.24,
                        r * 1.05,
                        start,
                        sweep * lit,
                        s.glow.with_alpha(0.2),
                    );
                    cv.arc(c, r * 1.2, r * 1.09, start, sweep * lit, s.glow);
                }
                return;
            }
            for i in 0..count {
                let t = i as f32 / gaps as f32;
                let a = p.first + t * p.sweep;
                let on = !p.endless && t <= lit + 0.5 / gaps as f32 && lit > 0.0;
                if p.scale == KnobScale::Lamps {
                    let size = (r * p.sweep / gaps as f32 * 0.36).clamp(1.2, r * 0.05);
                    let at = polar(c, r * 1.19, a);
                    if on {
                        cv.arc(at, size * 1.9, 0.0, 0.0, TAU, s.glow.with_alpha(0.18));
                    }
                    let color = if on { s.glow } else { s.mark.with_alpha(0.28) };
                    cv.arc(at, size, 0.0, 0.0, TAU, color);
                    continue;
                }
                let long = gaps <= 12 || i % 5 == 0;
                let color = s.mark.with_alpha(if long { 0.85 } else { 0.4 });
                let (from, to) = (r * 1.12, r * if long { 1.24 } else { 1.18 });
                let w = if long { 1.6 } else { 1.0 };
                cv.line(polar(c, from, a), polar(c, to, a), w, color);
            }
        });
        out.push(canvas.style(|n| n.absolute().inset_all(0.0)).build(arena));
    }
    let last = if p.endless {
        p.marks.len()
    } else {
        p.marks.len().saturating_sub(1)
    }
    .max(1);
    for (i, mark) in p.marks.iter().enumerate() {
        let t = i as f32 / last as f32;
        let a = p.first + t * p.sweep;
        let (x, y) = polar(c, r * 1.42, a);
        // A long word starts, not centres, next to its tick.
        let x = x + a.cos() * (mark.chars().count() as f32 * 3.4 - 4.0).max(0.0);
        let near = (lit - t).abs() < 0.5 / last as f32;
        let color = if near { s.text } else { s.mark };
        let word = text_medium(arena, &**mark, color, theme.type_scale.caption);
        let (w, h) = (r * 1.2, 16.0);
        out.push(
            div()
                .absolute()
                .inset(Some(y - h * 0.5), None, None, Some(x - w * 0.5))
                .w(w)
                .h(h)
                .row()
                .items_center()
                .justify_center()
                .child(word)
                .build(arena),
        );
    }
    out
}

pub(super) fn paint_wall(arena: &mut UiArena, d: &Dial, out: &mut Vec<NodeId>) {
    let ridges = match d.kind {
        KnobKind::Machined => 56,
        KnobKind::Jog => 84,
        KnobKind::Soft | KnobKind::Halo => {
            return d.wall(0.0, 1.0, d.r).smooth(arena, &d.body, out);
        }
        KnobKind::Skirted => return d.wall(0.0, 0.16, d.r).smooth(arena, &d.body, out),
        KnobKind::Pointer => return d.wall(0.0, 0.3, d.r * 0.98).smooth(arena, &d.metal, out),
    };
    let wall = d.wall(0.0, 1.0, d.r);
    out.push(d.overlay(arena, |cv| wall.ridged(cv, &d.body, ridges, d.angle)));
}

/// The edge that a top disc catches the light with, and the face inside it.
fn rim(arena: &mut UiArena, at: (f32, f32), r: f32, m: &Material, out: &mut Vec<NodeId>) {
    out.push(
        disc(at, r)
            .bg_gradient(Gradient::linear_3(
                AWAY,
                m.light.lerp(WHITE, 0.35),
                m.mid,
                m.deep,
            ))
            .build(arena),
    );
}

/// A face turned on a lathe: two pairs of bright rays that stay put while the knob turns.
fn brushed(arena: &mut UiArena, at: (f32, f32), r: f32, m: &Material, out: &mut Vec<NodeId>) {
    let (hi, lo) = (m.light.lerp(WHITE, 0.28), m.dark.lerp(m.mid, 0.45));
    // Two half discs, since a gradient holds five colours.
    let ray = [lo, hi, m.mid, lo, m.mid.lerp(hi, 0.5), lo, hi, lo];
    let n = 96;
    let canvas = Canvas::new(r * 2.0, r * 2.0).paint(|cv| {
        cv.arc((r, r), r, 0.0, 0.0, TAU, m.mid);
        for i in 0..n {
            let t = i as f32 / n as f32 * ray.len() as f32;
            let k = t as usize;
            let color = ray[k % ray.len()].lerp(ray[(k + 1) % ray.len()], t.fract());
            let a = i as f32 / n as f32 * TAU - 2.9;
            cv.arc((r, r), r, 0.0, a, TAU / n as f32 * 1.6, color);
        }
        for k in 1..7 {
            let ring = r * k as f32 / 7.0;
            cv.arc((r, r), ring, ring - 0.6, 0.0, TAU, BLACK.with_alpha(0.07));
        }
    });
    out.push(
        canvas
            .style(|n| {
                n.absolute()
                    .inset(Some(at.1 - r), None, None, Some(at.0 - r))
                    .rounded(r)
            })
            .build(arena),
    );
}

/// A lit line cut into a top face.
fn notch(cv: &mut CanvasPainter, at: (f32, f32), a: f32, span: (f32, f32), w: f32, color: Rgba) {
    let (from, to) = (polar(at, span.0, a), polar(at, span.1, a));
    let up = |p: (f32, f32)| (p.0 + LIGHT.0 * w * 0.28, p.1 + LIGHT.1 * w * 0.28);
    cv.line(up(from), up(to), w * 1.45, BLACK.with_alpha(0.55));
    cv.line(from, to, w, color);
}

/// A hollow: dark towards the light, bright away from it.
fn hollow(at: (f32, f32), r: f32, m: &Material) -> eayui_core::DivBuilder {
    disc(at, r)
        .bg_gradient(Gradient::linear(AWAY, m.dark, m.mid.lerp(m.light, 0.55)))
        .shadow_inset(r * 0.1, r * 0.16, r * 0.3, 0.0, BLACK.with_alpha(0.35))
}

pub(super) fn paint_top(arena: &mut UiArena, d: &Dial, out: &mut Vec<NodeId>) {
    let (r, at, m) = (d.r, d.top(), &d.body);
    match d.kind {
        KnobKind::Machined => {
            rim(arena, at, r, m, out);
            brushed(arena, at, r * 0.9, m, out);
            out.push(d.overlay(arena, |cv| {
                notch(cv, at, d.angle, (r * 0.44, r * 0.8), r * 0.07, d.glow);
            }));
        }
        KnobKind::Soft => {
            rim(arena, at, r, m, out);
            out.push(
                disc(at, r * 0.95)
                    .bg_gradient(Gradient::linear(AWAY, m.mid.lerp(m.light, 0.6), m.dark))
                    .build(arena),
            );
            out.push(
                disc(at, r * 0.8)
                    .bg_gradient(Gradient::linear(
                        AWAY,
                        m.mid.lerp(m.dark, 0.55),
                        m.mid.lerp(m.light, 0.35),
                    ))
                    .build(arena),
            );
            let dot = polar(at, r * 0.58, d.angle);
            out.push(
                disc(dot, r * 0.085)
                    .bg(d.glow)
                    .box_shadow(BoxShadow::new(
                        0.0,
                        0.0,
                        r * 0.2,
                        0.0,
                        d.glow.with_alpha(0.7),
                    ))
                    .build(arena),
            );
        }
        KnobKind::Skirted => {
            let skirt = d.at_height(0.16);
            rim(arena, skirt, r, m, out);
            out.push(
                disc(skirt, r * 0.96)
                    .bg_gradient(Gradient::linear(AWAY, m.mid.lerp(m.light, 0.35), m.dark))
                    .build(arena),
            );
            out.push(d.overlay(arena, |cv| {
                cv.line(
                    polar(skirt, r * 0.7, d.angle),
                    polar(skirt, r * 0.95, d.angle),
                    r * 0.06,
                    d.glow,
                );
                d.wall(0.16, 1.0, r * 0.62).ridged(cv, m, 22, d.angle);
            }));
            rim(arena, at, r * 0.62, m, out);
            brushed(arena, at, r * 0.53, &d.metal, out);
            out.push(d.overlay(arena, |cv| {
                notch(cv, at, d.angle, (r * 0.2, r * 0.48), r * 0.05, d.glow);
            }));
        }
        KnobKind::Pointer => {
            let base = d.at_height(0.3);
            rim(arena, base, r * 0.98, &d.metal, out);
            brushed(arena, base, r * 0.9, &d.metal, out);
            out.push(d.overlay(arena, |cv| paint_bar(cv, d)));
        }
        KnobKind::Halo => {
            rim(arena, at, r, m, out);
            let face = Rgba::rgba8(12, 13, 16, 255);
            out.push(
                disc(at, r * 0.92)
                    .bg_gradient(Gradient::radial_at(
                        [0.5, 1.05],
                        0.9,
                        face.lerp(d.glow, 0.26),
                        face,
                    ))
                    .shadow_inset(0.0, r * 0.05, r * 0.12, 0.0, BLACK.with_alpha(0.8))
                    .build(arena),
            );
            // The window reflected in the glass.
            out.push(
                disc((at.0 - r * 0.02, at.1 - r * 0.2), r * 0.68)
                    .bg_gradient(Gradient::linear(
                        165.0,
                        WHITE.with_alpha(0.16),
                        WHITE.with_alpha(0.0),
                    ))
                    .build(arena),
            );
            out.push(d.overlay(arena, |cv| {
                let (from, to) = (polar(at, r * 0.72, d.angle), polar(at, r * 0.84, d.angle));
                cv.line(from, to, r * 0.07, d.glow);
            }));
        }
        KnobKind::Jog => {
            rim(arena, at, r, m, out);
            brushed(arena, at, r * 0.94, m, out);
            let dip = polar(at, r * 0.56, d.angle);
            out.push(hollow(dip, r * 0.25, m).build(arena));
            out.push(
                disc(at, r * 0.1)
                    .bg_gradient(Gradient::linear(AWAY, m.light, m.dark))
                    .build(arena),
            );
        }
    }
}

/// The bar of [`KnobKind::Pointer`]: a round back that narrows to a tip, stacked up from the
/// base to its top.
fn paint_bar(cv: &mut CanvasPainter, d: &Dial) {
    let (r, m) = (d.r, &d.body);
    let (back, tip) = (r * 0.36, r * 0.94);
    let heel = r * 0.36;
    // Where the straight sides leave the round back.
    let side = (back / (tip + heel)).acos();
    let mut slab = |c: (f32, f32), shrink: f32, color: Rgba| {
        let (mid, q) = (polar(c, heel, d.angle + PI), back - shrink);
        cv.arc(mid, q, 0.0, 0.0, TAU, color);
        cv.triangle(
            polar(mid, q, d.angle + side),
            polar(mid, q, d.angle - side),
            polar(c, tip - shrink * 2.0, d.angle),
            color,
        );
    };
    let n = 16;
    for i in 0..n {
        let t = i as f32 / (n - 1) as f32;
        slab(d.at_height(0.3 + 0.7 * t), 0.0, m.deep.lerp(m.dark, t));
    }
    let top = d.top();
    slab(top, 0.0, m.light.lerp(WHITE, 0.2));
    slab(top, (r * 0.024).max(1.0), m.mid);
    // The ridge along its back splits it into a lit and a shaded half.
    let (mid, q) = (polar(top, heel, d.angle + PI), back * 0.94);
    for s in [-1.0_f32, 1.0] {
        let n = d.angle + s * FRAC_PI_2;
        let lit = n.cos() * LIGHT.0 + n.sin() * LIGHT.1;
        let color = if lit > 0.0 {
            WHITE.with_alpha(lit * 0.16)
        } else {
            BLACK.with_alpha(-lit * 0.24)
        };
        let end = polar(top, tip * 0.95, d.angle);
        cv.triangle(end, mid, polar(mid, q, d.angle + s * side), color);
        let from = if s > 0.0 {
            d.angle + side
        } else {
            d.angle + PI
        };
        cv.arc(mid, q, 0.0, from, PI - side, color);
    }
    let line = (
        polar(top, r * 0.1, d.angle),
        polar(top, tip * 0.82, d.angle),
    );
    cv.line(line.0, line.1, r * 0.06, d.glow);
}
