//! Paint & exact sub-box gradient projection for two-tone and gradient GPU SDF icons.

use eayui_core::{DivBuilder, Gradient, GradientStop, Rgba};

/// Resolved icon paint configuration (solid, two-tone, or icon-wide GPU gradient).
#[derive(Debug, Clone, Copy)]
pub(crate) struct IconPaint {
    pub fg: Rgba,
    pub secondary: Option<Rgba>,
    pub secondary_opacity: f32,
    pub gradient: Option<Gradient>,
}

impl IconPaint {
    /// Linearly interpolates two [`Rgba`] colours.
    #[inline]
    pub(crate) fn lerp_rgba(a: Rgba, b: Rgba, t: f32) -> Rgba {
        let t = t.clamp(0.0, 1.0);
        Rgba {
            r: a.r + (b.r - a.r) * t,
            g: a.g + (b.g - a.g) * t,
            b: a.b + (b.b - a.b) * t,
            a: a.a + (b.a - a.a) * t,
        }
    }

    /// Scales a colour's alpha by `mult`.
    #[inline]
    fn scale_alpha(c: Rgba, mult: f32) -> Rgba {
        c.with_alpha((c.a * mult).clamp(0.0, 1.0))
    }

    /// Evaluates a 2-to-5-stop colour ramp at `t` (`0.0..=1.0`).
    fn sample_stops(stops: &[GradientStop; 5], stop_count: u8, t: f32) -> Rgba {
        let n = (stop_count as usize).clamp(2, 5);
        let scaled = t.clamp(0.0, 1.0) * (n - 1) as f32;
        let seg = (scaled.floor() as usize).min(n - 2);
        let frac = (scaled - seg as f32).clamp(0.0, 1.0);
        Self::lerp_rgba(stops[seg].color, stops[seg + 1].color, frac)
    }

    /// Scales alpha across all stops of a [`Gradient`].
    fn scale_gradient_alpha(grad: Gradient, mult: f32) -> Gradient {
        let map_stops = |stops: [GradientStop; 5]| {
            stops.map(|s| GradientStop::new(s.offset, Self::scale_alpha(s.color, mult)))
        };
        match grad {
            Gradient::Linear {
                angle_deg,
                stops,
                stop_count,
            } => Gradient::Linear {
                angle_deg,
                stops: map_stops(stops),
                stop_count,
            },
            Gradient::Radial {
                center,
                radius,
                stops,
                stop_count,
            } => Gradient::Radial {
                center,
                radius,
                stops: map_stops(stops),
                stop_count,
            },
            Gradient::Conic {
                center,
                start_deg,
                stops,
                stop_count,
            } => Gradient::Conic {
                center,
                start_deg,
                stops: map_stops(stops),
                stop_count,
            },
        }
    }

