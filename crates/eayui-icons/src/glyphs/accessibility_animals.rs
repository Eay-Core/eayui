//! Lucide-inspired glyphs: Accessibility, Accounts & access, and Animals.

use super::kinds::IconKind;
use super::prim::{Ctx, a24, bez24, c24, d24, dd24, l24, p24, r24, rc24, tri24};
use eayui_core::NodeId;
use std::f32::consts::PI;

pub(super) fn build(ctx: &mut Ctx<'_>, kind: IconKind) -> Vec<NodeId> {
    let mut v = Vec::new();
    match kind {
        // ---- Accessibility ----
        IconKind::EarOff => {
            a24(ctx, &mut v, 12.0, 9.0, 6.0, -PI * 0.9, PI * 0.1);
            bez24(ctx, &mut v, (17.5, 11.0), (14.5, 16.0), (13.0, 19.5));
            a24(ctx, &mut v, 10.5, 19.5, 2.5, 0.0, PI);
            l24(ctx, &mut v, 2.0, 2.0, 22.0, 22.0);
        }
        IconKind::EyeClosed => {
            bez24(ctx, &mut v, (2.0, 9.0), (12.0, 19.0), (22.0, 9.0));
            l24(ctx, &mut v, 5.0, 14.5, 3.0, 17.5);
            l24(ctx, &mut v, 10.0, 16.5, 9.0, 20.0);
            l24(ctx, &mut v, 14.0, 16.5, 15.0, 20.0);
            l24(ctx, &mut v, 19.0, 14.5, 21.0, 17.5);
        }
        IconKind::Glasses => {
            c24(ctx, &mut v, 6.5, 15.0, 3.5);
            c24(ctx, &mut v, 17.5, 15.0, 3.5);
            a24(ctx, &mut v, 12.0, 15.5, 2.0, -PI * 0.9, -PI * 0.1);
            l24(ctx, &mut v, 3.0, 14.0, 5.0, 7.0);
            l24(ctx, &mut v, 21.0, 14.0, 19.0, 7.0);
        }
        IconKind::ClosedCaption => {
            r24(ctx, &mut v, 2.0, 5.0, 20.0, 14.0, 2.5);
            a24(ctx, &mut v, 9.0, 12.0, 2.6, PI * 0.28, PI * 1.72);
            a24(ctx, &mut v, 15.8, 12.0, 2.6, PI * 0.28, PI * 1.72);
        }
        IconKind::Speech => {
            c24(ctx, &mut v, 7.5, 8.0, 3.5);
            bez24(ctx, &mut v, (3.0, 20.0), (4.5, 14.5), (11.0, 14.5));
            a24(ctx, &mut v, 14.0, 10.0, 3.5, -0.7, 0.7);
            a24(ctx, &mut v, 14.0, 10.0, 6.8, -0.75, 0.75);
        }
        IconKind::PersonStanding => {
            c24(ctx, &mut v, 12.0, 5.0, 2.0);
            l24(ctx, &mut v, 12.0, 7.5, 12.0, 14.0);
            l24(ctx, &mut v, 6.5, 10.0, 17.5, 10.0);
            l24(ctx, &mut v, 12.0, 14.0, 8.5, 21.0);
            l24(ctx, &mut v, 12.0, 14.0, 15.5, 21.0);
        }
        IconKind::LifeBuoy => {
            c24(ctx, &mut v, 12.0, 12.0, 9.0);
            c24(ctx, &mut v, 12.0, 12.0, 4.0);
            l24(ctx, &mut v, 5.6, 5.6, 9.2, 9.2);
            l24(ctx, &mut v, 14.8, 14.8, 18.4, 18.4);
            l24(ctx, &mut v, 18.4, 5.6, 14.8, 9.2);
            l24(ctx, &mut v, 9.2, 14.8, 5.6, 18.4);
        }
        IconKind::MoonStar => {
            a24(ctx, &mut v, 12.0, 12.5, 8.0, 0.25, PI * 1.48);
            bez24(ctx, &mut v, (11.5, 4.5), (9.0, 13.5), (19.5, 14.5));
            l24(ctx, &mut v, 18.0, 3.0, 18.0, 8.0);
            l24(ctx, &mut v, 15.5, 5.5, 20.5, 5.5);
        }
        IconKind::ScanEye => {
            p24(ctx, &mut v, &[(3.0, 7.0), (3.0, 3.0), (7.0, 3.0)]);
            p24(ctx, &mut v, &[(17.0, 3.0), (21.0, 3.0), (21.0, 7.0)]);
            p24(ctx, &mut v, &[(21.0, 17.0), (21.0, 21.0), (17.0, 21.0)]);
            p24(ctx, &mut v, &[(7.0, 21.0), (3.0, 21.0), (3.0, 17.0)]);
            bez24(ctx, &mut v, (6.5, 12.0), (12.0, 7.2), (17.5, 12.0));
            bez24(ctx, &mut v, (6.5, 12.0), (12.0, 16.8), (17.5, 12.0));
            d24(ctx, &mut v, 12.0, 12.0);
        }
        IconKind::SunDim => {
            c24(ctx, &mut v, 12.0, 12.0, 4.2);
            for i in 0..8 {
                let ang = i as f32 * PI * 0.25;
                d24(ctx, &mut v, 12.0 + ang.cos() * 8.2, 12.0 + ang.sin() * 8.2);
            }
        }
        // ---- Accounts & access ----
        IconKind::IdCard => {
            r24(ctx, &mut v, 2.0, 5.0, 20.0, 14.0, 2.5);
            c24(ctx, &mut v, 8.0, 10.5, 2.0);
            a24(ctx, &mut v, 8.0, 16.0, 3.2, PI, PI * 2.0);
            l24(ctx, &mut v, 14.0, 10.0, 19.0, 10.0);
            l24(ctx, &mut v, 14.0, 14.0, 18.0, 14.0);
        }
        IconKind::BookUser => {
            r24(ctx, &mut v, 4.0, 2.5, 16.0, 19.0, 2.2);
            l24(ctx, &mut v, 4.0, 17.5, 20.0, 17.5);
            c24(ctx, &mut v, 12.0, 8.5, 2.2);
            a24(ctx, &mut v, 12.0, 15.0, 3.5, PI, PI * 2.0);
        }
        IconKind::UserPen => {
            c24(ctx, &mut v, 10.0, 7.5, 3.8);
            a24(ctx, &mut v, 10.0, 21.0, 6.5, PI, PI * 1.65);
            l24(ctx, &mut v, 15.0, 19.5, 20.5, 14.0);
            l24(ctx, &mut v, 19.0, 12.5, 21.5, 15.0);
        }
        IconKind::UserSearch => {
            c24(ctx, &mut v, 10.0, 7.5, 3.8);
            a24(ctx, &mut v, 10.0, 21.0, 6.5, PI, PI * 1.6);
            c24(ctx, &mut v, 17.0, 17.0, 2.8);
            l24(ctx, &mut v, 19.2, 19.2, 21.5, 21.5);
        }
        IconKind::UserLock => {
            c24(ctx, &mut v, 9.5, 7.5, 3.8);
            a24(ctx, &mut v, 9.5, 21.0, 6.5, PI, PI * 1.55);
            r24(ctx, &mut v, 14.5, 15.5, 6.5, 5.0, 1.4);
            a24(ctx, &mut v, 17.75, 15.5, 2.0, PI, PI * 2.0);
        }
        IconKind::BadgeInfo => {
            c24(ctx, &mut v, 12.0, 12.0, 9.0);
            l24(ctx, &mut v, 12.0, 12.0, 12.0, 16.5);
            d24(ctx, &mut v, 12.0, 8.0);
        }
        IconKind::BadgeAlert => {
            c24(ctx, &mut v, 12.0, 12.0, 9.0);
            l24(ctx, &mut v, 12.0, 7.5, 12.0, 13.0);
            d24(ctx, &mut v, 12.0, 16.5);
        }
        IconKind::BadgeHelp => {
            c24(ctx, &mut v, 12.0, 12.0, 9.0);
            a24(ctx, &mut v, 12.0, 9.5, 2.2, PI, PI * 2.4);
            l24(ctx, &mut v, 12.0, 11.8, 12.0, 13.5);
            d24(ctx, &mut v, 12.0, 16.8);
        }
        IconKind::Cookie => {
            a24(ctx, &mut v, 12.0, 12.0, 9.0, 0.2, PI * 1.55);
            bez24(ctx, &mut v, (13.0, 3.2), (14.5, 9.5), (20.8, 13.5));
            d24(ctx, &mut v, 8.5, 9.0);
            d24(ctx, &mut v, 12.5, 13.5);
            d24(ctx, &mut v, 8.0, 15.0);
            d24(ctx, &mut v, 15.5, 16.5);
        }
        IconKind::Settings2 => {
            l24(ctx, &mut v, 14.0, 17.0, 5.0, 17.0);
            l24(ctx, &mut v, 19.0, 7.0, 10.0, 7.0);
            c24(ctx, &mut v, 17.0, 17.0, 3.0);
            c24(ctx, &mut v, 7.0, 7.0, 3.0);
        }
        IconKind::BookmarkPlus => {
            p24(
                ctx,
                &mut v,
                &[
                    (6.0, 3.0),
                    (18.0, 3.0),
                    (18.0, 21.0),
                    (12.0, 17.0),
                    (6.0, 21.0),
                    (6.0, 3.0),
                ],
            );
            l24(ctx, &mut v, 12.0, 7.5, 12.0, 13.0);
            l24(ctx, &mut v, 9.2, 10.2, 14.8, 10.2);
        }
        IconKind::BookmarkMinus => {
            p24(
                ctx,
                &mut v,
                &[
                    (6.0, 3.0),
                    (18.0, 3.0),
                    (18.0, 21.0),
                    (12.0, 17.0),
                    (6.0, 21.0),
                    (6.0, 3.0),
                ],
            );
            l24(ctx, &mut v, 9.2, 10.2, 14.8, 10.2);
        }
        // ---- Animals ----
        IconKind::Cat => {
            p24(
                ctx,
                &mut v,
                &[
                    (4.5, 11.0),
                    (4.5, 4.5),
                    (9.0, 7.5),
                    (15.0, 7.5),
                    (19.5, 4.5),
                    (19.5, 11.0),
                ],
            );
            a24(ctx, &mut v, 12.0, 13.5, 7.5, 0.0, PI);
            d24(ctx, &mut v, 9.0, 13.0);
            d24(ctx, &mut v, 15.0, 13.0);
            dd24(ctx, &mut v, 12.0, 16.0);
        }
        IconKind::Dog => {
            c24(ctx, &mut v, 12.0, 13.5, 6.5);
            bez24(ctx, &mut v, (7.0, 8.5), (2.5, 7.0), (4.0, 14.5));
            bez24(ctx, &mut v, (17.0, 8.5), (21.5, 7.0), (20.0, 14.5));
            d24(ctx, &mut v, 9.5, 12.5);
            d24(ctx, &mut v, 14.5, 12.5);
            dd24(ctx, &mut v, 12.0, 15.5);
        }
        IconKind::Bone => {
            l24(ctx, &mut v, 7.5, 16.5, 16.5, 7.5);
            c24(ctx, &mut v, 6.0, 15.0, 2.2);
            c24(ctx, &mut v, 9.0, 18.0, 2.2);
            c24(ctx, &mut v, 15.0, 6.0, 2.2);
            c24(ctx, &mut v, 18.0, 9.0, 2.2);
        }
        IconKind::Egg => {
            bez24(ctx, &mut v, (12.0, 3.0), (4.5, 10.5), (6.0, 16.5));
            bez24(ctx, &mut v, (12.0, 3.0), (19.5, 10.5), (18.0, 16.5));
            a24(ctx, &mut v, 12.0, 15.5, 6.0, 0.15, PI - 0.15);
        }
        IconKind::Feather => {
            bez24(ctx, &mut v, (20.0, 4.0), (10.0, 5.0), (6.0, 16.0));
            bez24(ctx, &mut v, (20.0, 4.0), (19.0, 14.0), (8.0, 18.0));
            l24(ctx, &mut v, 4.0, 20.0, 16.0, 8.0);
        }
        IconKind::FishOff => {
            bez24(ctx, &mut v, (6.5, 12.0), (12.5, 6.5), (20.0, 12.0));
            bez24(ctx, &mut v, (6.5, 12.0), (12.5, 17.5), (20.0, 12.0));
            p24(
                ctx,
                &mut v,
                &[(6.5, 12.0), (3.0, 8.5), (3.0, 15.5), (6.5, 12.0)],
            );
            l24(ctx, &mut v, 2.0, 2.0, 22.0, 22.0);
        }
        IconKind::BugOff => {
            rc24(ctx, &mut v, 7.5, 8.0, 9.0, 12.0, 4.5);
            l24(ctx, &mut v, 4.0, 12.0, 7.5, 12.0);
            l24(ctx, &mut v, 16.5, 12.0, 20.0, 12.0);
            l24(ctx, &mut v, 2.0, 2.0, 22.0, 22.0);
        }
        IconKind::BugPlay => {
            rc24(ctx, &mut v, 7.5, 7.5, 8.5, 11.5, 4.2);
            l24(ctx, &mut v, 4.0, 12.0, 7.5, 12.0);
            l24(ctx, &mut v, 8.0, 4.5, 10.0, 7.5);
            l24(ctx, &mut v, 15.5, 4.5, 13.5, 7.5);
            tri24(ctx, &mut v, (15.5, 14.5), (21.0, 17.5), (15.5, 20.5));
        }
        IconKind::Snail => {
            c24(ctx, &mut v, 10.0, 13.5, 5.5);
            c24(ctx, &mut v, 10.0, 13.5, 2.2);
            l24(ctx, &mut v, 4.5, 19.0, 19.5, 19.0);
            bez24(ctx, &mut v, (15.5, 19.0), (19.5, 18.5), (20.0, 13.5));
            l24(ctx, &mut v, 19.0, 13.5, 21.0, 10.0);
            l24(ctx, &mut v, 18.0, 13.5, 17.5, 10.0);
        }
        IconKind::Turtle => {
            a24(ctx, &mut v, 10.5, 15.5, 6.5, PI, PI * 2.0);
            l24(ctx, &mut v, 4.0, 15.5, 17.0, 15.5);
            c24(ctx, &mut v, 19.2, 13.0, 2.0);
            l24(ctx, &mut v, 6.5, 15.5, 6.5, 19.0);
            l24(ctx, &mut v, 14.5, 15.5, 14.5, 19.0);
        }
        _ => {}
    }
    v
}
