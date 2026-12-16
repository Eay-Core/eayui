//! Extended Lucide-inspired developer, science, hardware, editor, and design tool glyphs (24×24).

use eayui_core::NodeId;

use super::IconKind;
use super::prim::Ctx;

pub(super) fn build(ctx: &mut Ctx<'_>, kind: IconKind) -> Vec<NodeId> {
    let mut p = Vec::new();
    match kind {
        IconKind::Brackets => {
            ctx.p24(
                &mut p,
                &[(9.0, 4.0), (5.0, 4.0), (5.0, 20.0), (9.0, 20.0)],
                false,
            );
            ctx.p24(
                &mut p,
                &[(15.0, 4.0), (19.0, 4.0), (19.0, 20.0), (15.0, 20.0)],
                false,
            );
        }
        IconKind::Binary => {
            p.push(ctx.r24(14.0, 3.5, 5.0, 7.0, 2.0));
            p.push(ctx.r24(5.0, 13.5, 5.0, 7.0, 2.0));
            p.push(ctx.l24(7.5, 3.5, 7.5, 10.5));
            p.push(ctx.l24(5.5, 10.5, 9.5, 10.5));
            p.push(ctx.l24(16.5, 13.5, 16.5, 20.5));
            p.push(ctx.l24(14.5, 20.5, 18.5, 20.5));
        }
        IconKind::Regex => {
            p.push(ctx.d24(6.0, 17.5, 2.2));
            p.push(ctx.l24(16.0, 4.5, 16.0, 14.5));
            p.push(ctx.l24(11.5, 7.0, 20.5, 12.0));
            p.push(ctx.l24(20.5, 7.0, 11.5, 12.0));
        }
        IconKind::Variable => {
            p.push(ctx.a24(9.0, 12.0, 6.0, 125.0, 110.0));
            p.push(ctx.a24(15.0, 12.0, 6.0, -55.0, 110.0));
            p.push(ctx.l24(9.5, 9.0, 14.5, 15.0));
            p.push(ctx.l24(14.5, 9.0, 9.5, 15.0));
        }
        IconKind::Webhook => {
            p.push(ctx.a24(12.0, 7.5, 3.8, -210.0, 240.0));
            p.push(ctx.a24(7.2, 16.2, 3.8, -90.0, 240.0));
            p.push(ctx.a24(16.8, 16.2, 3.8, 30.0, 240.0));
            p.push(ctx.d24(12.0, 7.5, 1.4));
            p.push(ctx.d24(7.2, 16.2, 1.4));
            p.push(ctx.d24(16.8, 16.2, 1.4));
        }
        IconKind::Workflow => {
            p.push(ctx.r24(3.0, 3.5, 7.5, 7.0, 2.0));
            p.push(ctx.r24(13.5, 13.5, 7.5, 7.0, 2.0));
            p.push(ctx.l24(6.8, 10.5, 6.8, 15.0));
            p.push(ctx.a24(8.8, 15.0, 2.0, 90.0, 90.0));
            p.push(ctx.l24(8.8, 17.0, 13.5, 17.0));
        }
        IconKind::Network => {
            p.push(ctx.r24(9.0, 3.0, 6.0, 5.5, 1.6));
            p.push(ctx.r24(3.0, 15.5, 6.0, 5.5, 1.6));
            p.push(ctx.r24(15.0, 15.5, 6.0, 5.5, 1.6));
            p.push(ctx.l24(12.0, 8.5, 12.0, 12.0));
            p.push(ctx.l24(6.0, 12.0, 18.0, 12.0));
            p.push(ctx.l24(6.0, 12.0, 6.0, 15.5));
            p.push(ctx.l24(18.0, 12.0, 18.0, 15.5));
        }
        IconKind::Blocks => {
            p.push(ctx.r24(13.5, 3.0, 7.5, 7.5, 2.0));
            p.push(ctx.r24(3.0, 13.5, 7.5, 7.5, 2.0));
            p.push(ctx.r24(3.0, 6.0, 7.5, 7.5, 2.0));
            p.push(ctx.r24(10.5, 13.5, 7.5, 7.5, 2.0));
        }
        IconKind::Puzzle => {
            p.push(ctx.r24(5.0, 6.0, 13.0, 13.0, 2.6));
            p.push(ctx.c24(11.5, 5.5, 2.5));
            p.push(ctx.c24(18.5, 12.5, 2.5));
        }
        IconKind::Brain => {
            p.push(ctx.l24(12.0, 4.5, 12.0, 19.5));
            p.push(ctx.a24(8.5, 8.2, 3.6, 120.0, 190.0));
            p.push(ctx.a24(15.5, 8.2, 3.6, -130.0, 190.0));
            p.push(ctx.a24(8.0, 14.5, 4.0, 75.0, 185.0));
            p.push(ctx.a24(16.0, 14.5, 4.0, -80.0, 185.0));
            p.push(ctx.d24(8.5, 11.5, 1.0));
            p.push(ctx.d24(15.5, 11.5, 1.0));
        }
        IconKind::CircuitBoard => {
            p.push(ctx.r24(3.0, 3.0, 18.0, 18.0, 3.0));
            p.push(ctx.dl24(11.0, 4.0, 11.0, 9.0));
            p.push(ctx.dl24(11.0, 9.0, 8.5, 11.5));
            p.push(ctx.dd24(8.0, 12.2, 1.6));
            p.push(ctx.dl24(15.5, 20.0, 15.5, 14.5));
            p.push(ctx.dd24(15.5, 13.5, 1.6));
        }
        IconKind::Container => {
            p.push(ctx.r24(3.0, 6.0, 18.0, 12.0, 2.4));
            for x in [7.5_f32, 12.0, 16.5] {
                p.push(ctx.dl24(x, 8.0, x, 16.0));
            }
        }
        IconKind::TestTube => {
            p.push(ctx.l24(8.0, 3.5, 16.0, 3.5));
            p.push(ctx.rc24(9.0, 3.5, 6.0, 17.0, [0.0, 0.0, 3.0, 3.0]));
            p.push(ctx.dl24(9.5, 12.0, 14.5, 12.0));
        }
        IconKind::FlaskConical => {
            p.push(ctx.l24(8.5, 3.5, 15.5, 3.5));
            let pts = [
                (10.0, 3.5),
                (10.0, 9.0),
                (4.5, 19.0),
                (19.5, 19.0),
                (14.0, 9.0),
                (14.0, 3.5),
            ];
            ctx.fill_poly24(&mut p, &pts);
            ctx.p24(&mut p, &pts, false);
            p.push(ctx.dl24(7.2, 15.0, 16.8, 15.0));
        }
        IconKind::Microscope => {
            p.push(ctx.l24(5.0, 20.5, 19.0, 20.5));
            p.push(ctx.l24(8.0, 16.5, 15.0, 16.5));
            p.push(ctx.l24(10.0, 5.0, 14.0, 12.0));
            p.push(ctx.a24(13.5, 14.5, 5.8, -65.0, 150.0));
            p.push(ctx.d24(9.5, 4.5, 1.5));
        }
        IconKind::Keyboard => {
            p.push(ctx.r24(2.5, 5.5, 19.0, 13.0, 2.8));
            for x in [6.5_f32, 10.2, 13.8, 17.5] {
                p.push(ctx.dd24(x, 9.5, 0.9));
            }
            p.push(ctx.dl24(7.5, 14.5, 16.5, 14.5));
        }
        IconKind::Mouse => {
            p.push(ctx.r24(6.0, 2.8, 12.0, 18.4, 6.0));
            p.push(ctx.dl24(12.0, 6.5, 12.0, 10.5));
        }
        IconKind::Printer => {
            p.push(ctx.rc24(6.5, 3.0, 11.0, 5.5, [1.8, 1.8, 0.0, 0.0]));
            p.push(ctx.r24(3.0, 8.5, 18.0, 8.5, 2.6));
            p.push(ctx.ro24(6.5, 14.0, 11.0, 7.0, 1.8));
        }
        IconKind::Strikethrough => {
            p.push(ctx.l24(4.0, 12.0, 20.0, 12.0));
            p.push(ctx.a24(12.0, 8.0, 4.0, 160.0, 160.0));
            p.push(ctx.a24(12.0, 16.0, 4.0, -20.0, 165.0));
        }
        IconKind::Type => {
            p.push(ctx.l24(5.0, 5.0, 19.0, 5.0));
            p.push(ctx.l24(12.0, 5.0, 12.0, 19.5));
            p.push(ctx.l24(9.0, 19.5, 15.0, 19.5));
        }
        IconKind::Heading1 => {
            p.push(ctx.l24(4.0, 6.0, 4.0, 18.0));
            p.push(ctx.l24(11.5, 6.0, 11.5, 18.0));
            p.push(ctx.l24(4.0, 12.0, 11.5, 12.0));
            ctx.p24(&mut p, &[(16.5, 10.5), (19.0, 8.5), (19.0, 18.0)], false);
        }
        IconKind::Heading2 => {
            p.push(ctx.l24(4.0, 6.0, 4.0, 18.0));
            p.push(ctx.l24(11.0, 6.0, 11.0, 18.0));
            p.push(ctx.l24(4.0, 12.0, 11.0, 12.0));
            p.push(ctx.a24(17.5, 11.2, 2.6, -180.0, 210.0));
            ctx.p24(&mut p, &[(19.5, 13.0), (15.0, 18.0), (20.2, 18.0)], false);
        }
        IconKind::ListOrdered => {
            p.push(ctx.l24(10.5, 6.5, 20.5, 6.5));
            p.push(ctx.l24(10.5, 12.0, 20.5, 12.0));
            p.push(ctx.l24(10.5, 17.5, 20.5, 17.5));
            p.push(ctx.l24(5.5, 4.5, 5.5, 8.5));
            ctx.p24(
                &mut p,
                &[(4.0, 11.0), (7.0, 11.0), (4.0, 14.0), (7.0, 14.0)],
                false,
            );
            ctx.p24(&mut p, &[(4.0, 16.5), (7.0, 17.5), (4.0, 19.0)], false);
        }
        IconKind::ListChecks => {
            ctx.p24(&mut p, &[(3.5, 7.0), (5.5, 9.0), (8.5, 5.5)], false);
            ctx.p24(&mut p, &[(3.5, 15.5), (5.5, 17.5), (8.5, 14.0)], false);
            p.push(ctx.l24(12.0, 7.5, 20.5, 7.5));
            p.push(ctx.l24(12.0, 16.0, 20.5, 16.0));
        }
        IconKind::Brush => {
            p.push(ctx.l24(10.0, 14.0, 20.0, 4.0));
            p.push(ctx.c24(7.2, 16.8, 3.6));
            p.push(ctx.l24(4.0, 20.0, 6.0, 18.5));
        }
        IconKind::PaintBucket => {
            let bucket = [(5.0, 12.0), (12.0, 5.0), (18.5, 11.5), (11.5, 18.5)];
            ctx.fill_poly24(&mut p, &bucket);
            ctx.p24(&mut p, &bucket, true);
            p.push(ctx.d24(19.5, 17.5, 2.0));
        }
        IconKind::Pipette => {
            p.push(ctx.l24(4.5, 19.5, 15.5, 8.5));
            p.push(ctx.l24(12.0, 5.5, 18.5, 12.0));
            p.push(ctx.c24(18.0, 6.0, 2.6));
        }
        IconKind::PenTool => {
            let nib = [
                (4.0, 20.0),
                (8.0, 9.0),
                (15.0, 4.5),
                (19.5, 9.0),
                (15.0, 16.0),
            ];
            ctx.fill_poly24(&mut p, &nib);
            ctx.p24(&mut p, &nib, true);
            p.push(ctx.dl24(4.5, 19.5, 11.5, 12.5));
            p.push(ctx.dd24(12.2, 11.8, 1.5));
        }
        IconKind::Eraser => {
            let pts = [
                (3.5, 14.5),
                (13.0, 5.0),
                (20.5, 12.5),
                (13.0, 20.0),
                (7.5, 20.0),
            ];
            ctx.fill_poly24(&mut p, &pts);
            ctx.p24(&mut p, &pts, true);
            p.push(ctx.dl24(8.5, 9.5, 16.0, 17.0));
            p.push(ctx.l24(13.0, 20.0, 20.5, 20.0));
        }
        IconKind::Ruler => {
            let bar = [(4.0, 15.5), (15.5, 4.0), (20.0, 8.5), (8.5, 20.0)];
            ctx.fill_poly24(&mut p, &bar);
            ctx.p24(&mut p, &bar, true);
            p.push(ctx.dl24(12.5, 7.0, 14.5, 9.0));
            p.push(ctx.dl24(9.5, 10.0, 11.5, 12.0));
            p.push(ctx.dl24(6.5, 13.0, 8.5, 15.0));
        }
        IconKind::Crop => {
            p.push(ctx.l24(6.5, 3.0, 6.5, 17.5));
            p.push(ctx.l24(6.5, 17.5, 21.0, 17.5));
            p.push(ctx.l24(3.0, 6.5, 17.5, 6.5));
            p.push(ctx.l24(17.5, 6.5, 17.5, 21.0));
        }
        IconKind::Contrast => {
            p.push(ctx.ring24(12.0, 12.0, 9.0));
            p.push(ctx.wedge(0.50, 0.50, 8.6 / 24.0, -90.0, 180.0, ctx.fg));
        }
        IconKind::Shapes => {
            let tri = [(8.0, 3.5), (12.0, 10.5), (4.0, 10.5)];
            ctx.fill_poly24(&mut p, &tri);
            ctx.p24(&mut p, &tri, true);
            p.push(ctx.c24(17.2, 7.2, 3.4));
            p.push(ctx.r24(4.0, 13.5, 7.5, 7.0, 1.8));
            p.push(ctx.r24(14.0, 13.5, 6.8, 7.0, 3.4));
        }
        IconKind::SlidersVertical => {
            for (x, ky) in [(6.0_f32, 15.0), (12.0, 8.5), (18.0, 16.0)] {
                p.push(ctx.l24(x, 3.5, x, ky - 2.4));
                p.push(ctx.l24(x, ky + 2.4, x, 20.5));
                p.push(ctx.c24(x, ky, 2.2));
            }
        }
        IconKind::Wand2 => {
            p.push(ctx.l24(4.0, 20.0, 19.5, 4.5));
            p.push(ctx.l24(15.0, 5.0, 19.0, 9.0));
            p.push(ctx.d24(6.0, 6.0, 1.3));
            p.push(ctx.d24(10.5, 4.0, 1.0));
            p.push(ctx.d24(19.5, 14.5, 1.3));
        }
        IconKind::Sparkle => {
            let pts = [
                (12.0, 2.5),
                (14.6, 9.4),
                (21.5, 12.0),
                (14.6, 14.6),
                (12.0, 21.5),
                (9.4, 14.6),
                (2.5, 12.0),
                (9.4, 9.4),
            ];
            ctx.fill_poly24(&mut p, &pts);
            ctx.p24(&mut p, &pts, true);
        }
        _ => {}
    }
    p
}
