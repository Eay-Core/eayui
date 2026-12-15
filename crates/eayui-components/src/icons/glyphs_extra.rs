//! People, media, system, and chart glyphs.

use eayui_core::NodeId;

use super::IconKind;
use super::prim::Ctx;

pub(super) fn build(ctx: &mut Ctx<'_>, kind: IconKind) -> Vec<NodeId> {
    let (s, stroke) = (ctx.s, ctx.stroke);
    let half = s * 0.5;
    let mut parts = Vec::new();
    match kind {
        IconKind::Zap => {
            for (x, y) in [
                (0.52, 0.12),
                (0.40, 0.36),
                (0.58, 0.36),
                (0.34, 0.62),
                (0.48, 0.62),
                (0.30, 0.88),
            ] {
                parts.push(ctx.dot(s * x, s * y, stroke * 1.35));
            }
            parts.push(ctx.bar(s * 0.36, s * 0.34, s * 0.28, stroke * 1.2, stroke));
            parts.push(ctx.bar(s * 0.30, s * 0.60, s * 0.28, stroke * 1.2, stroke));
        }
        IconKind::Power => {
            parts.push(ctx.circle(s * 0.14, s * 0.18, s * 0.72));
            if ctx.filled() {
                parts.push(ctx.surface_disc(s * 0.28, s * 0.32, s * 0.44));
            }
            parts.push(ctx.bar(half - stroke * 0.5, s * 0.12, stroke, s * 0.36, stroke));
        }
        IconKind::Wifi => {
            for (y, w) in [(0.28_f32, 0.56), (0.44, 0.40), (0.60, 0.24)] {
                parts.push(ctx.box_shape(half - s * w * 0.5, s * y, s * w, stroke * 1.3, stroke));
            }
            parts.push(ctx.dot(half, s * 0.78, s * 0.12));
        }
        IconKind::Battery => {
            parts.push(ctx.box_shape(s * 0.10, s * 0.30, s * 0.70, s * 0.40, 2.5));
            parts.push(ctx.bar(s * 0.82, s * 0.40, s * 0.08, s * 0.20, 1.5));
            let fill_w = if ctx.filled() { s * 0.48 } else { s * 0.28 };
            parts.push(ctx.bar(s * 0.18, s * 0.38, fill_w, s * 0.24, 1.5));
        }
        IconKind::Cpu => {
            parts.push(ctx.box_shape(s * 0.26, s * 0.26, s * 0.48, s * 0.48, 2.0));
            parts.push(ctx.box_shape(s * 0.36, s * 0.36, s * 0.28, s * 0.28, 1.5));
            for (x, y, w, h) in [
                (0.44, 0.10, 0.12, 0.14),
                (0.44, 0.76, 0.12, 0.14),
                (0.10, 0.44, 0.14, 0.12),
                (0.76, 0.44, 0.14, 0.12),
            ] {
                parts.push(ctx.bar(s * x, s * y, s * w, s * h, 1.0));
            }
        }
        IconKind::Terminal => {
            parts.push(ctx.box_shape(s * 0.12, s * 0.18, s * 0.76, s * 0.64, 2.5));
            for i in 0..=3 {
                let u = i as f32 / 3.0;
                parts.push(ctx.dot(s * (0.26 + 0.16 * u), s * (0.36 + 0.16 * u), stroke));
            }
            parts.push(ctx.bar(s * 0.46, s * 0.62, s * 0.28, stroke, stroke));
        }
        IconKind::Code => {
            for i in 0..=4 {
                let u = i as f32 / 4.0;
                parts.push(ctx.dot(s * (0.34 - 0.16 * u), s * (0.28 + 0.22 * u), stroke));
                parts.push(ctx.dot(s * (0.34 - 0.16 * u), s * (0.72 - 0.22 * u), stroke));
                parts.push(ctx.dot(s * (0.66 + 0.16 * u), s * (0.28 + 0.22 * u), stroke));
                parts.push(ctx.dot(s * (0.66 + 0.16 * u), s * (0.72 - 0.22 * u), stroke));
            }
        }
        IconKind::Database => {
            parts.push(ctx.box_shape(s * 0.18, s * 0.18, s * 0.64, s * 0.22, s * 0.11));
            parts.push(ctx.box_shape(s * 0.18, s * 0.40, s * 0.64, s * 0.22, s * 0.11));
            parts.push(ctx.box_shape(s * 0.18, s * 0.62, s * 0.64, s * 0.22, s * 0.11));
        }
        IconKind::Server => {
            parts.push(ctx.box_shape(s * 0.14, s * 0.16, s * 0.72, s * 0.28, 2.5));
            parts.push(ctx.box_shape(s * 0.14, s * 0.52, s * 0.72, s * 0.28, 2.5));
            parts.push(ctx.dot(s * 0.28, s * 0.30, stroke * 1.2));
            parts.push(ctx.dot(s * 0.28, s * 0.66, stroke * 1.2));
        }
        IconKind::Image => {
            parts.push(ctx.box_shape(s * 0.12, s * 0.18, s * 0.76, s * 0.64, 2.5));
            parts.push(ctx.circle(s * 0.24, s * 0.28, s * 0.18));
            for i in 0..=4 {
                let u = i as f32 / 4.0;
                parts.push(ctx.dot(s * (0.28 + 0.44 * u), s * (0.72 - 0.18 * u), stroke));
            }
        }
        IconKind::Download | IconKind::Upload => {
            let down = kind == IconKind::Download;
            parts.push(ctx.bar(half - stroke * 0.5, s * 0.14, stroke, s * 0.42, stroke));
            let tips = if down {
                [(0.30, 0.46), (0.42, 0.58), (0.58, 0.58), (0.70, 0.46)]
            } else {
                [(0.30, 0.40), (0.42, 0.28), (0.58, 0.28), (0.70, 0.40)]
            };
            for (x, y) in tips {
                parts.push(ctx.bar(s * x, s * y, stroke * 1.1, stroke * 1.1, stroke));
            }
            parts.push(ctx.box_shape(s * 0.20, s * 0.70, s * 0.60, s * 0.16, 2.0));
        }
        IconKind::Package | IconKind::Archive => {
            parts.push(ctx.box_shape(s * 0.16, s * 0.28, s * 0.68, s * 0.56, 2.5));
            parts.push(ctx.box_shape(s * 0.16, s * 0.16, s * 0.68, s * 0.22, 2.0));
            parts.push(ctx.bar(half - stroke * 0.5, s * 0.40, stroke, s * 0.28, stroke));
            if kind == IconKind::Archive {
                parts.push(ctx.bar(s * 0.36, s * 0.22, s * 0.28, stroke, stroke));
            }
        }
        IconKind::User => {
            parts.push(ctx.circle(s * 0.32, s * 0.12, s * 0.36));
            parts.push(ctx.box_shape(s * 0.18, s * 0.52, s * 0.64, s * 0.36, s * 0.18));
        }
        IconKind::Users => {
            parts.push(ctx.circle(s * 0.18, s * 0.16, s * 0.28));
            parts.push(ctx.circle(s * 0.48, s * 0.12, s * 0.30));
            parts.push(ctx.box_shape(s * 0.10, s * 0.52, s * 0.36, s * 0.32, s * 0.12));
            parts.push(ctx.box_shape(s * 0.42, s * 0.50, s * 0.44, s * 0.36, s * 0.14));
        }
        IconKind::Mail => {
            parts.push(ctx.box_shape(s * 0.12, s * 0.24, s * 0.76, s * 0.52, 2.5));
            for i in 0..=5 {
                let u = i as f32 / 5.0;
                parts.push(ctx.dot(s * (0.20 + 0.30 * u), s * (0.30 + 0.18 * u), stroke));
                parts.push(ctx.dot(s * (0.80 - 0.30 * u), s * (0.30 + 0.18 * u), stroke));
            }
        }
        IconKind::Bell => {
            parts.push(ctx.box_shape(s * 0.26, s * 0.18, s * 0.48, s * 0.48, s * 0.24));
            parts.push(ctx.bar(s * 0.18, s * 0.62, s * 0.64, stroke * 1.2, stroke));
            parts.push(ctx.dot(half, s * 0.78, s * 0.12));
        }
        IconKind::Heart => {
            parts.push(ctx.circle(s * 0.18, s * 0.22, s * 0.34));
            parts.push(ctx.circle(s * 0.48, s * 0.22, s * 0.34));
            for i in 0..=5 {
                let u = i as f32 / 5.0;
                parts.push(ctx.dot(s * (0.22 + 0.28 * u), s * (0.48 + 0.30 * u), stroke * 1.3));
                parts.push(ctx.dot(s * (0.78 - 0.28 * u), s * (0.48 + 0.30 * u), stroke * 1.3));
            }
            if ctx.filled() {
                parts.push(ctx.bar(s * 0.30, s * 0.36, s * 0.40, s * 0.28, s * 0.08));
            }
        }
        IconKind::ThumbsUp => {
            parts.push(ctx.box_shape(s * 0.18, s * 0.42, s * 0.22, s * 0.40, 2.0));
            parts.push(ctx.box_shape(s * 0.40, s * 0.34, s * 0.42, s * 0.48, 3.0));
            parts.push(ctx.box_shape(s * 0.46, s * 0.14, s * 0.22, s * 0.28, 2.0));
        }
        IconKind::MessageSquare => {
            parts.push(ctx.box_shape(s * 0.14, s * 0.14, s * 0.72, s * 0.52, 3.0));
            for i in 0..=3 {
                let u = i as f32 / 3.0;
                parts.push(ctx.dot(s * (0.28 + 0.10 * u), s * (0.64 + 0.14 * u), stroke));
            }
        }
        IconKind::Send => {
            for i in 0..=6 {
                let u = i as f32 / 6.0;
                parts.push(ctx.dot(s * (0.18 + 0.56 * u), s * (0.50 - 0.08 * u), stroke * 1.15));
            }
            parts.push(ctx.bar(s * 0.18, s * 0.46, s * 0.36, stroke, stroke));
            parts.push(ctx.bar(s * 0.18, half - stroke * 0.5, stroke, s * 0.28, stroke));
        }
        IconKind::Phone => {
            parts.push(ctx.box_shape(s * 0.30, s * 0.10, s * 0.40, s * 0.80, s * 0.12));
            parts.push(ctx.bar(s * 0.40, s * 0.18, s * 0.20, stroke, stroke));
            parts.push(ctx.dot(half, s * 0.78, stroke * 1.2));
        }
        IconKind::Globe => {
            parts.push(ctx.circle(s * 0.12, s * 0.12, s * 0.76));
            parts.push(ctx.bar(s * 0.18, half - stroke * 0.4, s * 0.64, stroke * 0.8, 0.0));
            parts.push(ctx.box_shape(s * 0.36, s * 0.16, s * 0.28, s * 0.68, s * 0.14));
        }
        IconKind::MapPin => {
            parts.push(ctx.circle(s * 0.26, s * 0.12, s * 0.48));
            if ctx.filled() {
                parts.push(ctx.surface_disc(s * 0.38, s * 0.24, s * 0.24));
            }
            for i in 0..=5 {
                let u = i as f32 / 5.0;
                parts.push(ctx.dot(s * (0.38 + 0.12 * u), s * (0.55 + 0.30 * u), stroke));
                parts.push(ctx.dot(s * (0.62 - 0.12 * u), s * (0.55 + 0.30 * u), stroke));
            }
        }
        IconKind::Link => {
            parts.push(ctx.box_shape(s * 0.14, s * 0.34, s * 0.40, s * 0.28, s * 0.14));
            parts.push(ctx.box_shape(s * 0.46, s * 0.34, s * 0.40, s * 0.28, s * 0.14));
            parts.push(ctx.bar(s * 0.36, half - stroke * 0.5, s * 0.28, stroke, stroke));
        }
        IconKind::Bookmark => {
            parts.push(ctx.box_shape(s * 0.26, s * 0.12, s * 0.48, s * 0.76, 2.0));
            if !ctx.filled() {
                for i in 0..=4 {
                    let u = i as f32 / 4.0;
                    parts.push(ctx.dot(s * (0.34 + 0.16 * u), s * (0.88 - 0.16 * u), stroke));
                    parts.push(ctx.dot(s * (0.66 - 0.16 * u), s * (0.88 - 0.16 * u), stroke));
                }
            }
        }
        IconKind::Tag => {
            parts.push(ctx.box_shape(s * 0.14, s * 0.34, s * 0.52, s * 0.32, 2.0));
            for i in 0..=4 {
                let u = i as f32 / 4.0;
                parts.push(ctx.dot(s * (0.60 + 0.18 * u), s * (0.38 + 0.12 * u), stroke));
                parts.push(ctx.dot(s * (0.60 + 0.18 * u), s * (0.62 - 0.12 * u), stroke));
            }
            parts.push(ctx.dot(s * 0.28, half, stroke * 1.3));
        }
        IconKind::Flag => {
            parts.push(ctx.bar(s * 0.24, s * 0.14, stroke, s * 0.72, stroke));
            parts.push(ctx.box_shape(s * 0.28, s * 0.16, s * 0.50, s * 0.36, 2.0));
        }
        IconKind::Lock | IconKind::Unlock => {
            parts.push(ctx.box_shape(s * 0.22, s * 0.44, s * 0.56, s * 0.42, 3.0));
            let shackle_x = if kind == IconKind::Unlock {
                s * 0.40
            } else {
                s * 0.32
            };
            parts.push(ctx.box_shape(shackle_x, s * 0.16, s * 0.36, s * 0.36, s * 0.18));
            if ctx.filled() || kind == IconKind::Lock {
                parts.push(ctx.surface_disc(shackle_x + s * 0.08, s * 0.28, s * 0.20));
            }
            parts.push(ctx.dot(half, s * 0.62, stroke * 1.2));
        }
        IconKind::Shield => {
            parts.push(ctx.box_shape(s * 0.22, s * 0.14, s * 0.56, s * 0.50, 3.0));
            for i in 0..=4 {
                let u = i as f32 / 4.0;
                parts.push(ctx.dot(s * (0.28 + 0.22 * u), s * (0.62 + 0.20 * u), stroke));
                parts.push(ctx.dot(s * (0.72 - 0.22 * u), s * (0.62 + 0.20 * u), stroke));
            }
        }
        IconKind::Key => {
            parts.push(ctx.circle(s * 0.12, s * 0.34, s * 0.36));
            if ctx.filled() {
                parts.push(ctx.surface_disc(s * 0.22, s * 0.44, s * 0.16));
            }
            parts.push(ctx.bar(s * 0.42, half - stroke * 0.5, s * 0.42, stroke, stroke));
            parts.push(ctx.bar(s * 0.70, half - stroke * 0.5, stroke, s * 0.18, stroke));
            parts.push(ctx.bar(s * 0.58, half - stroke * 0.5, stroke, s * 0.14, stroke));
        }
        IconKind::Sliders => {
            for (y, kx) in [(0.24_f32, 0.58), (0.50, 0.34), (0.76, 0.66)] {
                parts.push(ctx.bar(s * 0.14, s * y - stroke * 0.5, s * 0.72, stroke, stroke));
                parts.push(ctx.dot(s * kx, s * y, s * 0.16));
            }
        }
        IconKind::History | IconKind::RefreshCw => {
            parts.push(ctx.circle(s * 0.16, s * 0.16, s * 0.68));
            if ctx.filled() {
                parts.push(ctx.surface_disc(s * 0.30, s * 0.30, s * 0.40));
            }
            parts.push(ctx.bar(half - stroke * 0.5, s * 0.28, stroke, s * 0.24, stroke));
            parts.push(ctx.bar(
                half - stroke * 0.5,
                half - stroke * 0.5,
                s * 0.20,
                stroke,
                stroke,
            ));
            if kind == IconKind::RefreshCw {
                parts.push(ctx.bar(s * 0.62, s * 0.18, stroke * 1.2, s * 0.18, stroke));
                parts.push(ctx.bar(s * 0.18, s * 0.64, s * 0.18, stroke * 1.2, stroke));
            }
        }
        IconKind::GitBranch => {
            parts.push(ctx.dot(s * 0.28, s * 0.22, s * 0.16));
            parts.push(ctx.dot(s * 0.28, s * 0.78, s * 0.16));
            parts.push(ctx.dot(s * 0.72, s * 0.50, s * 0.16));
            parts.push(ctx.bar(s * 0.28 - stroke * 0.5, s * 0.28, stroke, s * 0.44, stroke));
            for i in 0..=4 {
                let u = i as f32 / 4.0;
                parts.push(ctx.dot(s * (0.32 + 0.32 * u), s * (0.40 + 0.08 * u), stroke));
            }
        }
        IconKind::Play => {
            for i in 0..=6 {
                let u = i as f32 / 6.0;
                let w = s * (0.12 + 0.28 * u);
                parts.push(ctx.bar(
                    s * 0.32,
                    s * (0.22 + 0.56 * u) - stroke * 0.5,
                    w,
                    stroke,
                    stroke,
                ));
            }
            if ctx.filled() {
                parts.push(ctx.bar(s * 0.34, s * 0.28, s * 0.36, s * 0.44, 2.0));
            }
        }
        IconKind::Pause => {
            parts.push(ctx.box_shape(s * 0.24, s * 0.20, s * 0.18, s * 0.60, 2.0));
            parts.push(ctx.box_shape(s * 0.58, s * 0.20, s * 0.18, s * 0.60, 2.0));
        }
        IconKind::Camera => {
            parts.push(ctx.box_shape(s * 0.10, s * 0.30, s * 0.80, s * 0.50, 3.0));
            parts.push(ctx.box_shape(s * 0.34, s * 0.18, s * 0.32, s * 0.18, 2.0));
            parts.push(ctx.circle(s * 0.34, s * 0.38, s * 0.32));
            if ctx.filled() {
                parts.push(ctx.surface_disc(s * 0.42, s * 0.46, s * 0.16));
            }
        }
        IconKind::Mic => {
            parts.push(ctx.box_shape(s * 0.36, s * 0.12, s * 0.28, s * 0.48, s * 0.14));
            parts.push(ctx.box_shape(s * 0.26, s * 0.42, s * 0.48, s * 0.28, s * 0.24));
            parts.push(ctx.bar(half - stroke * 0.5, s * 0.70, stroke, s * 0.16, stroke));
            parts.push(ctx.bar(s * 0.34, s * 0.82, s * 0.32, stroke, stroke));
        }
        IconKind::Volume2 => {
            parts.push(ctx.box_shape(s * 0.12, s * 0.36, s * 0.22, s * 0.28, 2.0));
            for i in 0..=4 {
                let u = i as f32 / 4.0;
                parts.push(ctx.dot(s * (0.34 + 0.08 * u), s * (0.28 + 0.22 * u), stroke));
                parts.push(ctx.dot(s * (0.34 + 0.08 * u), s * (0.72 - 0.22 * u), stroke));
            }
            parts.push(ctx.box_shape(s * 0.58, s * 0.28, s * 0.12, s * 0.44, s * 0.06));
            parts.push(ctx.box_shape(s * 0.74, s * 0.22, s * 0.12, s * 0.56, s * 0.06));
        }
        IconKind::Music => {
            parts.push(ctx.bar(s * 0.62, s * 0.18, stroke * 1.2, s * 0.52, stroke));
            parts.push(ctx.bar(s * 0.30, s * 0.30, stroke * 1.2, s * 0.40, stroke));
            parts.push(ctx.bar(s * 0.30, s * 0.28, s * 0.34, stroke, stroke));
            parts.push(ctx.circle(s * 0.18, s * 0.62, s * 0.24));
            parts.push(ctx.circle(s * 0.50, s * 0.52, s * 0.24));
        }
        IconKind::Activity => {
            let pts = [
                (0.10, 0.55),
                (0.28, 0.55),
                (0.38, 0.28),
                (0.52, 0.72),
                (0.64, 0.42),
                (0.78, 0.42),
                (0.90, 0.42),
            ];
            for w in pts.windows(2) {
                for i in 0..=3 {
                    let u = i as f32 / 3.0;
                    let x = w[0].0 + (w[1].0 - w[0].0) * u;
                    let y = w[0].1 + (w[1].1 - w[0].1) * u;
                    parts.push(ctx.dot(s * x, s * y, stroke));
                }
            }
        }
        IconKind::BarChart => {
            for (x, h) in [(0.18_f32, 0.36), (0.42, 0.56), (0.66, 0.44)] {
                parts.push(ctx.box_shape(s * x, s * (0.82 - h), s * 0.16, s * h, 1.5));
            }
        }
        IconKind::TrendingUp => {
            parts.push(ctx.bar(s * 0.14, s * 0.78, s * 0.72, stroke, stroke));
            for i in 0..=6 {
                let u = i as f32 / 6.0;
                parts.push(ctx.dot(s * (0.18 + 0.56 * u), s * (0.68 - 0.40 * u), stroke));
            }
            parts.push(ctx.bar(s * 0.62, s * 0.18, s * 0.20, stroke, stroke));
            parts.push(ctx.bar(s * 0.74, s * 0.18, stroke, s * 0.20, stroke));
        }
        _ => {}
    }
    parts
}
