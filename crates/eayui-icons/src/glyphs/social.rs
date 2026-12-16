//! Rounded-line people, social, messaging, location, and commerce glyphs.

use eayui_core::NodeId;

use super::IconKind;
use super::prim::Ctx;

pub(super) fn build(ctx: &mut Ctx<'_>, kind: IconKind) -> Vec<NodeId> {
    let mut p = Vec::new();
    let r_sm = ctx.r_sm();
    let r_md = ctx.r_md();
    match kind {
        IconKind::User => {
            p.push(ctx.circle(0.50, 0.30, 0.16));
            if ctx.filled() {
                p.push(ctx.rbox_corners(0.18, 0.56, 0.64, 0.28, [0.22, 0.22, 0.10, 0.10]));
            } else {
                p.push(ctx.arc(0.50, 0.86, 0.30, -162.0, 144.0));
            }
        }
        IconKind::Users => {
            p.push(ctx.circle(0.38, 0.32, 0.14));
            p.push(ctx.circle(0.68, 0.34, 0.11));
            if ctx.filled() {
                p.push(ctx.rbox_corners(0.14, 0.56, 0.48, 0.26, [0.20, 0.20, 0.08, 0.08]));
                p.push(ctx.rbox_corners(0.56, 0.58, 0.30, 0.24, [0.16, 0.16, 0.08, 0.08]));
            } else {
                p.push(ctx.arc(0.38, 0.84, 0.25, -162.0, 144.0));
                p.push(ctx.arc(0.66, 0.84, 0.22, -78.0, 62.0));
            }
        }
        IconKind::UserPlus => {
            p.push(ctx.circle(0.40, 0.32, 0.15));
            if ctx.filled() {
                p.push(ctx.rbox_corners(0.14, 0.56, 0.50, 0.26, [0.20, 0.20, 0.08, 0.08]));
            } else {
                p.push(ctx.arc(0.40, 0.86, 0.26, -162.0, 144.0));
            }
            p.push(ctx.seg((0.76, 0.36), (0.76, 0.62)));
            p.push(ctx.seg((0.63, 0.49), (0.89, 0.49)));
        }
        IconKind::UserCheck => {
            p.push(ctx.circle(0.40, 0.32, 0.15));
            if ctx.filled() {
                p.push(ctx.rbox_corners(0.14, 0.56, 0.50, 0.26, [0.20, 0.20, 0.08, 0.08]));
            } else {
                p.push(ctx.arc(0.40, 0.86, 0.26, -162.0, 144.0));
            }
            ctx.poly(&mut p, &[(0.64, 0.50), (0.73, 0.59), (0.88, 0.41)], false);
        }
        IconKind::Mail => {
            p.push(ctx.rbox(0.12, 0.22, 0.76, 0.56, r_md));
            let col = ctx.ink();
            ctx.poly_col(
                &mut p,
                &[(0.18, 0.30), (0.50, 0.54), (0.82, 0.30)],
                false,
                0.96,
                col,
            );
        }
        IconKind::Bell => {
            p.push(ctx.dot(0.50, 0.16, 0.04));
            if ctx.filled() {
                p.push(ctx.rbox_corners(0.24, 0.22, 0.52, 0.44, [0.26, 0.26, 0.06, 0.06]));
                p.push(ctx.seg((0.18, 0.68), (0.82, 0.68)));
            } else {
                p.push(ctx.arc(0.50, 0.44, 0.24, -180.0, 180.0));
                p.push(ctx.seg((0.26, 0.44), (0.22, 0.68)));
                p.push(ctx.seg((0.74, 0.44), (0.78, 0.68)));
                p.push(ctx.seg((0.18, 0.68), (0.82, 0.68)));
            }
            p.push(ctx.arc(0.50, 0.76, 0.09, 15.0, 150.0));
        }
        IconKind::Heart => {
            if ctx.filled() {
                p.push(ctx.dot(0.34, 0.36, 0.19));
                p.push(ctx.dot(0.66, 0.36, 0.19));
                p.push(ctx.tri((0.17, 0.44), (0.83, 0.44), (0.50, 0.82)));
            } else {
                p.push(ctx.arc(0.35, 0.36, 0.17, -185.0, 185.0));
                p.push(ctx.arc(0.65, 0.36, 0.17, -180.0, 185.0));
                p.push(ctx.seg((0.18, 0.40), (0.50, 0.80)));
                p.push(ctx.seg((0.82, 0.40), (0.50, 0.80)));
            }
        }
        IconKind::Star => {
            let pts = [
                (0.50, 0.14),
                (0.61, 0.37),
                (0.86, 0.40),
                (0.68, 0.58),
                (0.72, 0.83),
                (0.50, 0.71),
                (0.28, 0.83),
                (0.32, 0.58),
                (0.14, 0.40),
                (0.39, 0.37),
            ];
            if ctx.filled() {
                let c = (0.50, 0.51);
                for i in 0..pts.len() {
                    p.push(ctx.tri(c, pts[i], pts[(i + 1) % pts.len()]));
                }
            }
            ctx.poly(&mut p, &pts, true);
        }
        IconKind::ThumbsUp => {
            p.push(ctx.rbox(0.14, 0.44, 0.20, 0.38, 0.07));
            p.push(ctx.rbox_corners(0.36, 0.40, 0.48, 0.42, [0.06, 0.14, 0.14, 0.06]));
            p.push(ctx.rbox_corners(0.42, 0.16, 0.20, 0.28, [0.10, 0.10, 0.0, 0.0]));
        }
        IconKind::ThumbsDown => {
            p.push(ctx.rbox(0.66, 0.18, 0.20, 0.38, 0.07));
            p.push(ctx.rbox_corners(0.16, 0.18, 0.48, 0.42, [0.14, 0.06, 0.06, 0.14]));
            p.push(ctx.rbox_corners(0.38, 0.56, 0.20, 0.28, [0.0, 0.0, 0.10, 0.10]));
        }
        IconKind::MessageSquare => {
            p.push(ctx.rbox_corners(0.14, 0.16, 0.72, 0.54, [r_md, r_md, r_md, 0.04]));
            if ctx.filled() {
                p.push(ctx.tri((0.15, 0.68), (0.36, 0.68), (0.15, 0.85)));
            } else {
                ctx.poly(&mut p, &[(0.16, 0.68), (0.16, 0.84), (0.34, 0.70)], false);
            }
            p.push(ctx.detail_seg((0.32, 0.37), (0.68, 0.37)));
            p.push(ctx.detail_seg((0.32, 0.51), (0.54, 0.51)));
        }
        IconKind::MessageCircle => {
            if ctx.filled() {
                p.push(ctx.dot(0.50, 0.48, 0.35));
                p.push(ctx.tri((0.20, 0.62), (0.38, 0.76), (0.16, 0.84)));
            } else {
                p.push(ctx.arc(0.50, 0.48, 0.34, -220.0, 315.0));
                ctx.poly(&mut p, &[(0.22, 0.66), (0.17, 0.83), (0.36, 0.78)], false);
            }
            p.push(ctx.detail_dot(0.36, 0.48, 0.042));
            p.push(ctx.detail_dot(0.50, 0.48, 0.042));
            p.push(ctx.detail_dot(0.64, 0.48, 0.042));
        }
        IconKind::Send => {
            if ctx.filled() {
                p.push(ctx.tri((0.84, 0.16), (0.14, 0.44), (0.46, 0.54)));
                p.push(ctx.tri((0.84, 0.16), (0.56, 0.86), (0.46, 0.54)));
                p.push(ctx.detail_seg((0.46, 0.54), (0.76, 0.24)));
            } else {
                ctx.poly(
                    &mut p,
                    &[(0.84, 0.16), (0.16, 0.44), (0.46, 0.54), (0.56, 0.84)],
                    true,
                );
                p.push(ctx.seg((0.82, 0.18), (0.46, 0.54)));
            }
        }
        IconKind::Phone => {
            // Classic tilted rounded phone handset via smooth curve + ear/mouth caps
            p.push(ctx.arc(0.62, 0.38, 0.36, 95.0, 80.0));
            p.push(ctx.rbox(0.20, 0.16, 0.22, 0.24, 0.09));
            p.push(ctx.rbox(0.58, 0.60, 0.24, 0.22, 0.09));
        }
        IconKind::Globe => {
            p.push(ctx.circle(0.50, 0.50, 0.37));
            p.push(ctx.detail_seg((0.16, 0.50), (0.84, 0.50)));
            p.push(ctx.detail_seg((0.50, 0.16), (0.50, 0.84)));
            let col = ctx.ink();
            p.push(ctx.arc_styled(0.70, 0.50, 0.38, 130.0, 100.0, ctx.stroke * 0.9, col));
            p.push(ctx.arc_styled(0.30, 0.50, 0.38, -50.0, 100.0, ctx.stroke * 0.9, col));
        }
        IconKind::MapPin => {
            if ctx.filled() {
                p.push(ctx.dot(0.50, 0.38, 0.26));
                p.push(ctx.tri((0.26, 0.48), (0.74, 0.48), (0.50, 0.86)));
                p.push(ctx.dot_col(0.50, 0.38, 0.10, ctx.cut()));
            } else {
                p.push(ctx.arc(0.50, 0.38, 0.25, -205.0, 230.0));
                p.push(ctx.seg((0.28, 0.50), (0.50, 0.85)));
                p.push(ctx.seg((0.72, 0.50), (0.50, 0.85)));
                p.push(ctx.ring(0.50, 0.38, 0.09));
            }
        }
        IconKind::Link => {
            p.push(ctx.arc(0.32, 0.50, 0.16, 90.0, 180.0));
            p.push(ctx.seg((0.32, 0.34), (0.44, 0.34)));
            p.push(ctx.seg((0.32, 0.66), (0.44, 0.66)));
            p.push(ctx.arc(0.68, 0.50, 0.16, -90.0, 180.0));
            p.push(ctx.seg((0.56, 0.34), (0.68, 0.34)));
            p.push(ctx.seg((0.56, 0.66), (0.68, 0.66)));
            p.push(ctx.seg((0.36, 0.50), (0.64, 0.50)));
        }
        IconKind::Bookmark => {
            if ctx.filled() {
                p.push(ctx.rbox_corners(0.24, 0.14, 0.52, 0.68, [r_sm, r_sm, 0.0, 0.0]));
                p.push(ctx.tri_col((0.24, 0.84), (0.76, 0.84), (0.50, 0.66), ctx.cut()));
            } else {
                p.push(ctx.seg((0.32, 0.16), (0.68, 0.16)));
                p.push(ctx.arc(0.32, 0.24, 0.08, 180.0, 90.0));
                p.push(ctx.arc(0.68, 0.24, 0.08, -90.0, 90.0));
                ctx.poly(
                    &mut p,
                    &[
                        (0.24, 0.24),
                        (0.24, 0.84),
                        (0.50, 0.68),
                        (0.76, 0.84),
                        (0.76, 0.24),
                    ],
                    false,
                );
            }
        }
        IconKind::Tag => {
            let pts = [
                (0.18, 0.18),
                (0.48, 0.18),
                (0.84, 0.54),
                (0.54, 0.84),
                (0.18, 0.48),
            ];
            if ctx.filled() {
                p.push(ctx.tri(pts[0], pts[1], pts[2]));
                p.push(ctx.tri(pts[0], pts[2], pts[3]));
                p.push(ctx.tri(pts[0], pts[3], pts[4]));
            }
            ctx.poly(&mut p, &pts, true);
            p.push(ctx.detail_dot(0.34, 0.34, 0.055));
        }
        IconKind::Flag => {
            p.push(ctx.seg((0.22, 0.16), (0.22, 0.86)));
            p.push(ctx.rbox_corners(0.22, 0.18, 0.58, 0.38, [0.04, r_sm, r_sm, 0.04]));
        }
        IconKind::Smile => {
            p.push(ctx.circle(0.50, 0.50, 0.37));
            p.push(ctx.detail_dot(0.37, 0.41, 0.045));
            p.push(ctx.detail_dot(0.63, 0.41, 0.045));
            let col = ctx.ink();
            p.push(ctx.arc_styled(0.50, 0.52, 0.17, 25.0, 130.0, ctx.stroke * 0.96, col));
        }
        IconKind::AtSign => {
            p.push(ctx.circle(0.50, 0.50, 0.15));
            p.push(ctx.arc(0.50, 0.50, 0.35, 35.0, 325.0));
            p.push(ctx.seg((0.65, 0.36), (0.65, 0.56)));
            p.push(ctx.arc(0.75, 0.56, 0.10, 0.0, 180.0));
        }
        IconKind::CreditCard => {
            p.push(ctx.rbox(0.12, 0.22, 0.76, 0.56, r_md));
            p.push(ctx.detail_seg((0.16, 0.40), (0.84, 0.40)));
            p.push(ctx.detail_seg((0.24, 0.62), (0.44, 0.62)));
        }
        IconKind::Wallet => {
            p.push(ctx.rbox(0.14, 0.24, 0.72, 0.56, r_md));
            p.push(ctx.seg((0.20, 0.24), (0.66, 0.16)));
            p.push(ctx.rbox_opaque(0.60, 0.44, 0.26, 0.18, 0.07));
            p.push(ctx.detail_dot(0.71, 0.53, 0.038));
        }
        IconKind::ShoppingCart => {
            ctx.poly(
                &mut p,
                &[
                    (0.12, 0.20),
                    (0.24, 0.20),
                    (0.34, 0.62),
                    (0.76, 0.62),
                    (0.84, 0.32),
                    (0.28, 0.32),
                ],
                false,
            );
            if ctx.filled() {
                p.push(ctx.tri((0.28, 0.32), (0.84, 0.32), (0.76, 0.62)));
                p.push(ctx.tri((0.28, 0.32), (0.76, 0.62), (0.34, 0.62)));
            }
            p.push(ctx.circle(0.38, 0.78, 0.07));
            p.push(ctx.circle(0.72, 0.78, 0.07));
        }
        IconKind::ShoppingBag => {
            p.push(ctx.rbox_corners(0.18, 0.32, 0.64, 0.52, [0.06, 0.06, r_md, r_md]));
            p.push(ctx.arc(0.50, 0.34, 0.16, -180.0, 180.0));
        }
        IconKind::Receipt => {
            p.push(ctx.rbox_corners(0.20, 0.14, 0.60, 0.72, [r_sm, r_sm, 0.04, 0.04]));
            p.push(ctx.detail_seg((0.34, 0.34), (0.66, 0.34)));
            p.push(ctx.detail_seg((0.34, 0.50), (0.66, 0.50)));
            p.push(ctx.detail_seg((0.34, 0.66), (0.52, 0.66)));
        }
        IconKind::DollarSign => {
            p.push(ctx.seg((0.50, 0.12), (0.50, 0.88)));
            p.push(ctx.arc(0.50, 0.35, 0.15, 90.0, 235.0));
            p.push(ctx.arc(0.50, 0.65, 0.15, -90.0, 235.0));
        }
        IconKind::Percent => {
            p.push(ctx.seg((0.76, 0.24), (0.24, 0.76)));
            p.push(ctx.circle(0.30, 0.30, 0.11));
            p.push(ctx.circle(0.70, 0.70, 0.11));
        }
        IconKind::Gift => {
            p.push(ctx.rbox(0.14, 0.34, 0.72, 0.16, 0.06));
            p.push(ctx.rbox_corners(0.20, 0.50, 0.60, 0.34, [0.0, 0.0, r_sm, r_sm]));
            p.push(ctx.detail_seg((0.50, 0.34), (0.50, 0.84)));
            p.push(ctx.ring(0.40, 0.24, 0.10));
            p.push(ctx.ring(0.60, 0.24, 0.10));
        }
        IconKind::Award => {
            p.push(ctx.circle(0.50, 0.38, 0.24));
            ctx.poly(
                &mut p,
                &[
                    (0.36, 0.58),
                    (0.30, 0.86),
                    (0.50, 0.76),
                    (0.70, 0.86),
                    (0.64, 0.58),
                ],
                false,
            );
        }
        _ => {}
    }
    p
}
