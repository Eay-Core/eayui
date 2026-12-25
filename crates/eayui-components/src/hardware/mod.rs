//! Knobs, faders, keys, meters and other things modelled like the real ones: they have a height
//! and a lit side, move under the pointer, and click into place.
//!
//! ```ignore
//! ui!(arena, theme =>
//!     Row(gap: 24.0, children: [
//!         HardwareKnob(0.4, kind: KnobKind::Machined, steps: 10, label: "Volume"),
//!         HardwareSwitch("Lights", true, kind: SwitchKind::Wall),
//!     ])
//! )
//! ```

mod bank_card;
mod block;
mod cassette;
mod fader;
mod flip_board;
mod keycap;
mod knob;
mod knob_draw;
mod switch;
mod switch_draw;
mod vinyl;
mod vinyl_draw;
mod vu_meter;

pub use bank_card::{BankCard, BankCardStyle, ResolvedBankCardStyle, resolve_bank_card_style};
pub use cassette::{
    CassetteKind, CassetteStyle, CassetteTape, ResolvedCassetteStyle, resolve_cassette_style,
};
pub use fader::HardwareFader;
pub use flip_board::{FlipBoard, FlipBoardStyle, ResolvedFlipBoardStyle, resolve_flip_board_style};
pub use keycap::Keycap;
pub use knob::{HardwareKnob, KnobKind, KnobScale};
pub use switch::{HardwareSwitch, SwitchKind};
pub use vinyl::{ResolvedVinylStyle, VinylKind, VinylRecord, VinylStyle, resolve_vinyl_style};
pub use vu_meter::{VuKind, VuMeter};

use crate::device_mockup::{DeviceFinish, DeviceTilt, rgb};
use eayui_core::{
    ActionId, CanvasPainter, DivBuilder, EayTheme, Gradient, NodeId, Rgba, Spring, UiArena, div,
};
use std::f32::consts::TAU;

const WHITE: Rgba = rgb(255, 255, 255);
const BLACK: Rgba = rgb(0, 0, 0);
/// Direction the light comes from, as a unit vector on the screen.
const LIGHT: (f32, f32) = (-0.5, -0.866);

/// Black plastic.
const INK: Material = Material {
    light: rgb(74, 76, 82),
    mid: rgb(38, 39, 43),
    dark: rgb(21, 22, 25),
    deep: rgb(9, 9, 11),
};

/// The colours of one material from its lit to its dark side.
#[derive(Clone, Copy)]
struct Material {
    light: Rgba,
    mid: Rgba,
    dark: Rgba,
    deep: Rgba,
}

impl Material {
    fn metal(finish: DeviceFinish) -> Self {
        let p = finish.palette();
        Self {
            light: p.frame_light,
            mid: p.frame_mid,
            dark: p.frame_dark,
            deep: p.side_wall_deep,
        }
    }

    fn painted(c: Rgba) -> Self {
        Self {
            light: c.lerp(WHITE, 0.3),
            mid: c,
            dark: c.lerp(BLACK, 0.42),
            deep: c.lerp(BLACK, 0.72),
        }
    }

    /// The colour of a surface that gets `lit` of the light, `0.0..=1.0`.
    fn at(&self, lit: f32) -> Rgba {
        let lit = lit.clamp(0.0, 1.0) * 3.0;
        match lit {
            x if x < 1.0 => self.deep.lerp(self.dark, x),
            x if x < 2.0 => self.dark.lerp(self.mid, x - 1.0),
            x => self.mid.lerp(self.light, x - 2.0),
        }
    }
}

/// Where the top of something as high as the unit appears next to its foot. Follows the
/// pointer with [`DeviceTilt::Interactive3d`], unless it is `steady`: then it stays as it is.
fn view(
    arena: &mut UiArena,
    key: u64,
    tilt: DeviceTilt,
    action: Option<ActionId>,
    steady: bool,
) -> (f32, f32) {
    let rest = (-0.16, -0.62);
    let to = match tilt {
        DeviceTilt::Flat => (0.0, -0.3),
        DeviceTilt::AngleLeft => (-0.6, -0.55),
        DeviceTilt::AngleRight => (0.6, -0.55),
        DeviceTilt::Interactive3d if arena.reduced_motion => rest,
        DeviceTilt::Interactive3d if steady => {
            let now = |k: u64, or: f32| arena.spring_values.get(&k).map_or(or, |s| s.0);
            (now(key ^ 0xB1, rest.0), now(key ^ 0xB2, rest.1))
        }
        DeviceTilt::Interactive3d => {
            let held = action.is_some() && arena.active_action == action;
            let over = held || arena.pointer_in(key).is_some();
            match (arena.pointer.pos, arena.tracked_bounds(key)) {
                (Some((px, py)), Some(b)) if over => {
                    let across = |p: f32, from: f32, size: f32| {
                        ((p - from) / size.max(1.0) * 2.0 - 1.0).clamp(-1.0, 1.0)
                    };
                    (
                        across(px, b.x, b.width) * 0.5,
                        -0.5 + across(py, b.y, b.height) * 0.42,
                    )
                }
                _ => rest,
            }
        }
    };
    let spring = Spring::new(200.0, 22.0);
    (
        arena.animate_spring_with(key ^ 0xB1, to.0, spring),
        arena.animate_spring_with(key ^ 0xB2, to.1, spring),
    )
}

