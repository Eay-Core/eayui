//! Drawing of [`super::VinylRecord`]: the discs, the sleeve and the deck.

use super::vinyl::VinylKind;
use super::{BLACK, Material, WHITE, disc, shadow};
use crate::device_mockup::rgb;
use eayui_core::{BoxShadow, Canvas, Gradient, NodeId, Rgba, UiArena, div};
use std::f32::consts::TAU;

/// Everything the drawing depends on.
pub(super) struct Look {
    /// Diameter of the record.
    pub(super) s: f32,
    pub(super) kind: VinylKind,
    pub(super) record: Rgba,
    pub(super) label: Rgba,
    /// Degrees it has turned.
    pub(super) angle: f32,
    pub(super) dark: bool,
}

fn glow(alpha: f32) -> Rgba {
    WHITE.with_alpha(alpha)
}

fn shade(alpha: f32) -> Rgba {
    BLACK.with_alpha(alpha)
}

/// Scattered but always the same: number `k` of row `row`, between 0 and 1.
fn scatter(k: usize, row: u32) -> f32 {
    let mut x = (k as u32 + 1).wrapping_mul(0x9E37_79B9) ^ row.wrapping_mul(0x85EB_CA6B);
    x = (x ^ (x >> 15)).wrapping_mul(0x2C1B_3C6D);
    x = (x ^ (x >> 12)).wrapping_mul(0x297A_2D39);
    ((x ^ (x >> 15)) >> 8) as f32 / (1 << 24) as f32
}

impl Look {
    fn mid(&self) -> (f32, f32) {
        (self.s * 0.5, self.s * 0.5)
    }

    /// The record from its shadow to the pin in its middle.
    pub(super) fn record(&self, arena: &mut UiArena, cover: Option<NodeId>) -> Vec<NodeId> {
        let (s, mid) = (self.s, self.mid());
        let mut out = Vec::with_capacity(80);
        let dim = if self.dark { 0.7 } else { 0.34 };
        out.push(shadow((mid.0, mid.1 + s * 0.035), s * 0.56, dim).build(arena));
        if self.kind == VinylKind::CompactDisc {
            self.compact_disc(arena, cover, &mut out);
        } else {
            self.vinyl(arena, cover, &mut out);
        }
        let pin = Gradient::linear(150.0, WHITE, rgb(110, 112, 118));
        out.push(
            disc(mid, s * 0.013)
                .bg_gradient(pin)
                .box_shadow(BoxShadow::new(0.0, 0.5, 1.5, 0.0, shade(0.6)))
                .build(arena),
        );
        out
    }

    fn vinyl(&self, arena: &mut UiArena, mut cover: Option<NodeId>, out: &mut Vec<NodeId>) {
        let (s, mid, color) = (self.s, self.mid(), self.record);
        let clear = if self.kind == VinylKind::Clear {
            0.4
        } else {
            1.0
        };
        // The bead around the edge catches the light from above.
        let rim = Gradient::linear_3(
            160.0,
            color.lerp(WHITE, 0.42).with_alpha(clear),
            color.with_alpha(clear),
            color.lerp(BLACK, 0.55).with_alpha(clear),
        );
        out.push(disc(mid, s * 0.5).bg_gradient(rim).build(arena));
        out.push(
            disc(mid, s * 0.4935)
                .bg(color.lerp(BLACK, 0.12).with_alpha(clear))
                .build(arena),
        );
        match self.kind {
            VinylKind::Picture => {
                if let Some(picture) = cover.take() {
                    out.push(self.turning(arena, s * 0.488, None, vec![picture]));
                }
            }
            VinylKind::Splatter => out.push(self.splashes(arena)),
            _ => {}
        }
        self.grooves(arena, out);
        let light = match self.kind {
            VinylKind::Picture => 0.75,
            VinylKind::Clear => 1.5,
            _ => 1.0,
        };
        self.shine(arena, light, out);
        if self.kind == VinylKind::Picture {
            out.push(
                disc(mid, s * 0.03)
                    .border(1.0, shade(0.35))
                    .bg(glow(0.12))
                    .build(arena),
            );
        } else {
            self.paper(arena, cover, out);
        }
    }