    /// Projects an icon-wide `0..1 × 0..1` gradient onto a primitive's normalized sub-box
    /// `(bx, by, bw, bh)` so every line, arc, triangle, and box aligns seamlessly to the pixel.
    pub(crate) fn project_gradient(
        grad: Gradient,
        bx: f32,
        by: f32,
        bw: f32,
        bh: f32,
        alpha_mult: f32,
    ) -> Result<Gradient, Rgba> {
        let bw = bw.max(1e-4);
        let bh = bh.max(1e-4);
        match grad {
            Gradient::Linear {
                angle_deg,
                stops,
                stop_count,
            } => {
                let rad = angle_deg.to_radians();
                let dx = rad.sin();
                let dy = -rad.cos();
                let denom = (dx.abs() + dy.abs()).max(1e-4);
                let cx = bx + bw * 0.5;
                let cy = by + bh * 0.5;
                let t_mid = ((cx - 0.5) * dx + (cy - 0.5) * dy) / denom + 0.5;
                let half_span = 0.5 * (bw * dx.abs() + bh * dy.abs()) / denom;
                if half_span < 1e-4 {
                    let col = Self::sample_stops(&stops, stop_count, t_mid);
                    return Err(Self::scale_alpha(col, alpha_mult));
                }
                let sub_deg = (bw * dx).atan2(-(bh * dy)).to_degrees();
                let n = (stop_count as usize).clamp(2, 5);
                let mut projected = [Rgba::rgba8(0, 0, 0, 0); 5];
                let denom_n = (n - 1) as f32;
                for (i, slot) in projected.iter_mut().take(n).enumerate() {
                    let u = i as f32 / denom_n;
                    let sample_t = (t_mid - half_span) + u * (half_span * 2.0);
                    *slot = Self::scale_alpha(
                        Self::sample_stops(&stops, stop_count, sample_t),
                        alpha_mult,
                    );
                }
                Ok(Gradient::linear_stops(sub_deg, &projected[..n]))
            }
            Gradient::Radial {
                center,
                radius,
                stops,
                stop_count,
            } => {
                let sub_center = [(center[0] - bx) / bw, (center[1] - by) / bh];
                let scale = ((bw + bh) * 0.5).max(0.02);
                let g = Gradient::Radial {
                    center: sub_center,
                    radius: (radius / scale).max(0.05),
                    stops,
                    stop_count,
                };
                Ok(Self::scale_gradient_alpha(g, alpha_mult))
            }
            Gradient::Conic {
                center,
                start_deg,
                stops,
                stop_count,
            } => {
                let sub_center = [(center[0] - bx) / bw, (center[1] - by) / bh];
                let g = Gradient::Conic {
                    center: sub_center,
                    start_deg,
                    stops,
                    stop_count,
                };
                Ok(Self::scale_gradient_alpha(g, alpha_mult))
            }
        }
    }

    /// Opaque tinted surface fill for overlapping [`super::prim::Ctx::rbox_opaque`] in Duotone mode.
    #[inline]
    pub(crate) fn opaque_duotone_bg(&self, surface: Rgba) -> Rgba {
        let tint = if let Some(sec) = self.secondary {
            sec
        } else if let Some(g) = self.gradient {
            match g {
                Gradient::Linear {
                    stops, stop_count, ..
                }
                | Gradient::Radial {
                    stops, stop_count, ..
                }
                | Gradient::Conic {
                    stops, stop_count, ..
                } => Self::sample_stops(&stops, stop_count, 0.5),
            }
        } else {
            self.fg
        };
        Self::lerp_rgba(
            surface,
            tint,
            (self.secondary_opacity * 0.85).clamp(0.0, 0.6),
        )
    }

    /// Applies either the projected icon gradient or solid `fallback` onto a [`DivBuilder`].
    ///
    /// When `use_gradient` is `true` and `self.gradient` is set, projects the gradient onto the
    /// primitive's normalized sub-box `(bx, by, bw, bh)` with `alpha_mult` applied.
    pub(crate) fn apply_paint(
        &self,
        b: DivBuilder,
        bx: f32,
        by: f32,
        bw: f32,
        bh: f32,
        fallback: Rgba,
        use_gradient: bool,
        alpha_mult: f32,
    ) -> DivBuilder {
        if use_gradient && let Some(grad) = self.gradient {
            return match Self::project_gradient(grad, bx, by, bw, bh, alpha_mult) {
                Ok(sub) => b.bg_gradient(sub),
                Err(solid) => b.bg(solid),
            };
        }
        b.bg(Self::scale_alpha(fallback, alpha_mult))
    }

    /// Resolves whether a requested colour `col` represents primary icon ink (eligible for gradient).
    #[inline]
    pub(crate) fn is_primary_ink(&self, col: Rgba) -> bool {
        (col.r - self.fg.r).abs() < 1e-4
            && (col.g - self.fg.g).abs() < 1e-4
            && (col.b - self.fg.b).abs() < 1e-4
            && (col.a - self.fg.a).abs() < 1e-4
    }
}
