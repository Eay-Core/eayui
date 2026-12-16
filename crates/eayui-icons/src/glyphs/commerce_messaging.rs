//! Extended Lucide-inspired social, messaging, phone, commerce, and business glyphs (24×24 grid).

use eayui_core::NodeId;

use super::IconKind;
use super::prim::Ctx;

pub(super) fn build(ctx: &mut Ctx<'_>, kind: IconKind) -> Vec<NodeId> {
    let mut p = Vec::new();
    match kind {
        IconKind::UserMinus | IconKind::UserX | IconKind::UserCog => {
            p.push(ctx.c24(9.5, 7.8, 3.6));
            if ctx.filled() {
                p.push(ctx.rc24(3.2, 13.5, 12.2, 6.2, [4.6, 4.6, 2.0, 2.0]));
            } else {
                p.push(ctx.a24(9.5, 20.5, 6.2, -162.0, 144.0));
            }
            match kind {
                IconKind::UserMinus => p.push(ctx.l24(16.0, 11.5, 21.5, 11.5)),
                IconKind::UserX => {
                    p.push(ctx.l24(16.5, 9.0, 21.0, 13.5));
                    p.push(ctx.l24(21.0, 9.0, 16.5, 13.5));
                }
                IconKind::UserCog => {
                    p.push(ctx.c24(18.5, 12.5, 2.6));
                    p.push(ctx.l24(18.5, 8.8, 18.5, 9.8));
                    p.push(ctx.l24(18.5, 15.2, 18.5, 16.2));
                    p.push(ctx.l24(14.8, 12.5, 15.8, 12.5));
                    p.push(ctx.l24(21.2, 12.5, 22.2, 12.5));
                }
                _ => {}
            }
        }
        IconKind::UserCircle => {
            p.push(ctx.c24(12.0, 12.0, 9.0));
            p.push(ctx.dd24(12.0, 9.4, 2.4));
            p.push(ctx.arc_styled(
                0.50,
                0.80,
                0.22,
                -152.0,
                124.0,
                ctx.stroke * 0.95,
                ctx.ink(),
            ));
        }
        IconKind::Contact => {
            p.push(ctx.r24(3.5, 4.0, 17.0, 16.5, 3.0));
            p.push(ctx.l24(8.0, 2.4, 8.0, 4.4));
            p.push(ctx.l24(16.0, 2.4, 16.0, 4.4));
            p.push(ctx.dd24(12.0, 10.2, 2.2));
            p.push(ctx.arc_styled(
                0.50,
                0.78,
                0.18,
                -155.0,
                130.0,
                ctx.stroke * 0.95,
                ctx.ink(),
            ));
        }
        IconKind::MailOpen => {
            p.push(ctx.rc24(3.0, 9.5, 18.0, 11.0, [1.5, 1.5, 3.0, 3.0]));
            ctx.p24(&mut p, &[(3.2, 10.0), (12.0, 3.8), (20.8, 10.0)], false);
            ctx.dp24(&mut p, &[(4.5, 11.0), (12.0, 15.5), (19.5, 11.0)], false);
        }
        IconKind::MailPlus | IconKind::MailCheck => {
            p.push(ctx.r24(2.5, 4.8, 17.5, 13.2, 3.0));
            ctx.dp24(&mut p, &[(4.0, 6.8), (11.2, 12.0), (18.5, 6.8)], false);
            if kind == IconKind::MailPlus {
                p.push(ctx.l24(18.5, 15.0, 18.5, 21.0));
                p.push(ctx.l24(15.5, 18.0, 21.5, 18.0));
            } else {
                ctx.p24(&mut p, &[(15.0, 18.5), (17.2, 20.5), (21.5, 16.0)], false);
            }
        }
        IconKind::BellOff | IconKind::BellRing => {
            p.push(ctx.a24(12.0, 10.5, 5.6, -180.0, 180.0));
            p.push(ctx.l24(6.4, 10.5, 5.4, 16.2));
            p.push(ctx.l24(17.6, 10.5, 18.6, 16.2));
            p.push(ctx.l24(4.5, 16.2, 19.5, 16.2));
            p.push(ctx.a24(12.0, 18.2, 2.2, 15.0, 150.0));
            if kind == IconKind::BellOff {
                p.push(ctx.l24(3.5, 3.5, 20.5, 20.5));
            } else {
                p.push(ctx.a24(12.0, 10.5, 8.8, -155.0, 45.0));
                p.push(ctx.a24(12.0, 10.5, 8.8, -70.0, 45.0));
            }
        }
        IconKind::PhoneCall
        | IconKind::PhoneIncoming
        | IconKind::PhoneOutgoing
        | IconKind::PhoneOff => {
            p.push(ctx.a24(14.5, 9.5, 8.2, 95.0, 80.0));
            p.push(ctx.r24(4.5, 4.0, 5.2, 5.6, 2.0));
            p.push(ctx.r24(13.8, 14.2, 5.6, 5.2, 2.0));
            match kind {
                IconKind::PhoneCall => {
                    p.push(ctx.a24(15.0, 9.0, 3.6, -85.0, 80.0));
                    p.push(ctx.a24(15.0, 9.0, 6.4, -85.0, 80.0));
                }
                IconKind::PhoneIncoming => {
                    p.push(ctx.l24(20.5, 3.5, 14.5, 9.5));
                    ctx.p24(&mut p, &[(14.5, 5.5), (14.5, 9.5), (18.5, 9.5)], false);
                }
                IconKind::PhoneOutgoing => {
                    p.push(ctx.l24(14.5, 9.5, 20.5, 3.5));
                    ctx.p24(&mut p, &[(16.5, 3.5), (20.5, 3.5), (20.5, 7.5)], false);
                }
                IconKind::PhoneOff => p.push(ctx.l24(3.5, 3.5, 20.5, 20.5)),
                _ => {}
            }
        }
        IconKind::Megaphone => {
            let horn = [(4.0, 10.0), (19.0, 5.0), (19.0, 17.5), (4.0, 13.5)];
            ctx.fill_poly24(&mut p, &horn);
            ctx.p24(&mut p, &horn, true);
            p.push(ctx.l24(7.5, 14.5, 9.5, 20.0));
        }
        IconKind::Voicemail => {
            p.push(ctx.c24(6.5, 12.0, 4.0));
            p.push(ctx.c24(17.5, 12.0, 4.0));
            p.push(ctx.l24(6.5, 16.0, 17.5, 16.0));
        }
        IconKind::Coins => {
            p.push(ctx.c24(9.0, 9.0, 5.5));
            p.push(ctx.a24(15.2, 15.2, 5.5, -60.0, 240.0));
        }
        IconKind::Banknote => {
            p.push(ctx.r24(2.5, 5.5, 19.0, 13.0, 2.8));
            p.push(ctx.dd24(12.0, 12.0, 2.4));
            p.push(ctx.dd24(6.0, 12.0, 0.9));
            p.push(ctx.dd24(18.0, 12.0, 0.9));
        }
        IconKind::Landmark => {
            let roof = [(3.0, 9.0), (12.0, 3.5), (21.0, 9.0)];
            ctx.fill_poly24(&mut p, &roof);
            ctx.p24(&mut p, &roof, true);
            p.push(ctx.l24(3.0, 20.0, 21.0, 20.0));
            for x in [6.0_f32, 10.0, 14.0, 18.0] {
                p.push(ctx.l24(x, 10.0, x, 19.5));
            }
        }
        IconKind::PiggyBank => {
            p.push(ctx.r24(4.0, 7.5, 15.0, 10.5, 5.2));
            p.push(ctx.l24(19.0, 11.5, 21.0, 11.5));
            p.push(ctx.l24(19.0, 14.0, 21.0, 14.0));
            p.push(ctx.l24(8.0, 18.0, 8.0, 20.5));
            p.push(ctx.l24(15.0, 18.0, 15.0, 20.5));
            p.push(ctx.dl24(9.5, 10.5, 13.5, 10.5));
            p.push(ctx.dd24(15.8, 11.5, 0.9));
        }
        IconKind::BadgePercent | IconKind::BadgeCheck | IconKind::BadgeDollarSign => {
            p.push(ctx.c24(12.0, 12.0, 8.8));
            match kind {
                IconKind::BadgePercent => {
                    p.push(ctx.dl24(15.0, 9.0, 9.0, 15.0));
                    p.push(ctx.dd24(9.2, 9.2, 1.1));
                    p.push(ctx.dd24(14.8, 14.8, 1.1));
                }
                IconKind::BadgeCheck => {
                    ctx.dp24(&mut p, &[(8.2, 12.2), (10.8, 14.8), (16.0, 9.5)], false);
                }
                IconKind::BadgeDollarSign => {
                    p.push(ctx.dl24(12.0, 7.2, 12.0, 16.8));
                    p.push(ctx.arc_styled(
                        0.50,
                        0.43,
                        0.08,
                        90.0,
                        225.0,
                        ctx.stroke * 0.9,
                        ctx.ink(),
                    ));
                    p.push(ctx.arc_styled(
                        0.50,
                        0.58,
                        0.08,
                        -90.0,
                        225.0,
                        ctx.stroke * 0.9,
                        ctx.ink(),
                    ));
                }
                _ => {}
            }
        }
        IconKind::Store => {
            p.push(ctx.rc24(3.0, 4.0, 18.0, 6.0, [2.2, 2.2, 0.0, 0.0]));
            p.push(ctx.rc24(4.5, 10.0, 15.0, 10.0, [0.0, 0.0, 2.4, 2.4]));
            p.push(ctx.dl24(12.0, 14.0, 12.0, 19.5));
        }
        IconKind::Truck => {
            p.push(ctx.r24(2.5, 5.5, 12.0, 10.5, 2.2));
            p.push(ctx.rc24(14.5, 9.0, 7.0, 7.0, [0.0, 2.8, 1.6, 0.0]));
            p.push(ctx.c24(7.2, 17.5, 2.3));
            p.push(ctx.c24(17.2, 17.5, 2.3));
        }
        IconKind::Ticket => {
            p.push(ctx.r24(2.5, 6.0, 19.0, 12.0, 2.8));
            p.push(ctx.dl24(14.5, 7.2, 14.5, 16.8));
            p.push(ctx.dot_col(2.5 / 24.0, 0.50, 1.8 / 24.0, ctx.cut()));
            p.push(ctx.dot_col(21.5 / 24.0, 0.50, 1.8 / 24.0, ctx.cut()));
        }
        IconKind::Barcode => {
            for (x, m) in [
                (3.5_f32, 1.1),
                (7.5, 0.8),
                (11.0, 1.3),
                (15.5, 0.8),
                (19.5, 1.2),
            ] {
                p.push(ctx.seg_w((x / 24.0, 5.0 / 24.0), (x / 24.0, 19.0 / 24.0), m));
            }
        }
        IconKind::Calculator => {
            p.push(ctx.r24(4.5, 2.5, 15.0, 19.0, 2.8));
            p.push(ctx.dl24(8.0, 6.5, 16.0, 6.5));
            for y in [11.0_f32, 14.5, 18.0] {
                for x in [8.5_f32, 12.0, 15.5] {
                    p.push(ctx.dd24(x, y, 0.9));
                }
            }
        }
        IconKind::Briefcase => {
            p.push(ctx.r24(3.0, 7.2, 18.0, 13.2, 2.8));
            p.push(ctx.rc24(8.5, 3.8, 7.0, 3.8, [1.8, 1.8, 0.0, 0.0]));
            p.push(ctx.dl24(3.8, 13.0, 20.2, 13.0));
        }
        IconKind::Building => {
            p.push(ctx.r24(4.5, 2.8, 15.0, 18.4, 2.2));
            for y in [7.0_f32, 11.2, 15.2] {
                p.push(ctx.dd24(9.0, y, 1.0));
                p.push(ctx.dd24(15.0, y, 1.0));
            }
            p.push(ctx.dl24(12.0, 17.5, 12.0, 20.5));
        }
        IconKind::Crown => {
            let pts = [
                (3.0, 18.5),
                (3.0, 8.0),
                (8.2, 12.2),
                (12.0, 5.5),
                (15.8, 12.2),
                (21.0, 8.0),
                (21.0, 18.5),
            ];
            ctx.fill_poly24(&mut p, &pts);
            ctx.p24(&mut p, &pts, true);
        }
        IconKind::Trophy => {
            p.push(ctx.rc24(6.5, 4.0, 11.0, 9.5, [1.5, 1.5, 5.5, 5.5]));
            p.push(ctx.a24(6.5, 8.2, 2.8, 90.0, 180.0));
            p.push(ctx.a24(17.5, 8.2, 2.8, -90.0, 180.0));
            p.push(ctx.l24(12.0, 13.5, 12.0, 19.5));
            p.push(ctx.l24(7.5, 20.0, 16.5, 20.0));
        }
        IconKind::Gem => {
            let pts = [
                (6.5, 4.0),
                (17.5, 4.0),
                (21.5, 9.5),
                (12.0, 20.5),
                (2.5, 9.5),
            ];
            ctx.fill_poly24(&mut p, &pts);
            ctx.p24(&mut p, &pts, true);
            p.push(ctx.dl24(3.2, 9.5, 20.8, 9.5));
            p.push(ctx.dl24(12.0, 4.5, 12.0, 19.5));
        }
        IconKind::Scale => {
            p.push(ctx.l24(12.0, 3.5, 12.0, 20.0));
            p.push(ctx.l24(7.0, 20.0, 17.0, 20.0));
            p.push(ctx.l24(4.5, 7.5, 19.5, 7.5));
            ctx.p24(
                &mut p,
                &[(4.5, 7.5), (2.5, 13.5), (7.5, 13.5), (5.5, 7.5)],
                false,
            );
            ctx.p24(
                &mut p,
                &[(18.5, 7.5), (16.5, 13.5), (21.5, 13.5), (19.5, 7.5)],
                false,
            );
        }
        _ => {}
    }
    p
}
