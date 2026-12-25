//! Files: an upload queue and a small file browser.

use super::*;
use eayui_components::{
    AttachmentState, Checkbox, Dropzone, DropzoneFile, SegmentOption, SegmentedControl,
    SegmentedSize, ui,
};

pub(super) const FAMILY: Family = &[
    (
        entry(
            (310, "files-upload-queue", "Upload Queue", "Upload Queue"),
            (BlockCategory::Files, "Uploads"),
            "Drop area with files that are waiting, on their way, done or refused.",
            "The queue shows one file in every state, with a plain reason on the one that failed. Browse moves the running upload forward.",
            &["dropzone", "button"],
        ),
        queue,
    ),
    (
        entry(
            (311, "files-shelf", "File Shelf", "File Shelf"),
            (BlockCategory::Files, "Browsers"),
            "Folder view that switches between tiles and a list, with multi-select.",
            "Selection survives switching the view, and the bar at the bottom adds up what is selected.",
            &["checkbox", "segmented-control", "button"],
        ),
        shelf,
    ),
];

fn queue(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let step = pick(arena, cx.i, 0, 5, 2);
    let hidden = flag(arena, cx.i, 1, false);
    let ratio = 0.16 + 0.21 * step as f32;
    let moving = if step == 4 {
        DropzoneFile::new("harbour-at-dawn.jpg", "4.8 MB")
    } else {
        DropzoneFile::new(
            "harbour-at-dawn.jpg",
            format!("{:.1} of 4.8 MB", 4.8 * ratio),
        )
        .state(AttachmentState::Uploading)
        .progress(ratio)
    };
    let mut files = vec![
        DropzoneFile::new("ferry-timetable.pdf", "310 KB"),
        moving,
        DropzoneFile::new("market-stalls.png", "Waiting for its turn").state(AttachmentState::Idle),
    ];
    if !hidden {
        files.push(
            DropzoneFile::new("drone-tour.mov", "Too large: 212 MB, the limit is 20 MB")
                .state(AttachmentState::Error)
                .on_remove(toggle(cx.i, 1)),
        );
    }
    let more = Action::from_id(eayui_core::auto_set_action(
        key(cx.i, 0),
        ((step + 1) % 5) as u16,
    ));
    let zone = ui!(arena, t =>
        Dropzone(
            "Drop files here, or browse",
            more,
            subtitle: "JPG, PNG or PDF, up to 20 MB each",
            files: files,
        )
    );
    let done = if step == 4 { 2 } else { 1 };
    let kids = vec![
        heading(
            arena,
            t,
            "Add files to “Harbour guide”",
            "You can keep working while they upload.",
            20.0,
        ),
        zone,
        ui!(arena, t =>
            Row(
                w_full,
                items_center,
                justify_between,
                gap: 12.0,
                children: [
                    Text(format!("{done} of 3 uploaded"), color: c.text_muted, size: 12.5),
                    Button(
                        "Continue",
                        variant: ButtonVariant::Primary,
                        size: ButtonSize::Sm,
                        on_click: Action::from_id(eayui_core::AUTO_ACTION),
                    ),
                ],
            )
        ),
    ];
    page(arena, cx, kids)
}

/// `(name, icon, size in KB, changed)`.
const FILES: [(&str, IconKind, u32, &str); 6] = [
    ("Menu, autumn", IconKind::FileText, 84, "Today"),
    ("Supplier list", IconKind::LayoutGrid, 126, "Today"),
    ("Dining room", IconKind::Image, 3_840, "Yesterday"),
    ("Opening jingle", IconKind::Play, 1_920, "Monday"),
    ("Old menus", IconKind::Folder, 9_216, "2 Dec"),
    ("Floor plan", IconKind::FileText, 512, "28 Nov"),
];

fn size(kb: u32) -> String {
    if kb < 1024 {
        format!("{kb} KB")
    } else {
        format!("{:.1} MB", f64::from(kb) / 1024.0)
    }
}

