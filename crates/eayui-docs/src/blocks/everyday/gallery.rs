//! Gallery: a mosaic with a detail line and a filmstrip viewer.

use super::*;

pub(super) const FAMILY: Family = Family {
    blocks: &[
        (
            entry(
                (314, "gallery-mosaic", "Mosaic Wall", "Mosaic Wall"),
                BlockCategory::Gallery,
                "Uneven columns of pictures with a season filter and a like on each.",
                "Pictures keep their key when the filter changes, so the ones that stay glide to their new place.",
                &["button"],
            ),
            mosaic,
        ),
        (
            entry(
                (315, "gallery-filmstrip", "Filmstrip", "Filmstrip Viewer"),
                BlockCategory::Gallery,
                "One large picture, a caption and a strip of small ones to move through.",
                "Arrows and the strip share one index. The pictures are painted with gradients here; pass your own images instead.",
                &["button"],
            ),
            filmstrip,
        ),
    ],
    ui: r#"use eayui_components::{Button, ButtonVariant, ui};

let viewer = ui!(arena, theme => Column(w_full, gap: 12.0, p: 24.0, children: [
    large_picture,
    Row(justify_between, items_center, children: [
        Column(gap: 2.0, children: [Text(title, weight: SemiBold), Text(place, color: theme.colors.text_muted)]),
        Row(gap: 6.0, children: [previous_button, next_button]),
    ]),
    Row(w_full, gap: 8.0, children: [for item in small_pictures { item }]),
]));"#,
    builder: r#"let columns: Vec<NodeId> = (0..column_count)
    .map(|col| {
        let cards: Vec<NodeId> = pictures
            .iter()
            .enumerate()
            .filter(|(i, _)| i % column_count == col)
            .map(|(_, p)| picture_card(arena, theme, p))
            .collect();
        div().col().grow(1.0).basis_0().gap(12.0).children(cards).build(arena)
    })
    .collect();
let wall = div().row().w_full().gap(12.0).children(columns).build(arena);"#,
};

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
    let chips = ["All year", "Autumn", "Summer", "Winter"]
        .iter()
        .enumerate()
        .map(|(k, l)| chip(arena, t, l, season == k, set(cx.i, 0, k)))
        .collect();
    let shown: Vec<usize> = (0..PICTURES.len())
        .filter(|&k| season == 0 || PICTURES[k].2 == season)
        .collect();
    let columns = if cx.narrow() { 2 } else { 4 };
    let columns: Vec<NodeId> = (0..columns)
        .map(|col| {
            let cards = shown
                .iter()
                .skip(col)
                .step_by(columns)
                .map(|&k| {
                    let (title, place, _, h) = PICTURES[k];
                    let liked = flag(arena, cx.i, 2 + k as u64, k == 2);
                    let like = Button::new("")
                        .a11y_label(format!("Like {title}"))
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Xs)
                        .leading_icon(if liked {
                            IconKind::Check
                        } else {
                            IconKind::Heart
                        })
                        .on_click(toggle(cx.i, 2 + k as u64))
                        .build(arena, t);
                    let line = vec![two_lines(arena, t, title, place), like];
                    let kids = [scenery(arena, k, h, t.radius.md), row(arena, 6.0, line)];
                    div()
                        .col()
                        .w_full()
                        .gap(8.0)
                        .p(8.0)
                        .rounded(t.radius.lg)
                        .bg(c.surface)
                        .border(1.0, if liked { c.accent } else { c.border })
                        .layout_key(key(cx.i, 16 + k as u64))
                        .children(kids)
                        .build(arena)
                })
                .collect();
            column(arena, 1.0, 12.0, cards)
        })
        .collect();
    let wall = div()
        .row()
        .w_full()
        .items_start()
        .gap(12.0)
        .children(columns)
        .build(arena);
    let kids = vec![
        heading(
            arena,
            t,
            "A year outdoors",
            &format!("{} pictures", shown.len()),
            22.0,
        ),
        wrapped(arena, 8.0, chips),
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
        Button::new("")
            .a11y_label(label)
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Sm)
            .leading_icon(icon)
            .on_click(set(cx.i, 0, to))
            .build(arena, t)
    };
    let count = mono(arena, t, format!("{} / {n}", at + 1));
    let prev = step(
        arena,
        "Previous picture",
        IconKind::ChevronLeft,
        (at + n - 1) % n,
    );
    let next = step(arena, "Next picture", IconKind::ChevronRight, (at + 1) % n);
    let line = vec![
        two_lines(arena, t, title, place),
        group(arena, 8.0, vec![count, prev, next]),
    ];
    let around = if cx.narrow() { 4 } else { n };
    let first = at.saturating_sub(around / 2).min(n - around);
    let strip = (first..first + around)
        .map(|k| {
            let on = k == at;
            let art = scenery(arena, k, 56.0, t.radius.sm);
            div()
                .col()
                .grow(1.0)
                .basis_0()
                .min_w(0.0)
                .p(2.0)
                .rounded(t.radius.md)
                .border(2.0, if on { c.accent } else { c.canvas })
                .opacity(if on { 1.0 } else { 0.6 })
                .cursor(CursorStyle::Pointer)
                .on_click(set(cx.i, 0, k))
                .child(art)
                .build(arena)
        })
        .collect();
    let kids = vec![
        scenery(
            arena,
            at,
            if cx.narrow() { 220.0 } else { 340.0 },
            t.radius.lg,
        ),
        row(arena, 10.0, line),
        row(arena, 6.0, strip),
    ];
    page(arena, cx, kids)
}
