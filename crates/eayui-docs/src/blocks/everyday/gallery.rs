//! Gallery: a mosaic with a detail line and a filmstrip viewer.

use super::*;
use eayui_components::ui;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (314, "gallery-mosaic", "Mosaic Wall", "Mosaic Wall"),
            (BlockCategory::Gallery, "Walls and mosaics"),
            "Uneven columns of pictures with a season filter and a like on each.",
            "Pictures keep their key when the filter changes, so the ones that stay glide to their new place.",
            &["button"],
        ),
        mosaic,
    ),
    (
        entry(
            (315, "gallery-filmstrip", "Filmstrip", "Filmstrip Viewer"),
            (BlockCategory::Gallery, "Viewers"),
            "One large picture, a caption and a strip of small ones to move through.",
            "Arrows and the strip share one index. The pictures are painted with gradients here; pass your own images instead.",
            &["button"],
        ),
        filmstrip,
    ),
];

/// `(title, place, season, height)`.
const PICTURES: [(&str, &str, usize, f32); 8] = [
    ("Last ferry", "Harbour wall", 1, 170.0),
    ("Low water", "East beach", 2, 120.0),
    ("Red hour", "Old quarry", 1, 140.0),
    ("First frost", "North field", 3, 190.0),
    ("Dust and heat", "Mill road", 2, 150.0),
    ("Green tunnel", "Canal path", 2, 180.0),
    ("Lilac smoke", "Rooftops", 3, 130.0),
    ("Ember sky", "Watchtower", 1, 160.0),
];

fn mosaic(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let season = pick(arena, cx.i, 0, 4, 0);
    let shown: Vec<usize> = (0..PICTURES.len())
        .filter(|&k| season == 0 || PICTURES[k].2 == season)
        .collect();
    let columns = if cx.narrow() { 2 } else { 4 };
    let wall = ui!(arena, t =>
        Row(
            w_full,
            items_start,
            gap: 12.0,
            children: [
                for col in 0..columns {
                    Column(
                        grow: 1.0,
                        basis_0,
                        min_w: 0.0,
                        gap: 12.0,
                        children: [
                            for &k in shown.iter().skip(col).step_by(columns) {
                                let (title, place, _, h) = PICTURES[k];
                                let liked = flag(arena, cx.i, 2 + k as u64, k == 2);
                                Column(
                                    w_full,
                                    gap: 8.0,
                                    p: 8.0,
                                    rounded: t.radius.lg,
                                    bg: c.surface,
                                    border: (1.0, if liked { c.accent } else { c.border }),
                                    layout_key: key(cx.i, 16 + k as u64),
                                    children: [
                                        scenery(arena, k, h, t.radius.md),
                                        Row(
                                            w_full,
                                            items_center,
                                            gap: 6.0,
                                            children: [
                                                two_lines(arena, t, title, place),
                                                Button(
                                                    "",
                                                    a11y_label: format!("Like {title}"),
                                                    variant: ButtonVariant::Ghost,
                                                    size: ButtonSize::Xs,
                                                    leading_icon: if liked {
                                                        IconKind::Check
                                                    } else {
                                                        IconKind::Heart
                                                    },
                                                    on_click: toggle(cx.i, 2 + k as u64),
                                                ),
                                            ],
                                        ),
                                    ],
                                )
                            }
                        ],
                    )
                }
            ],
        )
    );
    let kids = vec![
        heading(
            arena,
            t,
            "A year outdoors",
            &format!("{} pictures", shown.len()),
            22.0,
        ),
        ui!(arena, t =>
            Row(
                wrap,
                w_full,
                items_center,
                gap: 8.0,
                children: [
                    for (k, l) in ["All year", "Autumn", "Summer", "Winter"].iter().enumerate() {
                        chip(arena, t, l, season == k, set(cx.i, 0, k))
                    }
                ],
            )
        ),
        wall,
    ];
    page(arena, cx, kids)
}

fn filmstrip(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let n = PICTURES.len();
    let at = pick(arena, cx.i, 0, n, 0);
    let (title, place, _, _) = PICTURES[at];
    let step = |arena: &mut UiArena, label: &str, icon: IconKind, to: usize| {
        ui!(arena, t =>
            Button(
                "",
                a11y_label: label,
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                leading_icon: icon,
                on_click: set(cx.i, 0, to),
            )
        )
    };
    let around = if cx.narrow() { 4 } else { n };
    let first = at.saturating_sub(around / 2).min(n - around);
    let kids = vec![
        scenery(
            arena,
            at,
            if cx.narrow() { 220.0 } else { 340.0 },
            t.radius.lg,
        ),
        ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 10.0,
                children: [
                    two_lines(arena, t, title, place),
                    Row(
                        items_center,
                        gap: 8.0,
                        children: [
                            Text(
                                format!("{} / {n}", at + 1),
                                color: c.text_muted,
                                size: 11.0,
                                family: Mono,
                                no_wrap,
                            ),
                            step(
                                arena,
                                "Previous picture",
                                IconKind::ChevronLeft,
                                (at + n - 1) % n,
                            ),
                            step(arena, "Next picture", IconKind::ChevronRight, (at + 1) % n),
                        ],
                    ),
                ],
            )
        ),
        ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 6.0,
                children: [
                    for k in first..first + around {
                        let on = k == at;
                        Column(
                            grow: 1.0,
                            basis_0,
                            min_w: 0.0,
                            p: 2.0,
                            rounded: t.radius.md,
                            border: (2.0, if on { c.accent } else { c.canvas }),
                            opacity: if on { 1.0 } else { 0.6 },
                            cursor: CursorStyle::Pointer,
                            on_click: set(cx.i, 0, k),
                            child: scenery(arena, k, 56.0, t.radius.sm),
                        )
                    }
                ],
            )
        ),
    ];
    page(arena, cx, kids)
}
