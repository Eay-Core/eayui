//! Rounded-line system, devices, security, settings, time, and analytics glyphs.

use std::f32::consts::PI;

use eayui_core::NodeId;

use super::IconKind;
use super::prim::Ctx;

pub(super) fn build(ctx: &mut Ctx<'_>, kind: IconKind) -> Vec<NodeId> {
    let mut p = Vec::new();
    let r_sm = ctx.r_sm();
    let r_md = ctx.r_md();
    match kind {
        IconKind::Sun => {
            p.push(ctx.circle(0.50, 0.50, 0.19));
            for i in 0..8 {
                let a = (i as f32) * (PI / 4.0);
                let (ca, sa) = (a.cos(), a.sin());
                p.push(ctx.seg(
                    (0.50 + ca * 0.32, 0.50 + sa * 0.32),
                    (0.50 + ca * 0.42, 0.50 + sa * 0.42),
                ));
            }
        }
        IconKind::Moon => {
            if ctx.filled() {
                p.push(ctx.dot(0.50, 0.50, 0.35));
                p.push(ctx.dot_col(0.65, 0.36, 0.27, ctx.cut()));
            } else {
                p.push(ctx.arc(0.50, 0.50, 0.34, 10.0, 250.0));
                p.push(ctx.arc(0.65, 0.36, 0.24, 65.0, 125.0));
            }
        }
        IconKind::Zap => {
            if ctx.filled() {
                p.push(ctx.tri((0.56, 0.12), (0.20, 0.54), (0.52, 0.54)));
                p.push(ctx.tri((0.44, 0.88), (0.80, 0.46), (0.48, 0.46)));
            }
            ctx.poly(
                &mut p,
                &[
                    (0.56, 0.14),
                    (0.22, 0.54),
                    (0.50, 0.54),
                    (0.44, 0.86),
                    (0.78, 0.46),
                    (0.50, 0.46),
                ],
                true,
            );
        }
        IconKind::Flame => {
            if ctx.filled() {
                p.push(ctx.dot(0.50, 0.60, 0.26));
                p.push(ctx.tri((0.26, 0.54), (0.74, 0.54), (0.52, 0.14)));
                p.push(ctx.dot_col(0.50, 0.66, 0.10, ctx.cut()));
            } else {
                p.push(ctx.arc(0.50, 0.60, 0.26, -15.0, 210.0));
                p.push(ctx.seg((0.25, 0.54), (0.52, 0.15)));
                p.push(ctx.seg((0.75, 0.54), (0.52, 0.15)));
                p.push(ctx.arc(0.50, 0.66, 0.10, 0.0, 180.0));
            }
        }
        IconKind::Power => {
            p.push(ctx.arc(0.50, 0.54, 0.32, -52.0, 284.0));
            p.push(ctx.seg((0.50, 0.14), (0.50, 0.50)));
        }
        IconKind::Wifi | IconKind::WifiOff => {
            p.push(ctx.arc(0.50, 0.78, 0.52, -135.0, 90.0));
            p.push(ctx.arc(0.50, 0.78, 0.35, -135.0, 90.0));
            p.push(ctx.arc(0.50, 0.78, 0.18, -135.0, 90.0));
            p.push(ctx.dot(0.50, 0.78, 0.06));
            if kind == IconKind::WifiOff {
                p.push(ctx.seg((0.18, 0.18), (0.82, 0.82)));
            }
        }
        IconKind::Battery => {
            p.push(ctx.rbox(0.10, 0.28, 0.70, 0.44, r_md));
            p.push(ctx.seg((0.88, 0.42), (0.88, 0.58)));
            if ctx.filled() {
                p.push(ctx.rect_fill(0.56, 0.36, 0.16, 0.28, 0.04, ctx.cut()));
            } else {
                p.push(ctx.rect_fill(0.20, 0.38, 0.34, 0.24, 0.06, ctx.fg));
            }
        }
        IconKind::Bluetooth => {
            ctx.poly(
                &mut p,
                &[
                    (0.30, 0.32),
                    (0.72, 0.68),
                    (0.50, 0.86),
                    (0.50, 0.14),
                    (0.72, 0.32),
                    (0.30, 0.68),
                ],
                false,
            );
        }
        IconKind::Monitor => {
            p.push(ctx.rbox(0.12, 0.16, 0.76, 0.52, r_md));
            p.push(ctx.seg((0.50, 0.68), (0.50, 0.84)));
            p.push(ctx.seg((0.32, 0.84), (0.68, 0.84)));
        }
        IconKind::Laptop => {
            p.push(ctx.rbox_corners(0.18, 0.20, 0.64, 0.48, [r_sm, r_sm, 0.04, 0.04]));
            p.push(ctx.seg((0.10, 0.76), (0.90, 0.76)));
        }
        IconKind::Smartphone => {
            p.push(ctx.rbox(0.26, 0.12, 0.48, 0.76, r_md));
            p.push(ctx.detail_dot(0.50, 0.74, 0.042));
        }
        IconKind::Eye | IconKind::EyeOff => {
            p.push(ctx.arc(0.50, 0.84, 0.58, -128.0, 76.0));
            p.push(ctx.arc(0.50, 0.16, 0.58, 52.0, 76.0));
            p.push(ctx.circle(0.50, 0.50, 0.13));
            if kind == IconKind::EyeOff {
                p.push(ctx.seg((0.18, 0.18), (0.82, 0.82)));
            }
        }
        IconKind::Lock | IconKind::Unlock => {
            p.push(ctx.rbox(0.18, 0.44, 0.64, 0.42, r_md));
            if kind == IconKind::Lock {
                p.push(ctx.arc(0.50, 0.34, 0.18, -180.0, 180.0));
                p.push(ctx.seg((0.32, 0.34), (0.32, 0.44)));
                p.push(ctx.seg((0.68, 0.34), (0.68, 0.44)));
            } else {
                p.push(ctx.arc(0.50, 0.32, 0.18, -180.0, 140.0));
                p.push(ctx.seg((0.32, 0.32), (0.32, 0.44)));
            }
            p.push(ctx.detail_dot(0.50, 0.63, 0.05));
            p.push(ctx.detail_seg((0.50, 0.63), (0.50, 0.73)));
        }
        IconKind::Shield | IconKind::ShieldCheck => {
            let pts = [
                (0.50, 0.14),
                (0.82, 0.26),
                (0.80, 0.54),
                (0.50, 0.86),
                (0.20, 0.54),
                (0.18, 0.26),
            ];
            if ctx.filled() {
                let c = (0.50, 0.48);
                for i in 0..pts.len() {
                    p.push(ctx.tri(c, pts[i], pts[(i + 1) % pts.len()]));
                }
            }
            ctx.poly(&mut p, &pts, true);
            if kind == IconKind::ShieldCheck {
                let col = ctx.ink();
                ctx.poly_col(
                    &mut p,
                    &[(0.36, 0.50), (0.46, 0.60), (0.66, 0.40)],
                    false,
                    0.96,
                    col,
                );
            }
        }
        IconKind::Key => {
            p.push(ctx.circle(0.32, 0.64, 0.17));
            if ctx.filled() {
                p.push(ctx.dot_col(0.32, 0.64, 0.06, ctx.cut()));
            }
            p.push(ctx.seg((0.44, 0.52), (0.82, 0.18)));
            p.push(ctx.seg((0.72, 0.27), (0.84, 0.38)));
            p.push(ctx.seg((0.60, 0.38), (0.70, 0.48)));
        }
        IconKind::Fingerprint => {
            p.push(ctx.arc(0.50, 0.54, 0.34, -165.0, 210.0));
            p.push(ctx.arc(0.50, 0.54, 0.23, -155.0, 250.0));
            p.push(ctx.arc(0.50, 0.54, 0.12, -160.0, 260.0));
            p.push(ctx.seg((0.50, 0.54), (0.50, 0.82)));
        }
        IconKind::Settings => {
            p.push(ctx.circle(0.50, 0.50, 0.25));
            p.push(ctx.detail_dot(0.50, 0.50, 0.09));
            if !ctx.filled() {
                p.push(ctx.ring(0.50, 0.50, 0.10));
            }
            for i in 0..8 {
                let a = (i as f32) * (PI / 4.0);
                let (ca, sa) = (a.cos(), a.sin());
                p.push(ctx.seg(
                    (0.50 + ca * 0.27, 0.50 + sa * 0.27),
                    (0.50 + ca * 0.38, 0.50 + sa * 0.38),
                ));
            }
        }
        IconKind::Sliders => {
            for (y, kx) in [(0.24_f32, 0.62), (0.50, 0.34), (0.76, 0.68)] {
                p.push(ctx.seg((0.14, y), (kx - 0.10, y)));
                p.push(ctx.seg((kx + 0.10, y), (0.86, y)));
                p.push(ctx.circle(kx, y, 0.09));
            }
        }
        IconKind::Wrench => {
            p.push(ctx.seg((0.22, 0.78), (0.56, 0.44)));
            p.push(ctx.arc(0.68, 0.32, 0.17, 15.0, 265.0));
            p.push(ctx.dot(0.22, 0.78, 0.06));
        }
        IconKind::Palette => {
            p.push(ctx.circle(0.50, 0.50, 0.36));
            p.push(ctx.detail_dot(0.36, 0.36, 0.055));
            p.push(ctx.detail_dot(0.56, 0.30, 0.055));
            p.push(ctx.detail_dot(0.68, 0.46, 0.055));
            p.push(ctx.detail_dot(0.36, 0.58, 0.055));
            p.push(ctx.dot_col(0.64, 0.70, 0.11, ctx.cut()));
        }
        IconKind::Compass => {
            p.push(ctx.circle(0.50, 0.50, 0.37));
            let col = ctx.ink();
            p.push(ctx.tri_col((0.66, 0.34), (0.43, 0.43), (0.57, 0.57), col));
            ctx.poly_col(
                &mut p,
                &[(0.66, 0.34), (0.57, 0.57), (0.34, 0.66), (0.43, 0.43)],
                true,
                0.85,
                col,
            );
        }
        IconKind::Info => {
            p.push(ctx.circle(0.50, 0.50, 0.37));
            p.push(ctx.detail_dot(0.50, 0.34, 0.046));
            p.push(ctx.detail_seg((0.50, 0.47), (0.50, 0.68)));
        }
        IconKind::AlertTriangle => {
            let pts = [(0.50, 0.16), (0.86, 0.82), (0.14, 0.82)];
            if ctx.filled() {
                p.push(ctx.tri(pts[0], pts[1], pts[2]));
            }
            ctx.poly(&mut p, &pts, true);
            p.push(ctx.detail_seg((0.50, 0.42), (0.50, 0.60)));
            p.push(ctx.detail_dot(0.50, 0.72, 0.044));
        }
        IconKind::Calendar => {
            p.push(ctx.rbox(0.14, 0.22, 0.72, 0.64, r_md));
            p.push(ctx.seg((0.32, 0.12), (0.32, 0.26)));
            p.push(ctx.seg((0.68, 0.12), (0.68, 0.26)));
            p.push(ctx.detail_seg((0.18, 0.42), (0.82, 0.42)));
            for y in [0.57_f32, 0.71] {
                for x in [0.32_f32, 0.50, 0.68] {
                    p.push(ctx.detail_dot(x, y, 0.036));
                }
            }
        }
        IconKind::Clock => {
            p.push(ctx.circle(0.50, 0.50, 0.37));
            p.push(ctx.detail_seg((0.50, 0.29), (0.50, 0.52)));
            p.push(ctx.detail_seg((0.50, 0.52), (0.66, 0.60)));
        }
        IconKind::Activity => {
            ctx.poly(
                &mut p,
                &[
                    (0.10, 0.52),
                    (0.28, 0.52),
                    (0.40, 0.22),
                    (0.58, 0.78),
                    (0.72, 0.52),
                    (0.90, 0.52),
                ],
                false,
            );
        }
        IconKind::BarChart => {
            p.push(ctx.rbox_corners(0.16, 0.50, 0.18, 0.34, [0.06, 0.06, 0.04, 0.04]));
            p.push(ctx.rbox_corners(0.41, 0.20, 0.18, 0.64, [0.06, 0.06, 0.04, 0.04]));
            p.push(ctx.rbox_corners(0.66, 0.36, 0.18, 0.48, [0.06, 0.06, 0.04, 0.04]));
        }
        IconKind::PieChart => {
            p.push(ctx.arc(0.48, 0.52, 0.34, 0.0, 270.0));
            p.push(ctx.wedge(0.54, 0.46, 0.31, -90.0, 90.0, ctx.fg));
        }
        IconKind::LineChart => {
            ctx.poly(&mut p, &[(0.16, 0.18), (0.16, 0.82), (0.84, 0.82)], false);
            ctx.poly(
                &mut p,
                &[(0.28, 0.66), (0.46, 0.46), (0.62, 0.58), (0.82, 0.28)],
                false,
            );
        }
        IconKind::TrendingUp => {
            ctx.poly(
                &mut p,
                &[(0.14, 0.72), (0.40, 0.46), (0.56, 0.60), (0.84, 0.28)],
                false,
            );
            ctx.poly(&mut p, &[(0.62, 0.28), (0.84, 0.28), (0.84, 0.50)], false);
        }
        IconKind::TrendingDown => {
            ctx.poly(
                &mut p,
                &[(0.14, 0.28), (0.40, 0.54), (0.56, 0.40), (0.84, 0.72)],
                false,
            );
            ctx.poly(&mut p, &[(0.62, 0.72), (0.84, 0.72), (0.84, 0.50)], false);
        }
        IconKind::Gauge => {
            p.push(ctx.arc(0.50, 0.62, 0.36, -180.0, 180.0));
            p.push(ctx.seg((0.50, 0.64), (0.68, 0.40)));
            p.push(ctx.dot(0.50, 0.64, 0.065));
        }
        _ => {}
    }
    p
}
