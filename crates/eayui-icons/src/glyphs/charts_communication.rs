//! Lucide-inspired glyphs: Charts and Communication.

use super::kinds::IconKind;
use super::prim::{Ctx, a24, bez24, c24, d24, dd24, l24, p24, r24};
use eayui_core::NodeId;
use std::f32::consts::PI;

pub(super) fn build(ctx: &mut Ctx<'_>, kind: IconKind) -> Vec<NodeId> {
    let mut v = Vec::new();
    match kind {
        // ---- Charts ----
        IconKind::ChartArea => {
            p24(ctx, &mut v, &[(3.0, 4.0), (3.0, 20.0), (21.0, 20.0)]);
            p24(
                ctx,
                &mut v,
                &[
                    (7.0, 16.0),
                    (7.0, 11.5),
                    (11.0, 8.0),
                    (15.0, 12.0),
                    (19.5, 7.5),
                    (19.5, 16.0),
                    (7.0, 16.0),
                ],
            );
        }
        IconKind::ChartBar => {
            p24(ctx, &mut v, &[(3.0, 4.0), (3.0, 20.0), (21.0, 20.0)]);
            l24(ctx, &mut v, 7.0, 15.5, 15.0, 15.5);
            l24(ctx, &mut v, 7.0, 11.5, 19.0, 11.5);
            l24(ctx, &mut v, 7.0, 7.5, 12.0, 7.5);
        }
        IconKind::ChartBarBig => {
            p24(ctx, &mut v, &[(3.0, 4.0), (3.0, 20.0), (21.0, 20.0)]);
            r24(ctx, &mut v, 7.0, 6.5, 9.0, 4.0, 1.2);
            r24(ctx, &mut v, 7.0, 12.5, 13.0, 4.0, 1.2);
        }
        IconKind::ChartBarDecreasing => {
            p24(ctx, &mut v, &[(3.0, 4.0), (3.0, 20.0), (21.0, 20.0)]);
            l24(ctx, &mut v, 7.0, 7.5, 19.0, 7.5);
            l24(ctx, &mut v, 7.0, 11.5, 15.0, 11.5);
            l24(ctx, &mut v, 7.0, 15.5, 11.0, 15.5);
        }
        IconKind::ChartBarIncreasing => {
            p24(ctx, &mut v, &[(3.0, 4.0), (3.0, 20.0), (21.0, 20.0)]);
            l24(ctx, &mut v, 7.0, 7.5, 11.0, 7.5);
            l24(ctx, &mut v, 7.0, 11.5, 15.0, 11.5);
            l24(ctx, &mut v, 7.0, 15.5, 19.0, 15.5);
        }
        IconKind::ChartColumn => {
            p24(ctx, &mut v, &[(3.0, 4.0), (3.0, 20.0), (21.0, 20.0)]);
            l24(ctx, &mut v, 8.0, 16.0, 8.0, 11.0);
            l24(ctx, &mut v, 13.0, 16.0, 13.0, 6.5);
            l24(ctx, &mut v, 18.0, 16.0, 18.0, 13.0);
        }
        IconKind::ChartColumnBig => {
            p24(ctx, &mut v, &[(3.0, 4.0), (3.0, 20.0), (21.0, 20.0)]);
            r24(ctx, &mut v, 7.5, 10.0, 4.0, 6.5, 1.2);
            r24(ctx, &mut v, 14.5, 6.0, 4.0, 10.5, 1.2);
        }
        IconKind::ChartColumnDecreasing => {
            p24(ctx, &mut v, &[(3.0, 4.0), (3.0, 20.0), (21.0, 20.0)]);
            l24(ctx, &mut v, 8.0, 16.0, 8.0, 6.5);
            l24(ctx, &mut v, 13.0, 16.0, 13.0, 10.5);
            l24(ctx, &mut v, 18.0, 16.0, 18.0, 14.0);
        }
        IconKind::ChartColumnIncreasing => {
            p24(ctx, &mut v, &[(3.0, 4.0), (3.0, 20.0), (21.0, 20.0)]);
            l24(ctx, &mut v, 8.0, 16.0, 8.0, 14.0);
            l24(ctx, &mut v, 13.0, 16.0, 13.0, 10.5);
            l24(ctx, &mut v, 18.0, 16.0, 18.0, 6.5);
        }
        IconKind::ChartCandlestick => {
            p24(ctx, &mut v, &[(3.0, 4.0), (3.0, 20.0), (21.0, 20.0)]);
            l24(ctx, &mut v, 9.5, 5.5, 9.5, 8.0);
            r24(ctx, &mut v, 7.5, 8.0, 4.0, 5.5, 1.0);
            l24(ctx, &mut v, 9.5, 13.5, 9.5, 16.5);
            l24(ctx, &mut v, 16.5, 7.5, 16.5, 10.0);
            r24(ctx, &mut v, 14.5, 10.0, 4.0, 4.5, 1.0);
            l24(ctx, &mut v, 16.5, 14.5, 16.5, 17.5);
        }
        IconKind::ChartScatter => {
            p24(ctx, &mut v, &[(3.0, 4.0), (3.0, 20.0), (21.0, 20.0)]);
            d24(ctx, &mut v, 7.5, 15.0);
            d24(ctx, &mut v, 11.0, 11.5);
            d24(ctx, &mut v, 14.5, 14.5);
            d24(ctx, &mut v, 17.5, 8.0);
            d24(ctx, &mut v, 10.0, 7.0);
        }
        IconKind::ChartSpline => {
            p24(ctx, &mut v, &[(3.0, 4.0), (3.0, 20.0), (21.0, 20.0)]);
            bez24(ctx, &mut v, (7.0, 16.0), (9.5, 7.0), (13.5, 12.0));
            bez24(ctx, &mut v, (13.5, 12.0), (16.5, 15.5), (20.0, 6.5));
        }
        IconKind::ChartNetwork => {
            c24(ctx, &mut v, 12.0, 12.0, 2.4);
            c24(ctx, &mut v, 6.0, 6.0, 1.8);
            c24(ctx, &mut v, 18.0, 7.0, 1.8);
            c24(ctx, &mut v, 17.0, 18.0, 1.8);
            c24(ctx, &mut v, 6.0, 17.5, 1.8);
            l24(ctx, &mut v, 7.5, 7.5, 10.2, 10.2);
            l24(ctx, &mut v, 13.8, 10.6, 16.4, 8.2);
            l24(ctx, &mut v, 13.5, 13.8, 15.8, 16.5);
            l24(ctx, &mut v, 10.2, 13.8, 7.5, 16.2);
        }
        IconKind::TrendingUpDown => {
            p24(
                ctx,
                &mut v,
                &[(3.0, 15.0), (9.5, 8.5), (13.5, 12.5), (21.0, 5.0)],
            );
            p24(ctx, &mut v, &[(16.5, 5.0), (21.0, 5.0), (21.0, 9.5)]);
            l24(ctx, &mut v, 14.5, 13.5, 21.0, 19.5);
            p24(ctx, &mut v, &[(16.5, 19.5), (21.0, 19.5), (21.0, 15.0)]);
        }
        // ---- Communication ----
        IconKind::AudioLines => {
            l24(ctx, &mut v, 4.0, 10.0, 4.0, 14.0);
            l24(ctx, &mut v, 8.0, 6.5, 8.0, 17.5);
            l24(ctx, &mut v, 12.0, 3.5, 12.0, 20.5);
            l24(ctx, &mut v, 16.0, 7.5, 16.0, 16.5);
            l24(ctx, &mut v, 20.0, 10.0, 20.0, 14.0);
        }
        IconKind::AudioWaveform => {
            p24(
                ctx,
                &mut v,
                &[
                    (2.5, 12.0),
                    (5.5, 12.0),
                    (8.0, 5.0),
                    (11.5, 19.0),
                    (15.0, 7.5),
                    (17.5, 14.5),
                    (19.5, 12.0),
                    (21.5, 12.0),
                ],
            );
        }
        IconKind::Headset => {
            a24(ctx, &mut v, 12.0, 12.0, 8.0, PI, PI * 2.0);
            r24(ctx, &mut v, 3.0, 12.0, 3.5, 6.0, 1.5);
            r24(ctx, &mut v, 17.5, 12.0, 3.5, 6.0, 1.5);
            bez24(ctx, &mut v, (19.0, 18.0), (19.0, 21.5), (13.0, 21.0));
        }
        IconKind::Antenna => {
            l24(ctx, &mut v, 3.0, 12.0, 21.0, 6.0);
            l24(ctx, &mut v, 6.0, 15.0, 9.0, 6.0);
            l24(ctx, &mut v, 11.0, 13.5, 14.0, 4.5);
            l24(ctx, &mut v, 16.0, 12.0, 19.0, 3.0);
            l24(ctx, &mut v, 12.0, 9.0, 12.0, 21.0);
        }
        IconKind::Cctv => {
            p24(
                ctx,
                &mut v,
                &[
                    (5.0, 5.5),
                    (19.0, 10.5),
                    (16.5, 15.5),
                    (3.5, 10.5),
                    (5.0, 5.5),
                ],
            );
            l24(ctx, &mut v, 10.5, 13.5, 8.0, 18.5);
            l24(ctx, &mut v, 4.0, 18.5, 8.0, 18.5);
            l24(ctx, &mut v, 4.0, 15.5, 4.0, 21.0);
        }
        IconKind::MegaphoneOff => {
            p24(
                ctx,
                &mut v,
                &[
                    (4.0, 10.5),
                    (18.5, 5.0),
                    (18.5, 17.5),
                    (4.0, 13.5),
                    (4.0, 10.5),
                ],
            );
            l24(ctx, &mut v, 2.0, 2.0, 22.0, 22.0);
        }
        IconKind::MessageCircleMore => {
            a24(ctx, &mut v, 12.0, 12.0, 8.5, -PI * 1.15, PI * 0.65);
            p24(ctx, &mut v, &[(5.5, 17.0), (3.5, 20.5), (8.0, 19.5)]);
            dd24(ctx, &mut v, 8.5, 12.0);
            dd24(ctx, &mut v, 12.0, 12.0);
            dd24(ctx, &mut v, 15.5, 12.0);
        }
        IconKind::MessageCirclePlus => {
            a24(ctx, &mut v, 12.0, 12.0, 8.5, -PI * 1.15, PI * 0.65);
            p24(ctx, &mut v, &[(5.5, 17.0), (3.5, 20.5), (8.0, 19.5)]);
            l24(ctx, &mut v, 12.0, 8.5, 12.0, 15.5);
            l24(ctx, &mut v, 8.5, 12.0, 15.5, 12.0);
        }
        IconKind::MessageCircleHeart => {
            a24(ctx, &mut v, 12.0, 12.0, 8.5, -PI * 1.15, PI * 0.65);
            p24(ctx, &mut v, &[(5.5, 17.0), (3.5, 20.5), (8.0, 19.5)]);
            p24(
                ctx,
                &mut v,
                &[
                    (12.0, 15.5),
                    (8.8, 12.2),
                    (10.2, 9.8),
                    (12.0, 11.2),
                    (13.8, 9.8),
                    (15.2, 12.2),
                    (12.0, 15.5),
                ],
            );
        }
        IconKind::MessageCircleCheck => {
            a24(ctx, &mut v, 12.0, 12.0, 8.5, -PI * 1.15, PI * 0.65);
            p24(ctx, &mut v, &[(5.5, 17.0), (3.5, 20.5), (8.0, 19.5)]);
            p24(ctx, &mut v, &[(8.8, 12.2), (11.0, 14.5), (15.5, 9.8)]);
        }
        IconKind::MessageCircleCode => {
            a24(ctx, &mut v, 12.0, 12.0, 8.5, -PI * 1.15, PI * 0.65);
            p24(ctx, &mut v, &[(5.5, 17.0), (3.5, 20.5), (8.0, 19.5)]);
            p24(ctx, &mut v, &[(10.0, 9.5), (7.8, 12.0), (10.0, 14.5)]);
            p24(ctx, &mut v, &[(14.0, 9.5), (16.2, 12.0), (14.0, 14.5)]);
        }
        IconKind::MessageCircleOff => {
            a24(ctx, &mut v, 12.0, 12.0, 8.5, -PI * 1.15, PI * 0.65);
            p24(ctx, &mut v, &[(5.5, 17.0), (3.5, 20.5), (8.0, 19.5)]);
            l24(ctx, &mut v, 2.5, 2.5, 21.5, 21.5);
        }
        IconKind::MessageSquareText => {
            p24(
                ctx,
                &mut v,
                &[
                    (3.5, 20.5),
                    (3.5, 4.5),
                    (20.5, 4.5),
                    (20.5, 16.5),
                    (7.5, 16.5),
                    (3.5, 20.5),
                ],
            );
            l24(ctx, &mut v, 8.0, 9.0, 16.0, 9.0);
            l24(ctx, &mut v, 8.0, 12.5, 13.5, 12.5);
        }
        IconKind::MessageSquareMore => {
            p24(
                ctx,
                &mut v,
                &[
                    (3.5, 20.5),
                    (3.5, 4.5),
                    (20.5, 4.5),
                    (20.5, 16.5),
                    (7.5, 16.5),
                    (3.5, 20.5),
                ],
            );
            dd24(ctx, &mut v, 8.5, 10.8);
            dd24(ctx, &mut v, 12.0, 10.8);
            dd24(ctx, &mut v, 15.5, 10.8);
        }
        IconKind::MessageSquarePlus => {
            p24(
                ctx,
                &mut v,
                &[
                    (3.5, 20.5),
                    (3.5, 4.5),
                    (20.5, 4.5),
                    (20.5, 16.5),
                    (7.5, 16.5),
                    (3.5, 20.5),
                ],
            );
            l24(ctx, &mut v, 12.0, 7.5, 12.0, 13.5);
            l24(ctx, &mut v, 9.0, 10.5, 15.0, 10.5);
        }
        IconKind::MessageSquareCode => {
            p24(
                ctx,
                &mut v,
                &[
                    (3.5, 20.5),
                    (3.5, 4.5),
                    (20.5, 4.5),
                    (20.5, 16.5),
                    (7.5, 16.5),
                    (3.5, 20.5),
                ],
            );
            p24(ctx, &mut v, &[(10.0, 8.2), (7.8, 10.5), (10.0, 12.8)]);
            p24(ctx, &mut v, &[(14.0, 8.2), (16.2, 10.5), (14.0, 12.8)]);
        }
        IconKind::PhoneMissed => {
            bez24(ctx, &mut v, (5.0, 5.5), (6.5, 17.5), (18.5, 19.0));
            l24(ctx, &mut v, 14.0, 4.5, 17.5, 8.0);
            l24(ctx, &mut v, 17.5, 8.0, 21.0, 4.5);
            p24(ctx, &mut v, &[(17.5, 4.5), (21.0, 4.5), (21.0, 8.0)]);
        }
        IconKind::PhoneForwarded => {
            bez24(ctx, &mut v, (5.0, 5.5), (6.5, 17.5), (18.5, 19.0));
            l24(ctx, &mut v, 13.5, 7.0, 20.5, 7.0);
            p24(ctx, &mut v, &[(17.0, 4.0), (20.5, 7.0), (17.0, 10.0)]);
        }
        _ => {}
    }
    v
}
