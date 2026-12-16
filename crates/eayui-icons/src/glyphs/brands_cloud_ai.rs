//! Brand & Tech glyphs (Part A): AI, Big Tech, Cloud & Infrastructure (22 icons).

use super::kinds::IconKind;
use super::prim::{Ctx, a24, bez24, c24, d24, l24, p24, r24};
use eayui_core::NodeId;
use std::f32::consts::PI;

pub(super) fn build(ctx: &mut Ctx<'_>, kind: IconKind) -> Vec<NodeId> {
    let mut v = Vec::new();
    match kind {
        // ---- AI & Models ----
        IconKind::OpenAi => {
            // Iconic 6-petal interlocking hexagonal blossom knot
            for i in 0..6 {
                let ang = i as f32 * PI / 3.0 - PI / 2.0;
                let next = ang + PI / 3.0;
                let px = 12.0 + ang.cos() * 4.4;
                let py = 12.0 + ang.sin() * 4.4;
                let qx = 12.0 + next.cos() * 4.4;
                let qy = 12.0 + next.sin() * 4.4;
                let ox = 12.0 + (ang + 0.35).cos() * 8.6;
                let oy = 12.0 + (ang + 0.35).sin() * 8.6;
                l24(ctx, &mut v, px, py, qx, qy);
                bez24(
                    ctx,
                    &mut v,
                    (px, py),
                    (ox, oy),
                    (
                        12.0 + (ang + 1.15).cos() * 8.2,
                        12.0 + (ang + 1.15).sin() * 8.2,
                    ),
                );
            }
        }
        IconKind::Claude => {
            // Radiant 12-ray sunburst starburst mark
            for i in 0..12 {
                let ang = i as f32 * PI / 6.0;
                let inner = if i % 2 == 0 { 2.4 } else { 3.2 };
                let outer = if i % 2 == 0 { 9.5 } else { 7.6 };
                l24(
                    ctx,
                    &mut v,
                    12.0 + ang.cos() * inner,
                    12.0 + ang.sin() * inner,
                    12.0 + ang.cos() * outer,
                    12.0 + ang.sin() * outer,
                );
            }
            d24(ctx, &mut v, 12.0, 12.0);
        }
        IconKind::Gemini => {
            // Smooth 4-point concave diamond star
            bez24(ctx, &mut v, (12.0, 2.5), (12.0, 12.0), (21.5, 12.0));
            bez24(ctx, &mut v, (21.5, 12.0), (12.0, 12.0), (12.0, 21.5));
            bez24(ctx, &mut v, (12.0, 21.5), (12.0, 12.0), (2.5, 12.0));
            bez24(ctx, &mut v, (2.5, 12.0), (12.0, 12.0), (12.0, 2.5));
        }
        IconKind::Anthropic => {
            // Geometric "A\" monogram
            p24(ctx, &mut v, &[(3.0, 19.0), (8.5, 5.0), (14.0, 19.0)]);
            l24(ctx, &mut v, 5.5, 14.5, 11.5, 14.5);
            l24(ctx, &mut v, 14.5, 5.0, 20.5, 19.0);
        }
        IconKind::HuggingFace => {
            c24(ctx, &mut v, 12.0, 11.5, 8.2);
            d24(ctx, &mut v, 9.2, 10.0);
            d24(ctx, &mut v, 14.8, 10.0);
            a24(ctx, &mut v, 12.0, 12.5, 3.6, 0.25, PI - 0.25);
            bez24(ctx, &mut v, (4.0, 16.5), (6.0, 19.0), (8.5, 18.0));
            bez24(ctx, &mut v, (20.0, 16.5), (18.0, 19.0), (15.5, 18.0));
        }
        IconKind::Perplexity => {
            l24(ctx, &mut v, 12.0, 3.0, 12.0, 21.0);
            p24(ctx, &mut v, &[(5.5, 5.0), (12.0, 10.0), (18.5, 5.0)]);
            p24(
                ctx,
                &mut v,
                &[
                    (5.5, 5.0),
                    (5.5, 15.0),
                    (12.0, 10.0),
                    (18.5, 15.0),
                    (18.5, 5.0),
                ],
            );
            p24(ctx, &mut v, &[(4.0, 10.0), (20.0, 10.0)]);
            p24(ctx, &mut v, &[(7.5, 19.0), (12.0, 14.0), (16.5, 19.0)]);
        }
        IconKind::DeepSeek => {
            // Sleek whale silhouette with tail fin
            bez24(ctx, &mut v, (4.0, 13.5), (7.5, 5.5), (17.5, 8.5));
            bez24(ctx, &mut v, (17.5, 8.5), (21.0, 12.5), (16.0, 17.5));
            bez24(ctx, &mut v, (16.0, 17.5), (9.5, 19.5), (4.0, 13.5));
            p24(ctx, &mut v, &[(17.0, 9.0), (21.0, 5.5), (20.0, 10.5)]);
            d24(ctx, &mut v, 9.2, 11.8);
        }
        IconKind::Copilot => {
            r24(ctx, &mut v, 3.5, 8.5, 17.0, 10.0, 4.5);
            a24(ctx, &mut v, 12.0, 8.5, 5.5, PI, PI * 2.0);
            l24(ctx, &mut v, 9.0, 12.0, 9.0, 15.0);
            l24(ctx, &mut v, 15.0, 12.0, 15.0, 15.0);
            l24(ctx, &mut v, 12.0, 8.5, 12.0, 18.5);
        }
        // ---- Big Tech ----
        IconKind::Google => {
            a24(ctx, &mut v, 12.0, 12.0, 8.5, 0.0, PI * 1.72);
            l24(ctx, &mut v, 12.0, 12.0, 20.5, 12.0);
        }
        IconKind::Apple => {
            bez24(ctx, &mut v, (12.0, 8.0), (5.0, 6.5), (5.5, 14.0));
            bez24(ctx, &mut v, (5.5, 14.0), (6.5, 21.0), (12.0, 19.5));
            bez24(ctx, &mut v, (12.0, 19.5), (17.5, 21.0), (18.8, 15.0));
            bez24(ctx, &mut v, (18.8, 15.0), (15.5, 12.5), (18.2, 9.2));
            bez24(ctx, &mut v, (18.2, 9.2), (16.0, 6.8), (12.0, 8.0));
            bez24(ctx, &mut v, (12.2, 7.0), (12.5, 3.5), (15.5, 3.0));
        }
        IconKind::Microsoft => {
            r24(ctx, &mut v, 3.5, 3.5, 7.5, 7.5, 1.0);
            r24(ctx, &mut v, 13.0, 3.5, 7.5, 7.5, 1.0);
            r24(ctx, &mut v, 3.5, 13.0, 7.5, 7.5, 1.0);
            r24(ctx, &mut v, 13.0, 13.0, 7.5, 7.5, 1.0);
        }
        IconKind::Meta => {
            // Sleek infinity ribbon
            bez24(ctx, &mut v, (12.0, 12.0), (7.5, 4.5), (4.0, 12.0));
            bez24(ctx, &mut v, (4.0, 12.0), (2.5, 18.5), (8.0, 17.0));
            bez24(ctx, &mut v, (8.0, 17.0), (10.5, 15.5), (12.0, 12.0));
            bez24(ctx, &mut v, (12.0, 12.0), (16.5, 4.5), (20.0, 12.0));
            bez24(ctx, &mut v, (20.0, 12.0), (21.5, 18.5), (16.0, 17.0));
            bez24(ctx, &mut v, (16.0, 17.0), (13.5, 15.5), (12.0, 12.0));
        }
        IconKind::Amazon => {
            // Lowercase "a" + curved smile arrow
            c24(ctx, &mut v, 11.5, 10.5, 3.2);
            l24(ctx, &mut v, 14.7, 7.3, 14.7, 13.8);
            bez24(ctx, &mut v, (4.0, 16.5), (12.0, 21.5), (20.0, 16.5));
            p24(ctx, &mut v, &[(17.0, 15.8), (20.2, 16.5), (19.0, 19.5)]);
        }
        IconKind::Nvidia => {
            // Iconic spiral eye
            bez24(ctx, &mut v, (3.0, 12.0), (12.0, 4.5), (21.0, 12.0));
            bez24(ctx, &mut v, (3.0, 12.0), (12.0, 19.5), (21.0, 12.0));
            a24(ctx, &mut v, 12.0, 12.0, 4.2, -PI * 0.75, PI * 0.85);
            d24(ctx, &mut v, 12.0, 12.0);
        }
        // ---- Cloud & Infrastructure ----
        IconKind::Vercel => {
            p24(
                ctx,
                &mut v,
                &[(12.0, 4.0), (21.0, 19.5), (3.0, 19.5), (12.0, 4.0)],
            );
        }
        IconKind::Cloudflare => {
            a24(ctx, &mut v, 9.5, 13.5, 4.5, PI * 0.5, PI * 1.85);
            a24(ctx, &mut v, 14.8, 14.2, 3.8, -PI * 0.55, PI * 0.5);
            l24(ctx, &mut v, 9.0, 18.0, 15.5, 18.0);
            l24(ctx, &mut v, 17.5, 8.0, 20.5, 6.5);
            l24(ctx, &mut v, 19.0, 11.0, 21.5, 11.0);
        }
        IconKind::Firebase => {
            p24(
                ctx,
                &mut v,
                &[
                    (5.5, 18.0),
                    (8.0, 4.0),
                    (12.0, 11.0),
                    (15.5, 6.5),
                    (18.5, 18.0),
                    (12.0, 21.0),
                    (5.5, 18.0),
                ],
            );
            l24(ctx, &mut v, 5.5, 18.0, 15.5, 6.5);
        }
        IconKind::Supabase => {
            p24(
                ctx,
                &mut v,
                &[
                    (13.0, 3.0),
                    (4.5, 13.5),
                    (12.0, 13.5),
                    (11.0, 21.0),
                    (19.5, 10.5),
                    (12.0, 10.5),
                    (13.0, 3.0),
                ],
            );
        }
        IconKind::Docker => {
            // Whale body + container stack
            bez24(ctx, &mut v, (3.0, 13.0), (4.5, 19.5), (13.0, 19.0));
            bez24(ctx, &mut v, (13.0, 19.0), (18.5, 18.5), (20.5, 12.5));
            l24(ctx, &mut v, 3.0, 13.0, 17.5, 13.0);
            r24(ctx, &mut v, 5.0, 9.5, 3.0, 3.0, 0.5);
            r24(ctx, &mut v, 8.5, 9.5, 3.0, 3.0, 0.5);
            r24(ctx, &mut v, 12.0, 9.5, 3.0, 3.0, 0.5);
            r24(ctx, &mut v, 8.5, 6.0, 3.0, 3.0, 0.5);
            d24(ctx, &mut v, 7.2, 15.5);
        }
        IconKind::Kubernetes => {
            // 7-spoke helm wheel
            c24(ctx, &mut v, 12.0, 12.0, 7.5);
            c24(ctx, &mut v, 12.0, 12.0, 2.2);
            for i in 0..7 {
                let ang = i as f32 * (2.0 * PI / 7.0) - PI / 2.0;
                l24(
                    ctx,
                    &mut v,
                    12.0 + ang.cos() * 2.4,
                    12.0 + ang.sin() * 2.4,
                    12.0 + ang.cos() * 9.8,
                    12.0 + ang.sin() * 9.8,
                );
            }
        }
        IconKind::Stripe => {
            r24(ctx, &mut v, 3.5, 3.5, 17.0, 17.0, 3.5);
            bez24(ctx, &mut v, (15.5, 8.2), (9.0, 7.0), (9.5, 10.5));
            bez24(ctx, &mut v, (9.5, 10.5), (10.5, 12.5), (14.5, 13.2));
            bez24(ctx, &mut v, (14.5, 13.2), (16.0, 16.5), (8.5, 16.0));
        }
        IconKind::Linear => {
            c24(ctx, &mut v, 12.0, 12.0, 8.8);
            l24(ctx, &mut v, 5.2, 14.0, 10.0, 18.8);
            l24(ctx, &mut v, 4.0, 10.0, 14.0, 20.0);
            l24(ctx, &mut v, 7.0, 6.8, 17.2, 17.0);
        }
        _ => {}
    }
    v
}
