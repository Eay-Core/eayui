//! Top-up domain glyphs split from `science_transport_time.rs` to stay under 600 LOC.

use crate::kinds::IconKind;
use crate::prim::{Ctx, a24, bez24, c24, dd24, l24, p24, r24};
use eayui_core::NodeId;
use std::f32::consts::PI;

pub(super) fn draw_topups(ctx: &mut Ctx<'_>, kind: IconKind, v: &mut Vec<NodeId>) {
    match kind {
        IconKind::Vault => {
            r24(ctx, v, 3.5, 3.5, 17.0, 17.0, 2.5);
            c24(ctx, v, 12.0, 12.0, 3.8);
            dd24(ctx, v, 7.5, 7.5);
            dd24(ctx, v, 16.5, 7.5);
            dd24(ctx, v, 7.5, 16.5);
            dd24(ctx, v, 16.5, 16.5);
        }
        IconKind::BadgeEuro => {
            c24(ctx, v, 12.0, 12.0, 9.0);
            a24(ctx, v, 13.0, 12.0, 4.2, 0.55, PI * 2.0 - 0.55);
            v.push(ctx.dl24(7.2, 10.6, 14.0, 10.6));
            v.push(ctx.dl24(7.2, 13.4, 14.0, 13.4));
        }
        IconKind::KeySquare => {
            r24(ctx, v, 11.5, 3.5, 9.0, 9.0, 2.2);
            l24(ctx, v, 11.8, 12.2, 4.0, 20.0);
            l24(ctx, v, 6.5, 17.5, 9.2, 20.2);
            l24(ctx, v, 9.2, 14.8, 11.8, 17.4);
        }
        IconKind::LockKeyhole => {
            r24(ctx, v, 4.5, 10.5, 15.0, 10.2, 2.2);
            a24(ctx, v, 12.0, 10.5, 4.5, PI, PI * 2.0);
            dd24(ctx, v, 12.0, 14.5);
            v.push(ctx.dl24(12.0, 15.5, 12.0, 18.2));
        }
        IconKind::Signal => {
            l24(ctx, v, 4.2, 19.5, 4.2, 17.5);
            l24(ctx, v, 8.2, 19.5, 8.2, 14.2);
            l24(ctx, v, 12.2, 19.5, 12.2, 10.8);
            l24(ctx, v, 16.2, 19.5, 16.2, 7.5);
            l24(ctx, v, 20.2, 19.5, 20.2, 4.2);
        }
        IconKind::Spline => {
            c24(ctx, v, 5.2, 18.8, 2.2);
            c24(ctx, v, 18.8, 5.2, 2.2);
            bez24(ctx, v, (5.5, 16.5), (6.5, 6.5), (16.5, 5.5));
        }
        IconKind::BellPlus => {
            a24(ctx, v, 11.0, 9.5, 5.5, PI, PI * 1.92);
            p24(
                ctx,
                v,
                &[
                    (5.5, 9.5),
                    (5.5, 15.0),
                    (3.5, 17.2),
                    (18.5, 17.2),
                    (16.5, 15.0),
                    (16.5, 12.5),
                ],
            );
            a24(ctx, v, 11.0, 18.5, 2.2, 0.0, PI);
            l24(ctx, v, 18.5, 4.0, 18.5, 9.0);
            l24(ctx, v, 16.0, 6.5, 21.0, 6.5);
        }
        IconKind::Rainbow => {
            a24(ctx, v, 12.0, 17.5, 9.0, PI, PI * 2.0);
            a24(ctx, v, 12.0, 17.5, 6.0, PI, PI * 2.0);
            a24(ctx, v, 12.0, 17.5, 3.0, PI, PI * 2.0);
        }
        _ => {}
    }
}
