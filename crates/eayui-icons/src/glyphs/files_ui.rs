//! Extended Lucide-inspired layout, window, document, folder, and book glyphs (24×24 grid).

use eayui_core::NodeId;

use super::IconKind;
use super::prim::Ctx;

pub(super) fn build(ctx: &mut Ctx<'_>, kind: IconKind) -> Vec<NodeId> {
    let mut p = Vec::new();
    match kind {
        IconKind::AppWindow => {
            p.push(ctx.r24(2.5, 4.0, 19.0, 16.0, 3.0));
            p.push(ctx.dl24(3.5, 9.0, 20.5, 9.0));
            p.push(ctx.dd24(6.2, 6.5, 0.9));
            p.push(ctx.dd24(9.2, 6.5, 0.9));
        }
        IconKind::PanelTop => {
            p.push(ctx.r24(3.0, 3.5, 18.0, 17.0, 3.0));
            p.push(ctx.dl24(4.0, 9.0, 20.0, 9.0));
            if ctx.filled() {
                p.push(ctx.rect_fill(
                    5.0 / 24.0,
                    10.5 / 24.0,
                    14.0 / 24.0,
                    8.0 / 24.0,
                    1.6 / 24.0,
                    ctx.cut(),
                ));
            }
        }
        IconKind::PanelBottom => {
            p.push(ctx.r24(3.0, 3.5, 18.0, 17.0, 3.0));
            p.push(ctx.dl24(4.0, 15.0, 20.0, 15.0));
            if ctx.filled() {
                p.push(ctx.rect_fill(
                    5.0 / 24.0,
                    5.5 / 24.0,
                    14.0 / 24.0,
                    8.0 / 24.0,
                    1.6 / 24.0,
                    ctx.cut(),
                ));
            }
        }
        IconKind::SidebarOpen | IconKind::SidebarClose => {
            p.push(ctx.r24(3.0, 3.5, 18.0, 17.0, 3.0));
            p.push(ctx.dl24(9.0, 4.5, 9.0, 19.5));
            if kind == IconKind::SidebarOpen {
                ctx.dp24(&mut p, &[(13.5, 9.5), (16.5, 12.0), (13.5, 14.5)], false);
            } else {
                ctx.dp24(&mut p, &[(16.0, 9.5), (13.0, 12.0), (16.0, 14.5)], false);
            }
        }
        IconKind::Rows => {
            p.push(ctx.r24(3.0, 3.5, 18.0, 7.2, 2.2));
            p.push(ctx.r24(3.0, 13.3, 18.0, 7.2, 2.2));
        }
        IconKind::Table => {
            p.push(ctx.r24(3.0, 3.5, 18.0, 17.0, 2.8));
            p.push(ctx.dl24(4.0, 9.0, 20.0, 9.0));
            p.push(ctx.dl24(4.0, 14.5, 20.0, 14.5));
            p.push(ctx.dl24(9.5, 4.5, 9.5, 19.5));
        }
        IconKind::Kanban => {
            p.push(ctx.r24(3.0, 4.0, 4.6, 15.0, 1.6));
            p.push(ctx.r24(9.7, 4.0, 4.6, 9.5, 1.6));
            p.push(ctx.r24(16.4, 4.0, 4.6, 12.5, 1.6));
        }
        IconKind::LayoutGrid => {
            p.push(ctx.r24(3.0, 3.0, 8.0, 10.0, 2.2));
            p.push(ctx.r24(13.0, 3.0, 8.0, 6.0, 2.2));
            p.push(ctx.r24(13.0, 11.0, 8.0, 10.0, 2.2));
            p.push(ctx.r24(3.0, 15.0, 8.0, 6.0, 2.2));
        }
        IconKind::LayoutList => {
            p.push(ctx.r24(3.0, 4.0, 6.5, 6.5, 1.8));
            p.push(ctx.r24(3.0, 13.5, 6.5, 6.5, 1.8));
            p.push(ctx.l24(13.0, 6.0, 21.0, 6.0));
            p.push(ctx.l24(13.0, 9.5, 18.5, 9.5));
            p.push(ctx.l24(13.0, 15.5, 21.0, 15.5));
            p.push(ctx.l24(13.0, 19.0, 18.5, 19.0));
        }
        IconKind::SquareStack => {
            p.push(ctx.r24(3.5, 3.5, 11.0, 11.0, 2.6));
            p.push(ctx.ro24(9.5, 9.5, 11.0, 11.0, 2.6));
        }
        IconKind::Split => {
            p.push(ctx.l24(12.0, 20.0, 12.0, 13.0));
            p.push(ctx.l24(12.0, 13.0, 5.5, 6.0));
            p.push(ctx.l24(12.0, 13.0, 18.5, 6.0));
            ctx.p24(&mut p, &[(5.5, 10.0), (5.5, 5.5), (10.0, 5.5)], false);
            ctx.p24(&mut p, &[(14.0, 5.5), (18.5, 5.5), (18.5, 10.0)], false);
        }
        IconKind::GripVertical => {
            for y in [6.0_f32, 12.0, 18.0] {
                p.push(ctx.d24(9.0, y, 1.5));
                p.push(ctx.d24(15.0, y, 1.5));
            }
        }
        IconKind::GripHorizontal => {
            for x in [6.0_f32, 12.0, 18.0] {
                p.push(ctx.d24(x, 9.0, 1.5));
                p.push(ctx.d24(x, 15.0, 1.5));
            }
        }
        IconKind::FolderCheck | IconKind::FolderMinus | IconKind::FolderSearch => {
            p.push(ctx.rc24(3.0, 4.5, 8.5, 4.5, [2.2, 2.2, 0.0, 0.0]));
            p.push(ctx.ro24(3.0, 7.2, 18.0, 12.8, 3.0));
            match kind {
                IconKind::FolderCheck => {
                    ctx.dp24(&mut p, &[(9.0, 13.8), (11.2, 16.0), (15.5, 11.5)], false);
                }
                IconKind::FolderMinus => p.push(ctx.dl24(9.0, 13.8, 15.0, 13.8)),
                IconKind::FolderSearch => {
                    p.push(ctx.arc_styled(
                        0.48,
                        0.56,
                        0.10,
                        0.0,
                        360.0,
                        ctx.stroke * 0.9,
                        ctx.ink(),
                    ));
                    p.push(ctx.dl24(13.5, 15.2, 15.8, 17.2));
                }
                _ => {}
            }
        }
        IconKind::FileCheck
        | IconKind::FileX
        | IconKind::FileMinus
        | IconKind::FileSearch
        | IconKind::FileArchive
        | IconKind::FileAudio
        | IconKind::FileVideo
        | IconKind::FileImage
        | IconKind::FileSpreadsheet
        | IconKind::FileJson => {
            p.push(ctx.rc24(4.5, 2.8, 15.0, 18.4, [2.4, 5.2, 2.4, 2.4]));
            if !ctx.filled() {
                ctx.p24(&mut p, &[(13.5, 3.2), (13.5, 8.2), (18.8, 8.2)], false);
            }
            match kind {
                IconKind::FileCheck => {
                    ctx.dp24(&mut p, &[(8.8, 14.2), (11.2, 16.5), (15.5, 11.8)], false);
                }
                IconKind::FileX => {
                    p.push(ctx.dl24(9.5, 11.8, 14.5, 16.8));
                    p.push(ctx.dl24(14.5, 11.8, 9.5, 16.8));
                }
                IconKind::FileMinus => p.push(ctx.dl24(9.0, 14.2, 15.0, 14.2)),
                IconKind::FileSearch => {
                    p.push(ctx.arc_styled(
                        0.48,
                        0.58,
                        0.10,
                        0.0,
                        360.0,
                        ctx.stroke * 0.9,
                        ctx.ink(),
                    ));
                    p.push(ctx.dl24(13.4, 15.8, 15.6, 17.8));
                }
                IconKind::FileArchive => {
                    for y in [9.0_f32, 12.0, 15.0, 18.0] {
                        p.push(ctx.dl24(9.5, y, 12.5, y));
                    }
                }
                IconKind::FileAudio => {
                    p.push(ctx.dl24(13.5, 10.5, 13.5, 16.2));
                    p.push(ctx.dl24(13.5, 10.5, 16.2, 11.4));
                    p.push(ctx.dd24(11.6, 16.4, 1.7));
                }
                IconKind::FileVideo => {
                    ctx.dp24(&mut p, &[(10.0, 11.2), (15.5, 14.2), (10.0, 17.2)], true);
                }
                IconKind::FileImage => {
                    p.push(ctx.dd24(9.2, 11.5, 1.2));
                    ctx.dp24(
                        &mut p,
                        &[(7.5, 17.5), (11.5, 13.5), (14.0, 15.8), (16.5, 13.8)],
                        false,
                    );
                }
                IconKind::FileSpreadsheet => {
                    p.push(ctx.dl24(8.0, 12.5, 16.0, 12.5));
                    p.push(ctx.dl24(8.0, 16.0, 16.0, 16.0));
                    p.push(ctx.dl24(12.0, 10.5, 12.0, 18.0));
                }
                IconKind::FileJson => {
                    ctx.dp24(
                        &mut p,
                        &[(10.5, 11.0), (9.0, 12.5), (9.0, 16.0), (10.5, 17.5)],
                        false,
                    );
                    ctx.dp24(
                        &mut p,
                        &[(13.5, 11.0), (15.0, 12.5), (15.0, 16.0), (13.5, 17.5)],
                        false,
                    );
                }
                _ => {}
            }
        }
        IconKind::CloudOff => {
            p.push(ctx.a24(7.5, 13.5, 4.0, 90.0, 170.0));
            p.push(ctx.a24(12.2, 9.8, 4.8, -155.0, 155.0));
            p.push(ctx.a24(17.2, 13.5, 3.8, -70.0, 160.0));
            p.push(ctx.l24(7.5, 17.5, 17.2, 17.5));
            p.push(ctx.l24(3.5, 3.5, 20.5, 20.5));
        }
        IconKind::BookOpen => {
            p.push(ctx.l24(12.0, 6.5, 12.0, 19.5));
            p.push(ctx.rc24(2.5, 4.5, 9.5, 14.5, [2.0, 3.5, 0.0, 2.0]));
            p.push(ctx.rc24(12.0, 4.5, 9.5, 14.5, [3.5, 2.0, 2.0, 0.0]));
        }
        IconKind::Notebook => {
            p.push(ctx.r24(5.5, 3.0, 14.5, 18.0, 2.8));
            for y in [6.5_f32, 10.2, 13.8, 17.5] {
                p.push(ctx.l24(3.2, y, 6.5, y));
            }
            p.push(ctx.dl24(10.0, 8.5, 16.2, 8.5));
            p.push(ctx.dl24(10.0, 12.5, 16.2, 12.5));
        }
        IconKind::BookmarkCheck => {
            p.push(ctx.rc24(5.5, 3.2, 13.0, 16.5, [2.4, 2.4, 0.0, 0.0]));
            p.push(ctx.tri_col(
                (5.5 / 24.0, 20.5 / 24.0),
                (18.5 / 24.0, 20.5 / 24.0),
                (12.0 / 24.0, 16.0 / 24.0),
                ctx.cut(),
            ));
            ctx.dp24(&mut p, &[(9.0, 10.5), (11.2, 12.8), (15.2, 8.5)], false);
        }
        IconKind::Newspaper => {
            p.push(ctx.r24(3.0, 4.0, 15.0, 16.0, 2.6));
            p.push(ctx.rc24(18.0, 7.5, 3.5, 12.5, [0.0, 2.0, 2.0, 0.0]));
            p.push(ctx.dl24(6.5, 8.5, 14.5, 8.5));
            p.push(ctx.dl24(6.5, 12.2, 14.5, 12.2));
            p.push(ctx.dl24(6.5, 15.8, 11.5, 15.8));
        }
        _ => {}
    }
    p
}
