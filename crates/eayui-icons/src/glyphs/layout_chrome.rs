//! Rounded-line layout, window chrome, files, folders, and cloud glyphs.

use eayui_core::NodeId;

use super::IconKind;
use super::prim::Ctx;

pub(super) fn build(ctx: &mut Ctx<'_>, kind: IconKind) -> Vec<NodeId> {
    let mut p = Vec::new();
    let r_sm = ctx.r_sm();
    let r_md = ctx.r_md();
    match kind {
        IconKind::Menu => {
            for y in [0.26_f32, 0.50, 0.74] {
                p.push(ctx.seg((0.16, y), (0.84, y)));
            }
        }
        IconKind::Grid => {
            for (x, y) in [(0.14, 0.14), (0.54, 0.14), (0.14, 0.54), (0.54, 0.54)] {
                p.push(ctx.rbox(x, y, 0.32, 0.32, r_sm));
            }
        }
        IconKind::Layout => {
            p.push(ctx.rbox(0.14, 0.14, 0.72, 0.24, r_sm));
            p.push(ctx.rbox(0.14, 0.44, 0.32, 0.42, r_sm));
            p.push(ctx.rbox(0.52, 0.44, 0.34, 0.42, r_sm));
        }
        IconKind::PanelLeft => {
            p.push(ctx.rbox(0.14, 0.16, 0.72, 0.68, r_md));
            p.push(ctx.detail_seg((0.39, 0.20), (0.39, 0.80)));
            if ctx.filled() {
                p.push(ctx.rect_fill(0.45, 0.24, 0.33, 0.52, 0.08, ctx.cut()));
            }
        }
        IconKind::PanelRight => {
            p.push(ctx.rbox(0.14, 0.16, 0.72, 0.68, r_md));
            p.push(ctx.detail_seg((0.61, 0.20), (0.61, 0.80)));
            if ctx.filled() {
                p.push(ctx.rect_fill(0.22, 0.24, 0.33, 0.52, 0.08, ctx.cut()));
            }
        }
        IconKind::Columns => {
            p.push(ctx.rbox(0.14, 0.16, 0.32, 0.68, r_sm));
            p.push(ctx.rbox(0.54, 0.16, 0.32, 0.68, r_sm));
        }
        IconKind::Layers => {
            let top = [(0.50, 0.14), (0.84, 0.34), (0.50, 0.54), (0.16, 0.34)];
            ctx.poly(&mut p, &top, true);
            if ctx.filled() {
                p.push(ctx.tri(top[0], top[1], top[2]));
                p.push(ctx.tri(top[0], top[2], top[3]));
            }
            ctx.poly(&mut p, &[(0.16, 0.52), (0.50, 0.70), (0.84, 0.52)], false);
            ctx.poly(&mut p, &[(0.16, 0.68), (0.50, 0.86), (0.84, 0.68)], false);
        }
        IconKind::MoreHorizontal => {
            for x in [0.22_f32, 0.50, 0.78] {
                p.push(ctx.dot(x, 0.50, 0.075));
            }
        }
        IconKind::MoreVertical => {
            for y in [0.22_f32, 0.50, 0.78] {
                p.push(ctx.dot(0.50, y, 0.075));
            }
        }
        IconKind::Home => {
            if ctx.filled() {
                p.push(ctx.tri((0.50, 0.16), (0.84, 0.46), (0.16, 0.46)));
                p.push(ctx.rbox_corners(0.22, 0.44, 0.56, 0.40, [0.0, 0.0, r_sm, r_sm]));
                p.push(ctx.rect_fill(0.42, 0.58, 0.16, 0.26, 0.06, ctx.cut()));
            } else {
                ctx.poly(&mut p, &[(0.16, 0.46), (0.50, 0.18), (0.84, 0.46)], false);
                p.push(ctx.seg((0.24, 0.42), (0.24, 0.74)));
                p.push(ctx.arc(0.32, 0.74, 0.08, 90.0, 90.0));
                p.push(ctx.seg((0.32, 0.82), (0.68, 0.82)));
                p.push(ctx.arc(0.68, 0.74, 0.08, 0.0, 90.0));
                p.push(ctx.seg((0.76, 0.74), (0.76, 0.42)));
                p.push(ctx.rbox_corners(0.41, 0.55, 0.18, 0.27, [0.06, 0.06, 0.0, 0.0]));
            }
        }
        IconKind::Maximize => {
            // Four rounded viewfinder corners
            p.push(ctx.arc(0.30, 0.30, 0.12, 180.0, 90.0));
            p.push(ctx.arc(0.70, 0.30, 0.12, -90.0, 90.0));
            p.push(ctx.arc(0.70, 0.70, 0.12, 0.0, 90.0));
            p.push(ctx.arc(0.30, 0.70, 0.12, 90.0, 90.0));
            p.push(ctx.seg((0.18, 0.30), (0.18, 0.38)));
            p.push(ctx.seg((0.30, 0.18), (0.38, 0.18)));
            p.push(ctx.seg((0.62, 0.18), (0.70, 0.18)));
            p.push(ctx.seg((0.82, 0.30), (0.82, 0.38)));
            p.push(ctx.seg((0.82, 0.62), (0.82, 0.70)));
            p.push(ctx.seg((0.62, 0.82), (0.70, 0.82)));
            p.push(ctx.seg((0.30, 0.82), (0.38, 0.82)));
            p.push(ctx.seg((0.18, 0.62), (0.18, 0.70)));
        }
        IconKind::Minimize => {
            p.push(ctx.seg((0.20, 0.50), (0.80, 0.50)));
        }
        IconKind::Maximize2 => {
            p.push(ctx.seg((0.58, 0.42), (0.82, 0.18)));
            ctx.poly(&mut p, &[(0.60, 0.18), (0.82, 0.18), (0.82, 0.40)], false);
            p.push(ctx.seg((0.42, 0.58), (0.18, 0.82)));
            ctx.poly(&mut p, &[(0.18, 0.60), (0.18, 0.82), (0.40, 0.82)], false);
        }
        IconKind::Minimize2 => {
            p.push(ctx.seg((0.82, 0.18), (0.58, 0.42)));
            ctx.poly(&mut p, &[(0.58, 0.22), (0.58, 0.42), (0.78, 0.42)], false);
            p.push(ctx.seg((0.18, 0.82), (0.42, 0.58)));
            ctx.poly(&mut p, &[(0.22, 0.58), (0.42, 0.58), (0.42, 0.78)], false);
        }
        IconKind::Folder | IconKind::FolderPlus => {
            p.push(ctx.rbox_corners(0.14, 0.20, 0.36, 0.18, [r_sm, r_sm, 0.0, 0.0]));
            p.push(ctx.rbox_opaque(0.14, 0.30, 0.72, 0.52, r_md));
            if kind == IconKind::FolderPlus {
                p.push(ctx.detail_seg((0.50, 0.45), (0.50, 0.67)));
                p.push(ctx.detail_seg((0.39, 0.56), (0.61, 0.56)));
            }
        }
        IconKind::FolderOpen => {
            p.push(ctx.rbox_corners(0.14, 0.20, 0.34, 0.18, [r_sm, r_sm, 0.0, 0.0]));
            p.push(ctx.rbox_opaque(0.14, 0.30, 0.64, 0.48, r_sm));
            ctx.poly(
                &mut p,
                &[(0.16, 0.80), (0.28, 0.48), (0.86, 0.48), (0.76, 0.80)],
                true,
            );
            if ctx.filled() {
                p.push(ctx.tri((0.16, 0.80), (0.28, 0.48), (0.86, 0.48)));
                p.push(ctx.tri((0.16, 0.80), (0.86, 0.48), (0.76, 0.80)));
            }
        }
        IconKind::File | IconKind::FileText | IconKind::FileCode | IconKind::FilePlus => {
            p.push(ctx.rbox_corners(0.20, 0.12, 0.60, 0.76, [r_sm, 0.22, r_sm, r_sm]));
            if !ctx.filled() {
                ctx.poly(&mut p, &[(0.56, 0.14), (0.56, 0.34), (0.78, 0.34)], false);
            }
            match kind {
                IconKind::File => {
                    p.push(ctx.detail_seg((0.35, 0.52), (0.65, 0.52)));
                    p.push(ctx.detail_seg((0.35, 0.66), (0.55, 0.66)));
                }
                IconKind::FileText => {
                    p.push(ctx.detail_seg((0.34, 0.44), (0.66, 0.44)));
                    p.push(ctx.detail_seg((0.34, 0.58), (0.66, 0.58)));
                    p.push(ctx.detail_seg((0.34, 0.72), (0.54, 0.72)));
                }
                IconKind::FileCode => {
                    let col = ctx.ink();
                    ctx.poly_col(
                        &mut p,
                        &[(0.43, 0.48), (0.34, 0.58), (0.43, 0.68)],
                        false,
                        0.9,
                        col,
                    );
                    ctx.poly_col(
                        &mut p,
                        &[(0.57, 0.48), (0.66, 0.58), (0.57, 0.68)],
                        false,
                        0.9,
                        col,
                    );
                }
                IconKind::FilePlus => {
                    p.push(ctx.detail_seg((0.50, 0.46), (0.50, 0.70)));
                    p.push(ctx.detail_seg((0.38, 0.58), (0.62, 0.58)));
                }
                _ => {}
            }
        }
        IconKind::Image => {
            p.push(ctx.rbox(0.14, 0.18, 0.72, 0.64, r_md));
            p.push(ctx.detail_dot(0.33, 0.36, 0.065));
            let col = ctx.ink();
            ctx.poly_col(
                &mut p,
                &[
                    (0.22, 0.74),
                    (0.44, 0.52),
                    (0.58, 0.64),
                    (0.68, 0.54),
                    (0.80, 0.70),
                ],
                false,
                0.95,
                col,
            );
        }
        IconKind::Download => {
            p.push(ctx.seg((0.50, 0.18), (0.50, 0.60)));
            ctx.poly(&mut p, &[(0.32, 0.44), (0.50, 0.62), (0.68, 0.44)], false);
            tray_bottom(&mut p, ctx);
        }
        IconKind::Upload => {
            p.push(ctx.seg((0.50, 0.62), (0.50, 0.20)));
            ctx.poly(&mut p, &[(0.32, 0.36), (0.50, 0.18), (0.68, 0.36)], false);
            tray_bottom(&mut p, ctx);
        }
        IconKind::Cloud | IconKind::CloudUpload | IconKind::CloudDownload => {
            draw_cloud(&mut p, ctx);
            if kind == IconKind::CloudUpload {
                p.push(ctx.seg((0.50, 0.84), (0.50, 0.52)));
                ctx.poly(&mut p, &[(0.38, 0.62), (0.50, 0.50), (0.62, 0.62)], false);
            } else if kind == IconKind::CloudDownload {
                p.push(ctx.seg((0.50, 0.50), (0.50, 0.82)));
                ctx.poly(&mut p, &[(0.38, 0.72), (0.50, 0.84), (0.62, 0.72)], false);
            }
        }
        IconKind::Package => {
            let hex = [
                (0.50, 0.14),
                (0.82, 0.32),
                (0.82, 0.68),
                (0.50, 0.86),
                (0.18, 0.68),
                (0.18, 0.32),
            ];
            if ctx.filled() {
                p.push(ctx.tri(hex[0], hex[1], hex[2]));
                p.push(ctx.tri(hex[0], hex[2], hex[3]));
                p.push(ctx.tri(hex[0], hex[3], hex[4]));
                p.push(ctx.tri(hex[0], hex[4], hex[5]));
            }
            ctx.poly(&mut p, &hex, true);
            p.push(ctx.detail_seg((0.18, 0.32), (0.50, 0.50)));
            p.push(ctx.detail_seg((0.82, 0.32), (0.50, 0.50)));
            p.push(ctx.detail_seg((0.50, 0.50), (0.50, 0.86)));
        }
        IconKind::Archive => {
            p.push(ctx.rbox(0.12, 0.16, 0.76, 0.22, r_sm));
            p.push(ctx.rbox_corners(0.18, 0.38, 0.64, 0.46, [0.0, 0.0, r_md, r_md]));
            p.push(ctx.detail_seg((0.40, 0.56), (0.60, 0.56)));
        }
        IconKind::Inbox => {
            p.push(ctx.rbox(0.14, 0.18, 0.72, 0.64, r_md));
            let col = ctx.ink();
            ctx.poly_col(
                &mut p,
                &[
                    (0.18, 0.56),
                    (0.36, 0.56),
                    (0.43, 0.66),
                    (0.57, 0.66),
                    (0.64, 0.56),
                    (0.82, 0.56),
                ],
                false,
                0.96,
                col,
            );
        }
        IconKind::Trash => {
            p.push(ctx.seg((0.16, 0.26), (0.84, 0.26)));
            p.push(ctx.rbox_corners(0.36, 0.14, 0.28, 0.14, [0.06, 0.06, 0.0, 0.0]));
            p.push(ctx.rbox_corners(0.24, 0.26, 0.52, 0.58, [0.0, 0.0, r_md, r_md]));
            p.push(ctx.detail_seg((0.42, 0.42), (0.42, 0.70)));
            p.push(ctx.detail_seg((0.58, 0.42), (0.58, 0.70)));
        }
        IconKind::HardDrive => {
            p.push(ctx.rbox(0.14, 0.22, 0.72, 0.56, r_md));
            p.push(ctx.detail_seg((0.18, 0.54), (0.82, 0.54)));
            p.push(ctx.detail_dot(0.60, 0.66, 0.042));
            p.push(ctx.detail_dot(0.73, 0.66, 0.042));
        }
        _ => {}
    }
    p
}

