//! Rounded-line action, mark, search, clipboard, and rich-text editor glyphs.

use eayui_core::NodeId;

use super::IconKind;
use super::prim::Ctx;

pub(super) fn build(ctx: &mut Ctx<'_>, kind: IconKind) -> Vec<NodeId> {
    let mut p = Vec::new();
    let r_sm = ctx.r_sm();
    let r_md = ctx.r_md();
    match kind {
        IconKind::Plus => {
            p.push(ctx.seg((0.50, 0.20), (0.50, 0.80)));
            p.push(ctx.seg((0.20, 0.50), (0.80, 0.50)));
        }
        IconKind::Minus => {
            p.push(ctx.seg((0.20, 0.50), (0.80, 0.50)));
        }
        IconKind::Check => {
            ctx.poly(&mut p, &[(0.20, 0.53), (0.41, 0.74), (0.82, 0.28)], false);
        }
        IconKind::Close => {
            p.push(ctx.seg((0.24, 0.24), (0.76, 0.76)));
            p.push(ctx.seg((0.76, 0.24), (0.24, 0.76)));
        }
        IconKind::CircleCheck => {
            p.push(ctx.circle(0.50, 0.50, 0.37));
            let col = ctx.ink();
            ctx.poly_col(
                &mut p,
                &[(0.34, 0.52), (0.45, 0.63), (0.68, 0.39)],
                false,
                0.96,
                col,
            );
        }
        IconKind::CircleX => {
            p.push(ctx.circle(0.50, 0.50, 0.37));
            p.push(ctx.detail_seg((0.37, 0.37), (0.63, 0.63)));
            p.push(ctx.detail_seg((0.63, 0.37), (0.37, 0.63)));
        }
        IconKind::CircleHelp => {
            p.push(ctx.circle(0.50, 0.50, 0.37));
            let col = ctx.ink();
            p.push(ctx.arc_styled(0.50, 0.38, 0.10, -170.0, 240.0, ctx.stroke * 0.94, col));
            p.push(ctx.detail_seg((0.50, 0.49), (0.50, 0.55)));
            p.push(ctx.detail_dot(0.50, 0.67, 0.045));
        }
        IconKind::CirclePlus => {
            p.push(ctx.circle(0.50, 0.50, 0.37));
            p.push(ctx.detail_seg((0.50, 0.34), (0.50, 0.66)));
            p.push(ctx.detail_seg((0.34, 0.50), (0.66, 0.50)));
        }
        IconKind::CircleMinus => {
            p.push(ctx.circle(0.50, 0.50, 0.37));
            p.push(ctx.detail_seg((0.34, 0.50), (0.66, 0.50)));
        }
        IconKind::CircleAlert => {
            p.push(ctx.circle(0.50, 0.50, 0.37));
            p.push(ctx.detail_seg((0.50, 0.32), (0.50, 0.53)));
            p.push(ctx.detail_dot(0.50, 0.66, 0.046));
        }
        IconKind::Ban => {
            p.push(ctx.circle(0.50, 0.50, 0.37));
            p.push(ctx.detail_seg((0.26, 0.26), (0.74, 0.74)));
        }
        IconKind::Search | IconKind::ZoomIn | IconKind::ZoomOut => {
            p.push(ctx.circle(0.44, 0.44, 0.29));
            p.push(ctx.seg((0.66, 0.66), (0.85, 0.85)));
            if kind == IconKind::ZoomIn {
                p.push(ctx.detail_seg((0.44, 0.32), (0.44, 0.56)));
                p.push(ctx.detail_seg((0.32, 0.44), (0.56, 0.44)));
            } else if kind == IconKind::ZoomOut {
                p.push(ctx.detail_seg((0.32, 0.44), (0.56, 0.44)));
            }
        }
        IconKind::Copy => {
            p.push(ctx.rbox(0.14, 0.14, 0.52, 0.56, r_sm));
            p.push(ctx.rbox_opaque(0.34, 0.32, 0.52, 0.54, r_sm));
        }
        IconKind::Pencil => {
            // Angled rounded pencil body
            ctx.poly(
                &mut p,
                &[
                    (0.18, 0.82),
                    (0.24, 0.62),
                    (0.68, 0.18),
                    (0.82, 0.32),
                    (0.38, 0.76),
                ],
                true,
            );
            p.push(ctx.seg((0.58, 0.28), (0.72, 0.42)));
            if ctx.filled() {
                p.push(ctx.tri((0.24, 0.62), (0.68, 0.18), (0.82, 0.32)));
                p.push(ctx.tri((0.24, 0.62), (0.82, 0.32), (0.38, 0.76)));
                p.push(ctx.tri((0.18, 0.82), (0.24, 0.62), (0.38, 0.76)));
                p.push(ctx.detail_seg((0.58, 0.28), (0.72, 0.42)));
            }
        }
        IconKind::Save => {
            p.push(ctx.rbox_corners(0.16, 0.16, 0.68, 0.68, [r_sm, 0.22, r_sm, r_sm]));
            if ctx.filled() {
                p.push(ctx.rect_fill(0.30, 0.20, 0.32, 0.20, 0.05, ctx.cut()));
                p.push(ctx.rect_fill(0.30, 0.54, 0.40, 0.26, 0.06, ctx.cut()));
            } else {
                p.push(ctx.rbox(0.30, 0.16, 0.34, 0.24, 0.06));
                p.push(ctx.rbox(0.30, 0.54, 0.40, 0.30, 0.08));
            }
        }
        IconKind::Clipboard => {
            p.push(ctx.rbox(0.18, 0.20, 0.64, 0.68, r_md));
            p.push(ctx.rbox_opaque(0.32, 0.11, 0.36, 0.17, 0.08));
            p.push(ctx.detail_seg((0.34, 0.46), (0.66, 0.46)));
            p.push(ctx.detail_seg((0.34, 0.62), (0.56, 0.62)));
        }
        IconKind::Scissors => {
            p.push(ctx.circle(0.26, 0.28, 0.11));
            p.push(ctx.circle(0.26, 0.72, 0.11));
            p.push(ctx.seg((0.35, 0.35), (0.82, 0.74)));
            p.push(ctx.seg((0.35, 0.65), (0.82, 0.26)));
        }
        IconKind::Paperclip => {
            // Graceful tilted capsule paperclip using vertical rounded arcs + segments
            p.push(ctx.seg((0.32, 0.32), (0.32, 0.64)));
            p.push(ctx.arc(0.50, 0.64, 0.18, 0.0, 180.0));
            p.push(ctx.seg((0.68, 0.64), (0.68, 0.30)));
            p.push(ctx.arc(0.56, 0.30, 0.12, -180.0, 180.0));
            p.push(ctx.seg((0.44, 0.30), (0.44, 0.60)));
        }
        IconKind::Filter => {
            if ctx.filled() {
                p.push(ctx.tri((0.16, 0.22), (0.84, 0.22), (0.50, 0.60)));
                p.push(ctx.seg((0.50, 0.52), (0.50, 0.80)));
            }
            ctx.poly(
                &mut p,
                &[
                    (0.16, 0.22),
                    (0.84, 0.22),
                    (0.56, 0.54),
                    (0.56, 0.78),
                    (0.44, 0.84),
                    (0.44, 0.54),
                ],
                true,
            );
        }
        IconKind::LogIn => {
            p.push(ctx.seg((0.56, 0.18), (0.72, 0.18)));
            p.push(ctx.arc(0.72, 0.28, 0.10, -90.0, 90.0));
            p.push(ctx.seg((0.82, 0.28), (0.82, 0.72)));
            p.push(ctx.arc(0.72, 0.72, 0.10, 0.0, 90.0));
            p.push(ctx.seg((0.72, 0.82), (0.56, 0.82)));
            p.push(ctx.seg((0.16, 0.50), (0.62, 0.50)));
            ctx.poly(&mut p, &[(0.44, 0.32), (0.62, 0.50), (0.44, 0.68)], false);
        }
        IconKind::LogOut => {
            p.push(ctx.seg((0.44, 0.18), (0.28, 0.18)));
            p.push(ctx.arc(0.28, 0.28, 0.10, 180.0, 90.0));
            p.push(ctx.seg((0.18, 0.28), (0.18, 0.72)));
            p.push(ctx.arc(0.28, 0.72, 0.10, 90.0, 90.0));
            p.push(ctx.seg((0.28, 0.82), (0.44, 0.82)));
            p.push(ctx.seg((0.42, 0.50), (0.84, 0.50)));
            ctx.poly(&mut p, &[(0.66, 0.32), (0.84, 0.50), (0.66, 0.68)], false);
        }
        IconKind::Hash => {
            p.push(ctx.seg((0.18, 0.36), (0.82, 0.36)));
            p.push(ctx.seg((0.18, 0.64), (0.82, 0.64)));
            p.push(ctx.seg((0.42, 0.18), (0.34, 0.82)));
            p.push(ctx.seg((0.66, 0.18), (0.58, 0.82)));
        }
        IconKind::Bold => {
            let mult = if ctx.filled() { 1.35 } else { 1.15 };
            p.push(ctx.seg_w((0.30, 0.20), (0.30, 0.80), mult));
            p.push(ctx.seg_w((0.30, 0.20), (0.54, 0.20), mult));
            p.push(ctx.arc_styled(0.54, 0.34, 0.14, -90.0, 180.0, ctx.stroke * mult, ctx.fg));
            p.push(ctx.seg_w((0.30, 0.48), (0.58, 0.48), mult));
            p.push(ctx.arc_styled(0.58, 0.64, 0.16, -90.0, 180.0, ctx.stroke * mult, ctx.fg));
            p.push(ctx.seg_w((0.30, 0.80), (0.58, 0.80), mult));
        }
        IconKind::Italic => {
            p.push(ctx.seg((0.42, 0.20), (0.74, 0.20)));
            p.push(ctx.seg((0.26, 0.80), (0.58, 0.80)));
            p.push(ctx.seg((0.58, 0.20), (0.42, 0.80)));
        }
        IconKind::Underline => {
            p.push(ctx.seg((0.28, 0.20), (0.28, 0.46)));
            p.push(ctx.arc(0.50, 0.46, 0.22, 0.0, 180.0));
            p.push(ctx.seg((0.72, 0.46), (0.72, 0.20)));
            p.push(ctx.seg((0.20, 0.82), (0.80, 0.82)));
        }
        IconKind::AlignLeft => {
            p.push(ctx.seg((0.16, 0.26), (0.84, 0.26)));
            p.push(ctx.seg((0.16, 0.50), (0.62, 0.50)));
            p.push(ctx.seg((0.16, 0.74), (0.76, 0.74)));
        }
        IconKind::AlignCenter => {
            p.push(ctx.seg((0.16, 0.26), (0.84, 0.26)));
            p.push(ctx.seg((0.28, 0.50), (0.72, 0.50)));
            p.push(ctx.seg((0.22, 0.74), (0.78, 0.74)));
        }
        IconKind::AlignRight => {
            p.push(ctx.seg((0.16, 0.26), (0.84, 0.26)));
            p.push(ctx.seg((0.38, 0.50), (0.84, 0.50)));
            p.push(ctx.seg((0.24, 0.74), (0.84, 0.74)));
        }
        IconKind::List => {
            for y in [0.26_f32, 0.50, 0.74] {
                p.push(ctx.dot(0.20, y, 0.055));
                p.push(ctx.seg((0.36, y), (0.84, y)));
            }
        }
        IconKind::Quote => {
            for x in [0.16_f32, 0.56] {
                p.push(ctx.rbox(x, 0.26, 0.28, 0.28, 0.09));
                p.push(ctx.arc(x + 0.08, 0.54, 0.20, 0.0, 90.0));
            }
        }
        _ => {}
    }
    p
}