    /// Fine rings from the first groove to the last, with a gap after each song.
    fn grooves(&self, arena: &mut UiArena, out: &mut Vec<NodeId>) {
        let (s, mid) = (self.s, self.mid());
        let lum = self.record.r * 0.3 + self.record.g * 0.59 + self.record.b * 0.11;
        let soft = if self.kind == VinylKind::Picture || lum > 0.5 {
            0.45
        } else {
            1.0
        };
        let count = ((s * 0.255 / 2.2) as usize).clamp(12, 56);
        let song = count / 4;
        for k in 0..count {
            let r = s * (0.474 - 0.255 * k as f32 / count as f32);
            let gap = k % song == song - 1;
            let (wide, ink) = if gap {
                (1.4, glow(0.16 * soft))
            } else {
                // Loud and quiet parts are cut differently deep.
                (0.8, shade((0.24 + 0.34 * scatter(k, 1)) * soft))
            };
            out.push(disc(mid, r).border(wide, ink).build(arena));
            if !gap && k % 2 == 0 {
                let hair = glow((0.03 + 0.05 * scatter(k, 2)) * soft);
                out.push(disc(mid, r - 0.9).border(0.6, hair).build(arena));
            }
        }
    }

    /// Light on the grooves. They look the same all around, so it stays where it is and only
    /// sways a little, as if the record were not quite flat.
    fn shine(&self, arena: &mut UiArena, light: f32, out: &mut Vec<NodeId>) {
        let (s, mid) = (self.s, self.mid());
        let sway = self.angle.to_radians().sin() * 3.0;
        let dim = if self.kind == VinylKind::Classic {
            0.4
        } else {
            0.16
        };
        let (a, b) = (glow(0.13 * light), glow(0.1 * light));
        let (none, dim) = (glow(0.0), shade(dim));
        // The light falls on both sides of the middle, the dark lies across it.
        for stops in [
            [none, a, none, b, none],
            [dim, shade(0.0), dim, shade(0.0), dim],
        ] {
            out.push(
                disc(mid, s * 0.484)
                    .bg_gradient(Gradient::conic_stops(-120.0 + sway, &stops))
                    .build(arena),
            );
        }
        // Glints, brightest in their middle: thin wedges on top of each other.
        let glints = Canvas::new(s, s).paint(|c| {
            for (at, wide, alpha) in [
                (-120.0_f32, 0.36, 0.024),
                (60.0, 0.36, 0.018),
                (-84.0, 0.1, 0.012),
                (96.0, 0.1, 0.01),
            ] {
                let at = (at + sway).to_radians();
                for k in 1..=9 {
                    let half = wide * (k as f32 / 9.0).powf(1.6);
                    let ink = glow(alpha * light);
                    c.arc(mid, s * 0.482, s * 0.17, at - half, half * 2.0, ink);
                }
            }
        });
        out.push(glints.style(|d| d.absolute().inset_all(0.0)).build(arena));
    }

    /// The paper label, with the cover on it or something else that shows that it turns.
    fn paper(&self, arena: &mut UiArena, cover: Option<NodeId>, out: &mut Vec<NodeId>) {
        let (s, mid, color) = (self.s, self.mid(), self.label);
        let r = s * 0.18;
        // Smooth vinyl between the last groove and the paper.
        out.push(
            disc(mid, s * 0.212)
                .bg(self.record.lerp(BLACK, 0.25).with_alpha(0.55))
                .border(1.0, glow(0.09))
                .build(arena),
        );
        let on_it = cover.unwrap_or_else(|| {
            let lum = color.r * 0.3 + color.g * 0.59 + color.b * 0.11;
            let ink = if lum > 0.55 { shade(0.6) } else { glow(0.85) };
            let drawn = Canvas::new(r * 2.0, r * 2.0).paint(|c| {
                c.arc((r, r), r * 0.9, r * 0.875, 0.0, TAU, ink.with_alpha(0.4));
                c.arc((r, r), r * 0.72, r * 0.6, -2.5, 1.9, ink);
                c.arc((r, r), r * 0.52, r * 0.47, -2.5, 1.2, ink.with_alpha(0.5));
                for (y, half, a) in [(0.42, 0.42, 1.0), (0.56, 0.3, 0.55), (0.68, 0.18, 0.55)] {
                    let y = r * (1.0 + y);
                    let ends = ((r - r * half, y), (r + r * half, y));
                    c.line(ends.0, ends.1, r * 0.05, ink.with_alpha(ink.a * a));
                }
            });
            drawn.build(arena)
        });
        out.push(self.turning(arena, r, Some(color), vec![on_it]));
        // Paper is a little brighter on the side of the light, and pressed in at its edge.
        out.push(
            disc(mid, r)
                .bg_gradient(Gradient::linear(160.0, glow(0.16), shade(0.16)))
                .border(1.0, shade(0.4))
                .build(arena),
        );
        out.push(disc(mid, s * 0.036).border(1.0, shade(0.28)).build(arena));
    }

