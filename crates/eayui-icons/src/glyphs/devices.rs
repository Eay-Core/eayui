//! Lucide-inspired glyphs: Devices and hardware.

use super::kinds::IconKind;
use super::prim::{Ctx, a24, c24, d24, dd24, l24, p24, r24, tri24};
use eayui_core::NodeId;
use std::f32::consts::PI;

pub(super) fn build(ctx: &mut Ctx<'_>, kind: IconKind) -> Vec<NodeId> {
    let mut v = Vec::new();
    match kind {
        IconKind::BatteryCharging => {
            r24(ctx, &mut v, 2.5, 7.0, 16.5, 10.0, 2.0);
            l24(ctx, &mut v, 21.5, 10.0, 21.5, 14.0);
            p24(
                ctx,
                &mut v,
                &[(11.5, 8.5), (9.0, 12.0), (12.5, 12.0), (10.0, 15.5)],
            );
        }
        IconKind::BatteryFull => {
            r24(ctx, &mut v, 2.5, 7.0, 16.5, 10.0, 2.0);
            l24(ctx, &mut v, 21.5, 10.0, 21.5, 14.0);
            l24(ctx, &mut v, 6.5, 10.0, 6.5, 14.0);
            l24(ctx, &mut v, 10.5, 10.0, 10.5, 14.0);
            l24(ctx, &mut v, 14.5, 10.0, 14.5, 14.0);
        }
        IconKind::BatteryMedium => {
            r24(ctx, &mut v, 2.5, 7.0, 16.5, 10.0, 2.0);
            l24(ctx, &mut v, 21.5, 10.0, 21.5, 14.0);
            l24(ctx, &mut v, 6.5, 10.0, 6.5, 14.0);
            l24(ctx, &mut v, 10.5, 10.0, 10.5, 14.0);
        }
        IconKind::BatteryLow => {
            r24(ctx, &mut v, 2.5, 7.0, 16.5, 10.0, 2.0);
            l24(ctx, &mut v, 21.5, 10.0, 21.5, 14.0);
            l24(ctx, &mut v, 6.5, 10.0, 6.5, 14.0);
        }
        IconKind::BatteryWarning => {
            r24(ctx, &mut v, 2.5, 7.0, 16.5, 10.0, 2.0);
            l24(ctx, &mut v, 21.5, 10.0, 21.5, 14.0);
            l24(ctx, &mut v, 10.5, 9.0, 10.5, 12.2);
            dd24(ctx, &mut v, 10.5, 14.8);
        }
        IconKind::BluetoothConnected => {
            p24(
                ctx,
                &mut v,
                &[
                    (7.5, 7.5),
                    (16.5, 16.5),
                    (12.0, 21.0),
                    (12.0, 3.0),
                    (16.5, 7.5),
                    (7.5, 16.5),
                ],
            );
            d24(ctx, &mut v, 4.0, 12.0);
            d24(ctx, &mut v, 20.0, 12.0);
        }
        IconKind::BluetoothOff => {
            p24(
                ctx,
                &mut v,
                &[
                    (12.0, 3.0),
                    (16.5, 7.5),
                    (12.0, 12.0),
                    (12.0, 21.0),
                    (16.5, 16.5),
                ],
            );
            l24(ctx, &mut v, 2.5, 2.5, 21.5, 21.5);
        }
        IconKind::BluetoothSearching => {
            p24(
                ctx,
                &mut v,
                &[
                    (5.5, 7.5),
                    (14.5, 16.5),
                    (10.0, 21.0),
                    (10.0, 3.0),
                    (14.5, 7.5),
                    (5.5, 16.5),
                ],
            );
            a24(ctx, &mut v, 15.5, 12.0, 3.5, -0.75, 0.75);
            a24(ctx, &mut v, 15.5, 12.0, 6.5, -0.75, 0.75);
        }
        IconKind::Router => {
            r24(ctx, &mut v, 3.0, 13.5, 18.0, 6.5, 2.0);
            d24(ctx, &mut v, 7.0, 16.8);
            d24(ctx, &mut v, 10.5, 16.8);
            l24(ctx, &mut v, 16.0, 13.5, 16.0, 9.5);
            a24(ctx, &mut v, 16.0, 9.5, 3.5, -PI * 0.85, -PI * 0.15);
            a24(ctx, &mut v, 16.0, 9.5, 6.2, -PI * 0.82, -PI * 0.18);
        }
        IconKind::SatelliteDish => {
            a24(ctx, &mut v, 10.0, 12.0, 7.5, PI * 0.12, PI * 0.92);
            l24(ctx, &mut v, 4.5, 17.5, 15.5, 6.5);
            l24(ctx, &mut v, 10.5, 11.5, 15.5, 7.0);
            l24(ctx, &mut v, 8.5, 20.5, 13.5, 20.5);
            l24(ctx, &mut v, 11.0, 17.5, 11.0, 20.5);
            a24(ctx, &mut v, 15.5, 7.0, 3.5, -PI * 0.45, 0.15);
        }
        IconKind::Webcam => {
            c24(ctx, &mut v, 12.0, 10.0, 7.0);
            c24(ctx, &mut v, 12.0, 10.0, 2.8);
            l24(ctx, &mut v, 12.0, 17.0, 12.0, 20.5);
            l24(ctx, &mut v, 7.5, 20.5, 16.5, 20.5);
        }
        IconKind::Projector => {
            r24(ctx, &mut v, 2.5, 10.5, 19.0, 8.0, 2.0);
            c24(ctx, &mut v, 9.0, 14.5, 2.5);
            l24(ctx, &mut v, 14.5, 14.5, 18.0, 14.5);
            l24(ctx, &mut v, 5.5, 6.5, 7.5, 8.5);
            l24(ctx, &mut v, 9.0, 5.0, 9.0, 8.0);
            l24(ctx, &mut v, 12.5, 6.5, 10.5, 8.5);
        }
        IconKind::Flashlight => {
            p24(
                ctx,
                &mut v,
                &[
                    (7.0, 3.5),
                    (17.0, 3.5),
                    (17.0, 7.0),
                    (14.5, 10.0),
                    (14.5, 20.5),
                    (9.5, 20.5),
                    (9.5, 10.0),
                    (7.0, 7.0),
                    (7.0, 3.5),
                ],
            );
            l24(ctx, &mut v, 7.0, 6.5, 17.0, 6.5);
            d24(ctx, &mut v, 12.0, 13.0);
        }
        IconKind::Gamepad => {
            r24(ctx, &mut v, 2.5, 6.5, 19.0, 11.0, 3.0);
            l24(ctx, &mut v, 8.0, 9.5, 8.0, 14.5);
            l24(ctx, &mut v, 5.5, 12.0, 10.5, 12.0);
            d24(ctx, &mut v, 15.0, 13.0);
            d24(ctx, &mut v, 18.0, 11.0);
        }
        IconKind::Joystick => {
            r24(ctx, &mut v, 4.0, 15.5, 16.0, 5.0, 2.0);
            l24(ctx, &mut v, 12.0, 9.5, 12.0, 15.5);
            c24(ctx, &mut v, 12.0, 6.5, 3.0);
            l24(ctx, &mut v, 7.0, 15.5, 7.0, 14.0);
        }
        IconKind::Microchip => {
            r24(ctx, &mut v, 6.5, 3.0, 11.0, 18.0, 2.0);
            for y in [6.5_f32, 10.0, 14.0, 17.5] {
                l24(ctx, &mut v, 3.5, y, 6.5, y);
                l24(ctx, &mut v, 17.5, y, 20.5, y);
            }
        }
        IconKind::MemoryStick => {
            r24(ctx, &mut v, 2.5, 7.0, 19.0, 10.0, 1.8);
            l24(ctx, &mut v, 6.0, 17.0, 6.0, 19.5);
            l24(ctx, &mut v, 10.0, 17.0, 10.0, 19.5);
            l24(ctx, &mut v, 14.0, 17.0, 14.0, 19.5);
            l24(ctx, &mut v, 18.0, 17.0, 18.0, 19.5);
            l24(ctx, &mut v, 8.0, 10.5, 8.0, 13.5);
            l24(ctx, &mut v, 12.0, 10.5, 12.0, 13.5);
            l24(ctx, &mut v, 16.0, 10.5, 16.0, 13.5);
        }
        IconKind::HardDriveDownload => {
            r24(ctx, &mut v, 3.0, 13.5, 18.0, 7.0, 2.0);
            d24(ctx, &mut v, 7.0, 17.0);
            d24(ctx, &mut v, 10.5, 17.0);
            l24(ctx, &mut v, 12.0, 3.0, 12.0, 10.5);
            p24(ctx, &mut v, &[(8.5, 7.5), (12.0, 11.0), (15.5, 7.5)]);
        }
        IconKind::HardDriveUpload => {
            r24(ctx, &mut v, 3.0, 13.5, 18.0, 7.0, 2.0);
            d24(ctx, &mut v, 7.0, 17.0);
            d24(ctx, &mut v, 10.5, 17.0);
            l24(ctx, &mut v, 12.0, 3.5, 12.0, 11.0);
            p24(ctx, &mut v, &[(8.5, 6.5), (12.0, 3.0), (15.5, 6.5)]);
        }
        IconKind::MonitorCheck => {
            r24(ctx, &mut v, 2.5, 3.5, 19.0, 13.0, 2.2);
            l24(ctx, &mut v, 12.0, 16.5, 12.0, 20.5);
            l24(ctx, &mut v, 8.0, 20.5, 16.0, 20.5);
            p24(ctx, &mut v, &[(8.5, 10.2), (11.0, 12.5), (15.5, 7.8)]);
        }
        IconKind::MonitorPlay => {
            r24(ctx, &mut v, 2.5, 3.5, 19.0, 13.0, 2.2);
            l24(ctx, &mut v, 12.0, 16.5, 12.0, 20.5);
            l24(ctx, &mut v, 8.0, 20.5, 16.0, 20.5);
            tri24(ctx, &mut v, (10.0, 7.5), (15.2, 10.0), (10.0, 12.5));
        }
        IconKind::MonitorOff => {
            r24(ctx, &mut v, 2.5, 3.5, 19.0, 13.0, 2.2);
            l24(ctx, &mut v, 12.0, 16.5, 12.0, 20.5);
            l24(ctx, &mut v, 8.0, 20.5, 16.0, 20.5);
            l24(ctx, &mut v, 2.5, 2.5, 21.5, 21.5);
        }
        IconKind::MonitorSmartphone => {
            p24(
                ctx,
                &mut v,
                &[
                    (18.0, 8.0),
                    (18.0, 4.0),
                    (3.0, 4.0),
                    (3.0, 15.0),
                    (12.0, 15.0),
                ],
            );
            l24(ctx, &mut v, 8.5, 15.0, 8.5, 19.0);
            l24(ctx, &mut v, 5.5, 19.0, 11.5, 19.0);
            r24(ctx, &mut v, 15.0, 10.0, 6.5, 11.0, 1.5);
        }
        IconKind::ServerCog => {
            r24(ctx, &mut v, 3.0, 3.5, 18.0, 6.0, 1.8);
            d24(ctx, &mut v, 6.5, 6.5);
            p24(
                ctx,
                &mut v,
                &[(11.0, 19.5), (3.0, 19.5), (3.0, 13.5), (12.0, 13.5)],
            );
            d24(ctx, &mut v, 6.5, 16.5);
            c24(ctx, &mut v, 17.5, 16.5, 3.0);
            l24(ctx, &mut v, 17.5, 12.0, 17.5, 13.5);
            l24(ctx, &mut v, 17.5, 19.5, 17.5, 21.0);
            l24(ctx, &mut v, 13.0, 16.5, 14.5, 16.5);
            l24(ctx, &mut v, 20.5, 16.5, 22.0, 16.5);
        }
        IconKind::ServerOff => {
            r24(ctx, &mut v, 3.0, 3.5, 18.0, 6.0, 1.8);
            r24(ctx, &mut v, 3.0, 13.5, 18.0, 6.0, 1.8);
            l24(ctx, &mut v, 2.5, 2.5, 21.5, 21.5);
        }
        IconKind::SmartphoneCharging => {
            r24(ctx, &mut v, 6.0, 2.5, 12.0, 19.0, 2.5);
            p24(
                ctx,
                &mut v,
                &[(12.5, 7.5), (10.0, 12.0), (14.0, 12.0), (11.5, 16.5)],
            );
        }
        IconKind::RadioTower => {
            c24(ctx, &mut v, 12.0, 9.0, 2.0);
            p24(ctx, &mut v, &[(8.0, 21.0), (12.0, 11.0), (16.0, 21.0)]);
            l24(ctx, &mut v, 9.2, 17.5, 14.8, 17.5);
            a24(ctx, &mut v, 12.0, 9.0, 5.5, -2.5, -0.65);
            a24(ctx, &mut v, 12.0, 9.0, 8.5, -2.4, -0.75);
        }
        IconKind::Nfc => {
            l24(ctx, &mut v, 5.0, 8.5, 5.0, 15.5);
            a24(ctx, &mut v, 6.0, 12.0, 4.5, -0.85, 0.85);
            a24(ctx, &mut v, 6.0, 12.0, 8.5, -0.85, 0.85);
            a24(ctx, &mut v, 6.0, 12.0, 12.5, -0.8, 0.8);
        }
        IconKind::EthernetPort => {
            p24(
                ctx,
                &mut v,
                &[
                    (3.0, 6.0),
                    (21.0, 6.0),
                    (21.0, 15.5),
                    (17.5, 15.5),
                    (17.5, 18.5),
                    (6.5, 18.5),
                    (6.5, 15.5),
                    (3.0, 15.5),
                    (3.0, 6.0),
                ],
            );
            l24(ctx, &mut v, 7.5, 6.0, 7.5, 9.5);
            l24(ctx, &mut v, 10.5, 6.0, 10.5, 9.5);
            l24(ctx, &mut v, 13.5, 6.0, 13.5, 9.5);
            l24(ctx, &mut v, 16.5, 6.0, 16.5, 9.5);
        }
        IconKind::HdmiPort => {
            p24(
                ctx,
                &mut v,
                &[
                    (3.0, 8.5),
                    (21.0, 8.5),
                    (21.0, 13.5),
                    (18.0, 16.5),
                    (6.0, 16.5),
                    (3.0, 13.5),
                    (3.0, 8.5),
                ],
            );
            l24(ctx, &mut v, 7.5, 12.5, 16.5, 12.5);
        }
        IconKind::PowerOff => {
            a24(ctx, &mut v, 12.0, 12.5, 7.5, -0.85, PI + 0.85);
            l24(ctx, &mut v, 12.0, 3.0, 12.0, 9.5);
            l24(ctx, &mut v, 2.5, 2.5, 21.5, 21.5);
        }
        IconKind::Unplug => {
            l24(ctx, &mut v, 19.0, 5.0, 16.0, 8.0);
            l24(ctx, &mut v, 5.0, 19.0, 8.0, 16.0);
            p24(
                ctx,
                &mut v,
                &[
                    (13.0, 6.0),
                    (18.0, 11.0),
                    (15.0, 14.0),
                    (10.0, 9.0),
                    (13.0, 6.0),
                ],
            );
            p24(
                ctx,
                &mut v,
                &[
                    (6.0, 13.0),
                    (11.0, 18.0),
                    (13.5, 15.5),
                    (8.5, 10.5),
                    (6.0, 13.0),
                ],
            );
        }
        _ => {}
    }
    v
}
