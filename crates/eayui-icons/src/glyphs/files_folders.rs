//! Lucide-inspired Folder, Image, Save & Trash glyphs (24 icons).

use super::kinds::IconKind;
use super::prim::{Ctx, a24, c24, d24, l24, p24, r24};
use eayui_core::NodeId;
use std::f32::consts::PI;

fn folder_shell(ctx: &mut Ctx<'_>, v: &mut Vec<NodeId>) {
    p24(
        ctx,
        v,
        &[
            (3.0, 5.5),
            (9.5, 5.5),
            (11.5, 8.0),
            (21.0, 8.0),
            (21.0, 19.0),
            (3.0, 19.0),
            (3.0, 5.5),
        ],
    );
}

fn folder_open_br(ctx: &mut Ctx<'_>, v: &mut Vec<NodeId>) {
    p24(
        ctx,
        v,
        &[
            (11.5, 19.0),
            (3.0, 19.0),
            (3.0, 5.5),
            (9.5, 5.5),
            (11.5, 8.0),
            (21.0, 8.0),
            (21.0, 11.5),
        ],
    );
}

pub(super) fn build(ctx: &mut Ctx<'_>, kind: IconKind) -> Vec<NodeId> {
    let mut v = Vec::new();
    match kind {
        IconKind::Files => {
            p24(
                ctx,
                &mut v,
                &[
                    (15.5, 2.5),
                    (9.0, 2.5),
                    (9.0, 16.5),
                    (20.0, 16.5),
                    (20.0, 7.0),
                    (15.5, 2.5),
                ],
            );
            p24(ctx, &mut v, &[(15.5, 2.5), (15.5, 7.0), (20.0, 7.0)]);
            p24(
                ctx,
                &mut v,
                &[
                    (6.0, 7.5),
                    (4.0, 7.5),
                    (4.0, 21.5),
                    (15.0, 21.5),
                    (15.0, 19.5),
                ],
            );
        }
        IconKind::FolderArchive => {
            folder_open_br(ctx, &mut v);
            c24(ctx, &mut v, 16.5, 18.0, 2.2);
            l24(ctx, &mut v, 16.5, 11.0, 16.5, 15.8);
            l24(ctx, &mut v, 15.0, 13.0, 18.0, 13.0);
        }
        IconKind::FolderClock => {
            folder_open_br(ctx, &mut v);
            c24(ctx, &mut v, 17.0, 16.5, 4.0);
            p24(ctx, &mut v, &[(17.0, 14.5), (17.0, 16.5), (18.8, 17.5)]);
        }
        IconKind::FolderCode => {
            folder_shell(ctx, &mut v);
            p24(ctx, &mut v, &[(10.0, 11.2), (8.0, 13.5), (10.0, 15.8)]);
            p24(ctx, &mut v, &[(14.0, 11.2), (16.0, 13.5), (14.0, 15.8)]);
        }
        IconKind::FolderCog => {
            folder_open_br(ctx, &mut v);
            c24(ctx, &mut v, 17.5, 16.5, 2.5);
            l24(ctx, &mut v, 17.5, 12.5, 17.5, 14.0);
            l24(ctx, &mut v, 17.5, 19.0, 17.5, 20.5);
            l24(ctx, &mut v, 13.5, 16.5, 15.0, 16.5);
            l24(ctx, &mut v, 20.0, 16.5, 21.5, 16.5);
        }
        IconKind::FolderDot => {
            folder_shell(ctx, &mut v);
            d24(ctx, &mut v, 12.0, 13.8);
        }
        IconKind::FolderDown => {
            folder_shell(ctx, &mut v);
            l24(ctx, &mut v, 12.0, 10.5, 12.0, 16.2);
            p24(ctx, &mut v, &[(9.5, 13.8), (12.0, 16.2), (14.5, 13.8)]);
        }
        IconKind::FolderUp => {
            folder_shell(ctx, &mut v);
            l24(ctx, &mut v, 12.0, 10.8, 12.0, 16.5);
            p24(ctx, &mut v, &[(9.5, 13.2), (12.0, 10.8), (14.5, 13.2)]);
        }
        IconKind::FolderGit => {
            folder_shell(ctx, &mut v);
            c24(ctx, &mut v, 12.0, 13.5, 1.8);
            l24(ctx, &mut v, 7.5, 13.5, 10.2, 13.5);
            l24(ctx, &mut v, 13.8, 13.5, 16.5, 13.5);
        }
        IconKind::FolderHeart => {
            folder_open_br(ctx, &mut v);
            p24(
                ctx,
                &mut v,
                &[
                    (17.5, 20.5),
                    (14.0, 17.0),
                    (15.5, 14.2),
                    (17.5, 15.8),
                    (19.5, 14.2),
                    (21.0, 17.0),
                    (17.5, 20.5),
                ],
            );
        }
        IconKind::FolderKey => {
            folder_open_br(ctx, &mut v);
            c24(ctx, &mut v, 15.0, 18.0, 2.2);
            l24(ctx, &mut v, 16.6, 16.4, 20.5, 12.5);
            l24(ctx, &mut v, 19.0, 14.0, 20.5, 15.5);
        }
        IconKind::FolderLock => {
            folder_open_br(ctx, &mut v);
            r24(ctx, &mut v, 14.0, 16.0, 7.5, 5.0, 1.2);
            a24(ctx, &mut v, 17.75, 16.0, 2.2, PI, PI * 2.0);
        }
        IconKind::FolderRoot => {
            p24(
                ctx,
                &mut v,
                &[
                    (4.0, 4.5),
                    (10.0, 4.5),
                    (12.0, 7.0),
                    (20.0, 7.0),
                    (20.0, 16.0),
                    (4.0, 16.0),
                    (4.0, 4.5),
                ],
            );
            l24(ctx, &mut v, 12.0, 16.0, 12.0, 19.5);
            c24(ctx, &mut v, 12.0, 20.2, 1.6);
            l24(ctx, &mut v, 4.0, 20.2, 10.4, 20.2);
            l24(ctx, &mut v, 13.6, 20.2, 20.0, 20.2);
        }
        IconKind::FolderSync => {
            folder_open_br(ctx, &mut v);
            a24(ctx, &mut v, 17.0, 16.5, 3.5, -2.5, 0.2);
            a24(ctx, &mut v, 17.0, 16.5, 3.5, 0.6, 3.3);
            p24(ctx, &mut v, &[(19.5, 13.5), (20.5, 15.5), (18.5, 15.5)]);
            p24(ctx, &mut v, &[(14.5, 19.5), (13.5, 17.5), (15.5, 17.5)]);
        }
        IconKind::FolderTree => {
            r24(ctx, &mut v, 13.0, 3.5, 8.0, 6.0, 1.4);
            r24(ctx, &mut v, 13.0, 14.5, 8.0, 6.0, 1.4);
            p24(ctx, &mut v, &[(4.0, 4.0), (4.0, 17.5), (13.0, 17.5)]);
            l24(ctx, &mut v, 4.0, 6.5, 13.0, 6.5);
        }
        IconKind::FolderX => {
            folder_shell(ctx, &mut v);
            l24(ctx, &mut v, 9.8, 11.2, 14.2, 15.8);
            l24(ctx, &mut v, 14.2, 11.2, 9.8, 15.8);
        }
        IconKind::ImageDown => {
            p24(
                ctx,
                &mut v,
                &[
                    (12.5, 20.0),
                    (4.0, 20.0),
                    (4.0, 4.0),
                    (20.0, 4.0),
                    (20.0, 12.5),
                ],
            );
            c24(ctx, &mut v, 8.8, 9.0, 1.8);
            p24(ctx, &mut v, &[(4.5, 18.0), (10.5, 12.5), (14.5, 16.0)]);
            l24(ctx, &mut v, 18.0, 14.5, 18.0, 21.0);
            p24(ctx, &mut v, &[(15.5, 18.5), (18.0, 21.0), (20.5, 18.5)]);
        }
        IconKind::ImageUp => {
            p24(
                ctx,
                &mut v,
                &[
                    (12.5, 20.0),
                    (4.0, 20.0),
                    (4.0, 4.0),
                    (20.0, 4.0),
                    (20.0, 12.5),
                ],
            );
            c24(ctx, &mut v, 8.8, 9.0, 1.8);
            p24(ctx, &mut v, &[(4.5, 18.0), (10.5, 12.5), (14.5, 16.0)]);
            l24(ctx, &mut v, 18.0, 15.0, 18.0, 21.5);
            p24(ctx, &mut v, &[(15.5, 17.5), (18.0, 15.0), (20.5, 17.5)]);
        }
        IconKind::ImagePlus => {
            p24(
                ctx,
                &mut v,
                &[
                    (12.5, 4.0),
                    (4.0, 4.0),
                    (4.0, 20.0),
                    (20.0, 20.0),
                    (20.0, 12.0),
                ],
            );
            c24(ctx, &mut v, 8.8, 9.0, 1.8);
            p24(ctx, &mut v, &[(4.5, 18.5), (11.0, 12.5), (18.5, 19.5)]);
            l24(ctx, &mut v, 18.5, 3.5, 18.5, 9.0);
            l24(ctx, &mut v, 15.8, 6.2, 21.2, 6.2);
        }
        IconKind::ImageOff => {
            r24(ctx, &mut v, 4.0, 4.0, 16.0, 16.0, 2.2);
            p24(ctx, &mut v, &[(4.5, 18.0), (10.5, 12.5), (16.5, 18.5)]);
            l24(ctx, &mut v, 2.5, 2.5, 21.5, 21.5);
        }
        IconKind::Images => {
            r24(ctx, &mut v, 7.0, 3.5, 14.0, 13.5, 2.0);
            c24(ctx, &mut v, 11.2, 8.0, 1.5);
            p24(ctx, &mut v, &[(7.5, 15.0), (13.0, 10.5), (19.5, 16.0)]);
            p24(ctx, &mut v, &[(4.0, 8.5), (4.0, 20.0), (16.5, 20.0)]);
        }
        IconKind::SaveAll => {
            p24(
                ctx,
                &mut v,
                &[
                    (7.5, 3.5),
                    (17.5, 3.5),
                    (20.5, 6.5),
                    (20.5, 16.5),
                    (7.5, 16.5),
                    (7.5, 3.5),
                ],
            );
            r24(ctx, &mut v, 11.0, 3.5, 5.5, 4.0, 0.8);
            r24(ctx, &mut v, 10.5, 11.5, 7.0, 5.0, 0.8);
            p24(ctx, &mut v, &[(4.0, 8.0), (4.0, 20.0), (16.0, 20.0)]);
        }
        IconKind::SaveOff => {
            p24(
                ctx,
                &mut v,
                &[
                    (4.0, 4.0),
                    (16.5, 4.0),
                    (20.0, 7.5),
                    (20.0, 20.0),
                    (4.0, 20.0),
                    (4.0, 4.0),
                ],
            );
            r24(ctx, &mut v, 8.0, 13.5, 8.0, 6.5, 0.8);
            l24(ctx, &mut v, 2.5, 2.5, 21.5, 21.5);
        }
        IconKind::Trash2 => {
            l24(ctx, &mut v, 3.5, 6.0, 20.5, 6.0);
            p24(
                ctx,
                &mut v,
                &[(8.5, 6.0), (8.5, 3.5), (15.5, 3.5), (15.5, 6.0)],
            );
            p24(
                ctx,
                &mut v,
                &[(5.5, 6.0), (6.5, 20.0), (17.5, 20.0), (18.5, 6.0)],
            );
            l24(ctx, &mut v, 10.0, 10.5, 10.0, 16.5);
            l24(ctx, &mut v, 14.0, 10.5, 14.0, 16.5);
        }
        _ => {}
    }
    v
}
