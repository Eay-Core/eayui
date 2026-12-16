//! Programming Languages & Runtimes glyphs (26 GPU SDF icons on a 24x24 rounded-line grid).

use super::kinds::IconKind;
use super::prim::{Ctx, a24, bez24, c24, d24, dd24, l24, p24, r24, tri24};
use eayui_core::NodeId;
use std::f32::consts::PI;

pub(super) fn build(ctx: &mut Ctx<'_>, kind: IconKind) -> Vec<NodeId> {
    let mut v = Vec::new();
    match kind {
        IconKind::GoLang => {
            // Speed lines on the left
            l24(ctx, &mut v, 2.5, 9.5, 5.2, 9.5);
            l24(ctx, &mut v, 2.0, 12.2, 4.8, 12.2);
            l24(ctx, &mut v, 3.0, 14.9, 5.4, 14.9);
            // Stylized rounded "G"
            a24(ctx, &mut v, 10.2, 12.0, 3.6, 0.25, PI * 1.75);
            p24(ctx, &mut v, &[(10.4, 12.0), (13.6, 12.0), (13.6, 14.8)]);
            // Stylized rounded "O"
            c24(ctx, &mut v, 18.2, 12.0, 3.5);
        }
        IconKind::CLang => {
            // Hexagonal emblem with crisp C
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
            a24(ctx, &mut v, 12.2, 12.0, 4.4, 0.55, PI * 2.0 - 0.55);
        }
        IconKind::Cpp => {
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
            a24(ctx, &mut v, 9.8, 12.0, 3.6, 0.65, PI * 2.0 - 0.65);
            // First "+"
            l24(ctx, &mut v, 13.0, 12.0, 15.6, 12.0);
            l24(ctx, &mut v, 14.3, 10.7, 14.3, 13.3);
            // Second "+"
            l24(ctx, &mut v, 16.4, 12.0, 19.0, 12.0);
            l24(ctx, &mut v, 17.7, 10.7, 17.7, 13.3);
        }
        IconKind::CSharp => {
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
            a24(ctx, &mut v, 9.8, 12.0, 3.6, 0.65, PI * 2.0 - 0.65);
            // "#"
            l24(ctx, &mut v, 14.4, 9.6, 13.8, 14.4);
            l24(ctx, &mut v, 17.0, 9.6, 16.4, 14.4);
            l24(ctx, &mut v, 13.0, 11.0, 18.0, 11.0);
            l24(ctx, &mut v, 12.6, 13.0, 17.6, 13.0);
        }
        IconKind::Java => {
            // Iconic wavy steam plumes
            bez24(ctx, &mut v, (11.5, 9.5), (9.5, 6.8), (12.2, 3.5));
            bez24(ctx, &mut v, (14.5, 9.5), (16.5, 7.2), (14.2, 4.8));
            // Coffee cup & handle
            p24(
                ctx,
                &mut v,
                &[
                    (5.5, 11.2),
                    (16.5, 11.2),
                    (15.5, 16.5),
                    (6.5, 16.5),
                    (5.5, 11.2),
                ],
            );
            a24(ctx, &mut v, 16.5, 13.5, 2.1, -PI * 0.5, PI * 0.5);
            // Saucer waves
            bez24(ctx, &mut v, (4.0, 19.2), (11.5, 21.2), (19.0, 19.2));
        }
        IconKind::Kotlin => {
            p24(
                ctx,
                &mut v,
                &[
                    (4.5, 4.5),
                    (19.5, 4.5),
                    (12.0, 12.0),
                    (19.5, 19.5),
                    (4.5, 19.5),
                    (4.5, 4.5),
                ],
            );
            l24(ctx, &mut v, 4.5, 19.5, 19.5, 4.5);
            l24(ctx, &mut v, 4.5, 12.5, 12.5, 4.5);
        }
        IconKind::Swift => {
            // Sweeping Swift bird wings
            bez24(ctx, &mut v, (4.0, 15.8), (11.5, 21.5), (20.2, 18.2));
            bez24(ctx, &mut v, (20.2, 18.2), (18.8, 12.5), (14.5, 4.2));
            bez24(ctx, &mut v, (14.5, 4.2), (16.2, 10.5), (13.8, 13.2));
            bez24(ctx, &mut v, (8.2, 6.2), (11.2, 11.0), (13.8, 13.2));
            bez24(ctx, &mut v, (5.2, 9.2), (9.5, 14.2), (14.5, 15.8));
        }
        IconKind::Dart => {
            // Dart folded aerodynamic kite
            p24(
                ctx,
                &mut v,
                &[
                    (6.0, 7.0),
                    (13.0, 4.0),
                    (19.5, 10.5),
                    (19.5, 16.8),
                    (16.5, 19.8),
                    (10.5, 19.8),
                    (4.0, 13.2),
                    (6.0, 7.0),
                ],
            );
            l24(ctx, &mut v, 6.0, 7.0, 19.5, 16.8);
            l24(ctx, &mut v, 6.0, 7.0, 16.5, 19.8);
        }
        IconKind::Php => {
            // Oval emblem with compact "php"
            bez24(ctx, &mut v, (2.5, 12.0), (12.0, 3.8), (21.5, 12.0));
            bez24(ctx, &mut v, (2.5, 12.0), (12.0, 20.2), (21.5, 12.0));
            // left p
            l24(ctx, &mut v, 6.4, 15.2, 7.2, 10.0);
            p24(
                ctx,
                &mut v,
                &[(7.1, 10.2), (9.0, 10.2), (8.7, 12.6), (6.8, 12.6)],
            );
            // middle h
            l24(ctx, &mut v, 10.8, 8.8, 10.0, 14.2);
            p24(ctx, &mut v, &[(10.4, 11.2), (12.6, 11.2), (12.1, 14.2)]);
            // right p
            l24(ctx, &mut v, 14.3, 15.2, 15.1, 10.0);
            p24(
                ctx,
                &mut v,
                &[(15.0, 10.2), (16.9, 10.2), (16.6, 12.6), (14.7, 12.6)],
            );
        }
        IconKind::Ruby => {
            p24(
                ctx,
                &mut v,
                &[
                    (6.0, 4.5),
                    (18.0, 4.5),
                    (21.0, 9.5),
                    (12.0, 20.0),
                    (3.0, 9.5),
                    (6.0, 4.5),
                ],
            );
            l24(ctx, &mut v, 3.0, 9.5, 21.0, 9.5);
            p24(
                ctx,
                &mut v,
                &[
                    (6.0, 4.5),
                    (9.0, 9.5),
                    (12.0, 20.0),
                    (15.0, 9.5),
                    (18.0, 4.5),
                ],
            );
        }
        IconKind::Zig => {
            // Iconic Zig angled Z + side chevrons
            p24(ctx, &mut v, &[(3.2, 10.0), (3.2, 6.5), (6.5, 6.5)]);
            p24(ctx, &mut v, &[(20.8, 14.0), (20.8, 17.5), (17.5, 17.5)]);
            p24(
                ctx,
                &mut v,
                &[(6.5, 7.0), (17.8, 7.0), (6.2, 17.0), (17.5, 17.0)],
            );
            l24(ctx, &mut v, 3.5, 14.2, 7.5, 10.2);
            l24(ctx, &mut v, 16.5, 13.8, 20.5, 9.8);
        }
        IconKind::Elixir => {
            // Faceted teardrop crystal
            bez24(ctx, &mut v, (12.0, 3.0), (5.0, 11.5), (6.5, 16.2));
            bez24(ctx, &mut v, (12.0, 3.0), (19.0, 11.5), (17.5, 16.2));
            a24(ctx, &mut v, 12.0, 15.2, 5.6, 0.15, PI - 0.15);
            l24(ctx, &mut v, 12.0, 3.5, 10.2, 14.5);
            l24(ctx, &mut v, 10.2, 14.5, 17.2, 15.0);
        }
        IconKind::Scala => {
            // Three angled Scala ribbon bars
            p24(
                ctx,
                &mut v,
                &[
                    (6.0, 7.2),
                    (18.0, 4.2),
                    (18.0, 7.5),
                    (6.0, 10.5),
                    (6.0, 7.2),
                ],
            );
            p24(
                ctx,
                &mut v,
                &[
                    (6.0, 12.2),
                    (18.0, 9.2),
                    (18.0, 12.5),
                    (6.0, 15.5),
                    (6.0, 12.2),
                ],
            );
            p24(
                ctx,
                &mut v,
                &[
                    (6.0, 17.2),
                    (18.0, 14.2),
                    (18.0, 17.5),
                    (6.0, 20.5),
                    (6.0, 17.2),
                ],
            );
        }
        IconKind::Haskell => {
            // Iconic Haskell >>= lambda chevron mark
            p24(ctx, &mut v, &[(3.2, 5.5), (7.8, 12.0), (3.2, 18.5)]);
            p24(ctx, &mut v, &[(8.2, 5.5), (12.8, 12.0), (8.2, 18.5)]);
            l24(ctx, &mut v, 12.8, 12.0, 17.2, 18.5);
            l24(ctx, &mut v, 14.8, 9.8, 20.8, 9.8);
            l24(ctx, &mut v, 16.5, 13.4, 20.8, 13.4);
        }
        IconKind::Lua => {
            c24(ctx, &mut v, 11.5, 12.5, 7.5);
            c24(ctx, &mut v, 14.2, 9.8, 2.0);
            d24(ctx, &mut v, 19.6, 4.6);
        }
        IconKind::Rlang => {
            // Tilted orbital ellipse + crisp R
            bez24(ctx, &mut v, (2.8, 11.2), (11.0, 4.2), (19.5, 9.5));
            bez24(ctx, &mut v, (2.8, 11.2), (6.5, 17.2), (12.5, 16.2));
            l24(ctx, &mut v, 10.8, 9.2, 10.8, 19.2);
            p24(
                ctx,
                &mut v,
                &[
                    (10.8, 9.2),
                    (16.5, 9.2),
                    (18.0, 11.5),
                    (16.5, 14.0),
                    (10.8, 14.0),
                ],
            );
            l24(ctx, &mut v, 14.5, 14.0, 18.6, 19.2);
        }
        IconKind::Julia => {
            // Iconic 3-circle equilateral triad
            c24(ctx, &mut v, 12.0, 7.2, 3.6);
            c24(ctx, &mut v, 7.2, 16.0, 3.6);
            c24(ctx, &mut v, 16.8, 16.0, 3.6);
        }
        IconKind::Perl => {
            // Classic Perl concentric onion rings with top sprout
            c24(ctx, &mut v, 12.0, 13.5, 7.0);
            c24(ctx, &mut v, 12.0, 14.2, 4.0);
            d24(ctx, &mut v, 12.0, 14.8);
            p24(ctx, &mut v, &[(9.5, 6.8), (12.0, 3.2), (14.5, 6.8)]);
        }
        IconKind::Html5 => {
            // HTML5 shield + crisp "5"
            p24(
                ctx,
                &mut v,
                &[
                    (4.2, 3.5),
                    (19.8, 3.5),
                    (18.2, 17.8),
                    (12.0, 20.5),
                    (5.8, 17.8),
                    (4.2, 3.5),
                ],
            );
            p24(
                ctx,
                &mut v,
                &[
                    (15.8, 7.5),
                    (8.6, 7.5),
                    (9.0, 11.5),
                    (15.2, 11.5),
                    (14.6, 15.5),
                    (12.0, 16.5),
                    (9.2, 15.4),
                ],
            );
        }
        IconKind::Css3 => {
            // CSS3 shield + crisp "3"
            p24(
                ctx,
                &mut v,
                &[
                    (4.2, 3.5),
                    (19.8, 3.5),
                    (18.2, 17.8),
                    (12.0, 20.5),
                    (5.8, 17.8),
                    (4.2, 3.5),
                ],
            );
            p24(
                ctx,
                &mut v,
                &[(8.2, 7.5), (15.8, 7.5), (15.2, 11.5), (9.4, 11.5)],
            );
            p24(
                ctx,
                &mut v,
                &[(15.2, 11.5), (14.6, 15.5), (12.0, 16.5), (9.0, 15.4)],
            );
        }
        IconKind::Sql => {
            // Database cylinder with SQL query bar
            bez24(ctx, &mut v, (4.5, 6.5), (12.0, 2.8), (19.5, 6.5));
            bez24(ctx, &mut v, (4.5, 6.5), (12.0, 10.2), (19.5, 6.5));
            l24(ctx, &mut v, 4.5, 6.5, 4.5, 17.5);
            l24(ctx, &mut v, 19.5, 6.5, 19.5, 17.5);
            bez24(ctx, &mut v, (4.5, 17.5), (12.0, 21.2), (19.5, 17.5));
            bez24(ctx, &mut v, (4.5, 12.0), (12.0, 15.2), (19.5, 12.0));
            l24(ctx, &mut v, 9.2, 10.2, 14.8, 10.2);
        }
        IconKind::GraphQl => {
            // Hexagon + inscribed triangle + 6 vertex nodes
            let pts = [
                (12.0, 3.2),
                (19.6, 7.6),
                (19.6, 16.4),
                (12.0, 20.8),
                (4.4, 16.4),
                (4.4, 7.6),
            ];
            p24(
                ctx,
                &mut v,
                &[pts[0], pts[1], pts[2], pts[3], pts[4], pts[5], pts[0]],
            );
            p24(ctx, &mut v, &[pts[0], pts[2], pts[4], pts[0]]);
            for &(x, y) in &pts {
                d24(ctx, &mut v, x, y);
            }
        }
        IconKind::WebAssembly => {
            // Notched top badge + crisp WA
            p24(ctx, &mut v, &[(3.5, 4.0), (9.2, 4.0)]);
            a24(ctx, &mut v, 12.0, 4.0, 2.8, 0.0, PI);
            p24(
                ctx,
                &mut v,
                &[
                    (14.8, 4.0),
                    (20.5, 4.0),
                    (20.5, 20.0),
                    (3.5, 20.0),
                    (3.5, 4.0),
                ],
            );
            // W
            p24(
                ctx,
                &mut v,
                &[
                    (6.0, 11.5),
                    (7.2, 16.8),
                    (8.8, 13.0),
                    (10.4, 16.8),
                    (11.6, 11.5),
                ],
            );
            // A
            p24(ctx, &mut v, &[(13.2, 16.8), (15.4, 11.5), (17.6, 16.8)]);
            l24(ctx, &mut v, 14.0, 15.0, 16.8, 15.0);
        }
        IconKind::Bash => {
            // Hexagonal shell with $_ prompt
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
            p24(ctx, &mut v, &[(7.5, 9.2), (10.8, 12.0), (7.5, 14.8)]);
            l24(ctx, &mut v, 12.2, 15.0, 16.5, 15.0);
        }
        IconKind::Solidity => {
            // Stacked crystal diamond prism
            p24(
                ctx,
                &mut v,
                &[
                    (12.0, 2.8),
                    (18.2, 10.5),
                    (12.0, 13.8),
                    (5.8, 10.5),
                    (12.0, 2.8),
                ],
            );
            l24(ctx, &mut v, 12.0, 2.8, 12.0, 13.8);
            p24(ctx, &mut v, &[(6.5, 14.2), (12.0, 21.2), (17.5, 14.2)]);
            l24(ctx, &mut v, 12.0, 16.8, 12.0, 21.2);
        }
        IconKind::Markdown => {
            r24(ctx, &mut v, 2.5, 5.2, 19.0, 13.6, 2.5);
            // M
            ctx.dp24(
                &mut v,
                &[
                    (5.8, 15.2),
                    (5.8, 8.8),
                    (8.8, 12.2),
                    (11.8, 8.8),
                    (11.8, 15.2),
                ],
                false,
            );
            // Down arrow
            v.push(ctx.dl24(16.2, 8.8, 16.2, 15.0));
            ctx.dp24(&mut v, &[(14.2, 13.0), (16.2, 15.2), (18.2, 13.0)], false);
            dd24(ctx, &mut v, 16.2, 15.0);
        }
        _ => {}
    }
    let _ = tri24;
    v
}
