//! Lucide-inspired File & Archive glyphs (24 icons).

use super::kinds::IconKind;
use super::prim::{Ctx, a24, c24, d24, l24, p24, r24, tri24};
use eayui_core::NodeId;
use std::f32::consts::PI;

fn file_shell(ctx: &mut Ctx<'_>, v: &mut Vec<NodeId>) {
    p24(
        ctx,
        v,
        &[
            (5.0, 21.0),
            (5.0, 3.0),
            (14.5, 3.0),
            (19.0, 7.5),
            (19.0, 21.0),
            (5.0, 21.0),
        ],
    );
    p24(ctx, v, &[(14.5, 3.0), (14.5, 7.5), (19.0, 7.5)]);
}

fn file_open_bl(ctx: &mut Ctx<'_>, v: &mut Vec<NodeId>) {
    p24(
        ctx,
        v,
        &[
            (5.0, 12.0),
            (5.0, 3.0),
            (14.5, 3.0),
            (19.0, 7.5),
            (19.0, 21.0),
            (13.0, 21.0),
        ],
    );
    p24(ctx, v, &[(14.5, 3.0), (14.5, 7.5), (19.0, 7.5)]);
}

pub(super) fn build(ctx: &mut Ctx<'_>, kind: IconKind) -> Vec<NodeId> {
    let mut v = Vec::new();
    match kind {
        IconKind::ArchiveRestore => {
            r24(ctx, &mut v, 2.5, 3.5, 19.0, 4.5, 1.2);
            p24(ctx, &mut v, &[(4.5, 8.0), (4.5, 19.5), (9.0, 19.5)]);
            p24(ctx, &mut v, &[(19.5, 8.0), (19.5, 19.5), (15.0, 19.5)]);
            l24(ctx, &mut v, 12.0, 12.0, 12.0, 20.5);
            p24(ctx, &mut v, &[(9.0, 15.0), (12.0, 12.0), (15.0, 15.0)]);
        }
        IconKind::ArchiveX => {
            r24(ctx, &mut v, 2.5, 3.5, 19.0, 4.5, 1.2);
            p24(
                ctx,
                &mut v,
                &[(4.5, 8.0), (4.5, 19.5), (19.5, 19.5), (19.5, 8.0)],
            );
            l24(ctx, &mut v, 9.5, 11.5, 14.5, 16.5);
            l24(ctx, &mut v, 14.5, 11.5, 9.5, 16.5);
        }
        IconKind::FileBadge => {
            file_open_bl(ctx, &mut v);
            c24(ctx, &mut v, 7.5, 15.0, 2.6);
            p24(
                ctx,
                &mut v,
                &[
                    (6.0, 17.5),
                    (5.5, 21.5),
                    (7.5, 20.2),
                    (9.5, 21.5),
                    (9.0, 17.5),
                ],
            );
        }
        IconKind::FileBox => {
            file_open_bl(ctx, &mut v);
            p24(
                ctx,
                &mut v,
                &[
                    (7.5, 13.0),
                    (11.0, 15.0),
                    (11.0, 19.0),
                    (7.5, 21.0),
                    (4.0, 19.0),
                    (4.0, 15.0),
                    (7.5, 13.0),
                ],
            );
            l24(ctx, &mut v, 7.5, 17.0, 7.5, 21.0);
            l24(ctx, &mut v, 4.0, 15.0, 7.5, 17.0);
            l24(ctx, &mut v, 11.0, 15.0, 7.5, 17.0);
        }
        IconKind::FileChartColumn => {
            file_shell(ctx, &mut v);
            l24(ctx, &mut v, 9.0, 17.5, 9.0, 14.5);
            l24(ctx, &mut v, 12.0, 17.5, 12.0, 11.0);
            l24(ctx, &mut v, 15.0, 17.5, 15.0, 13.5);
        }
        IconKind::FileChartLine => {
            file_shell(ctx, &mut v);
            p24(
                ctx,
                &mut v,
                &[(8.0, 16.5), (10.5, 13.5), (13.0, 15.5), (16.0, 11.5)],
            );
        }
        IconKind::FileChartPie => {
            file_open_bl(ctx, &mut v);
            c24(ctx, &mut v, 8.0, 16.5, 3.8);
            p24(ctx, &mut v, &[(8.0, 12.7), (8.0, 16.5), (11.8, 16.5)]);
        }
        IconKind::FileClock => {
            file_open_bl(ctx, &mut v);
            c24(ctx, &mut v, 8.0, 16.5, 4.0);
            p24(ctx, &mut v, &[(8.0, 14.5), (8.0, 16.5), (9.8, 17.5)]);
        }
        IconKind::FileCog => {
            file_open_bl(ctx, &mut v);
            c24(ctx, &mut v, 7.5, 16.5, 2.5);
            l24(ctx, &mut v, 7.5, 12.5, 7.5, 14.0);
            l24(ctx, &mut v, 7.5, 19.0, 7.5, 20.5);
            l24(ctx, &mut v, 3.5, 16.5, 5.0, 16.5);
            l24(ctx, &mut v, 10.0, 16.5, 11.5, 16.5);
        }
        IconKind::FileDiff => {
            file_shell(ctx, &mut v);
            l24(ctx, &mut v, 12.0, 10.0, 12.0, 14.5);
            l24(ctx, &mut v, 9.5, 12.2, 14.5, 12.2);
            l24(ctx, &mut v, 9.5, 17.0, 14.5, 17.0);
        }
        IconKind::FileDigit => {
            file_open_bl(ctx, &mut v);
            r24(ctx, &mut v, 3.5, 14.0, 3.5, 6.0, 1.2);
            l24(ctx, &mut v, 10.0, 14.0, 10.0, 20.0);
            l24(ctx, &mut v, 8.8, 14.8, 10.0, 14.0);
            l24(ctx, &mut v, 8.5, 20.0, 11.5, 20.0);
        }
        IconKind::FileDown => {
            file_shell(ctx, &mut v);
            l24(ctx, &mut v, 12.0, 11.0, 12.0, 17.5);
            p24(ctx, &mut v, &[(9.0, 14.5), (12.0, 17.5), (15.0, 14.5)]);
        }
        IconKind::FileUp => {
            file_shell(ctx, &mut v);
            l24(ctx, &mut v, 12.0, 11.5, 12.0, 18.0);
            p24(ctx, &mut v, &[(9.0, 14.5), (12.0, 11.5), (15.0, 14.5)]);
        }
        IconKind::FileWarning => {
            file_shell(ctx, &mut v);
            l24(ctx, &mut v, 12.0, 10.0, 12.0, 14.5);
            d24(ctx, &mut v, 12.0, 17.5);
        }
        IconKind::FileHeart => {
            file_open_bl(ctx, &mut v);
            p24(
                ctx,
                &mut v,
                &[
                    (7.5, 20.5),
                    (4.0, 17.0),
                    (5.5, 14.2),
                    (7.5, 15.8),
                    (9.5, 14.2),
                    (11.0, 17.0),
                    (7.5, 20.5),
                ],
            );
        }
        IconKind::FileKey => {
            file_open_bl(ctx, &mut v);
            c24(ctx, &mut v, 6.0, 18.0, 2.2);
            l24(ctx, &mut v, 7.6, 16.4, 11.5, 12.5);
            l24(ctx, &mut v, 10.0, 14.0, 11.5, 15.5);
        }
        IconKind::FileLock => {
            file_open_bl(ctx, &mut v);
            r24(ctx, &mut v, 3.5, 16.0, 7.5, 5.0, 1.2);
            a24(ctx, &mut v, 7.25, 16.0, 2.2, PI, PI * 2.0);
        }
        IconKind::FileMusic => {
            file_open_bl(ctx, &mut v);
            c24(ctx, &mut v, 6.0, 19.0, 1.8);
            p24(
                ctx,
                &mut v,
                &[(7.8, 19.0), (7.8, 13.0), (11.5, 12.0), (11.5, 15.0)],
            );
        }
        IconKind::FilePen => {
            file_open_bl(ctx, &mut v);
            p24(
                ctx,
                &mut v,
                &[
                    (4.0, 20.5),
                    (5.0, 16.8),
                    (11.0, 11.0),
                    (13.5, 13.5),
                    (7.5, 19.5),
                    (4.0, 20.5),
                ],
            );
        }
        IconKind::FilePlay => {
            file_shell(ctx, &mut v);
            tri24(ctx, &mut v, (10.0, 11.5), (15.5, 14.5), (10.0, 17.5));
        }
        IconKind::FileQuestion => {
            file_shell(ctx, &mut v);
            a24(ctx, &mut v, 12.0, 12.2, 2.0, PI, PI * 2.4);
            l24(ctx, &mut v, 12.0, 14.2, 12.0, 15.2);
            d24(ctx, &mut v, 12.0, 17.8);
        }
        IconKind::FileScan => {
            p24(
                ctx,
                &mut v,
                &[
                    (12.0, 21.0),
                    (5.0, 21.0),
                    (5.0, 3.0),
                    (14.5, 3.0),
                    (19.0, 7.5),
                    (19.0, 11.0),
                ],
            );
            p24(ctx, &mut v, &[(14.5, 3.0), (14.5, 7.5), (19.0, 7.5)]);
            p24(ctx, &mut v, &[(14.5, 15.5), (14.5, 14.0), (16.0, 14.0)]);
            p24(ctx, &mut v, &[(19.5, 14.0), (21.0, 14.0), (21.0, 15.5)]);
            p24(ctx, &mut v, &[(21.0, 19.0), (21.0, 20.5), (19.5, 20.5)]);
            p24(ctx, &mut v, &[(16.0, 20.5), (14.5, 20.5), (14.5, 19.0)]);
        }
        IconKind::FileTerminal => {
            file_shell(ctx, &mut v);
            p24(ctx, &mut v, &[(8.5, 12.0), (11.2, 14.5), (8.5, 17.0)]);
            l24(ctx, &mut v, 12.5, 17.0, 16.0, 17.0);
        }
        IconKind::FileUser => {
            file_shell(ctx, &mut v);
            c24(ctx, &mut v, 12.0, 12.2, 2.0);
            a24(ctx, &mut v, 12.0, 19.0, 3.5, PI, PI * 2.0);
        }
        _ => {}
    }
    v
}