    /// A circle that turns with the record and cuts off what is on it.
    fn turning(
        &self,
        arena: &mut UiArena,
        r: f32,
        color: Option<Rgba>,
        kids: Vec<NodeId>,
    ) -> NodeId {
        let circle = disc(self.mid(), r);
        let circle = match color {
            Some(c) => circle.bg(c),
            None => circle,
        };
        circle
            .row()
            .items_center()
            .justify_center()
            .clip()
            .rotate(self.angle)
            .children(kids)
            .build(arena)
    }

    /// Paint that was thrown at the record from the middle.
    fn splashes(&self, arena: &mut UiArena) -> NodeId {
        let (s, mid, ink) = (self.s, self.mid(), self.label);
        let canvas = Canvas::new(s, s).paint(|c| {
            for k in 0..110 {
                let a = scatter(k, 3) * TAU;
                let from = s * (0.18 + 0.28 * scatter(k, 4));
                // Few large drops, many small ones.
                let r = s * (0.0025 + 0.013 * scatter(k, 5).powi(4));
                let long = (s * 0.2 * scatter(k, 6).powi(3)).min(s * 0.475 - from);
                let at = |d: f32, aside: f32| {
                    let (x, y) = (a.cos(), a.sin());
                    (mid.0 + x * d - y * aside, mid.1 + y * d + x * aside)
                };
                let ink = ink.with_alpha(0.8 + 0.2 * scatter(k, 7));
                let far = from + long.max(0.0);
                c.arc(at(far, 0.0), r, 0.0, 0.0, TAU, ink);
                if long > r * 2.0 {
                    // The trail gets thin towards where it came from.
                    c.triangle(at(from, 0.0), at(far, r * 0.9), at(far, r * -0.9), ink);
                }
            }
        });
        canvas
            .style(|d| d.absolute().inset_all(0.0).rotate(self.angle))
            .build(arena)
    }

    fn compact_disc(&self, arena: &mut UiArena, cover: Option<NodeId>, out: &mut Vec<NodeId>) {
        let (s, mid) = (self.s, self.mid());
        let silver = Gradient::linear_3(150.0, WHITE, rgb(188, 192, 200), rgb(128, 132, 142));
        out.push(disc(mid, s * 0.5).bg_gradient(silver).build(arena));
        out.push(disc(mid, s * 0.492).bg(rgb(206, 210, 217)).build(arena));
        let printed = cover.is_some();
        if let Some(picture) = cover {
            out.push(self.turning(arena, s * 0.485, None, vec![picture]));
        }
        // Colours of the rainbow in two fans. They swing with the disc.
        let much = if printed { 0.4 } else { 1.0 };
        let sway = self.angle.to_radians().sin() * 14.0;
        let fan = |at: f32, colors: [Rgba; 3]| {
            let [a, b, c] = colors.map(|c| c.with_alpha(0.62 * much));
            let ends = (a.with_alpha(0.0), c.with_alpha(0.0));
            Gradient::conic_stops(at + sway, &[ends.0, a, b, c, ends.1])
        };
        for (at, colors) in [
            (
                -75.0,
                [rgb(255, 92, 138), rgb(255, 214, 92), rgb(92, 226, 170)],
            ),
            (
                105.0,
                [rgb(84, 196, 255), rgb(142, 112, 255), rgb(255, 122, 206)],
            ),
        ] {
            out.push(
                disc(mid, s * 0.485)
                    .bg_gradient(fan(at, colors))
                    .build(arena),
            );
        }
        self.shine(arena, 1.6 * much.max(0.6), out);
        for (r, ink) in [(0.476, 0.2), (0.21, 0.24), (0.196, 0.12)] {
            out.push(disc(mid, s * r).border(1.0, shade(ink)).build(arena));
        }
        // Plain plastic around the hole, and the hub that holds the disc.
        let plastic = Gradient::linear(150.0, rgb(238, 240, 244), rgb(176, 180, 188));
        out.push(
            disc(mid, s * 0.17)
                .bg_gradient(plastic)
                .border(1.0, shade(0.22))
                .build(arena),
        );
        out.push(disc(mid, s * 0.12).border(1.0, shade(0.12)).build(arena));
        out.push(
            disc(mid, s * 0.066)
                .bg(rgb(38, 40, 45))
                .border(1.0, shade(0.5))
                .build(arena),
        );
        let hub = Canvas::new(s, s).paint(|c| {
            for k in 0..3 {
                let a = self.angle.to_radians() + k as f32 * TAU / 3.0;
                let at = |d: f32| (mid.0 + a.cos() * s * d, mid.1 + a.sin() * s * d);
                c.line(at(0.03), at(0.056), s * 0.014, glow(0.5));
            }
        });
        out.push(hub.style(|d| d.absolute().inset_all(0.0)).build(arena));
    }