fn tray_bottom(p: &mut Vec<NodeId>, ctx: &mut Ctx<'_>) {
    p.push(ctx.seg((0.18, 0.62), (0.18, 0.72)));
    p.push(ctx.arc(0.28, 0.72, 0.10, 90.0, 90.0));
    p.push(ctx.seg((0.28, 0.82), (0.72, 0.82)));
    p.push(ctx.arc(0.72, 0.72, 0.10, 0.0, 90.0));
    p.push(ctx.seg((0.82, 0.72), (0.82, 0.62)));
}

fn draw_cloud(p: &mut Vec<NodeId>, ctx: &mut Ctx<'_>) {
    if ctx.filled() {
        p.push(ctx.dot(0.32, 0.54, 0.17));
        p.push(ctx.dot(0.50, 0.38, 0.21));
        p.push(ctx.dot(0.70, 0.54, 0.16));
        p.push(ctx.rect_fill(0.28, 0.48, 0.44, 0.23, 0.10, ctx.fg));
    } else {
        p.push(ctx.arc(0.31, 0.55, 0.16, 90.0, 175.0));
        p.push(ctx.arc(0.50, 0.40, 0.20, -165.0, 170.0));
        p.push(ctx.arc(0.71, 0.55, 0.16, -75.0, 165.0));
        p.push(ctx.seg((0.31, 0.71), (0.71, 0.71)));
    }
}
