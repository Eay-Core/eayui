//! Frameworks, Libraries, Runtimes & Database glyphs (26 GPU SDF icons on a 24x24 grid).

use super::kinds::IconKind;
use super::prim::{Ctx, a24, bez24, c24, d24, dd24, l24, p24, r24};
use eayui_core::NodeId;
use std::f32::consts::PI;

pub(super) fn build(ctx: &mut Ctx<'_>, kind: IconKind) -> Vec<NodeId> {
    let mut v = Vec::new();
    match kind {
        IconKind::Angular => {
            // Angular shield + bold A
            p24(
                ctx,
                &mut v,
                &[
                    (12.0, 2.8),
                    (20.2, 5.8),
                    (18.8, 16.5),
                    (12.0, 21.2),
                    (5.2, 16.5),
                    (3.8, 5.8),
                    (12.0, 2.8),
                ],
            );
            p24(ctx, &mut v, &[(8.2, 16.5), (12.0, 7.2), (15.8, 16.5)]);
            l24(ctx, &mut v, 9.6, 13.5, 14.4, 13.5);
        }
        IconKind::Svelte => {
            // Interlocking curved S-ribbon
            bez24(ctx, &mut v, (16.5, 6.2), (13.0, 2.5), (7.8, 5.8));
            bez24(ctx, &mut v, (7.8, 5.8), (4.8, 8.2), (8.2, 11.2));
            bez24(ctx, &mut v, (8.2, 11.2), (12.5, 13.8), (16.2, 12.5));
            bez24(ctx, &mut v, (7.5, 17.8), (11.0, 21.5), (16.2, 18.2));
            bez24(ctx, &mut v, (16.2, 18.2), (19.2, 15.8), (15.8, 12.8));
            bez24(ctx, &mut v, (16.5, 6.2), (19.2, 8.5), (15.5, 11.0));
            bez24(ctx, &mut v, (7.5, 17.8), (4.8, 15.5), (8.5, 13.0));
        }
        IconKind::Nuxt => {
            // Twin overlapping mountain triangles
            p24(
                ctx,
                &mut v,
                &[(2.8, 18.0), (9.5, 6.0), (16.2, 18.0), (2.8, 18.0)],
            );
            p24(
                ctx,
                &mut v,
                &[(10.2, 18.0), (15.4, 9.0), (21.2, 18.0), (10.2, 18.0)],
            );
        }
        IconKind::Astro => {
            // Astro A-ship + curved bottom flame
            p24(
                ctx,
                &mut v,
                &[(6.0, 15.5), (9.6, 4.5), (14.4, 4.5), (18.0, 15.5)],
            );
            l24(ctx, &mut v, 7.6, 12.5, 16.4, 12.5);
            bez24(ctx, &mut v, (9.2, 15.8), (11.5, 21.5), (15.2, 18.5));
            bez24(ctx, &mut v, (15.2, 18.5), (13.2, 17.2), (14.2, 15.5));
        }
        IconKind::Remix => {
            // Rounded square with bold Remix R
            r24(ctx, &mut v, 3.5, 3.5, 17.0, 17.0, 3.2);
            v.push(ctx.dl24(8.2, 7.5, 8.2, 16.5));
            ctx.dp24(
                &mut v,
                &[
                    (8.2, 7.5),
                    (14.2, 7.5),
                    (15.8, 9.6),
                    (14.2, 11.8),
                    (8.2, 11.8),
                ],
                false,
            );
            ctx.dp24(&mut v, &[(13.2, 11.8), (15.6, 14.0), (15.6, 16.5)], false);
        }
        IconKind::SolidJs => {
            // Layered isometric S ribbons
            p24(
                ctx,
                &mut v,
                &[
                    (8.2, 5.2),
                    (19.5, 7.8),
                    (15.2, 12.2),
                    (4.5, 9.8),
                    (8.2, 5.2),
                ],
            );
            p24(
                ctx,
                &mut v,
                &[
                    (4.5, 14.2),
                    (15.2, 11.8),
                    (19.5, 16.2),
                    (8.8, 19.0),
                    (4.5, 14.2),
                ],
            );
        }
        IconKind::Vite => {
            // V-frame pierced by lightning bolt
            p24(
                ctx,
                &mut v,
                &[(3.5, 5.2), (12.0, 20.5), (20.5, 5.2), (15.2, 6.4)],
            );
            l24(ctx, &mut v, 3.5, 5.2, 9.0, 6.4);
            p24(
                ctx,
                &mut v,
                &[
                    (13.5, 3.2),
                    (9.8, 10.5),
                    (13.5, 10.2),
                    (11.2, 16.2),
                    (15.8, 8.8),
                    (12.4, 9.0),
                    (13.5, 3.2),
                ],
            );
        }
        IconKind::Flutter => {
            // Flutter folded F-chevrons
            p24(
                ctx,
                &mut v,
                &[
                    (13.2, 3.5),
                    (4.5, 12.2),
                    (7.5, 15.2),
                    (19.2, 3.5),
                    (13.2, 3.5),
                ],
            );
            p24(
                ctx,
                &mut v,
                &[
                    (13.2, 11.5),
                    (9.2, 15.5),
                    (13.8, 20.5),
                    (19.2, 20.5),
                    (14.6, 15.8),
                    (19.0, 11.5),
                    (13.2, 11.5),
                ],
            );
        }
        IconKind::NodeJs => {
            // Node.js hexagon with inner stylized N/JS ridge
            p24(
                ctx,
                &mut v,
                &[
                    (12.0, 2.5),
                    (20.2, 7.2),
                    (20.2, 16.8),
                    (12.0, 21.5),
                    (3.8, 16.8),
                    (3.8, 7.2),
                    (12.0, 2.5),
                ],
            );
            p24(
                ctx,
                &mut v,
                &[(8.8, 15.2), (8.8, 8.8), (15.2, 15.2), (15.2, 8.8)],
            );
        }
        IconKind::Deno => {
            // Circular badge with dinosaur head profile
            c24(ctx, &mut v, 12.0, 12.0, 9.0);
            ctx.dp24(
                &mut v,
                &[
                    (8.5, 19.8),
                    (8.5, 13.5),
                    (6.5, 11.2),
                    (7.5, 8.2),
                    (13.5, 7.5),
                    (16.5, 9.5),
                    (16.5, 12.8),
                    (12.5, 13.5),
                    (13.8, 19.5),
                ],
                false,
            );
            dd24(ctx, &mut v, 10.2, 10.2);
        }
        IconKind::Bun => {
            // Iconic rounded bao bun with happy face
            bez24(ctx, &mut v, (3.2, 14.2), (4.5, 5.2), (12.0, 5.2));
            bez24(ctx, &mut v, (20.8, 14.2), (19.5, 5.2), (12.0, 5.2));
            bez24(ctx, &mut v, (3.2, 14.2), (12.0, 21.2), (20.8, 14.2));
            l24(ctx, &mut v, 10.2, 5.6, 12.0, 7.8);
            l24(ctx, &mut v, 13.8, 5.6, 12.0, 7.8);
            d24(ctx, &mut v, 8.8, 13.0);
            d24(ctx, &mut v, 15.2, 13.0);
            a24(ctx, &mut v, 12.0, 14.2, 1.8, 0.2, PI - 0.2);
        }
        IconKind::Django => {
            r24(ctx, &mut v, 3.2, 3.2, 17.6, 17.6, 3.0);
            // "d"
            v.push(ctx.dl24(11.2, 6.8, 11.2, 15.8));
            ctx.dp24(
                &mut v,
                &[
                    (11.2, 10.5),
                    (7.5, 10.5),
                    (6.8, 13.2),
                    (7.5, 15.8),
                    (11.2, 15.8),
                ],
                false,
            );
            // "j"
            dd24(ctx, &mut v, 15.2, 7.8);
            ctx.dp24(&mut v, &[(15.2, 10.5), (15.2, 16.5), (13.6, 18.0)], false);
        }
        IconKind::FastApi => {
            c24(ctx, &mut v, 12.0, 12.0, 9.0);
            ctx.dp24(
                &mut v,
                &[
                    (13.2, 6.2),
                    (8.2, 12.8),
                    (12.2, 12.8),
                    (10.8, 17.8),
                    (15.8, 11.2),
                    (11.8, 11.2),
                    (13.2, 6.2),
                ],
                false,
            );
        }
        IconKind::Flask => {
            // Iconic Flask stylized curved horn/chili silhouette
            bez24(ctx, &mut v, (5.5, 5.0), (14.5, 4.5), (18.5, 12.0));
            bez24(ctx, &mut v, (18.5, 12.0), (19.5, 17.8), (12.5, 19.5));
            bez24(ctx, &mut v, (12.5, 19.5), (6.0, 19.5), (5.5, 14.2));
            bez24(ctx, &mut v, (5.5, 14.2), (9.5, 15.5), (12.5, 12.2));
            bez24(ctx, &mut v, (12.5, 12.2), (13.5, 8.8), (5.5, 5.0));
        }
        IconKind::Spring => {
            // Spring circle with inner leaf & diagonal vein
            c24(ctx, &mut v, 12.0, 12.0, 9.0);
            ctx.dp24(&mut v, &[(7.5, 15.5), (11.5, 11.5), (16.2, 7.8)], false);
            v.push(ctx.dl24(7.8, 15.2, 14.8, 15.2));
            dd24(ctx, &mut v, 15.5, 15.2);
        }
        IconKind::Laravel => {
            // Iconic isometric Laravel L-cubes
            p24(
                ctx,
                &mut v,
                &[
                    (4.0, 6.5),
                    (7.5, 4.5),
                    (11.0, 6.5),
                    (11.0, 14.5),
                    (15.5, 12.0),
                    (19.5, 14.2),
                    (19.5, 17.8),
                    (12.0, 21.2),
                    (4.0, 16.8),
                    (4.0, 6.5),
                ],
            );
            l24(ctx, &mut v, 7.5, 8.5, 7.5, 16.5);
            l24(ctx, &mut v, 7.5, 16.5, 15.5, 12.0);
            l24(ctx, &mut v, 12.0, 16.8, 12.0, 21.2);
        }
        IconKind::Rails => {
            // Curved railway arch with cross-ties
            bez24(ctx, &mut v, (4.5, 19.5), (6.5, 6.5), (19.5, 5.8));
            bez24(ctx, &mut v, (9.8, 19.5), (11.5, 11.0), (19.5, 9.8));
            l24(ctx, &mut v, 4.2, 16.2, 9.8, 16.2);
            l24(ctx, &mut v, 6.2, 12.2, 11.4, 13.0);
            l24(ctx, &mut v, 9.6, 8.6, 13.8, 10.6);
            l24(ctx, &mut v, 14.5, 6.2, 16.5, 9.8);
        }
        IconKind::DotNet => {
            r24(ctx, &mut v, 3.0, 4.5, 18.0, 15.0, 3.0);
            dd24(ctx, &mut v, 6.6, 15.2);
            // N
            ctx.dp24(
                &mut v,
                &[(9.5, 15.5), (9.5, 8.8), (14.2, 15.5), (14.2, 8.8)],
                false,
            );
            // T
            v.push(ctx.dl24(16.2, 8.8, 19.2, 8.8));
            v.push(ctx.dl24(17.7, 8.8, 17.7, 15.5));
        }
        IconKind::Express => {
            // Clean "ex" rounded glyph
            a24(ctx, &mut v, 7.4, 12.5, 3.8, 0.45, PI * 1.95);
            l24(ctx, &mut v, 3.8, 12.5, 11.2, 12.5);
            l24(ctx, &mut v, 13.5, 8.8, 20.2, 16.2);
            l24(ctx, &mut v, 20.2, 8.8, 13.5, 16.2);
        }
        IconKind::NestJs => {
            // NestJS stylized crest / feline emblem
            bez24(ctx, &mut v, (4.8, 6.5), (12.0, 3.5), (19.2, 6.5));
            bez24(ctx, &mut v, (4.8, 6.5), (3.5, 16.2), (12.0, 20.5));
            bez24(ctx, &mut v, (19.2, 6.5), (20.5, 16.2), (12.0, 20.5));
            p24(ctx, &mut v, &[(7.5, 9.8), (10.5, 11.2), (7.8, 14.5)]);
            p24(ctx, &mut v, &[(16.5, 9.8), (13.5, 11.2), (16.2, 14.5)]);
            bez24(ctx, &mut v, (9.8, 15.8), (12.0, 17.8), (14.2, 15.8));
        }
        IconKind::Electron => {
            // Crossing atomic rings with 3 outer dots + nucleus
            d24(ctx, &mut v, 12.0, 12.0);
            bez24(ctx, &mut v, (4.0, 7.5), (12.0, 4.5), (20.0, 16.5));
            bez24(ctx, &mut v, (4.0, 7.5), (12.0, 19.5), (20.0, 16.5));
            bez24(ctx, &mut v, (20.0, 7.5), (12.0, 4.5), (4.0, 16.5));
            bez24(ctx, &mut v, (20.0, 7.5), (12.0, 19.5), (4.0, 16.5));
            d24(ctx, &mut v, 12.0, 4.2);
            d24(ctx, &mut v, 4.8, 16.5);
            d24(ctx, &mut v, 19.2, 16.5);
        }
        IconKind::Tauri => {
            // Iconic Tauri interlocking crescent orbits + 2 dots
            a24(ctx, &mut v, 14.2, 9.5, 5.2, -PI * 0.85, PI * 0.35);
            a24(ctx, &mut v, 9.8, 14.5, 5.2, PI * 0.15, PI * 1.35);
            c24(ctx, &mut v, 14.2, 9.5, 1.8);
            c24(ctx, &mut v, 9.8, 14.5, 1.8);
        }
        IconKind::Prisma => {
            // Iconic 3D triangular Prisma prism
            p24(
                ctx,
                &mut v,
                &[
                    (11.2, 3.2),
                    (20.0, 17.5),
                    (9.5, 20.8),
                    (4.0, 15.8),
                    (11.2, 3.2),
                ],
            );
            l24(ctx, &mut v, 11.2, 3.2, 9.5, 20.8);
        }
        IconKind::Postgres => {
            // Classic PostgreSQL elephant head silhouette
            bez24(ctx, &mut v, (5.0, 7.5), (12.0, 2.5), (19.0, 7.5));
            bez24(ctx, &mut v, (5.0, 7.5), (3.0, 13.5), (7.8, 15.8));
            bez24(ctx, &mut v, (19.0, 7.5), (21.0, 13.5), (16.2, 15.8));
            // Trunk curving down
            bez24(ctx, &mut v, (10.2, 13.5), (10.5, 20.5), (15.5, 20.2));
            l24(ctx, &mut v, 13.8, 13.5, 13.8, 17.2);
            d24(ctx, &mut v, 9.5, 9.8);
            d24(ctx, &mut v, 14.5, 9.8);
        }
        IconKind::MongoDb => {
            // Centered MongoDB leaf with midrib & stem
            bez24(ctx, &mut v, (12.0, 3.0), (5.5, 9.8), (12.0, 18.8));
            bez24(ctx, &mut v, (12.0, 3.0), (18.5, 9.8), (12.0, 18.8));
            l24(ctx, &mut v, 12.0, 6.2, 12.0, 21.2);
        }
        IconKind::Redis => {
            // Stacked isometric Redis layers with top diamond facet
            p24(
                ctx,
                &mut v,
                &[
                    (12.0, 4.2),
                    (20.5, 8.2),
                    (12.0, 12.2),
                    (3.5, 8.2),
                    (12.0, 4.2),
                ],
            );
            p24(ctx, &mut v, &[(3.5, 12.0), (12.0, 16.0), (20.5, 12.0)]);
            p24(ctx, &mut v, &[(3.5, 15.8), (12.0, 19.8), (20.5, 15.8)]);
            d24(ctx, &mut v, 12.0, 8.2);
        }
        _ => {}
    }
    v
}
