//! Complete Lucide-inspired AI category glyphs (Bot*, Brain*, CpuAi, *Sparkles, Prompt).

use super::kinds::IconKind;
use super::prim::{Ctx, a24, bez24, c24, d24, l24, p24, r24};
use eayui_core::NodeId;
use std::f32::consts::PI;

fn bot_antenna_and_ears(ctx: &mut Ctx<'_>, v: &mut Vec<NodeId>) {
    l24(ctx, v, 9.0, 4.0, 12.0, 4.0);
    l24(ctx, v, 12.0, 4.0, 12.0, 8.0);
    l24(ctx, v, 2.0, 14.0, 4.0, 14.0);
    l24(ctx, v, 20.0, 14.0, 22.0, 14.0);
}

fn mini_sparkle(ctx: &mut Ctx<'_>, v: &mut Vec<NodeId>, cx: f32, cy: f32, r: f32) {
    l24(ctx, v, cx, cy - r, cx, cy + r);
    l24(ctx, v, cx - r, cy, cx + r, cy);
}

pub(super) fn build(ctx: &mut Ctx<'_>, kind: IconKind) -> Vec<NodeId> {
    let mut v = Vec::new();
    match kind {
        IconKind::BotCheck => {
            bot_antenna_and_ears(ctx, &mut v);
            p24(
                ctx,
                &mut v,
                &[
                    (12.0, 20.0),
                    (5.5, 20.0),
                    (4.0, 18.5),
                    (4.0, 9.5),
                    (5.5, 8.0),
                    (18.5, 8.0),
                    (20.0, 9.5),
                    (20.0, 13.5),
                ],
            );
            l24(ctx, &mut v, 9.0, 13.0, 9.0, 15.0);
            l24(ctx, &mut v, 15.0, 13.0, 15.0, 15.0);
            p24(ctx, &mut v, &[(15.0, 19.0), (17.2, 21.0), (21.5, 16.5)]);
        }
        IconKind::BotMessageSquare => {
            l24(ctx, &mut v, 9.0, 3.0, 12.0, 3.0);
            l24(ctx, &mut v, 12.0, 3.0, 12.0, 6.5);
            l24(ctx, &mut v, 2.0, 12.5, 4.0, 12.5);
            l24(ctx, &mut v, 20.0, 12.5, 22.0, 12.5);
            p24(
                ctx,
                &mut v,
                &[
                    (4.0, 21.0),
                    (4.0, 8.0),
                    (5.5, 6.5),
                    (18.5, 6.5),
                    (20.0, 8.0),
                    (20.0, 16.5),
                    (18.5, 18.0),
                    (8.0, 18.0),
                    (4.0, 21.0),
                ],
            );
            l24(ctx, &mut v, 9.0, 11.5, 9.0, 13.8);
            l24(ctx, &mut v, 15.0, 11.5, 15.0, 13.8);
        }
        IconKind::BotMinus => {
            bot_antenna_and_ears(ctx, &mut v);
            p24(
                ctx,
                &mut v,
                &[
                    (12.5, 20.0),
                    (5.5, 20.0),
                    (4.0, 18.5),
                    (4.0, 9.5),
                    (5.5, 8.0),
                    (18.5, 8.0),
                    (20.0, 9.5),
                    (20.0, 14.5),
                ],
            );
            l24(ctx, &mut v, 9.0, 13.0, 9.0, 15.0);
            l24(ctx, &mut v, 15.0, 13.0, 15.0, 15.0);
            l24(ctx, &mut v, 15.5, 19.5, 21.5, 19.5);
        }
        IconKind::BotOff => {
            bot_antenna_and_ears(ctx, &mut v);
            r24(ctx, &mut v, 4.0, 8.0, 16.0, 12.0, 2.2);
            l24(ctx, &mut v, 9.0, 13.0, 9.0, 15.0);
            l24(ctx, &mut v, 15.0, 13.0, 15.0, 15.0);
            l24(ctx, &mut v, 2.5, 2.5, 21.5, 21.5);
        }
        IconKind::BotPlus => {
            bot_antenna_and_ears(ctx, &mut v);
            p24(
                ctx,
                &mut v,
                &[
                    (12.5, 20.0),
                    (5.5, 20.0),
                    (4.0, 18.5),
                    (4.0, 9.5),
                    (5.5, 8.0),
                    (18.5, 8.0),
                    (20.0, 9.5),
                    (20.0, 13.5),
                ],
            );
            l24(ctx, &mut v, 9.0, 13.0, 9.0, 15.0);
            l24(ctx, &mut v, 15.0, 13.0, 15.0, 15.0);
            l24(ctx, &mut v, 18.5, 16.0, 18.5, 21.5);
            l24(ctx, &mut v, 15.8, 18.8, 21.2, 18.8);
        }
        IconKind::BotX => {
            bot_antenna_and_ears(ctx, &mut v);
            p24(
                ctx,
                &mut v,
                &[
                    (12.5, 20.0),
                    (5.5, 20.0),
                    (4.0, 18.5),
                    (4.0, 9.5),
                    (5.5, 8.0),
                    (18.5, 8.0),
                    (20.0, 9.5),
                    (20.0, 13.5),
                ],
            );
            l24(ctx, &mut v, 9.0, 13.0, 9.0, 15.0);
            l24(ctx, &mut v, 15.0, 13.0, 15.0, 15.0);
            l24(ctx, &mut v, 16.0, 16.5, 21.0, 21.5);
            l24(ctx, &mut v, 21.0, 16.5, 16.0, 21.5);
        }
        IconKind::BrainCircuit => {
            l24(ctx, &mut v, 12.0, 4.5, 12.0, 19.5);
            a24(ctx, &mut v, 9.0, 7.5, 3.2, PI * 0.75, PI * 1.9);
            a24(ctx, &mut v, 7.2, 12.0, 3.2, PI * 0.55, PI * 1.45);
            a24(ctx, &mut v, 9.2, 16.8, 3.0, 0.1, PI * 1.25);
            p24(ctx, &mut v, &[(12.0, 8.0), (15.5, 8.0), (17.5, 5.5)]);
            c24(ctx, &mut v, 19.0, 4.8, 1.3);
            l24(ctx, &mut v, 12.0, 12.0, 18.0, 12.0);
            c24(ctx, &mut v, 19.5, 12.0, 1.3);
            p24(ctx, &mut v, &[(12.0, 16.0), (15.5, 16.0), (17.5, 18.5)]);
            c24(ctx, &mut v, 19.0, 19.2, 1.3);
        }
        IconKind::BrainCog => {
            a24(ctx, &mut v, 8.5, 7.5, 3.3, PI * 0.85, PI * 2.0);
            a24(ctx, &mut v, 6.2, 12.2, 3.2, PI * 0.55, PI * 1.45);
            a24(ctx, &mut v, 8.8, 17.0, 3.1, 0.0, PI * 1.2);
            a24(ctx, &mut v, 15.5, 7.5, 3.3, -PI, 0.15);
            a24(ctx, &mut v, 17.8, 12.2, 3.2, -PI * 0.45, PI * 0.45);
            a24(ctx, &mut v, 15.2, 17.0, 3.1, -0.2, PI);
            c24(ctx, &mut v, 12.0, 12.0, 2.8);
            l24(ctx, &mut v, 12.0, 7.8, 12.0, 9.2);
            l24(ctx, &mut v, 12.0, 14.8, 12.0, 16.2);
            l24(ctx, &mut v, 7.8, 12.0, 9.2, 12.0);
            l24(ctx, &mut v, 14.8, 12.0, 16.2, 12.0);
        }
        IconKind::BrainOff => {
            a24(ctx, &mut v, 8.5, 7.5, 3.3, PI * 0.85, PI * 2.0);
            a24(ctx, &mut v, 6.2, 12.2, 3.2, PI * 0.55, PI * 1.45);
            a24(ctx, &mut v, 8.8, 17.0, 3.1, 0.0, PI * 1.2);
            a24(ctx, &mut v, 15.5, 7.5, 3.3, -PI, 0.15);
            a24(ctx, &mut v, 17.8, 12.2, 3.2, -PI * 0.45, PI * 0.45);
            a24(ctx, &mut v, 15.2, 17.0, 3.1, -0.2, PI);
            l24(ctx, &mut v, 2.5, 2.5, 21.5, 21.5);
        }
        IconKind::CpuAi => {
            r24(ctx, &mut v, 5.0, 5.0, 14.0, 14.0, 2.2);
            for t in [8.5_f32, 12.0, 15.5] {
                l24(ctx, &mut v, t, 2.0, t, 5.0);
                l24(ctx, &mut v, t, 19.0, t, 22.0);
                l24(ctx, &mut v, 2.0, t, 5.0, t);
                l24(ctx, &mut v, 19.0, t, 22.0, t);
            }
            // "A"
            p24(ctx, &mut v, &[(7.8, 15.0), (9.8, 9.0), (11.8, 15.0)]);
            l24(ctx, &mut v, 8.5, 13.0, 11.1, 13.0);
            // "I"
            l24(ctx, &mut v, 15.2, 9.0, 15.2, 15.0);
        }
        IconKind::FileSparkles => {
            p24(
                ctx,
                &mut v,
                &[
                    (12.5, 21.0),
                    (5.0, 21.0),
                    (5.0, 3.0),
                    (14.0, 3.0),
                    (19.0, 8.0),
                    (19.0, 12.5),
                ],
            );
            p24(ctx, &mut v, &[(14.0, 3.0), (14.0, 8.0), (19.0, 8.0)]);
            l24(ctx, &mut v, 8.5, 12.0, 14.0, 12.0);
            l24(ctx, &mut v, 8.5, 15.8, 12.0, 15.8);
            mini_sparkle(ctx, &mut v, 18.0, 18.0, 2.8);
        }
        IconKind::ImageSparkles => {
            p24(
                ctx,
                &mut v,
                &[
                    (13.0, 4.0),
                    (4.5, 4.0),
                    (3.5, 5.0),
                    (3.5, 19.0),
                    (4.5, 20.0),
                    (19.0, 20.0),
                    (20.0, 19.0),
                    (20.0, 12.0),
                ],
            );
            c24(ctx, &mut v, 8.5, 9.5, 1.8);
            p24(
                ctx,
                &mut v,
                &[
                    (4.5, 18.5),
                    (10.5, 12.5),
                    (15.5, 17.5),
                    (17.5, 15.5),
                    (19.5, 17.5),
                ],
            );
            mini_sparkle(ctx, &mut v, 18.5, 6.0, 2.5);
            d24(ctx, &mut v, 14.5, 3.5);
        }
        IconKind::PenSparkles => {
            p24(
                ctx,
                &mut v,
                &[
                    (4.0, 20.0),
                    (5.5, 14.5),
                    (16.0, 4.0),
                    (20.0, 8.0),
                    (9.5, 18.5),
                    (4.0, 20.0),
                ],
            );
            l24(ctx, &mut v, 13.5, 6.5, 17.5, 10.5);
            mini_sparkle(ctx, &mut v, 6.5, 6.5, 2.2);
            mini_sparkle(ctx, &mut v, 18.5, 17.5, 2.2);
        }
        IconKind::SearchSparkles => {
            a24(ctx, &mut v, 10.5, 10.5, 6.8, -0.35, PI * 1.45);
            l24(ctx, &mut v, 15.5, 15.5, 20.5, 20.5);
            mini_sparkle(ctx, &mut v, 18.5, 7.5, 2.4);
            d24(ctx, &mut v, 15.5, 3.8);
        }
        IconKind::SquareSparkles => {
            p24(
                ctx,
                &mut v,
                &[
                    (11.0, 4.0),
                    (5.0, 4.0),
                    (4.0, 5.0),
                    (4.0, 19.0),
                    (5.0, 20.0),
                    (19.0, 20.0),
                    (20.0, 19.0),
                    (20.0, 13.0),
                ],
            );
            bez24(ctx, &mut v, (16.5, 3.0), (16.5, 7.5), (21.0, 7.5));
            bez24(ctx, &mut v, (21.0, 7.5), (16.5, 7.5), (16.5, 12.0));
            bez24(ctx, &mut v, (16.5, 12.0), (16.5, 7.5), (12.0, 7.5));
            bez24(ctx, &mut v, (12.0, 7.5), (16.5, 7.5), (16.5, 3.0));
            mini_sparkle(ctx, &mut v, 9.5, 14.5, 2.0);
        }
        IconKind::Prompt => {
            p24(
                ctx,
                &mut v,
                &[(4.5, 4.5), (4.5, 17.5), (6.0, 19.0), (20.0, 19.0)],
            );
            p24(ctx, &mut v, &[(16.5, 15.5), (20.0, 19.0), (16.5, 22.0)]);
            l24(ctx, &mut v, 9.0, 6.0, 19.5, 6.0);
            l24(ctx, &mut v, 9.0, 10.5, 17.5, 10.5);
            l24(ctx, &mut v, 9.0, 15.0, 14.5, 15.0);
        }
        _ => {}
    }
    v
}
