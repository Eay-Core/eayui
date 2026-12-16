//! Extended Lucide-inspired media, weather, nature, travel, time, and lifestyle glyphs (24×24).

use std::f32::consts::PI;

use eayui_core::NodeId;

use super::IconKind;
use super::prim::Ctx;

pub(super) fn build(ctx: &mut Ctx<'_>, kind: IconKind) -> Vec<NodeId> {
    let mut p = Vec::new();
    match kind {
        IconKind::FastForward => {
            let a = [(3.5, 6.0), (11.5, 12.0), (3.5, 18.0)];
            let b = [(13.0, 6.0), (21.0, 12.0), (13.0, 18.0)];
            ctx.fill_poly24(&mut p, &a);
            ctx.fill_poly24(&mut p, &b);
            ctx.p24(&mut p, &a, true);
            ctx.p24(&mut p, &b, true);
        }
        IconKind::Rewind => {
            let a = [(11.0, 6.0), (3.0, 12.0), (11.0, 18.0)];
            let b = [(20.5, 6.0), (12.5, 12.0), (20.5, 18.0)];
            ctx.fill_poly24(&mut p, &a);
            ctx.fill_poly24(&mut p, &b);
            ctx.p24(&mut p, &a, true);
            ctx.p24(&mut p, &b, true);
        }
        IconKind::MicOff => {
            p.push(ctx.r24(8.8, 3.5, 6.4, 10.5, 3.2));
            p.push(ctx.a24(12.0, 11.5, 5.6, 0.0, 180.0));
            p.push(ctx.l24(12.0, 17.2, 12.0, 20.5));
            p.push(ctx.l24(8.5, 20.5, 15.5, 20.5));
            p.push(ctx.l24(3.5, 3.5, 20.5, 20.5));
        }
        IconKind::VideoOff => {
            p.push(ctx.r24(2.5, 6.5, 13.0, 11.0, 2.8));
            ctx.p24(
                &mut p,
                &[(15.5, 10.0), (21.2, 6.8), (21.2, 17.2), (15.5, 14.0)],
                true,
            );
            p.push(ctx.l24(3.5, 3.5, 20.5, 20.5));
        }
        IconKind::CameraOff => {
            p.push(ctx.r24(2.8, 7.0, 18.4, 12.5, 3.0));
            p.push(ctx.ring24(12.0, 13.2, 3.4));
            p.push(ctx.l24(3.5, 3.5, 20.5, 20.5));
        }
        IconKind::Radio => {
            p.push(ctx.d24(12.0, 12.0, 2.0));
            p.push(ctx.a24(12.0, 12.0, 5.2, -45.0, 90.0));
            p.push(ctx.a24(12.0, 12.0, 5.2, 135.0, 90.0));
            p.push(ctx.a24(12.0, 12.0, 8.8, -45.0, 90.0));
            p.push(ctx.a24(12.0, 12.0, 8.8, 135.0, 90.0));
        }
        IconKind::Podcast => {
            p.push(ctx.d24(12.0, 11.0, 2.0));
            p.push(ctx.l24(12.0, 13.5, 12.0, 20.5));
            p.push(ctx.l24(9.0, 20.5, 15.0, 20.5));
            p.push(ctx.a24(12.0, 11.0, 5.2, -210.0, 240.0));
            p.push(ctx.a24(12.0, 11.0, 8.6, -205.0, 230.0));
        }
        IconKind::Disc => {
            p.push(ctx.c24(12.0, 12.0, 9.0));
            p.push(ctx.dd24(12.0, 12.0, 2.6));
            if !ctx.filled() {
                p.push(ctx.ring24(12.0, 12.0, 2.6));
            }
        }
        IconKind::Cast => {
            p.push(ctx.l24(4.0, 7.5, 4.0, 5.5));
            p.push(ctx.r24(3.5, 4.5, 17.5, 14.0, 2.6));
            p.push(ctx.rect_fill(
                2.0 / 24.0,
                11.0 / 24.0,
                10.5 / 24.0,
                9.5 / 24.0,
                0.0,
                ctx.cut(),
            ));
            p.push(ctx.d24(4.2, 18.8, 1.1));
            p.push(ctx.a24(4.2, 18.8, 4.2, -90.0, 90.0));
            p.push(ctx.a24(4.2, 18.8, 7.8, -90.0, 90.0));
        }
        IconKind::Tv => {
            p.push(ctx.r24(2.5, 7.0, 19.0, 13.5, 2.8));
            ctx.p24(&mut p, &[(8.0, 3.0), (12.0, 7.0), (16.0, 3.0)], false);
        }
        IconKind::Speaker => {
            p.push(ctx.r24(5.0, 2.8, 14.0, 18.4, 2.8));
            p.push(ctx.dd24(12.0, 7.2, 1.3));
            p.push(ctx.arc_styled(0.50, 0.62, 0.16, 0.0, 360.0, ctx.stroke * 0.95, ctx.ink()));
            p.push(ctx.dd24(12.0, 14.8, 1.1));
        }
        IconKind::Clapperboard => {
            p.push(ctx.r24(3.0, 9.5, 18.0, 11.0, 2.6));
            p.push(ctx.r24(3.0, 4.5, 18.0, 5.0, 2.0));
            p.push(ctx.dl24(8.0, 5.0, 10.5, 9.0));
            p.push(ctx.dl24(14.0, 5.0, 16.5, 9.0));
        }
        IconKind::Aperture => {
            p.push(ctx.ring24(12.0, 12.0, 9.0));
            for i in 0..6 {
                let a = (i as f32) * (PI / 3.0);
                let b = a + 1.15;
                p.push(ctx.l24(
                    12.0 + a.cos() * 3.5,
                    12.0 + a.sin() * 3.5,
                    12.0 + b.cos() * 8.6,
                    12.0 + b.sin() * 8.6,
                ));
            }
        }
        IconKind::Gamepad2 => {
            p.push(ctx.r24(2.5, 6.5, 19.0, 11.5, 5.5));
            p.push(ctx.dl24(6.5, 12.2, 10.0, 12.2));
            p.push(ctx.dl24(8.2, 10.5, 8.2, 14.0));
            p.push(ctx.dd24(15.2, 13.4, 1.05));
            p.push(ctx.dd24(17.8, 11.0, 1.05));
        }
        IconKind::CloudRain | IconKind::CloudSnow | IconKind::CloudLightning => {
            draw_cloud_top(&mut p, ctx);
            match kind {
                IconKind::CloudRain => {
                    p.push(ctx.l24(8.5, 16.2, 7.5, 20.5));
                    p.push(ctx.l24(12.5, 17.0, 11.5, 21.2));
                    p.push(ctx.l24(16.5, 16.2, 15.5, 20.5));
                }
                IconKind::CloudSnow => {
                    for (x, y) in [(8.0, 18.0), (12.0, 20.2), (16.0, 18.0)] {
                        p.push(ctx.d24(x, y, 1.25));
                    }
                }
                IconKind::CloudLightning => {
                    ctx.p24(
                        &mut p,
                        &[(13.0, 13.0), (10.0, 17.5), (13.8, 17.5), (11.2, 21.5)],
                        false,
                    );
                }
                _ => {}
            }
        }
        IconKind::CloudSun => {
            p.push(ctx.c24(15.5, 8.2, 3.2));
            p.push(ctx.l24(15.5, 2.8, 15.5, 4.0));
            p.push(ctx.l24(20.0, 8.2, 21.2, 8.2));
            p.push(ctx.l24(18.8, 4.8, 19.8, 3.8));
            draw_cloud_low(&mut p, ctx);
        }
        IconKind::Wind => {
            p.push(ctx.l24(3.0, 9.5, 15.5, 9.5));
            p.push(ctx.a24(15.5, 7.0, 2.5, -180.0, 270.0));
            p.push(ctx.l24(3.0, 13.5, 18.5, 13.5));
            p.push(ctx.a24(18.5, 16.0, 2.5, -90.0, 270.0));
            p.push(ctx.l24(3.0, 17.5, 11.5, 17.5));
        }
        IconKind::Droplet => {
            if ctx.filled() {
                p.push(ctx.d24(12.0, 14.8, 5.8));
                p.push(ctx.tri24((6.6, 13.2), (17.4, 13.2), (12.0, 3.2)));
            } else {
                p.push(ctx.a24(12.0, 14.8, 5.8, -15.0, 210.0));
                p.push(ctx.l24(6.5, 13.2, 12.0, 3.5));
                p.push(ctx.l24(17.5, 13.2, 12.0, 3.5));
            }
        }
        IconKind::Snowflake => {
            for i in 0..3 {
                let a = (i as f32) * (PI / 3.0);
                let (ca, sa) = (a.cos() * 8.5, a.sin() * 8.5);
                p.push(ctx.l24(12.0 - ca, 12.0 - sa, 12.0 + ca, 12.0 + sa));
            }
            p.push(ctx.d24(12.0, 12.0, 2.0));
        }
        IconKind::Thermometer => {
            p.push(ctx.r24(9.5, 3.0, 5.0, 12.0, 2.5));
            p.push(ctx.c24(12.0, 17.0, 4.0));
            p.push(ctx.dl24(12.0, 8.5, 12.0, 16.5));
        }
        IconKind::Umbrella => {
            p.push(ctx.a24(12.0, 12.0, 8.8, -180.0, 180.0));
            p.push(ctx.l24(3.2, 12.0, 20.8, 12.0));
            p.push(ctx.l24(12.0, 12.0, 12.0, 19.0));
            p.push(ctx.a24(14.0, 19.0, 2.0, 0.0, 180.0));
        }
        IconKind::Leaf => {
            ctx.bez24(&mut p, (5.0, 19.0), (5.0, 5.0), (19.5, 4.5), 6);
            ctx.bez24(&mut p, (5.0, 19.0), (19.0, 19.0), (19.5, 4.5), 6);
            p.push(ctx.l24(4.0, 20.0, 14.0, 10.0));
        }
        IconKind::TreePine => {
            let top = [(12.0, 3.0), (17.5, 11.0), (6.5, 11.0)];
            let bot = [(12.0, 8.5), (19.5, 17.5), (4.5, 17.5)];
            ctx.fill_poly24(&mut p, &top);
            ctx.fill_poly24(&mut p, &bot);
            ctx.p24(&mut p, &top, true);
            ctx.p24(&mut p, &bot, true);
            p.push(ctx.l24(12.0, 17.5, 12.0, 21.2));
        }
        IconKind::Plane => {
            p.push(ctx.l24(12.0, 3.0, 12.0, 20.0));
            p.push(ctx.l24(3.5, 13.5, 12.0, 9.0));
            p.push(ctx.l24(20.5, 13.5, 12.0, 9.0));
            p.push(ctx.l24(8.5, 19.5, 15.5, 19.5));
        }
        IconKind::Car => {
            p.push(ctx.rc24(5.0, 6.0, 14.0, 6.0, [3.0, 3.0, 0.0, 0.0]));
            p.push(ctx.r24(2.5, 11.2, 19.0, 6.0, 2.4));
            p.push(ctx.c24(7.0, 17.5, 2.2));
            p.push(ctx.c24(17.0, 17.5, 2.2));
        }
        IconKind::Bike => {
            p.push(ctx.c24(6.0, 16.5, 3.6));
            p.push(ctx.c24(18.0, 16.5, 3.6));
            ctx.p24(
                &mut p,
                &[(6.0, 16.5), (10.5, 10.0), (15.5, 10.0), (18.0, 16.5)],
                false,
            );
            p.push(ctx.l24(10.5, 10.0, 12.0, 16.5));
            p.push(ctx.l24(15.0, 6.5, 17.5, 6.5));
        }
        IconKind::Ship => {
            p.push(ctx.r24(6.5, 5.5, 11.0, 6.5, 1.8));
            let hull = [(3.0, 12.5), (21.0, 12.5), (18.5, 18.5), (5.5, 18.5)];
            ctx.fill_poly24(&mut p, &hull);
            ctx.p24(&mut p, &hull, true);
            p.push(ctx.l24(12.0, 3.0, 12.0, 5.5));
            p.push(ctx.l24(3.0, 21.0, 21.0, 21.0));
        }
        IconKind::Anchor => {
            p.push(ctx.c24(12.0, 5.5, 2.3));
            p.push(ctx.l24(12.0, 7.8, 12.0, 20.2));
            p.push(ctx.l24(7.5, 11.0, 16.5, 11.0));
            p.push(ctx.a24(12.0, 13.2, 7.2, 10.0, 160.0));
        }
        IconKind::Map => {
            ctx.p24(
                &mut p,
                &[
                    (3.0, 6.0),
                    (9.0, 4.0),
                    (15.0, 6.5),
                    (21.0, 4.5),
                    (21.0, 18.0),
                    (15.0, 20.0),
                    (9.0, 17.5),
                    (3.0, 19.5),
                ],
                true,
            );
            p.push(ctx.l24(9.0, 4.2, 9.0, 17.5));
            p.push(ctx.l24(15.0, 6.5, 15.0, 19.8));
        }
        IconKind::Route => {
            p.push(ctx.c24(6.0, 18.5, 2.6));
            p.push(ctx.c24(18.0, 5.5, 2.6));
            p.push(ctx.l24(8.6, 18.5, 14.0, 18.5));
            p.push(ctx.a24(14.0, 15.5, 3.0, -90.0, 180.0));
            p.push(ctx.l24(14.0, 12.5, 10.0, 12.5));
            p.push(ctx.a24(10.0, 9.0, 3.5, 90.0, 180.0));
            p.push(ctx.l24(10.0, 5.5, 15.4, 5.5));
        }
        IconKind::Coffee => {
            p.push(ctx.rc24(4.0, 8.5, 12.5, 11.0, [1.4, 1.4, 4.2, 4.2]));
            p.push(ctx.a24(16.5, 13.0, 3.2, -90.0, 180.0));
            p.push(ctx.l24(7.2, 3.5, 7.2, 6.0));
            p.push(ctx.l24(10.5, 3.0, 10.5, 6.0));
            p.push(ctx.l24(13.8, 3.5, 13.8, 6.0));
        }
        IconKind::Utensils => {
            p.push(ctx.l24(6.5, 3.5, 6.5, 20.5));
            p.push(ctx.l24(4.0, 3.5, 4.0, 9.5));
            p.push(ctx.l24(9.0, 3.5, 9.0, 9.5));
            p.push(ctx.l24(4.0, 9.5, 9.0, 9.5));
            p.push(ctx.l24(17.5, 3.5, 17.5, 20.5));
            p.push(ctx.a24(17.5, 8.0, 3.5, 90.0, 180.0));
        }
        IconKind::Lamp => {
            let shade = [(6.5, 4.0), (17.5, 4.0), (20.5, 12.5), (3.5, 12.5)];
            ctx.fill_poly24(&mut p, &shade);
            ctx.p24(&mut p, &shade, true);
            p.push(ctx.l24(12.0, 12.5, 12.0, 20.0));
            p.push(ctx.l24(7.5, 20.2, 16.5, 20.2));
        }
        IconKind::HeartPulse => {
            p.push(ctx.a24(8.4, 8.6, 4.1, -185.0, 185.0));
            p.push(ctx.a24(15.6, 8.6, 4.1, -180.0, 185.0));
            p.push(ctx.l24(4.3, 9.6, 12.0, 19.5));
            p.push(ctx.l24(19.7, 9.6, 12.0, 19.5));
            ctx.p24(
                &mut p,
                &[
                    (5.5, 12.5),
                    (9.0, 12.5),
                    (10.8, 9.5),
                    (13.2, 15.0),
                    (14.8, 12.5),
                    (18.5, 12.5),
                ],
                false,
            );
        }
        IconKind::Pill => {
            p.push(ctx.r24(5.0, 8.0, 14.0, 8.0, 4.0));
            p.push(ctx.dl24(12.0, 8.5, 12.0, 15.5));
        }
        IconKind::AlarmClock => {
            p.push(ctx.c24(12.0, 13.0, 7.6));
            p.push(ctx.dl24(12.0, 8.8, 12.0, 13.2));
            p.push(ctx.dl24(12.0, 13.2, 15.2, 14.8));
            p.push(ctx.l24(4.5, 5.5, 7.2, 3.2));
            p.push(ctx.l24(19.5, 5.5, 16.8, 3.2));
        }
        IconKind::Timer => {
            p.push(ctx.l24(9.5, 2.8, 14.5, 2.8));
            p.push(ctx.c24(12.0, 13.5, 7.6));
            p.push(ctx.dl24(12.0, 13.5, 15.4, 10.2));
        }
        IconKind::Hourglass => {
            p.push(ctx.l24(6.0, 3.2, 18.0, 3.2));
            p.push(ctx.l24(6.0, 20.8, 18.0, 20.8));
            ctx.p24(
                &mut p,
                &[
                    (7.2, 3.5),
                    (7.2, 7.2),
                    (12.0, 12.0),
                    (16.8, 7.2),
                    (16.8, 3.5),
                ],
                false,
            );
            ctx.p24(
                &mut p,
                &[
                    (7.2, 20.5),
                    (7.2, 16.8),
                    (12.0, 12.0),
                    (16.8, 16.8),
                    (16.8, 20.5),
                ],
                false,
            );
        }
        IconKind::Watch => {
            p.push(ctx.c24(12.0, 12.0, 6.0));
            p.push(ctx.dl24(12.0, 9.0, 12.0, 12.2));
            p.push(ctx.dl24(12.0, 12.2, 14.2, 13.4));
            p.push(ctx.rc24(8.5, 2.5, 7.0, 4.0, [1.5, 1.5, 0.0, 0.0]));
            p.push(ctx.rc24(8.5, 17.5, 7.0, 4.0, [0.0, 0.0, 1.5, 1.5]));
        }
        IconKind::Usb => {
            p.push(ctx.l24(12.0, 4.0, 12.0, 18.0));
            ctx.p24(&mut p, &[(9.5, 6.5), (12.0, 3.5), (14.5, 6.5)], false);
            p.push(ctx.d24(12.0, 19.2, 2.0));
            ctx.p24(&mut p, &[(12.0, 14.5), (7.0, 12.0), (7.0, 9.5)], false);
            p.push(ctx.d24(7.0, 8.8, 1.4));
            ctx.p24(&mut p, &[(12.0, 12.5), (17.0, 10.0), (17.0, 8.0)], false);
            p.push(ctx.r24(15.5, 6.2, 3.0, 3.0, 0.6));
        }
        IconKind::Plug => {
            p.push(ctx.l24(9.0, 3.0, 9.0, 8.0));
            p.push(ctx.l24(15.0, 3.0, 15.0, 8.0));
            p.push(ctx.rc24(6.0, 8.0, 12.0, 8.0, [1.2, 1.2, 5.5, 5.5]));
            p.push(ctx.l24(12.0, 16.0, 12.0, 21.0));
        }
        _ => {}
    }
    p
}

