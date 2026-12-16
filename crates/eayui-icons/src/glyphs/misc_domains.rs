//! Starter Lucide glyphs for Accessibility, Animals, Cursors, Education, Letters, Math, Medical, Sports, Sustainability & Travel (24×24).

use std::f32::consts::PI;

use eayui_core::NodeId;

use super::IconKind;
use super::prim::Ctx;

pub(super) fn build(ctx: &mut Ctx<'_>, kind: IconKind) -> Vec<NodeId> {
    let mut p = Vec::new();
    match kind {
        IconKind::Accessibility => {
            p.push(ctx.c24(12.0, 12.0, 9.2));
            p.push(ctx.dd24(12.0, 7.6, 1.35));
            p.push(ctx.dl24(7.5, 10.8, 16.5, 10.8));
            p.push(ctx.dl24(12.0, 10.8, 12.0, 14.5));
            p.push(ctx.dl24(12.0, 14.5, 9.2, 18.2));
            p.push(ctx.dl24(12.0, 14.5, 14.8, 18.2));
        }
        IconKind::Ear => {
            p.push(ctx.a24(12.0, 10.0, 6.2, -170.0, 225.0));
            p.push(ctx.a24(12.0, 10.5, 3.0, -160.0, 200.0));
            ctx.bez24(&mut p, (16.5, 14.2), (14.0, 21.0), (8.5, 19.8), 5);
            p.push(ctx.a24(9.0, 17.8, 2.2, 10.0, 170.0));
        }
        IconKind::PawPrint => {
            p.push(ctx.c24(6.0, 9.5, 2.0));
            p.push(ctx.c24(10.0, 6.0, 2.0));
            p.push(ctx.c24(14.5, 6.0, 2.0));
            p.push(ctx.c24(18.5, 9.5, 2.0));
            p.push(ctx.rc24(7.2, 11.5, 9.6, 7.8, [4.8, 4.8, 3.2, 3.2]));
        }
        IconKind::Bird => {
            p.push(ctx.a24(13.0, 11.5, 6.5, -150.0, 230.0));
            p.push(ctx.l24(18.5, 8.5, 21.5, 7.8));
            p.push(ctx.l24(18.5, 10.5, 21.0, 9.8));
            p.push(ctx.l24(7.5, 14.5, 3.0, 18.5));
            p.push(ctx.l24(11.0, 17.8, 11.0, 21.0));
            p.push(ctx.l24(14.5, 17.8, 14.5, 21.0));
            p.push(ctx.d24(16.0, 8.5, 1.0));
        }
        IconKind::Fish => {
            ctx.bez24(&mut p, (6.5, 12.0), (13.0, 4.0), (20.5, 12.0), 6);
            ctx.bez24(&mut p, (6.5, 12.0), (13.0, 20.0), (20.5, 12.0), 6);
            ctx.p24(
                &mut p,
                &[(6.5, 12.0), (3.0, 7.5), (3.0, 16.5), (6.5, 12.0)],
                false,
            );
            p.push(ctx.d24(16.8, 11.2, 1.1));
        }
        IconKind::MousePointer => {
            let pts = [(5.0, 4.0), (11.5, 20.0), (13.8, 13.8), (20.0, 11.5)];
            ctx.fill_poly24(&mut p, &pts);
            ctx.p24(&mut p, &pts, true);
        }
        IconKind::Pointer => {
            p.push(ctx.l24(10.0, 13.0, 10.0, 4.5));
            p.push(ctx.a24(11.5, 4.5, 1.5, -180.0, 180.0));
            p.push(ctx.l24(13.0, 4.5, 13.0, 11.0));
            p.push(ctx.rc24(7.0, 11.0, 12.0, 9.5, [2.5, 3.5, 4.5, 4.5]));
            p.push(ctx.l24(7.0, 15.0, 4.5, 12.5));
        }
        IconKind::Hand => {
            p.push(ctx.l24(7.0, 13.0, 7.0, 6.5));
            p.push(ctx.l24(10.5, 12.0, 10.5, 4.2));
            p.push(ctx.l24(14.0, 12.0, 14.0, 4.8));
            p.push(ctx.l24(17.5, 13.0, 17.5, 7.5));
            p.push(ctx.rc24(6.5, 11.5, 11.5, 9.0, [2.0, 2.0, 5.2, 5.2]));
        }
        IconKind::GraduationCap => {
            let top = [(12.0, 4.5), (21.5, 9.5), (12.0, 14.5), (2.5, 9.5)];
            ctx.fill_poly24(&mut p, &top);
            ctx.p24(&mut p, &top, true);
            p.push(ctx.l24(6.2, 11.8, 6.2, 16.5));
            p.push(ctx.l24(17.8, 11.8, 17.8, 16.5));
            ctx.bez24(&mut p, (6.2, 16.5), (12.0, 20.5), (17.8, 16.5), 5);
            p.push(ctx.l24(21.2, 9.8, 21.2, 16.0));
        }
        IconKind::School => {
            let roof = [(4.0, 10.5), (12.0, 4.5), (20.0, 10.5)];
            ctx.fill_poly24(&mut p, &roof);
            ctx.p24(&mut p, &roof, true);
            p.push(ctx.rc24(5.0, 10.5, 14.0, 9.5, [0.0, 0.0, 2.0, 2.0]));
            p.push(ctx.l24(2.5, 20.0, 21.5, 20.0));
            p.push(ctx.dl24(12.0, 14.5, 12.0, 19.5));
            p.push(ctx.dd24(12.0, 9.0, 1.2));
        }
        IconKind::ALargeSmall => {
            ctx.p24(&mut p, &[(3.0, 17.5), (7.5, 6.5), (12.0, 17.5)], false);
            p.push(ctx.l24(4.6, 14.0, 10.4, 14.0));
            p.push(ctx.c24(17.5, 15.0, 2.8));
            p.push(ctx.l24(20.3, 12.2, 20.3, 17.8));
        }
        IconKind::CaseSensitive => {
            ctx.p24(&mut p, &[(3.2, 16.5), (7.2, 7.5), (11.2, 16.5)], false);
            p.push(ctx.l24(4.6, 13.8, 9.8, 13.8));
            p.push(ctx.c24(17.2, 13.8, 3.0));
            p.push(ctx.l24(20.2, 10.8, 20.2, 16.8));
        }
        IconKind::WholeWord => {
            p.push(ctx.c24(7.2, 11.8, 3.0));
            p.push(ctx.c24(16.8, 11.8, 3.0));
            p.push(ctx.l24(10.2, 6.2, 10.2, 14.8));
            p.push(ctx.l24(13.8, 6.2, 13.8, 14.8));
            ctx.p24(
                &mut p,
                &[(3.0, 17.5), (3.0, 19.5), (21.0, 19.5), (21.0, 17.5)],
                false,
            );
        }
        IconKind::Divide => {
            p.push(ctx.l24(4.5, 12.0, 19.5, 12.0));
            p.push(ctx.d24(12.0, 6.2, 1.8));
            p.push(ctx.d24(12.0, 17.8, 1.8));
        }
        IconKind::Equal => {
            p.push(ctx.l24(5.0, 9.0, 19.0, 9.0));
            p.push(ctx.l24(5.0, 15.0, 19.0, 15.0));
        }
        IconKind::Sigma => {
            ctx.p24(
                &mut p,
                &[
                    (18.5, 5.5),
                    (18.5, 4.5),
                    (5.5, 4.5),
                    (13.0, 12.0),
                    (5.5, 19.5),
                    (18.5, 19.5),
                    (18.5, 18.5),
                ],
                false,
            );
        }
        IconKind::Stethoscope => {
            p.push(ctx.l24(6.0, 4.0, 6.0, 9.5));
            p.push(ctx.l24(12.5, 4.0, 12.5, 9.5));
            p.push(ctx.a24(9.25, 9.5, 3.25, 0.0, 180.0));
            p.push(ctx.l24(9.25, 12.8, 9.25, 16.5));
            p.push(ctx.a24(13.5, 16.5, 4.25, 0.0, 180.0));
            p.push(ctx.l24(17.75, 16.5, 17.75, 12.5));
            p.push(ctx.c24(17.75, 10.2, 2.2));
        }
        IconKind::Cross => {
            p.push(ctx.r24(9.0, 3.5, 6.0, 17.0, 2.0));
            p.push(ctx.r24(3.5, 9.0, 17.0, 6.0, 2.0));
        }
        IconKind::Dumbbell => {
            p.push(ctx.l24(7.0, 12.0, 17.0, 12.0));
            p.push(ctx.r24(5.0, 6.5, 3.2, 11.0, 1.4));
            p.push(ctx.r24(15.8, 6.5, 3.2, 11.0, 1.4));
            p.push(ctx.l24(3.0, 9.0, 3.0, 15.0));
            p.push(ctx.l24(21.0, 9.0, 21.0, 15.0));
        }
        IconKind::Medal => {
            ctx.p24(&mut p, &[(7.0, 3.5), (10.5, 10.5)], false);
            ctx.p24(&mut p, &[(17.0, 3.5), (13.5, 10.5)], false);
            p.push(ctx.c24(12.0, 15.2, 5.2));
            p.push(ctx.dd24(12.0, 15.2, 1.6));
        }
        IconKind::Volleyball => {
            p.push(ctx.ring24(12.0, 12.0, 9.0));
            p.push(ctx.a24(12.0, 21.0, 9.0, -135.0, 90.0));
            p.push(ctx.a24(4.5, 8.0, 9.0, -20.0, 90.0));
            p.push(ctx.a24(19.5, 8.0, 9.0, 110.0, 90.0));
        }
        IconKind::Recycle => {
            p.push(ctx.l24(7.0, 18.5, 17.0, 18.5));
            p.push(ctx.l24(4.2, 13.5, 9.2, 5.0));
            p.push(ctx.l24(14.8, 5.0, 19.8, 13.5));
            ctx.p24(&mut p, &[(15.0, 16.5), (17.5, 18.5), (15.0, 20.5)], false);
            ctx.p24(&mut p, &[(6.5, 5.8), (9.4, 4.8), (10.0, 7.8)], false);
            ctx.p24(&mut p, &[(17.5, 13.2), (20.0, 13.8), (20.2, 11.0)], false);
        }
        IconKind::Sprout => {
            p.push(ctx.l24(12.0, 20.5, 12.0, 10.5));
            p.push(ctx.l24(6.5, 20.5, 17.5, 20.5));
            ctx.bez24(&mut p, (12.0, 13.5), (5.0, 13.0), (5.0, 7.0), 5);
            ctx.bez24(&mut p, (12.0, 13.5), (11.5, 7.0), (5.0, 7.0), 5);
            ctx.bez24(&mut p, (12.0, 11.5), (19.0, 11.0), (19.0, 5.0), 5);
            ctx.bez24(&mut p, (12.0, 11.5), (12.5, 5.0), (19.0, 5.0), 5);
        }
        IconKind::SunMedium => {
            p.push(ctx.c24(12.0, 12.0, 4.2));
            for i in 0..8 {
                let a = (i as f32) * (PI / 4.0);
                let (ca, sa) = (a.cos(), a.sin());
                p.push(ctx.l24(
                    12.0 + ca * 7.2,
                    12.0 + sa * 7.2,
                    12.0 + ca * 9.4,
                    12.0 + sa * 9.4,
                ));
            }
        }
        IconKind::Luggage => {
            p.push(ctx.r24(5.5, 7.2, 13.0, 12.5, 2.8));
            p.push(ctx.rc24(9.0, 3.2, 6.0, 4.2, [1.8, 1.8, 0.0, 0.0]));
            p.push(ctx.dl24(9.5, 9.5, 9.5, 17.5));
            p.push(ctx.dl24(14.5, 9.5, 14.5, 17.5));
            p.push(ctx.d24(8.2, 20.8, 1.1));
            p.push(ctx.d24(15.8, 20.8, 1.1));
        }
        IconKind::Tent => {
            let pts = [(12.0, 4.5), (20.5, 19.5), (3.5, 19.5)];
            ctx.fill_poly24(&mut p, &pts);
            ctx.p24(&mut p, &pts, true);
            p.push(ctx.l24(10.0, 2.5, 14.0, 6.5));
            p.push(ctx.l24(14.0, 2.5, 10.0, 6.5));
            ctx.dp24(&mut p, &[(9.5, 19.2), (12.0, 13.5), (14.5, 19.2)], false);
        }
        IconKind::TicketCheck => {
            p.push(ctx.r24(2.5, 6.0, 19.0, 12.0, 2.8));
            p.push(ctx.dot_col(2.5 / 24.0, 0.50, 1.8 / 24.0, ctx.cut()));
            p.push(ctx.dot_col(21.5 / 24.0, 0.50, 1.8 / 24.0, ctx.cut()));
            ctx.dp24(&mut p, &[(8.8, 12.2), (11.2, 14.6), (15.8, 9.8)], false);
        }
        _ => {}
    }
    p
}
