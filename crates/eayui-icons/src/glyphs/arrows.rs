//! Rounded-line chevron, arrow, rotation, and history glyphs.

use eayui_core::NodeId;

use super::IconKind;
use super::prim::Ctx;

pub(super) fn build(ctx: &mut Ctx<'_>, kind: IconKind) -> Vec<NodeId> {
    let mut p = Vec::new();
    match kind {
        IconKind::ChevronDown => {
            ctx.poly(&mut p, &[(0.24, 0.38), (0.50, 0.64), (0.76, 0.38)], false);
        }
        IconKind::ChevronUp => ctx.poly(&mut p, &[(0.24, 0.62), (0.50, 0.36), (0.76, 0.62)], false),
        IconKind::ChevronRight => {
            ctx.poly(&mut p, &[(0.38, 0.24), (0.64, 0.50), (0.38, 0.76)], false);
        }
        IconKind::ChevronLeft => {
            ctx.poly(&mut p, &[(0.62, 0.24), (0.36, 0.50), (0.62, 0.76)], false);
        }
        IconKind::ChevronsLeft => {
            ctx.poly(&mut p, &[(0.48, 0.26), (0.24, 0.50), (0.48, 0.74)], false);
            ctx.poly(&mut p, &[(0.76, 0.26), (0.52, 0.50), (0.76, 0.74)], false);
        }
        IconKind::ChevronsRight => {
            ctx.poly(&mut p, &[(0.24, 0.26), (0.48, 0.50), (0.24, 0.74)], false);
            ctx.poly(&mut p, &[(0.52, 0.26), (0.76, 0.50), (0.52, 0.74)], false);
        }
        IconKind::ChevronsUp => {
            ctx.poly(&mut p, &[(0.26, 0.48), (0.50, 0.24), (0.74, 0.48)], false);
            ctx.poly(&mut p, &[(0.26, 0.76), (0.50, 0.52), (0.74, 0.76)], false);
        }
        IconKind::ChevronsDown => {
            ctx.poly(&mut p, &[(0.26, 0.24), (0.50, 0.48), (0.74, 0.24)], false);
            ctx.poly(&mut p, &[(0.26, 0.52), (0.50, 0.76), (0.74, 0.52)], false);
        }
        IconKind::ArrowRight => {
            p.push(ctx.seg((0.18, 0.50), (0.80, 0.50)));
            if ctx.filled() {
                p.push(ctx.tri((0.56, 0.24), (0.84, 0.50), (0.56, 0.76)));
            } else {
                ctx.poly(&mut p, &[(0.54, 0.24), (0.80, 0.50), (0.54, 0.76)], false);
            }
        }
        IconKind::ArrowLeft => {
            p.push(ctx.seg((0.82, 0.50), (0.20, 0.50)));
            if ctx.filled() {
                p.push(ctx.tri((0.44, 0.24), (0.16, 0.50), (0.44, 0.76)));
            } else {
                ctx.poly(&mut p, &[(0.46, 0.24), (0.20, 0.50), (0.46, 0.76)], false);
            }
        }
        IconKind::ArrowUp => {
            p.push(ctx.seg((0.50, 0.82), (0.50, 0.20)));
            if ctx.filled() {
                p.push(ctx.tri((0.24, 0.44), (0.50, 0.16), (0.76, 0.44)));
            } else {
                ctx.poly(&mut p, &[(0.24, 0.46), (0.50, 0.20), (0.76, 0.46)], false);
            }
        }
        IconKind::ArrowDown => {
            p.push(ctx.seg((0.50, 0.18), (0.50, 0.80)));
            if ctx.filled() {
                p.push(ctx.tri((0.24, 0.56), (0.50, 0.84), (0.76, 0.56)));
            } else {
                ctx.poly(&mut p, &[(0.24, 0.54), (0.50, 0.80), (0.76, 0.54)], false);
            }
        }
        IconKind::ArrowUpRight => {
            p.push(ctx.seg((0.26, 0.74), (0.74, 0.26)));
            ctx.poly(&mut p, &[(0.34, 0.26), (0.74, 0.26), (0.74, 0.66)], false);
        }
        IconKind::ArrowDownLeft => {
            p.push(ctx.seg((0.74, 0.26), (0.26, 0.74)));
            ctx.poly(&mut p, &[(0.66, 0.74), (0.26, 0.74), (0.26, 0.34)], false);
        }
        IconKind::CornerDownLeft => {
            // Vertical drop into rounded bottom-right corner then left arrow
            p.push(ctx.seg((0.78, 0.22), (0.78, 0.48)));
            p.push(ctx.arc(0.64, 0.48, 0.14, 0.0, 90.0));
            p.push(ctx.seg((0.64, 0.62), (0.22, 0.62)));
            ctx.poly(&mut p, &[(0.38, 0.46), (0.22, 0.62), (0.38, 0.78)], false);
        }
        IconKind::CornerUpLeft => {
            p.push(ctx.seg((0.78, 0.78), (0.78, 0.52)));
            p.push(ctx.arc(0.64, 0.52, 0.14, -90.0, 90.0));
            p.push(ctx.seg((0.64, 0.38), (0.22, 0.38)));
            ctx.poly(&mut p, &[(0.38, 0.22), (0.22, 0.38), (0.38, 0.54)], false);
        }
        IconKind::ExternalLink => {
            // Open rounded frame with top-right gap
            p.push(ctx.seg((0.46, 0.22), (0.28, 0.22)));
            p.push(ctx.arc(0.28, 0.34, 0.12, 180.0, 90.0));
            p.push(ctx.seg((0.16, 0.34), (0.16, 0.72)));
            p.push(ctx.arc(0.28, 0.72, 0.12, 90.0, 90.0));
            p.push(ctx.seg((0.28, 0.84), (0.66, 0.84)));
            p.push(ctx.arc(0.66, 0.72, 0.12, 0.0, 90.0));
            p.push(ctx.seg((0.78, 0.72), (0.78, 0.54)));
            // Outward diagonal arrow
            p.push(ctx.seg((0.44, 0.56), (0.82, 0.18)));
            ctx.poly(&mut p, &[(0.58, 0.18), (0.82, 0.18), (0.82, 0.42)], false);
        }
        IconKind::Share => {
            p.push(ctx.seg((0.35, 0.44), (0.65, 0.28)));
            p.push(ctx.seg((0.35, 0.56), (0.65, 0.72)));
            p.push(ctx.circle(0.74, 0.22, 0.11));
            p.push(ctx.circle(0.24, 0.50, 0.11));
            p.push(ctx.circle(0.74, 0.78, 0.11));
        }
        IconKind::Undo => {
            p.push(ctx.seg((0.22, 0.34), (0.58, 0.34)));
            p.push(ctx.arc(0.58, 0.56, 0.22, -90.0, 180.0));
            p.push(ctx.seg((0.58, 0.78), (0.36, 0.78)));
            ctx.poly(&mut p, &[(0.38, 0.18), (0.20, 0.34), (0.38, 0.50)], false);
        }
        IconKind::Redo => {
            p.push(ctx.seg((0.78, 0.34), (0.42, 0.34)));
            p.push(ctx.arc(0.42, 0.56, 0.22, 90.0, 180.0));
            p.push(ctx.seg((0.42, 0.78), (0.64, 0.78)));
            ctx.poly(&mut p, &[(0.62, 0.18), (0.80, 0.34), (0.62, 0.50)], false);
        }
        IconKind::RotateCw => {
            p.push(ctx.arc(0.50, 0.50, 0.32, 30.0, 300.0));
            ctx.poly(&mut p, &[(0.80, 0.16), (0.80, 0.36), (0.60, 0.36)], false);
        }
        IconKind::RotateCcw => {
            p.push(ctx.arc(0.50, 0.50, 0.32, -150.0, 300.0));
            ctx.poly(&mut p, &[(0.20, 0.16), (0.20, 0.36), (0.40, 0.36)], false);
        }
        IconKind::RefreshCw => {
            p.push(ctx.arc(0.50, 0.50, 0.32, -150.0, 130.0));
            p.push(ctx.arc(0.50, 0.50, 0.32, 30.0, 130.0));
            ctx.poly(&mut p, &[(0.80, 0.18), (0.80, 0.36), (0.62, 0.36)], false);
            ctx.poly(&mut p, &[(0.20, 0.82), (0.20, 0.64), (0.38, 0.64)], false);
        }
        IconKind::History => {
            p.push(ctx.arc(0.50, 0.50, 0.34, -145.0, 295.0));
            ctx.poly(&mut p, &[(0.18, 0.20), (0.18, 0.38), (0.36, 0.38)], false);
            p.push(ctx.seg((0.50, 0.32), (0.50, 0.52)));
            p.push(ctx.seg((0.50, 0.52), (0.66, 0.62)));
        }
        IconKind::Repeat => {
            p.push(ctx.seg((0.26, 0.28), (0.76, 0.28)));
            p.push(ctx.arc(0.28, 0.40, 0.12, 180.0, 90.0));
            ctx.poly(&mut p, &[(0.64, 0.16), (0.78, 0.28), (0.64, 0.40)], false);
            p.push(ctx.seg((0.74, 0.72), (0.24, 0.72)));
            p.push(ctx.arc(0.72, 0.60, 0.12, 0.0, 90.0));
            ctx.poly(&mut p, &[(0.36, 0.60), (0.22, 0.72), (0.36, 0.84)], false);
        }
        IconKind::Shuffle => {
            p.push(ctx.seg((0.18, 0.72), (0.80, 0.26)));
            p.push(ctx.seg((0.18, 0.28), (0.42, 0.46)));
            p.push(ctx.seg((0.58, 0.56), (0.80, 0.74)));
            ctx.poly(&mut p, &[(0.66, 0.22), (0.82, 0.26), (0.76, 0.42)], false);
            ctx.poly(&mut p, &[(0.66, 0.78), (0.82, 0.74), (0.76, 0.58)], false);
        }
        _ => {}
    }
    p
}
