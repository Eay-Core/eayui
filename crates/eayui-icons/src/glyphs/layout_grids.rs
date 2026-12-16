//! Lucide-inspired Layout, Alignment, Sort, Grid & Panel glyphs (32 GPU SDF icons on a 24x24 grid).

use super::kinds::IconKind;
use super::prim::{Ctx, c24, dd24, l24, p24, r24};
use eayui_core::NodeId;

pub(super) fn build(ctx: &mut Ctx<'_>, kind: IconKind) -> Vec<NodeId> {
    let mut v = Vec::new();
    match kind {
        // ---- Alignments (6) ----
        IconKind::AlignStartHorizontal => {
            l24(ctx, &mut v, 3.0, 3.5, 21.0, 3.5);
            r24(ctx, &mut v, 6.0, 7.0, 4.5, 13.5, 1.2);
            r24(ctx, &mut v, 13.5, 7.0, 4.5, 8.5, 1.2);
        }
        IconKind::AlignCenterHorizontal => {
            l24(ctx, &mut v, 3.0, 12.0, 21.0, 12.0);
            r24(ctx, &mut v, 6.0, 4.5, 4.5, 15.0, 1.2);
            r24(ctx, &mut v, 13.5, 7.5, 4.5, 9.0, 1.2);
        }
        IconKind::AlignEndHorizontal => {
            l24(ctx, &mut v, 3.0, 20.5, 21.0, 20.5);
            r24(ctx, &mut v, 6.0, 3.5, 4.5, 13.5, 1.2);
            r24(ctx, &mut v, 13.5, 8.5, 4.5, 8.5, 1.2);
        }
        IconKind::AlignStartVertical => {
            l24(ctx, &mut v, 3.5, 3.0, 3.5, 21.0);
            r24(ctx, &mut v, 7.0, 6.0, 13.5, 4.5, 1.2);
            r24(ctx, &mut v, 7.0, 13.5, 8.5, 4.5, 1.2);
        }
        IconKind::AlignCenterVertical => {
            l24(ctx, &mut v, 12.0, 3.0, 12.0, 21.0);
            r24(ctx, &mut v, 4.5, 6.0, 15.0, 4.5, 1.2);
            r24(ctx, &mut v, 7.5, 13.5, 9.0, 4.5, 1.2);
        }
        IconKind::AlignEndVertical => {
            l24(ctx, &mut v, 20.5, 3.0, 20.5, 21.0);
            r24(ctx, &mut v, 3.5, 6.0, 13.5, 4.5, 1.2);
            r24(ctx, &mut v, 8.5, 13.5, 8.5, 4.5, 1.2);
        }
        // ---- Sorting (4) ----
        IconKind::ArrowDownAZ => {
            l24(ctx, &mut v, 7.0, 4.5, 7.0, 19.5);
            p24(ctx, &mut v, &[(4.0, 16.5), (7.0, 19.5), (10.0, 16.5)]);
            p24(ctx, &mut v, &[(14.2, 10.0), (17.0, 4.5), (19.8, 10.0)]);
            l24(ctx, &mut v, 15.2, 8.2, 18.8, 8.2);
            p24(
                ctx,
                &mut v,
                &[(14.5, 14.0), (19.5, 14.0), (14.5, 19.5), (19.5, 19.5)],
            );
        }
        IconKind::ArrowUpAZ => {
            l24(ctx, &mut v, 7.0, 19.5, 7.0, 4.5);
            p24(ctx, &mut v, &[(4.0, 7.5), (7.0, 4.5), (10.0, 7.5)]);
            p24(ctx, &mut v, &[(14.2, 10.0), (17.0, 4.5), (19.8, 10.0)]);
            l24(ctx, &mut v, 15.2, 8.2, 18.8, 8.2);
            p24(
                ctx,
                &mut v,
                &[(14.5, 14.0), (19.5, 14.0), (14.5, 19.5), (19.5, 19.5)],
            );
        }
        IconKind::ArrowDown01 => {
            l24(ctx, &mut v, 7.0, 4.5, 7.0, 19.5);
            p24(ctx, &mut v, &[(4.0, 16.5), (7.0, 19.5), (10.0, 16.5)]);
            r24(ctx, &mut v, 15.0, 4.5, 4.2, 5.5, 2.0);
            l24(ctx, &mut v, 17.2, 14.0, 17.2, 19.5);
            l24(ctx, &mut v, 15.5, 19.5, 19.0, 19.5);
        }
        IconKind::ArrowUp01 => {
            l24(ctx, &mut v, 7.0, 19.5, 7.0, 4.5);
            p24(ctx, &mut v, &[(4.0, 7.5), (7.0, 4.5), (10.0, 7.5)]);
            r24(ctx, &mut v, 15.0, 4.5, 4.2, 5.5, 2.0);
            l24(ctx, &mut v, 17.2, 14.0, 17.2, 19.5);
            l24(ctx, &mut v, 15.5, 19.5, 19.0, 19.5);
        }
        // ---- Grids, Columns, Rows & Templates (9) ----
        IconKind::Columns3 => {
            r24(ctx, &mut v, 3.0, 3.5, 18.0, 17.0, 2.0);
            v.push(ctx.dl24(9.0, 4.0, 9.0, 20.0));
            v.push(ctx.dl24(15.0, 4.0, 15.0, 20.0));
        }
        IconKind::Columns4 => {
            r24(ctx, &mut v, 3.0, 3.5, 18.0, 17.0, 2.0);
            v.push(ctx.dl24(7.5, 4.0, 7.5, 20.0));
            v.push(ctx.dl24(12.0, 4.0, 12.0, 20.0));
            v.push(ctx.dl24(16.5, 4.0, 16.5, 20.0));
        }
        IconKind::Rows3 => {
            r24(ctx, &mut v, 3.5, 3.0, 17.0, 18.0, 2.0);
            v.push(ctx.dl24(4.0, 9.0, 20.0, 9.0));
            v.push(ctx.dl24(4.0, 15.0, 20.0, 15.0));
        }
        IconKind::Rows4 => {
            r24(ctx, &mut v, 3.5, 3.0, 17.0, 18.0, 2.0);
            v.push(ctx.dl24(4.0, 7.5, 20.0, 7.5));
            v.push(ctx.dl24(4.0, 12.0, 20.0, 12.0));
            v.push(ctx.dl24(4.0, 16.5, 20.0, 16.5));
        }
        IconKind::Grid2x2 => {
            r24(ctx, &mut v, 3.5, 3.5, 17.0, 17.0, 2.0);
            v.push(ctx.dl24(12.0, 4.0, 12.0, 20.0));
            v.push(ctx.dl24(4.0, 12.0, 20.0, 12.0));
        }
        IconKind::Grid3x3 => {
            r24(ctx, &mut v, 3.5, 3.5, 17.0, 17.0, 2.0);
            v.push(ctx.dl24(9.2, 4.0, 9.2, 20.0));
            v.push(ctx.dl24(14.8, 4.0, 14.8, 20.0));
            v.push(ctx.dl24(4.0, 9.2, 20.0, 9.2));
            v.push(ctx.dl24(4.0, 14.8, 20.0, 14.8));
        }
        IconKind::Grid3x3Off => {
            r24(ctx, &mut v, 3.5, 3.5, 17.0, 17.0, 2.0);
            v.push(ctx.dl24(12.0, 4.0, 12.0, 20.0));
            v.push(ctx.dl24(4.0, 12.0, 20.0, 12.0));
            l24(ctx, &mut v, 3.0, 3.0, 21.0, 21.0);
        }
        IconKind::LayoutDashboard => {
            r24(ctx, &mut v, 3.5, 3.5, 7.2, 9.5, 1.5);
            r24(ctx, &mut v, 13.2, 3.5, 7.2, 5.5, 1.5);
            r24(ctx, &mut v, 13.2, 11.2, 7.2, 9.3, 1.5);
            r24(ctx, &mut v, 3.5, 15.2, 7.2, 5.3, 1.5);
        }
        IconKind::LayoutTemplate => {
            r24(ctx, &mut v, 3.5, 3.5, 17.0, 6.2, 1.5);
            r24(ctx, &mut v, 3.5, 12.2, 7.5, 8.3, 1.5);
            r24(ctx, &mut v, 13.2, 12.2, 7.3, 8.3, 1.5);
        }
        // ---- Panels & Toggles (13) ----
        IconKind::LayoutPanelLeft => {
            r24(ctx, &mut v, 3.5, 3.5, 7.2, 17.0, 1.5);
            r24(ctx, &mut v, 13.2, 3.5, 7.2, 7.2, 1.5);
            r24(ctx, &mut v, 13.2, 13.2, 7.2, 7.3, 1.5);
        }
        IconKind::LayoutPanelTop => {
            r24(ctx, &mut v, 3.5, 3.5, 17.0, 6.8, 1.5);
            r24(ctx, &mut v, 3.5, 12.8, 7.2, 7.7, 1.5);
            r24(ctx, &mut v, 13.2, 12.8, 7.3, 7.7, 1.5);
        }
        IconKind::PanelLeftClose => {
            r24(ctx, &mut v, 3.5, 3.5, 17.0, 17.0, 2.0);
            v.push(ctx.dl24(9.0, 4.0, 9.0, 20.0));
            ctx.dp24(&mut v, &[(16.0, 9.5), (13.2, 12.0), (16.0, 14.5)], false);
        }
        IconKind::PanelLeftOpen => {
            r24(ctx, &mut v, 3.5, 3.5, 17.0, 17.0, 2.0);
            v.push(ctx.dl24(9.0, 4.0, 9.0, 20.0));
            ctx.dp24(&mut v, &[(13.5, 9.5), (16.2, 12.0), (13.5, 14.5)], false);
        }
        IconKind::PanelRightClose => {
            r24(ctx, &mut v, 3.5, 3.5, 17.0, 17.0, 2.0);
            v.push(ctx.dl24(15.0, 4.0, 15.0, 20.0));
            ctx.dp24(&mut v, &[(8.0, 9.5), (10.8, 12.0), (8.0, 14.5)], false);
        }
        IconKind::PanelRightOpen => {
            r24(ctx, &mut v, 3.5, 3.5, 17.0, 17.0, 2.0);
            v.push(ctx.dl24(15.0, 4.0, 15.0, 20.0));
            ctx.dp24(&mut v, &[(10.5, 9.5), (7.8, 12.0), (10.5, 14.5)], false);
        }
        IconKind::PanelTopClose => {
            r24(ctx, &mut v, 3.5, 3.5, 17.0, 17.0, 2.0);
            v.push(ctx.dl24(4.0, 9.0, 20.0, 9.0));
            ctx.dp24(&mut v, &[(9.5, 15.5), (12.0, 12.8), (14.5, 15.5)], false);
        }
        IconKind::PanelTopOpen => {
            r24(ctx, &mut v, 3.5, 3.5, 17.0, 17.0, 2.0);
            v.push(ctx.dl24(4.0, 9.0, 20.0, 9.0));
            ctx.dp24(&mut v, &[(9.5, 13.0), (12.0, 15.8), (14.5, 13.0)], false);
        }
        IconKind::PanelBottomClose => {
            r24(ctx, &mut v, 3.5, 3.5, 17.0, 17.0, 2.0);
            v.push(ctx.dl24(4.0, 15.0, 20.0, 15.0));
            ctx.dp24(&mut v, &[(9.5, 8.5), (12.0, 11.2), (14.5, 8.5)], false);
        }
        IconKind::PanelBottomOpen => {
            r24(ctx, &mut v, 3.5, 3.5, 17.0, 17.0, 2.0);
            v.push(ctx.dl24(4.0, 15.0, 20.0, 15.0));
            ctx.dp24(&mut v, &[(9.5, 11.0), (12.0, 8.2), (14.5, 11.0)], false);
        }
        IconKind::ToggleLeft => {
            r24(ctx, &mut v, 2.5, 6.5, 19.0, 11.0, 5.5);
            c24(ctx, &mut v, 8.2, 12.0, 3.2);
        }
        IconKind::ToggleRight => {
            r24(ctx, &mut v, 2.5, 6.5, 19.0, 11.0, 5.5);
            c24(ctx, &mut v, 15.8, 12.0, 3.2);
        }
        IconKind::SplitSquareHorizontal => {
            p24(
                ctx,
                &mut v,
                &[(8.5, 4.5), (4.0, 4.5), (4.0, 19.5), (8.5, 19.5)],
            );
            p24(
                ctx,
                &mut v,
                &[(15.5, 4.5), (20.0, 4.5), (20.0, 19.5), (15.5, 19.5)],
            );
            l24(ctx, &mut v, 12.0, 3.0, 12.0, 21.0);
        }
        _ => {}
    }
    let _ = dd24;
    v
}