fn draw_cloud_top(p: &mut Vec<NodeId>, ctx: &mut Ctx<'_>) {
    if ctx.filled() {
        p.push(ctx.d24(7.5, 11.2, 3.8));
        p.push(ctx.d24(12.0, 8.0, 4.6));
        p.push(ctx.d24(16.8, 11.2, 3.5));
        p.push(ctx.rect_fill(
            7.0 / 24.0,
            9.5 / 24.0,
            10.0 / 24.0,
            5.4 / 24.0,
            2.0 / 24.0,
            ctx.fg,
        ));
    } else {
        p.push(ctx.a24(7.5, 11.2, 3.6, 90.0, 175.0));
        p.push(ctx.a24(12.0, 8.0, 4.5, -165.0, 170.0));
        p.push(ctx.a24(16.8, 11.2, 3.5, -75.0, 165.0));
        p.push(ctx.l24(7.5, 14.8, 16.8, 14.8));
    }
}

fn draw_cloud_low(p: &mut Vec<NodeId>, ctx: &mut Ctx<'_>) {
    p.push(ctx.a24(7.2, 16.0, 3.6, 90.0, 175.0));
    p.push(ctx.a24(11.6, 13.0, 4.2, -165.0, 170.0));
    p.push(ctx.a24(16.2, 16.0, 3.4, -75.0, 165.0));
    p.push(ctx.l24(7.2, 19.6, 16.2, 19.6));
}
