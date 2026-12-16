//! Extended Lucide-inspired navigation, action, status, and security glyphs (24×24 grid).

use eayui_core::NodeId;

use super::IconKind;
use super::prim::Ctx;

pub(super) fn build(ctx: &mut Ctx<'_>, kind: IconKind) -> Vec<NodeId> {
    let mut p = Vec::new();
    match kind {
        IconKind::ArrowUpLeft => {
            p.push(ctx.l24(17.0, 17.0, 7.0, 7.0));
            ctx.p24(&mut p, &[(7.0, 17.0), (7.0, 7.0), (17.0, 7.0)], false);
        }
        IconKind::ArrowDownRight => {
            p.push(ctx.l24(7.0, 7.0, 17.0, 17.0));
            ctx.p24(&mut p, &[(17.0, 7.0), (17.0, 17.0), (7.0, 17.0)], false);
        }
        IconKind::ArrowUpDown => {
            p.push(ctx.l24(7.0, 20.0, 7.0, 4.0));
            ctx.p24(&mut p, &[(4.0, 7.0), (7.0, 4.0), (10.0, 7.0)], false);
            p.push(ctx.l24(17.0, 4.0, 17.0, 20.0));
            ctx.p24(&mut p, &[(14.0, 17.0), (17.0, 20.0), (20.0, 17.0)], false);
        }
        IconKind::ArrowLeftRight => {
            p.push(ctx.l24(4.0, 8.0, 20.0, 8.0));
            ctx.p24(&mut p, &[(17.0, 5.0), (20.0, 8.0), (17.0, 11.0)], false);
            p.push(ctx.l24(20.0, 16.0, 4.0, 16.0));
            ctx.p24(&mut p, &[(7.0, 13.0), (4.0, 16.0), (7.0, 19.0)], false);
        }
        IconKind::CornerDownRight => {
            p.push(ctx.l24(5.0, 4.0, 5.0, 12.0));
            p.push(ctx.a24(8.0, 12.0, 3.0, 90.0, 90.0));
            p.push(ctx.l24(8.0, 15.0, 19.0, 15.0));
            ctx.p24(&mut p, &[(15.0, 11.0), (19.0, 15.0), (15.0, 19.0)], false);
        }
        IconKind::CornerUpRight => {
            p.push(ctx.l24(5.0, 20.0, 5.0, 12.0));
            p.push(ctx.a24(8.0, 12.0, 3.0, 180.0, 90.0));
            p.push(ctx.l24(8.0, 9.0, 19.0, 9.0));
            ctx.p24(&mut p, &[(15.0, 5.0), (19.0, 9.0), (15.0, 13.0)], false);
        }
        IconKind::Move => {
            p.push(ctx.l24(3.0, 12.0, 21.0, 12.0));
            p.push(ctx.l24(12.0, 3.0, 12.0, 21.0));
            ctx.p24(&mut p, &[(6.0, 9.0), (3.0, 12.0), (6.0, 15.0)], false);
            ctx.p24(&mut p, &[(18.0, 9.0), (21.0, 12.0), (18.0, 15.0)], false);
            ctx.p24(&mut p, &[(9.0, 6.0), (12.0, 3.0), (15.0, 6.0)], false);
            ctx.p24(&mut p, &[(9.0, 18.0), (12.0, 21.0), (15.0, 18.0)], false);
        }
        IconKind::MoveHorizontal => {
            p.push(ctx.l24(3.0, 12.0, 21.0, 12.0));
            ctx.p24(&mut p, &[(7.0, 8.0), (3.0, 12.0), (7.0, 16.0)], false);
            ctx.p24(&mut p, &[(17.0, 8.0), (21.0, 12.0), (17.0, 16.0)], false);
        }
        IconKind::MoveVertical => {
            p.push(ctx.l24(12.0, 3.0, 12.0, 21.0));
            ctx.p24(&mut p, &[(8.0, 7.0), (12.0, 3.0), (16.0, 7.0)], false);
            ctx.p24(&mut p, &[(8.0, 17.0), (12.0, 21.0), (16.0, 17.0)], false);
        }
        IconKind::Expand => {
            p.push(ctx.l24(15.0, 9.0, 20.0, 4.0));
            ctx.p24(&mut p, &[(16.0, 4.0), (20.0, 4.0), (20.0, 8.0)], false);
            p.push(ctx.l24(9.0, 15.0, 4.0, 20.0));
            ctx.p24(&mut p, &[(4.0, 16.0), (4.0, 20.0), (8.0, 20.0)], false);
            p.push(ctx.l24(9.0, 9.0, 4.0, 4.0));
            ctx.p24(&mut p, &[(4.0, 8.0), (4.0, 4.0), (8.0, 4.0)], false);
            p.push(ctx.l24(15.0, 15.0, 20.0, 20.0));
            ctx.p24(&mut p, &[(20.0, 16.0), (20.0, 20.0), (16.0, 20.0)], false);
        }
        IconKind::Shrink => {
            p.push(ctx.l24(20.0, 4.0, 15.0, 9.0));
            ctx.p24(&mut p, &[(15.0, 5.0), (15.0, 9.0), (19.0, 9.0)], false);
            p.push(ctx.l24(4.0, 20.0, 9.0, 15.0));
            ctx.p24(&mut p, &[(5.0, 15.0), (9.0, 15.0), (9.0, 19.0)], false);
            p.push(ctx.l24(4.0, 4.0, 9.0, 9.0));
            ctx.p24(&mut p, &[(9.0, 5.0), (9.0, 9.0), (5.0, 9.0)], false);
            p.push(ctx.l24(20.0, 20.0, 15.0, 15.0));
            ctx.p24(&mut p, &[(15.0, 19.0), (15.0, 15.0), (19.0, 15.0)], false);
        }
        IconKind::Navigation => {
            let pts = [(20.0, 4.0), (12.0, 20.0), (10.5, 13.5), (4.0, 12.0)];
            if ctx.filled() {
                p.push(ctx.tri24(pts[0], pts[1], pts[2]));
                p.push(ctx.tri24(pts[0], pts[2], pts[3]));
            }
            ctx.p24(&mut p, &pts, true);
        }
        IconKind::Crosshair => {
            p.push(ctx.c24(12.0, 12.0, 8.5));
            p.push(ctx.l24(12.0, 2.0, 12.0, 6.0));
            p.push(ctx.l24(12.0, 18.0, 12.0, 22.0));
            p.push(ctx.l24(2.0, 12.0, 6.0, 12.0));
            p.push(ctx.l24(18.0, 12.0, 22.0, 12.0));
            if ctx.filled() {
                p.push(ctx.dd24(12.0, 12.0, 2.2));
            }
        }
        IconKind::Milestone => {
            p.push(ctx.l24(12.0, 3.0, 12.0, 6.0));
            p.push(ctx.l24(12.0, 14.0, 12.0, 21.0));
            let pts = [
                (4.0, 6.0),
                (17.5, 6.0),
                (21.0, 10.0),
                (17.5, 14.0),
                (4.0, 14.0),
            ];
            ctx.fill_poly24(&mut p, &pts);
            ctx.p24(&mut p, &pts, true);
        }
        IconKind::Pin => {
            p.push(ctx.l24(12.0, 15.5, 12.0, 21.5));
            let body = [
                (7.0, 4.0),
                (17.0, 4.0),
                (15.5, 10.0),
                (18.5, 14.5),
                (5.5, 14.5),
                (8.5, 10.0),
            ];
            ctx.fill_poly24(&mut p, &body);
            ctx.p24(&mut p, &body, true);
        }
        IconKind::CheckCheck => {
            ctx.p24(&mut p, &[(3.0, 13.0), (7.5, 17.5), (16.5, 7.5)], false);
            ctx.p24(&mut p, &[(11.5, 15.5), (13.5, 17.5), (21.5, 8.5)], false);
        }
        IconKind::PlusSquare => {
            p.push(ctx.r24(3.0, 3.0, 18.0, 18.0, 3.5));
            p.push(ctx.dl24(12.0, 8.0, 12.0, 16.0));
            p.push(ctx.dl24(8.0, 12.0, 16.0, 12.0));
        }
        IconKind::MinusSquare => {
            p.push(ctx.r24(3.0, 3.0, 18.0, 18.0, 3.5));
            p.push(ctx.dl24(8.0, 12.0, 16.0, 12.0));
        }
        IconKind::XSquare => {
            p.push(ctx.r24(3.0, 3.0, 18.0, 18.0, 3.5));
            p.push(ctx.dl24(9.0, 9.0, 15.0, 15.0));
            p.push(ctx.dl24(15.0, 9.0, 9.0, 15.0));
        }
        IconKind::CheckSquare => {
            p.push(ctx.r24(3.0, 3.0, 18.0, 18.0, 3.5));
            ctx.dp24(&mut p, &[(8.0, 12.5), (11.0, 15.5), (16.5, 9.5)], false);
        }
        IconKind::CircleDot => {
            p.push(ctx.c24(12.0, 12.0, 9.0));
            p.push(ctx.dd24(12.0, 12.0, 2.4));
        }
        IconKind::CirclePlay => {
            p.push(ctx.c24(12.0, 12.0, 9.0));
            let tri = [(10.0, 8.5), (16.0, 12.0), (10.0, 15.5)];
            if ctx.filled() {
                p.push(ctx.tri_col(
                    (tri[0].0 / 24.0, tri[0].1 / 24.0),
                    (tri[1].0 / 24.0, tri[1].1 / 24.0),
                    (tri[2].0 / 24.0, tri[2].1 / 24.0),
                    ctx.cut(),
                ));
            } else {
                ctx.p24(&mut p, &tri, true);
            }
        }
        IconKind::CirclePause => {
            p.push(ctx.c24(12.0, 12.0, 9.0));
            p.push(ctx.dl24(10.0, 9.0, 10.0, 15.0));
            p.push(ctx.dl24(14.0, 9.0, 14.0, 15.0));
        }
        IconKind::CircleStop => {
            p.push(ctx.c24(12.0, 12.0, 9.0));
            p.push(ctx.rect_fill(
                9.0 / 24.0,
                9.0 / 24.0,
                6.0 / 24.0,
                6.0 / 24.0,
                1.4 / 24.0,
                ctx.ink(),
            ));
        }
        IconKind::CircleArrowRight => {
            p.push(ctx.c24(12.0, 12.0, 9.0));
            p.push(ctx.dl24(8.0, 12.0, 16.0, 12.0));
            ctx.dp24(&mut p, &[(12.5, 8.5), (16.0, 12.0), (12.5, 15.5)], false);
        }
        IconKind::CircleArrowUp => {
            p.push(ctx.c24(12.0, 12.0, 9.0));
            p.push(ctx.dl24(12.0, 16.0, 12.0, 8.0));
            ctx.dp24(&mut p, &[(8.5, 11.5), (12.0, 8.0), (15.5, 11.5)], false);
        }
        IconKind::OctagonAlert => {
            let pts = [
                (8.5, 3.0),
                (15.5, 3.0),
                (21.0, 8.5),
                (21.0, 15.5),
                (15.5, 21.0),
                (8.5, 21.0),
                (3.0, 15.5),
                (3.0, 8.5),
            ];
            ctx.fill_poly24(&mut p, &pts);
            ctx.p24(&mut p, &pts, true);
            p.push(ctx.dl24(12.0, 8.0, 12.0, 12.8));
            p.push(ctx.dd24(12.0, 16.0, 1.1));
        }
        IconKind::ShieldAlert | IconKind::ShieldOff => {
            let pts = [
                (12.0, 3.0),
                (19.5, 6.0),
                (19.0, 13.0),
                (12.0, 21.0),
                (5.0, 13.0),
                (4.5, 6.0),
            ];
            ctx.fill_poly24(&mut p, &pts);
            ctx.p24(&mut p, &pts, true);
            if kind == IconKind::ShieldAlert {
                p.push(ctx.dl24(12.0, 8.5, 12.0, 12.8));
                p.push(ctx.dd24(12.0, 15.8, 1.05));
            } else {
                p.push(ctx.l24(4.0, 4.0, 20.0, 20.0));
            }
        }
        IconKind::KeyRound => {
            p.push(ctx.c24(8.5, 15.5, 4.8));
            if ctx.filled() {
                p.push(ctx.dd24(7.8, 16.2, 1.5));
            } else {
                p.push(ctx.d24(7.8, 16.2, 1.1));
            }
            p.push(ctx.l24(12.0, 12.0, 20.0, 4.0));
            p.push(ctx.l24(16.5, 7.5, 19.5, 10.5));
            p.push(ctx.l24(19.0, 5.0, 21.0, 7.0));
        }
        IconKind::ScanLine => {
            p.push(ctx.a24(6.5, 6.5, 2.5, 180.0, 90.0));
            p.push(ctx.a24(17.5, 6.5, 2.5, -90.0, 90.0));
            p.push(ctx.a24(17.5, 17.5, 2.5, 0.0, 90.0));
            p.push(ctx.a24(6.5, 17.5, 2.5, 90.0, 90.0));
            p.push(ctx.l24(5.0, 12.0, 19.0, 12.0));
        }
        IconKind::Magnet => {
            p.push(ctx.l24(6.0, 5.0, 6.0, 13.0));
            p.push(ctx.a24(12.0, 13.0, 6.0, 0.0, 180.0));
            p.push(ctx.l24(18.0, 13.0, 18.0, 5.0));
            p.push(ctx.l24(4.5, 8.0, 7.5, 8.0));
            p.push(ctx.l24(16.5, 8.0, 19.5, 8.0));
        }
        IconKind::Hammer => {
            p.push(ctx.l24(5.0, 19.0, 14.0, 10.0));
            let head = [(11.0, 7.0), (15.0, 3.5), (20.5, 9.0), (17.0, 13.0)];
            ctx.fill_poly24(&mut p, &head);
            ctx.p24(&mut p, &head, true);
        }
        IconKind::Frown => {
            p.push(ctx.c24(12.0, 12.0, 9.0));
            p.push(ctx.dd24(9.0, 9.8, 1.1));
            p.push(ctx.dd24(15.0, 9.8, 1.1));
            p.push(ctx.arc_styled(
                0.50,
                0.72,
                0.16,
                -145.0,
                110.0,
                ctx.stroke * 0.96,
                ctx.ink(),
            ));
        }
        IconKind::Meh => {
            p.push(ctx.c24(12.0, 12.0, 9.0));
            p.push(ctx.dd24(9.0, 9.8, 1.1));
            p.push(ctx.dd24(15.0, 9.8, 1.1));
            p.push(ctx.dl24(8.5, 15.2, 15.5, 15.2));
        }
        _ => {}
    }
    p
}
