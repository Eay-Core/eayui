//! Shared deterministic sample series, tiny RNG, and thumbnail sample entrypoint
//! delegating all 43 gallery charts to `variant_chart`.

use super::entries::G;
use super::variant_render::variant_chart;
use super::variants::Opts;
use eayui_components::ChartPoint;
use eayui_core::{EayTheme, NodeId, UiArena};
use std::f32::consts::TAU;

pub(super) const MONTHS: [&str; 6] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];
pub(super) const MONTHS12: [&str; 12] = [
    "J", "F", "M", "A", "M", "J", "J", "A", "S", "O", "N", "D",
];
pub(super) const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
pub(super) const DESKTOP: [f32; 6] = [186.0, 305.0, 237.0, 273.0, 209.0, 314.0];
pub(super) const MOBILE: [f32; 6] = [80.0, 200.0, 120.0, 190.0, 130.0, 140.0];

/// Tiny xorshift RNG so sample data is identical every frame.
pub(super) struct Rng(u64);

impl Rng {
    pub(super) fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    pub(super) fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }

    pub(super) fn normal(&mut self, mean: f32, sd: f32) -> f32 {
        let u1 = self.f().max(1e-6);
        let u2 = self.f();
        mean + sd * (-2.0 * u1.ln()).sqrt() * (TAU * u2).cos()
    }

    pub(super) fn normals(&mut self, n: usize, mean: f32, sd: f32) -> Vec<f32> {
        (0..n).map(|_| self.normal(mean, sd)).collect()
    }
}

pub(super) fn month_points(values: [f32; 6]) -> Vec<ChartPoint<'static>> {
    MONTHS
        .iter()
        .zip(values)
        .map(|(m, v)| ChartPoint::new(*m, v))
        .collect()
}

/// Renders the preview chart for `g` at `w`×`h`; `labels` toggles axes/labels (off for thumbnails).
pub(super) fn sample_chart(
    arena: &mut UiArena,
    theme: &EayTheme,
    g: G,
    w: f32,
    h: f32,
    labels: bool,
) -> NodeId {
    variant_chart(arena, theme, g, &Opts::preview(w, h, labels))
}