/// `0.0` at rest, `1.0` while `action` is held.
fn held(arena: &mut UiArena, key: u64, action: Option<ActionId>) -> f32 {
    let down = action.is_some() && arena.active_action == action;
    let to = if down { 1.0 } else { 0.0 };
    arena.animate_spring_with(key ^ 0xB3, to, Spring::new(520.0, 26.0))
}

/// A circle around `(x, y)`.
fn disc((x, y): (f32, f32), r: f32) -> DivBuilder {
    div()
        .absolute()
        .inset(Some(y - r), None, None, Some(x - r))
        .w(r * 2.0)
        .h(r * 2.0)
        .rounded(r)
}

/// The soft shadow around `at` of something round, `r` where it has faded out.
fn shadow(at: (f32, f32), r: f32, alpha: f32) -> DivBuilder {
    let fade = [1.0, 0.92, 0.6, 0.2, 0.0].map(|a| BLACK.with_alpha(alpha * a));
    disc(at, r).bg_gradient(Gradient::radial_stops([0.5, 0.5], 0.5, &fade))
}

/// The wall of a cylinder.
struct Wall {
    foot: (f32, f32),
    r: f32,
    /// From the foot to the top.
    rise: (f32, f32),
}

impl Wall {
    /// A smooth wall: discs stacked up to the top, each with the same bands of light.
    fn smooth(&self, arena: &mut UiArena, m: &Material, out: &mut Vec<NodeId>) {
        let (rx, ry) = self.rise;
        let across = rx.atan2(-ry).to_degrees() + 90.0;
        let bands = [0.1, 0.92, 0.42, 0.12, 0.34].map(|lit| m.at(lit));
        let layers = (rx.hypot(ry) / 1.2).ceil().clamp(1.0, 40.0);
        for i in 0..layers as usize {
            let t = i as f32 / layers;
            let at = (self.foot.0 + rx * t, self.foot.1 + ry * t);
            out.push(
                disc(at, self.r)
                    .bg_gradient(Gradient::linear_stops(across, &bands))
                    .build(arena),
            );
        }
    }

    /// A wall with `ridges` around it, the first at the angle `turned`.
    fn ridged(&self, c: &mut CanvasPainter, m: &Material, ridges: usize, turned: f32) {
        let (rx, ry) = self.rise;
        let long = rx.hypot(ry).max(0.01);
        let layers = (long / 1.5).ceil().clamp(1.0, 24.0);
        for i in 0..layers as usize {
            let t = i as f32 / layers;
            let at = (self.foot.0 + rx * t, self.foot.1 + ry * t);
            c.arc(at, self.r, 0.0, 0.0, TAU, m.deep);
        }
        let pitch = TAU * self.r / ridges as f32;
        for k in 0..ridges {
            let a = turned + k as f32 / ridges as f32 * TAU;
            let (nx, ny) = (a.cos(), a.sin());
            // Only the side that the top does not hide.
            if nx * rx + ny * ry > long * -0.06 {
                continue;
            }
            // Two bands of light run down the wall, a wide one on the left.
            let glint = |at: f32, tight: f32| (a - at).cos().max(0.0).powf(tight);
            let lit = 0.3 + 0.95 * glint(2.25, 9.0) + 0.45 * glint(0.75, 26.0);
            let foot = (self.foot.0 + nx * self.r, self.foot.1 + ny * self.r);
            c.line(foot, (foot.0 + rx, foot.1 + ry), pitch * 0.62, m.at(lit));
        }
    }
}

/// Colour overrides for [`HardwareKnob`], [`HardwareSwitch`], [`HardwareFader`], [`Keycap`] and
/// [`VuMeter`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct HardwareStyle {
    /// Paints the part you hold instead of leaving it plastic or metal.
    pub body: Option<Rgba>,
    /// Colour of lamps and of the pointer.
    pub glow: Option<Rgba>,
    /// Colour of marks and unlit ticks around the control.
    pub mark: Option<Rgba>,
    /// Colour of the label under the control.
    pub text: Option<Rgba>,
}

/// Colours made from a [`HardwareStyle`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedHardwareStyle {
    /// Colour of plastic parts.
    pub plastic: Rgba,
    /// Paint on metal parts, if any.
    pub paint: Option<Rgba>,
    /// Colour of lamps and of the pointer.
    pub glow: Rgba,
    /// Colour of marks and unlit ticks around the control.
    pub mark: Rgba,
    /// Colour of the label under the control.
    pub text: Rgba,
}

/// Resolves a [`HardwareStyle`] from `theme` and `overrides`.
#[must_use]
pub fn resolve_hardware_style(theme: &EayTheme, overrides: HardwareStyle) -> ResolvedHardwareStyle {
    let accent = theme.colors.accent;
    let [low, high] = [f32::min, f32::max].map(|of| of(of(accent.r, accent.g), accent.b));
    // A black, white or grey accent makes no lamp.
    let lamp = if high - low > 0.2 {
        accent
    } else {
        rgb(255, 140, 46)
    };
    let plastic = if theme.is_dark() {
        rgb(52, 53, 58)
    } else {
        rgb(226, 226, 230)
    };
    ResolvedHardwareStyle {
        plastic: overrides.body.unwrap_or(plastic),
        paint: overrides.body,
        glow: overrides.glow.unwrap_or(lamp),
        mark: overrides.mark.unwrap_or(theme.colors.text_muted),
        text: overrides.text.unwrap_or(theme.colors.text_secondary),
    }
}

impl ResolvedHardwareStyle {
    fn metal(&self, finish: DeviceFinish) -> Material {
        self.paint
            .map_or_else(|| Material::metal(finish), Material::painted)
    }
}