    /// The cardboard the record slides out of, with `front` printed on it.
    pub(super) fn sleeve(&self, arena: &mut UiArena, front: NodeId) -> NodeId {
        let (side, r) = (self.s * 1.04, self.s * 0.018);
        let light = div()
            .absolute()
            .inset_all(0.0)
            .rounded(r)
            .bg_gradient(Gradient::linear_3(105.0, glow(0.16), glow(0.0), shade(0.2)))
            .border(1.0, glow(0.14))
            .build(arena);
        let print = div()
            .absolute()
            .inset_all(0.0)
            .rounded(r)
            .clip()
            .child(front)
            .build(arena);
        // The opening the record comes out of.
        let edge = div()
            .absolute()
            .inset(Some(0.0), Some(0.0), Some(0.0), None)
            .w(self.s * 0.012)
            .bg_gradient(Gradient::linear(90.0, glow(0.0), glow(0.3)))
            .build(arena);
        div()
            .absolute()
            .inset(Some(0.0), None, None, Some(0.0))
            .w(side)
            .h(side)
            .rounded(r)
            .bg(self.label)
            .box_shadow(BoxShadow::new(
                self.s * 0.012,
                self.s * 0.02,
                self.s * 0.07,
                0.0,
                shade(if self.dark { 0.7 } else { 0.36 }),
            ))
            .children([print, light, edge])
            .build(arena)
    }

    /// The record player, `(w, h)` large, with the record at `(x, y)`.
    pub(super) fn deck(
        &self,
        arena: &mut UiArena,
        (w, h): (f32, f32),
        (x, y): (f32, f32),
        paint: Rgba,
        playing: bool,
    ) -> NodeId {
        let s = self.s;
        let m = Material::painted(paint);
        let mid = (x + s * 0.5, y + s * 0.5);
        let side = |r: f32| div().absolute().rounded(r);
        let body = side(s * 0.055)
            .inset_all(0.0)
            .bg_gradient(Gradient::linear_3(
                165.0,
                m.light.lerp(WHITE, 0.25),
                m.mid,
                m.dark,
            ))
            .box_shadow(BoxShadow::new(
                0.0,
                s * 0.04,
                s * 0.11,
                -s * 0.01,
                shade(if self.dark { 0.75 } else { 0.32 }),
            ))
            .build(arena);
        let top = side(s * 0.047)
            .inset_all(s * 0.009)
            .bg_gradient(Gradient::linear(
                165.0,
                m.mid.lerp(WHITE, 0.07),
                m.mid.lerp(BLACK, 0.07),
            ))
            .build(arena);
        let metal = Gradient::linear_3(150.0, WHITE, rgb(150, 153, 160), rgb(82, 84, 91));
        let platter = disc(mid, s * 0.53)
            .bg_gradient(metal)
            .box_shadow(BoxShadow::new(0.0, s * 0.012, s * 0.035, 0.0, shade(0.5)))
            .build(arena);
        let lamp = rgb(255, 92, 58);
        // Dots around the platter turn with it. The lamp is in the corner under the arm.
        let marks = Canvas::new(w, h).paint(|c| {
            for k in 0..72 {
                let a = self.angle.to_radians() + k as f32 / 72.0 * TAU;
                let at = (mid.0 + a.cos() * s * 0.515, mid.1 + a.sin() * s * 0.515);
                c.arc(at, s * 0.0065, 0.0, 0.0, TAU, shade(0.62));
            }
            let at = (w - s * 0.09, h - s * 0.09);
            c.arc(at, s * 0.026, 0.0, 0.0, TAU, m.deep);
            if playing {
                c.arc(at, s * 0.036, 0.0, 0.0, TAU, lamp.with_alpha(0.25));
            }
            let lit = if playing { lamp } else { m.dark };
            c.arc(at, s * 0.017, 0.0, 0.0, TAU, lit);
        });
        let marks = marks.style(|d| d.absolute().inset_all(0.0)).build(arena);
        div()
            .absolute()
            .inset_all(0.0)
            .children([body, top, platter, marks])
            .build(arena)
    }
}