fn shelf(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let list = pick(arena, cx.i, 0, 2, 0) == 1;
    let on: Vec<bool> = (0..FILES.len())
        .map(|k| flag(arena, cx.i, 2 + k as u64, k == 2))
        .collect();
    let views = [("Tiles", IconKind::LayoutGrid), ("List", IconKind::List)]
        .iter()
        .enumerate()
        .map(|(k, (l, icon))| SegmentOption::new(l, set(cx.i, 0, k)).icon(*icon));
    let mut kids = vec![ui!(arena, t =>
        Row(
            w_full,
            items_center,
            justify_between,
            gap: 12.0,
            children: [
                Text("Bistro Marlow", color: c.text, size: 20.0, weight: SemiBold),
                SegmentedControl(views, usize::from(list), size: SegmentedSize::Sm),
            ],
        )
    )];

    let items: Vec<NodeId> = FILES
        .iter()
        .enumerate()
        .map(|(k, (name, icon, kb, when))| {
            let act = toggle(cx.i, 2 + k as u64);
            let sub = format!("{} · {when}", size(*kb));
            let tint = if on[k] { c.accent } else { c.text_muted };
            ui!(arena, t =>
                Container(
                    rounded: t.radius.md,
                    bg: if on[k] { c.accent_subtle } else { c.surface },
                    border: (1.0, if on[k] { c.accent } else { c.border }),
                    hover_bg: c.hover,
                    cursor: CursorStyle::Pointer,
                    layout_key: key(cx.i, 16 + k as u64),
                    on_click: act,
                    if list {
                        row,
                        w_full,
                        items_center,
                        gap: 12.0,
                        p: 9.0,
                    } else {
                        col,
                        grow: 1.0,
                        basis: 118.0,
                        min_w: 110.0,
                        gap: 8.0,
                        p: 12.0,
                    },
                    children: [
                        if list {
                            Checkbox::from_bool(on[k]).on_click(act),
                            tile(arena, t, *icon, tint, 30.0),
                            two_lines(arena, t, name, &sub),
                        } else {
                            Row(
                                w_full,
                                items_center,
                                justify_between,
                                gap: 12.0,
                                children: [
                                    tile(arena, t, *icon, tint, 40.0),
                                    Checkbox::from_bool(on[k]).on_click(act),
                                ],
                            ),
                            Text(*name, color: c.text, size: 13.0, weight: Medium),
                            Text(&sub, color: c.text_muted, size: 12.0),
                        }
                    ],
                )
            )
        })
        .collect();
    kids.push(if list {
        ui!(arena, t => Column(w_full, gap: 6.0, children: [..items]))
    } else {
        ui!(arena, t => Row(wrap, w_full, items_center, gap: 10.0, children: [..items]))
    });

    let count = on.iter().filter(|x| **x).count();
    let total: u32 = FILES
        .iter()
        .zip(&on)
        .filter(|(_, on)| **on)
        .map(|(f, _)| f.2)
        .sum();
    let label = if count == 0 {
        "Nothing selected".to_string()
    } else {
        format!("{count} selected · {}", size(total))
    };
    kids.push(rule(arena, t));
    kids.push(ui!(arena, t =>
        Row(
            w_full,
            min_h: 32.0,
            items_center,
            justify_between,
            children: [
                Text(label, color: c.text_secondary, size: 12.5),
                if count > 0 {
                    let nothing = Action::from_id(eayui_core::AUTO_ACTION);
                    let acts = vec![
                        ui!(arena, t =>
                            Button(
                                "Move",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                on_click: nothing,
                            )
                        ),
                        ui!(arena, t =>
                            Button(
                                "Download",
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                on_click: nothing,
                            )
                        ),
                    ];
                    Row(items_center, gap: 6.0, children: [..acts])
                }
            ],
        )
    ));
    page(arena, cx, kids)
}
