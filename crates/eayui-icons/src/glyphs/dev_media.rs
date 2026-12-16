//! Rounded-line developer, Git, AI, audio, video, and media glyphs.

use eayui_core::NodeId;

use super::IconKind;
use super::prim::Ctx;

pub(super) fn build(ctx: &mut Ctx<'_>, kind: IconKind) -> Vec<NodeId> {
    let mut p = Vec::new();
    let r_sm = ctx.r_sm();
    let r_md = ctx.r_md();
    match kind {
        IconKind::Command => {
            p.push(ctx.rbox(0.35, 0.35, 0.30, 0.30, 0.04));
            p.push(ctx.rbox_corners(0.14, 0.14, 0.23, 0.23, [0.11, 0.11, 0.0, 0.11]));
            p.push(ctx.rbox_corners(0.63, 0.14, 0.23, 0.23, [0.11, 0.11, 0.11, 0.0]));
            p.push(ctx.rbox_corners(0.14, 0.63, 0.23, 0.23, [0.11, 0.0, 0.11, 0.11]));
            p.push(ctx.rbox_corners(0.63, 0.63, 0.23, 0.23, [0.0, 0.11, 0.11, 0.11]));
        }
        IconKind::Sparkles => {
            draw_sparkle(&mut p, ctx, 0.44, 0.50, 0.30);
            draw_sparkle(&mut p, ctx, 0.78, 0.24, 0.13);
            p.push(ctx.dot(0.78, 0.74, 0.048));
        }
        IconKind::Cpu => {
            p.push(ctx.rbox(0.24, 0.24, 0.52, 0.52, r_sm));
            p.push(ctx.rbox_opaque(0.38, 0.38, 0.24, 0.24, 0.06));
            for t in [0.38_f32, 0.62] {
                p.push(ctx.seg((t, 0.12), (t, 0.23)));
                p.push(ctx.seg((t, 0.77), (t, 0.88)));
                p.push(ctx.seg((0.12, t), (0.23, t)));
                p.push(ctx.seg((0.77, t), (0.88, t)));
            }
        }
        IconKind::Terminal => {
            p.push(ctx.rbox(0.12, 0.18, 0.76, 0.64, r_md));
            let col = ctx.ink();
            ctx.poly_col(
                &mut p,
                &[(0.28, 0.38), (0.42, 0.50), (0.28, 0.62)],
                false,
                0.96,
                col,
            );
            p.push(ctx.detail_seg((0.48, 0.62), (0.72, 0.62)));
        }
        IconKind::Code => {
            ctx.poly(&mut p, &[(0.34, 0.28), (0.14, 0.50), (0.34, 0.72)], false);
            ctx.poly(&mut p, &[(0.66, 0.28), (0.86, 0.50), (0.66, 0.72)], false);
            p.push(ctx.seg((0.56, 0.22), (0.44, 0.78)));
        }
        IconKind::Braces => {
            // Smooth rounded curly braces `{ }`
            ctx.poly(
                &mut p,
                &[
                    (0.36, 0.18),
                    (0.26, 0.24),
                    (0.26, 0.44),
                    (0.16, 0.50),
                    (0.26, 0.56),
                    (0.26, 0.76),
                    (0.36, 0.82),
                ],
                false,
            );
            ctx.poly(
                &mut p,
                &[
                    (0.64, 0.18),
                    (0.74, 0.24),
                    (0.74, 0.44),
                    (0.84, 0.50),
                    (0.74, 0.56),
                    (0.74, 0.76),
                    (0.64, 0.82),
                ],
                false,
            );
        }
        IconKind::Bug => {
            p.push(ctx.rbox(0.32, 0.32, 0.36, 0.48, 0.18));
            p.push(ctx.arc(0.50, 0.30, 0.12, -180.0, 180.0));
            p.push(ctx.detail_seg((0.50, 0.40), (0.50, 0.74)));
            for y in [0.44_f32, 0.60, 0.74] {
                p.push(ctx.seg((0.16, y), (0.30, y)));
                p.push(ctx.seg((0.70, y), (0.84, y)));
            }
            p.push(ctx.seg((0.36, 0.14), (0.43, 0.22)));
            p.push(ctx.seg((0.64, 0.14), (0.57, 0.22)));
        }
        IconKind::Bot => {
            p.push(ctx.seg((0.50, 0.16), (0.50, 0.30)));
            p.push(ctx.dot(0.50, 0.15, 0.048));
            p.push(ctx.rbox(0.16, 0.30, 0.68, 0.52, r_md));
            p.push(ctx.seg((0.10, 0.50), (0.15, 0.50)));
            p.push(ctx.seg((0.85, 0.50), (0.90, 0.50)));
            p.push(ctx.detail_dot(0.37, 0.52, 0.05));
            p.push(ctx.detail_dot(0.63, 0.52, 0.05));
            p.push(ctx.detail_seg((0.38, 0.68), (0.62, 0.68)));
        }
        IconKind::Wand => {
            p.push(ctx.seg((0.18, 0.82), (0.74, 0.26)));
            p.push(ctx.seg((0.58, 0.30), (0.70, 0.42)));
            draw_sparkle(&mut p, ctx, 0.32, 0.28, 0.12);
            p.push(ctx.dot(0.80, 0.58, 0.045));
            p.push(ctx.dot(0.54, 0.16, 0.04));
        }
        IconKind::Rocket => {
            let body = [
                (0.82, 0.18),
                (0.68, 0.52),
                (0.48, 0.72),
                (0.28, 0.52),
                (0.48, 0.32),
            ];
            if ctx.filled() {
                p.push(ctx.tri(body[0], body[1], body[4]));
                p.push(ctx.tri(body[1], body[2], body[3]));
                p.push(ctx.tri(body[1], body[3], body[4]));
            }
            ctx.poly(&mut p, &body, true);
            p.push(ctx.detail_dot(0.58, 0.42, 0.055));
            p.push(ctx.seg((0.28, 0.72), (0.18, 0.82)));
            p.push(ctx.seg((0.36, 0.80), (0.28, 0.86)));
        }
        IconKind::QrCode => {
            p.push(ctx.rbox(0.14, 0.14, 0.30, 0.30, 0.07));
            p.push(ctx.rbox(0.56, 0.14, 0.30, 0.30, 0.07));
            p.push(ctx.rbox(0.14, 0.56, 0.30, 0.30, 0.07));
            p.push(ctx.dot(0.62, 0.62, 0.06));
            p.push(ctx.dot(0.80, 0.62, 0.06));
            p.push(ctx.dot(0.62, 0.80, 0.06));
            p.push(ctx.dot(0.80, 0.80, 0.06));
        }
        IconKind::Database => {
            p.push(ctx.rbox(0.18, 0.14, 0.64, 0.22, 0.11));
            p.push(ctx.rbox(0.18, 0.39, 0.64, 0.22, 0.11));
            p.push(ctx.rbox(0.18, 0.64, 0.64, 0.22, 0.11));
        }
        IconKind::Server => {
            p.push(ctx.rbox(0.14, 0.16, 0.72, 0.30, r_sm));
            p.push(ctx.rbox(0.14, 0.54, 0.72, 0.30, r_sm));
            p.push(ctx.detail_dot(0.28, 0.31, 0.044));
            p.push(ctx.detail_dot(0.28, 0.69, 0.044));
            p.push(ctx.detail_seg((0.44, 0.31), (0.72, 0.31)));
            p.push(ctx.detail_seg((0.44, 0.69), (0.72, 0.69)));
        }
        IconKind::GitHub => {
            p.push(ctx.rect_fill(0.22, 0.12, 0.17, 0.20, 0.06, ctx.fg));
            p.push(ctx.rect_fill(0.61, 0.12, 0.17, 0.20, 0.06, ctx.fg));
            p.push(ctx.rect_fill(0.16, 0.20, 0.68, 0.44, 0.22, ctx.fg));
            p.push(ctx.rect_fill(0.34, 0.58, 0.32, 0.30, 0.10, ctx.fg));
            p.push(ctx.seg((0.14, 0.72), (0.34, 0.76)));
        }
        IconKind::GitBranch => {
            p.push(ctx.circle(0.28, 0.24, 0.10));
            p.push(ctx.circle(0.28, 0.76, 0.10));
            p.push(ctx.circle(0.72, 0.30, 0.10));
            p.push(ctx.seg((0.28, 0.34), (0.28, 0.66)));
            p.push(ctx.arc(0.50, 0.42, 0.22, 0.0, 90.0));
            p.push(ctx.seg((0.50, 0.64), (0.36, 0.68)));
        }
        IconKind::GitCommit => {
            p.push(ctx.seg((0.12, 0.50), (0.35, 0.50)));
            p.push(ctx.seg((0.65, 0.50), (0.88, 0.50)));
            p.push(ctx.circle(0.50, 0.50, 0.15));
        }
        IconKind::GitPullRequest => {
            p.push(ctx.circle(0.28, 0.24, 0.10));
            p.push(ctx.circle(0.28, 0.76, 0.10));
            p.push(ctx.circle(0.72, 0.76, 0.10));
            p.push(ctx.seg((0.28, 0.34), (0.28, 0.66)));
            p.push(ctx.seg((0.56, 0.24), (0.64, 0.24)));
            p.push(ctx.arc(0.62, 0.34, 0.10, -90.0, 90.0));
            p.push(ctx.seg((0.72, 0.34), (0.72, 0.66)));
            ctx.poly(&mut p, &[(0.62, 0.16), (0.54, 0.24), (0.62, 0.32)], false);
        }
        IconKind::GitMerge => {
            p.push(ctx.circle(0.28, 0.24, 0.10));
            p.push(ctx.circle(0.28, 0.76, 0.10));
            p.push(ctx.circle(0.72, 0.70, 0.10));
            p.push(ctx.seg((0.28, 0.34), (0.28, 0.66)));
            p.push(ctx.arc(0.54, 0.46, 0.24, 100.0, 80.0));
        }
        IconKind::Play => {
            let tri = [(0.26, 0.18), (0.82, 0.50), (0.26, 0.82)];
            if ctx.filled() {
                p.push(ctx.tri(tri[0], tri[1], tri[2]));
            }
            ctx.poly(&mut p, &tri, true);
        }
        IconKind::Pause => {
            p.push(ctx.rbox(0.22, 0.18, 0.20, 0.64, 0.08));
            p.push(ctx.rbox(0.58, 0.18, 0.20, 0.64, 0.08));
        }
        IconKind::Stop => {
            p.push(ctx.rbox(0.20, 0.20, 0.60, 0.60, r_md));
        }
        IconKind::SkipBack => {
            p.push(ctx.seg((0.22, 0.22), (0.22, 0.78)));
            let tri = [(0.78, 0.22), (0.36, 0.50), (0.78, 0.78)];
            if ctx.filled() {
                p.push(ctx.tri(tri[0], tri[1], tri[2]));
            }
            ctx.poly(&mut p, &tri, true);
        }
        IconKind::SkipForward => {
            p.push(ctx.seg((0.78, 0.22), (0.78, 0.78)));
            let tri = [(0.22, 0.22), (0.64, 0.50), (0.22, 0.78)];
            if ctx.filled() {
                p.push(ctx.tri(tri[0], tri[1], tri[2]));
            }
            ctx.poly(&mut p, &tri, true);
        }
        IconKind::Camera => {
            p.push(ctx.rbox_corners(0.32, 0.18, 0.36, 0.16, [0.07, 0.07, 0.0, 0.0]));
            p.push(ctx.rbox(0.12, 0.30, 0.76, 0.52, r_md));
            if ctx.filled() {
                p.push(ctx.dot_col(0.50, 0.56, 0.15, ctx.cut()));
                p.push(ctx.dot(0.50, 0.56, 0.08));
            } else {
                p.push(ctx.ring(0.50, 0.56, 0.14));
            }
        }
        IconKind::Video => {
            p.push(ctx.rbox(0.10, 0.26, 0.54, 0.48, r_md));
            let cone = [(0.64, 0.42), (0.88, 0.28), (0.88, 0.72), (0.64, 0.58)];
            if ctx.filled() {
                p.push(ctx.tri(cone[0], cone[1], cone[2]));
                p.push(ctx.tri(cone[0], cone[2], cone[3]));
            }
            ctx.poly(&mut p, &cone, true);
        }
        IconKind::Film => {
            p.push(ctx.rbox(0.14, 0.16, 0.72, 0.68, r_sm));
            p.push(ctx.detail_seg((0.32, 0.20), (0.32, 0.80)));
            p.push(ctx.detail_seg((0.68, 0.20), (0.68, 0.80)));
            p.push(ctx.detail_seg((0.18, 0.50), (0.82, 0.50)));
            p.push(ctx.detail_seg((0.18, 0.34), (0.30, 0.34)));
            p.push(ctx.detail_seg((0.18, 0.66), (0.30, 0.66)));
            p.push(ctx.detail_seg((0.70, 0.34), (0.82, 0.34)));
            p.push(ctx.detail_seg((0.70, 0.66), (0.82, 0.66)));
        }
        IconKind::Mic => {
            p.push(ctx.rbox(0.36, 0.14, 0.28, 0.44, 0.14));
            p.push(ctx.arc(0.50, 0.48, 0.24, 0.0, 180.0));
            p.push(ctx.seg((0.50, 0.72), (0.50, 0.86)));
            p.push(ctx.seg((0.34, 0.86), (0.66, 0.86)));
        }
        IconKind::Headphones => {
            p.push(ctx.arc(0.50, 0.54, 0.34, -180.0, 180.0));
            p.push(ctx.rbox(0.12, 0.54, 0.18, 0.28, 0.08));
            p.push(ctx.rbox(0.70, 0.54, 0.18, 0.28, 0.08));
        }
        IconKind::Volume2 | IconKind::Volume1 | IconKind::VolumeX => {
            let speaker = [
                (0.14, 0.38),
                (0.30, 0.38),
                (0.50, 0.22),
                (0.50, 0.78),
                (0.30, 0.62),
                (0.14, 0.62),
            ];
            if ctx.filled() {
                p.push(ctx.rect_fill(0.14, 0.38, 0.18, 0.24, 0.05, ctx.fg));
                p.push(ctx.tri((0.28, 0.50), (0.50, 0.22), (0.50, 0.78)));
            }
            ctx.poly(&mut p, &speaker, true);
            match kind {
                IconKind::Volume2 => {
                    p.push(ctx.arc(0.50, 0.50, 0.18, -45.0, 90.0));
                    p.push(ctx.arc(0.50, 0.50, 0.32, -48.0, 96.0));
                }
                IconKind::Volume1 => {
                    p.push(ctx.arc(0.50, 0.50, 0.20, -45.0, 90.0));
                }
                IconKind::VolumeX => {
                    p.push(ctx.seg((0.66, 0.38), (0.86, 0.62)));
                    p.push(ctx.seg((0.86, 0.38), (0.66, 0.62)));
                }
                _ => {}
            }
        }
        IconKind::Music => {
            p.push(ctx.seg((0.36, 0.70), (0.36, 0.26)));
            p.push(ctx.seg((0.76, 0.62), (0.76, 0.18)));
            p.push(ctx.seg((0.36, 0.26), (0.76, 0.18)));
            p.push(ctx.circle(0.26, 0.72, 0.11));
            p.push(ctx.circle(0.66, 0.64, 0.11));
        }
        _ => {}
    }
    p
}

fn draw_sparkle(p: &mut Vec<NodeId>, ctx: &mut Ctx<'_>, cx: f32, cy: f32, r: f32) {
    let k = r * 0.28;
    let pts = [
        (cx, cy - r),
        (cx + k, cy - k),
        (cx + r, cy),
        (cx + k, cy + k),
        (cx, cy + r),
        (cx - k, cy + k),
        (cx - r, cy),
        (cx - k, cy - k),
    ];
    if ctx.filled() {
        for i in 0..pts.len() {
            p.push(ctx.tri((cx, cy), pts[i], pts[(i + 1) % pts.len()]));
        }
    }
    ctx.poly(p, &pts, true);
}
